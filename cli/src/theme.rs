//! `dotfiles theme`: the color theme for Ghostty, Neovim, tmux, and dotfiles'
//! own output. Themes are `themes/<name>.toml` in the dotfiles repo plus any
//! pack's `theme.toml`. `resolved` builds the merged theme the templates
//! read as `theme`; `resolve` names the theme in effect and why.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::Deserialize;
use serde_json::{Map, Value, json};

use crate::config::{Config, Pack, Paths};
use crate::{Format, Outcome, ui};

/// The default theme, and the base every other theme is merged onto.
pub const DEFAULT: &str = "cyberdream";

/// Validated copies of pack themes, read by the templates; one per pack,
/// named by `Pack::key`. Written only after a file parses.
const PACK_THEMES: &str = ".local/share/dotfiles/pack-themes";

#[derive(Deserialize)]
struct Header {
    name: String,
    #[serde(default)]
    description: String,
}

#[derive(Debug, Clone)]
pub struct Theme {
    pub name: String,
    pub description: String,
    /// "built-in" or the pack's name.
    pub source: String,
}

/// Every available theme: built-ins, then pack themes in pack order. Bad
/// pack files are returned as (spec, error) and skipped. Good pack files
/// are copied for the templates; copies of removed packs go.
pub fn discover(source: &Path, packs: &[Pack], home: &Path) -> (Vec<Theme>, Vec<(String, String)>) {
    let mut themes = Vec::new();
    let mut files: Vec<PathBuf> = std::fs::read_dir(source.join("themes"))
        .map(|d| d.flatten().map(|e| e.path()).collect())
        .unwrap_or_default();
    files.sort();
    for path in files
        .iter()
        .filter(|p| p.extension().is_some_and(|e| e == "toml"))
    {
        if let Some(h) = read_header(path) {
            themes.push(Theme {
                name: h.name,
                description: h.description,
                source: "built-in".into(),
            });
        }
    }
    let copies = home.join(PACK_THEMES);
    let mut keep = BTreeSet::new();
    let mut errors = Vec::new();
    for pack in packs {
        let path = pack.dir.join("theme.toml");
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let file = format!("{}.toml", pack.key);
        keep.insert(file.clone());
        match toml::from_str::<Header>(&text) {
            Ok(h) if !h.name.is_empty() => {
                let copy = copies.join(&file);
                if std::fs::read_to_string(&copy).ok().as_deref() != Some(text.as_str()) {
                    let _ = std::fs::create_dir_all(&copies);
                    let _ = std::fs::write(&copy, &text);
                }
                themes.push(Theme {
                    name: h.name,
                    description: h.description,
                    source: format!("pack {}", pack.name()),
                });
            }
            Ok(_) => errors.push((pack.spec.clone(), "missing string field `name`".into())),
            Err(e) => errors.push((pack.spec.clone(), e.message().to_string())),
        }
    }
    if let Ok(entries) = std::fs::read_dir(&copies) {
        for entry in entries.flatten() {
            if !keep.contains(&entry.file_name().to_string_lossy().to_string()) {
                let _ = std::fs::remove_file(entry.path());
            }
        }
    }
    (themes, errors)
}

/// `over` laid onto `base`: tables merge key by key, anything else replaces.
fn overlay(base: &mut Map<String, Value>, over: &Map<String, Value>) {
    for (key, value) in over {
        match (base.get_mut(key), value) {
            (Some(Value::Object(below)), Value::Object(above)) => overlay(below, above),
            _ => {
                base.insert(key.clone(), value.clone());
            }
        }
    }
}

