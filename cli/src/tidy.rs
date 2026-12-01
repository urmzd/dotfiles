//! `dotfiles tidy`: put the dotfiles source in order. Sorts skill and agent
//! lists (catalog.toml, README.md, llms.txt), formats the CLI with cargo fmt,
//! and removes ignored junk files. Every step is idempotent; the
//! `repo_is_tidy` test keeps the checked-in files in the sorted form.

use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::{Context, Result};
use serde_json::json;
use toml_edit::{DocumentMut, Value};

use crate::chezmoi::Paths;
use crate::commands::Ctx;
use crate::{Format, Outcome, ui};

/// One rewrite: the file text in, the tidy text out.
type Rewrite = fn(&str) -> Result<String>;

/// Files tidy rewrites, relative to the source, with what each rewrite does.
const REWRITES: [(&str, Rewrite); 3] = [
    ("catalog.toml", sort_catalog_skills),
    ("README.md", sort_tables),
    ("llms.txt", sort_link_lists),
];

/// Longest line of a refilled multi-line `skills` list.
const WRAP: usize = 80;

/// Sort every package's `skills` list. A one-line list stays on one line; a
/// multi-line list is refilled to `WRAP` columns at a 4-space indent. A list
/// with a comment inside is left alone: the comment would end up on another
/// entry.
fn sort_catalog_skills(text: &str) -> Result<String> {
    let mut doc: DocumentMut = text.parse().context("not valid TOML")?;
    let Some(packages) = doc
        .get_mut("package")
        .and_then(|p| p.as_array_of_tables_mut())
    else {
        return Ok(text.to_string());
    };
    for table in packages.iter_mut() {
        let Some(skills) = table.get_mut("skills").and_then(|s| s.as_array_mut()) else {
            continue;
        };
        let commented = |raw: Option<&toml_edit::RawString>| {
            raw.and_then(|r| r.as_str())
                .is_some_and(|s| s.contains('#'))
        };
        if commented(Some(skills.trailing()))
            || skills
                .iter()
                .any(|v| commented(v.decor().prefix()) || commented(v.decor().suffix()))
        {
            continue;
        }
        let mut names: Vec<String> = skills
            .iter()
            .filter_map(|v| v.as_str().map(str::to_string))
            .collect();
        if names.len() != skills.len() || names.is_sorted() {
            continue;
        }
        names.sort();
        let multiline = skills.iter().any(|v| {
            let prefix = v.decor().prefix().and_then(|p| p.as_str());
            prefix.is_some_and(|p| p.contains('\n'))
        });
        let mut width = 0;
        for (slot, name) in skills.iter_mut().zip(names) {
            let decor = slot.decor().clone();
            let len = name.len() + 3; // quotes and comma
            *slot = Value::from(name);
            if !multiline {
                *slot.decor_mut() = decor;
                continue;
            }
            let wrap = width == 0 || width + 1 + len > WRAP;
            width = if wrap { 4 + len } else { width + 1 + len };
            slot.decor_mut()
                .set_prefix(if wrap { "\n    " } else { " " });
            slot.decor_mut().set_suffix("");
        }
    }
    Ok(doc.to_string())
}

/// First cell of a Markdown table row, lowercased, without backticks.
fn first_cell(line: &str) -> Option<String> {
    let cell = line.trim().strip_prefix('|')?.split('|').next()?;
    Some(cell.trim().trim_matches('`').to_lowercase())
}

/// `| --- | :--: |`: the row under a table header.
fn is_separator(line: &str) -> bool {
    let line = line.trim();
    line.starts_with('|') && line.contains('-') && line.chars().all(|c| "|-: ".contains(c))
}

/// Sort the rows of every Markdown table whose first column is `Skill` or
/// `Agent`. Other tables keep their order.
fn sort_tables(text: &str) -> Result<String> {
    let lines: Vec<&str> = text.split('\n').collect();
    let mut out: Vec<&str> = Vec::with_capacity(lines.len());
    let mut i = 0;
    while i < lines.len() {
        out.push(lines[i]);
        let header = matches!(first_cell(lines[i]).as_deref(), Some("skill" | "agent"))
            && lines.get(i + 1).is_some_and(|l| is_separator(l));
        i += 1;
        if !header {
            continue;
        }
        out.push(lines[i]);
        i += 1;
        let start = i;
        while i < lines.len() && lines[i].trim_start().starts_with('|') {
            i += 1;
        }
        let mut rows = lines[start..i].to_vec();
        rows.sort_by_key(|row| first_cell(row));
        out.extend(rows);
    }
    Ok(out.join("\n"))
}