/// The machine's theme as the templates see it: themes/cyberdream.toml (the
/// base) with the chosen theme laid over it, so a theme lists only what it
/// changes. Chosen: the `theme` setting (a themes/<name>.toml, or a pack
/// theme with that name), else the last pack that ships a theme.toml, else
/// the base. Pack themes are read from validated copies, never the pack's
/// own file: a broken pack file must not break every apply.
pub fn resolved(
    source: &Path,
    packs: &[Pack],
    home: &Path,
    setting: Option<&str>,
) -> Result<Value> {
    let read = |path: &Path| -> Result<Map<String, Value>> {
        match crate::engine::data::read_toml(path)? {
            Value::Object(map) => Ok(map),
            _ => bail!("{}: not a table", path.display()),
        }
    };
    let mut theme = read(&source.join("themes").join(format!("{DEFAULT}.toml")))
        .context("the default theme")?;
    let name = setting.unwrap_or_default();
    let builtin = source.join("themes").join(format!("{name}.toml"));
    let mut chosen = Map::new();
    if !name.is_empty() && builtin.exists() {
        chosen = read(&builtin)?;
    } else {
        for pack in packs {
            let copy = home.join(PACK_THEMES).join(format!("{}.toml", pack.key));
            if !copy.exists() || !pack.dir.join("theme.toml").exists() {
                continue;
            }
            let pack_theme = read(&copy)?;
            let pack_name = pack_theme
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default();
            if name.is_empty() || pack_name == name {
                chosen = pack_theme;
            }
        }
    }
    overlay(&mut theme, &chosen);
    // Sections tied to one plugin replace the base instead of merging:
    // tokyonight must not inherit cyberdream's setup options or module.
    for (section, defaults) in [
        ("nvim", json!({ "background": "dark", "setup": {} })),
        ("tmux", json!({ "colors": {} })),
    ] {
        if let (Some(Value::Object(own)), Value::Object(mut filled)) =
            (chosen.get(section), defaults)
        {
            overlay(&mut filled, own);
            theme.insert(section.to_string(), Value::Object(filled));
        }
    }
    Ok(Value::Object(theme))
}

fn read_header(path: &Path) -> Option<Header> {
    toml::from_str(&std::fs::read_to_string(path).ok()?).ok()
}

/// The theme in effect and why: the `theme` setting when it names a known
/// theme (built-ins win a name clash), else the last pack theme, else the
/// default. The bool is false when `theme` names something unknown.
pub fn resolve<'a>(
    setting: Option<&str>,
    themes: &'a [Theme],
) -> (Option<&'a Theme>, &'static str, bool) {
    let builtin = |n: &str| {
        themes
            .iter()
            .find(|t| t.name == n && t.source == "built-in")
    };
    let from_pack = |n: &str| {
        themes
            .iter()
            .rev()
            .find(|t| t.name == n && t.source != "built-in")
    };
    if let Some(name) = setting {
        if let Some(t) = builtin(name).or_else(|| from_pack(name)) {
            return (Some(t), "set on this machine", true);
        }
        return (
            builtin(DEFAULT),
            "default (the setting names an unknown theme)",
            false,
        );
    }
    if let Some(t) = themes.iter().rev().find(|t| t.source != "built-in") {
        return (Some(t), "from the last pack with a theme", true);
    }
    (builtin(DEFAULT), "default", true)
}

fn load() -> Result<(Paths, Config, Vec<Theme>)> {
    let (paths, config) = crate::adopt::open()?;
    let packs = config.packs(&paths.home);
    let (themes, errors) = discover(&paths.source, &packs, &paths.home);
    for (spec, error) in errors {
        ui::warn(&format!("{spec}: theme ignored: {error}"));
    }
    Ok((paths, config, themes))
}

pub fn list(ctx: &crate::commands::Ctx) -> Result<Outcome> {
    let (_, config, themes) = load()?;
    let setting = config.data_str("theme");
    let (current, why, _) = resolve(setting.as_deref(), &themes);
    let current = current.map(|t| (t.name.clone(), t.source.clone()));
    if ctx.format == Format::Json {
        let data: Vec<_> = themes
            .iter()
            .map(|t| {
                json!({
                    "name": t.name, "description": t.description, "source": t.source,
                    "current": current.as_ref() == Some(&(t.name.clone(), t.source.clone())),
                })
            })
            .collect();
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({ "setting": setting, "themes": data }))?
        );
        return Ok(Outcome::Done);
    }
    ui::section("Themes (Ghostty, Neovim, tmux, dotfiles output)");
    let width = themes.iter().map(|t| t.name.len()).max().unwrap_or(0);
    for t in &themes {
        let line = format!(
            "{:<width$}  {}  {}",
            t.name,
            ui::dim(&t.source),
            t.description
        );
        if current.as_ref() == Some(&(t.name.clone(), t.source.clone())) {
            ui::ok(&format!("{line}  ({why})"));
        } else {
            ui::skip(&line);
        }
    }
    ui::hint("switch: dotfiles theme set <name>; follow packs again: dotfiles theme set auto");
    Ok(Outcome::Done)
}