/// A `- [name](.../dot_agents/skills/...)` bullet: which list it belongs to
/// (skills or agents) and the name to sort by.
fn link_bullet(line: &str) -> Option<(&'static str, String)> {
    let rest = line.strip_prefix("- [")?;
    let (name, target) = rest.split_once("](")?;
    let kind = ["/dot_agents/skills/", "/dot_agents/agents/"]
        .into_iter()
        .find(|dir| target.split(')').next().is_some_and(|t| t.contains(dir)))?;
    // The directory links themselves (`dot_agents/skills/`) are not entries.
    (!name.ends_with('/')).then(|| (kind, name.to_lowercase()))
}

/// Sort each run of consecutive skill (or agent) link bullets by name.
fn sort_link_lists(text: &str) -> Result<String> {
    let lines: Vec<&str> = text.split('\n').collect();
    let mut out: Vec<&str> = Vec::with_capacity(lines.len());
    let mut i = 0;
    while i < lines.len() {
        let Some((kind, _)) = link_bullet(lines[i]) else {
            out.push(lines[i]);
            i += 1;
            continue;
        };
        let start = i;
        while i < lines.len() && link_bullet(lines[i]).is_some_and(|(k, _)| k == kind) {
            i += 1;
        }
        let mut run = lines[start..i].to_vec();
        run.sort_by_key(|line| link_bullet(line).map(|(_, name)| name));
        out.extend(run);
    }
    Ok(out.join("\n"))
}

/// Editor, OS, and merge leftovers that are safe to delete.
fn is_junk(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    name == ".DS_Store"
        || name.ends_with('~')
        || [".log", ".orig", ".rej", ".swp", ".swo"]
            .iter()
            .any(|ext| name.ends_with(ext))
}

/// Junk files in the source that git ignores. Tracked files and the contents
/// of ignored directories (`.worktrees/`, `cli/target/`) are never listed.
/// `None` when the source is not a git checkout.
fn junk_files(source: &Path) -> Option<Vec<String>> {
    let out = Command::new("git")
        .arg("-C")
        .arg(source)
        .args([
            "ls-files",
            "--others",
            "--ignored",
            "--exclude-standard",
            "--directory",
            "-z",
        ])
        .stderr(Stdio::null())
        .output()
        .ok()
        .filter(|o| o.status.success())?;
    Some(
        String::from_utf8_lossy(&out.stdout)
            .split('\0')
            .filter(|p| !p.is_empty() && !p.ends_with('/') && is_junk(p))
            .map(str::to_string)
            .collect(),
    )
}

/// Run `cargo fmt` in cli/ with the given extra arguments, quietly. `None`
/// when there is no crate or no cargo.
fn cargo_fmt(source: &Path, extra: &[&str]) -> Option<bool> {
    let cli = source.join("cli");
    if !cli.join("Cargo.toml").is_file() {
        return None;
    }
    Command::new("cargo")
        .current_dir(cli)
        .args(["fmt", "--all"])
        .args(extra)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .ok()
        .map(|s| s.success())
}