pub fn set(ctx: &crate::commands::Ctx, name: &str) -> Result<Outcome> {
    let (paths, mut config, themes) = load()?;
    let value = if name == "auto" { "" } else { name };
    if !value.is_empty() && !themes.iter().any(|t| t.name == value) {
        let known: Vec<&str> = themes.iter().map(|t| t.name.as_str()).collect();
        bail!(
            "unknown theme `{name}`; known: {} (or auto)",
            known.join(", ")
        );
    }
    if config.data_str("theme").unwrap_or_default() == value {
        ui::skip(&format!("theme already {name}"));
        return Ok(Outcome::NoChange);
    }
    ui::section("Theme");
    ui::change('~', &format!("theme: {name}"));
    if ctx.dry_run {
        ui::skip("dry run; nothing saved");
        return Ok(Outcome::Done);
    }
    config.set_data_str("theme", value)?;
    config.save()?;
    ui::ok(&format!("saved to {}", paths.config.display()));
    crate::commands::apply_files(&paths, &config)?;
    ui::hint(
        "open a new Ghostty window and restart Neovim; tmux: prefix + r (or tmux kill-server)",
    );
    Ok(Outcome::Done)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(name: &str, source: &str) -> Theme {
        Theme {
            name: name.into(),
            description: String::new(),
            source: source.into(),
        }
    }

    #[test]
    fn lays_the_chosen_theme_over_the_default() {
        let dir = tempfile::tempdir().unwrap();
        let themes = dir.path().join("themes");
        std::fs::create_dir_all(&themes).unwrap();
        std::fs::write(
            themes.join("cyberdream.toml"),
            "name = \"cyberdream\"\nghostty = \"cyberdream\"\n[nvim]\nmodule = \"cyberdream\"\n[nvim.setup]\ntransparent = true\n[tmux]\nflavour = \"cyberdream\"\n[ui.ok]\nsymbol = \"✓\"\ncolor = \"32\"\n",
        )
        .unwrap();
        std::fs::write(
            themes.join("tokyonight.toml"),
            "name = \"tokyonight\"\n[nvim]\nmodule = \"tokyonight\"\n[ui.ok]\ncolor = \"#9ece6a\"\n",
        )
        .unwrap();
        let home = dir.path().join("home");
        let base = resolved(dir.path(), &[], &home, None).unwrap();
        assert_eq!(base["nvim"]["setup"]["transparent"], json!(true));
        let chosen = resolved(dir.path(), &[], &home, Some("tokyonight")).unwrap();
        assert_eq!(chosen["name"], "tokyonight");
        // Untouched keys come from the base; ui merges key by key.
        assert_eq!(chosen["ghostty"], "cyberdream");
        assert_eq!(
            chosen["ui"]["ok"],
            json!({ "symbol": "✓", "color": "#9ece6a" })
        );
        // nvim is replaced whole, with its own defaults.
        assert_eq!(
            chosen["nvim"],
            json!({ "module": "tokyonight", "background": "dark", "setup": {} })
        );
        assert_eq!(chosen["tmux"]["flavour"], "cyberdream");
        // An unknown name falls back to the base.
        assert_eq!(
            resolved(dir.path(), &[], &home, Some("nope")).unwrap()["name"],
            "cyberdream"
        );
    }

    #[test]
    fn resolves_setting_then_packs_then_default() {
        let themes = vec![
            t("cyberdream", "built-in"),
            t("tokyonight", "built-in"),
            t("acme", "pack base"),
            t("acme-dark", "pack backend"),
        ];
        assert_eq!(
            resolve(Some("tokyonight"), &themes).0.unwrap().name,
            "tokyonight"
        );
        assert_eq!(resolve(Some("acme"), &themes).0.unwrap().name, "acme");
        assert_eq!(resolve(None, &themes).0.unwrap().name, "acme-dark");
        let (theme, _, known) = resolve(Some("nope"), &themes);
        assert_eq!((theme.unwrap().name.as_str(), known), ("cyberdream", false));
        assert_eq!(resolve(None, &themes[..2]).0.unwrap().name, "cyberdream");
    }
}