pub fn run(ctx: &Ctx) -> Result<Outcome> {
    let paths = Paths::discover()?;
    let source = &paths.source;
    let human = ctx.format == Format::Human;
    let dry = ctx.dry_run;
    if human {
        ui::section(&format!("Tidy {}", source.display()));
    }
    // Planned changes print with `~` and `-`; done ones with the ok marker.
    let report = |sign: char, planned: &str, done: &str| {
        if !human {
            return;
        }
        if dry {
            ui::change(sign, planned);
        } else {
            ui::ok(done);
        }
    };

    let mut sorted = Vec::new();
    for (file, tidy) in REWRITES {
        let path = source.join(file);
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        let tidied = tidy(&text).with_context(|| format!("tidying {file}"))?;
        if tidied == text {
            continue;
        }
        if !dry {
            fs::write(&path, tidied).with_context(|| format!("writing {}", path.display()))?;
        }
        report(
            '~',
            &format!("would sort skill lists in {file}"),
            &format!("sorted skill lists in {file}"),
        );
        sorted.push(file);
    }

    let mut formatted = false;
    if cargo_fmt(source, &["--", "--check"]) == Some(false) {
        if !dry && cargo_fmt(source, &[]) != Some(true) {
            ui::warn("cargo fmt failed in cli/");
            ui::hint(&format!(
                "run: cd {}/cli && cargo fmt --all",
                source.display()
            ));
        } else {
            formatted = true;
            report(
                '~',
                "would format cli/ (cargo fmt)",
                "formatted cli/ (cargo fmt)",
            );
        }
    }

    let mut removed = Vec::new();
    for file in junk_files(source).unwrap_or_default() {
        if !dry && let Err(err) = fs::remove_file(source.join(&file)) {
            ui::warn(&format!("could not remove {file}: {err}"));
            continue;
        }
        report(
            '-',
            &format!("would remove {file}"),
            &format!("removed {file}"),
        );
        removed.push(file);
    }

    let changed = !sorted.is_empty() || formatted || !removed.is_empty();
    if !human {
        let data = json!({
            "source": source, "dry_run": dry, "sorted": sorted,
            "formatted": formatted, "removed": removed,
        });
        println!("{}", serde_json::to_string_pretty(&data)?);
    } else if !changed {
        ui::skip("already tidy");
    }
    Ok(if changed {
        Outcome::Done
    } else {
        Outcome::NoChange
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_skills_and_keeps_the_layout() {
        let text = "# head\n[[package]]\nid = \"a\"\nskills = [\n    \"write\", \"build\",\n    \"owner/repo@x\",\n]\n\n[[package]]\nid = \"b\"\nskills = [\"z\", \"a\"] # why\n";
        let want = "# head\n[[package]]\nid = \"a\"\nskills = [\n    \"build\", \"owner/repo@x\", \"write\",\n]\n\n[[package]]\nid = \"b\"\nskills = [\"a\", \"z\"] # why\n";
        let once = sort_catalog_skills(text).unwrap();
        assert_eq!(once, want);
        assert_eq!(sort_catalog_skills(&once).unwrap(), once);
    }

    #[test]
    fn leaves_a_commented_skill_list_alone() {
        let text =
            "[[package]]\nid = \"a\"\nskills = [\n    \"z\", # stays with z\n    \"a\",\n]\n";
        assert_eq!(sort_catalog_skills(text).unwrap(), text);
    }

    #[test]
    fn sorts_only_skill_and_agent_tables() {
        let text = "| Pack | Skills |\n|---|---|\n| z | 1 |\n| a | 2 |\n\n| Skill | Purpose |\n| ----- | ------- |\n| write-code | w |\n| `build-cli` | b |\n| commit | c |\nafter\n";
        let want = "| Pack | Skills |\n|---|---|\n| z | 1 |\n| a | 2 |\n\n| Skill | Purpose |\n| ----- | ------- |\n| `build-cli` | b |\n| commit | c |\n| write-code | w |\nafter\n";
        assert_eq!(sort_tables(text).unwrap(), want);
        assert_eq!(sort_tables(want).unwrap(), want);
    }

    #[test]
    fn sorts_link_runs_by_kind() {
        let base = "https://github.com/o/r/blob/main/dot_agents";
        let text = format!(
            "- [dot_agents/skills/]({base}/skills/): dir\n- [README]({base}/../README.md): doc\n\n- [writer]({base}/agents/writer.md): w\n- [architect]({base}/agents/architect.md): a\n\n- [pr]({base}/skills/pr/SKILL.md): p\n- [commit]({base}/skills/commit/SKILL.md): c"
        );
        let want = format!(
            "- [dot_agents/skills/]({base}/skills/): dir\n- [README]({base}/../README.md): doc\n\n- [architect]({base}/agents/architect.md): a\n- [writer]({base}/agents/writer.md): w\n\n- [commit]({base}/skills/commit/SKILL.md): c\n- [pr]({base}/skills/pr/SKILL.md): p"
        );
        assert_eq!(sort_link_lists(&text).unwrap(), want);
    }

    #[test]
    fn junk_is_leftovers_only() {
        for junk in [
            ".DS_Store",
            "dot_config/.DS_Store",
            "nvim.log",
            "a.orig",
            "x~",
        ] {
            assert!(is_junk(junk), "{junk}");
        }
        for keep in [
            "catalog.toml",
            "dot_zshrc.tmpl",
            "logs.md",
            "cli/Cargo.lock",
        ] {
            assert!(!is_junk(keep), "{keep}");
        }
    }

    /// The checked-in files are already in the form `dotfiles tidy` writes.
    #[test]
    fn repo_is_tidy() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        for (file, tidy) in REWRITES {
            let text = fs::read_to_string(root.join(file)).unwrap();
            assert!(
                tidy(&text).unwrap() == text,
                "{file} is not tidy; run: dotfiles tidy"
            );
        }
    }
}
