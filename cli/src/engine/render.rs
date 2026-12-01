//! Templates: Jinja syntax (minijinja) over the data in `data.rs`.
//!
//!   {{ name }}  {% if is_macos %}...{% endif %}  {## a comment ##}
//!   {% include "ui.sh" %}       a partial from .dotfiles/templates/
//!
//! Comments use `{## ##}` because `${#array[@]}` is everyday bash. An
//! undefined name is an error, never an empty string: write
//! `{{ x | default("") }}` for a key that may be missing.
//!
//! Functions: include(path) stat(path) look_path(name) env(name)
//!            output(cmd, args...) join_path(parts...)
//! Filters:   quote squote sha256sum b64enc to_json to_toml
//!            (plus minijinja's own: default, join, trim, int, ...)

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result};
use base64::Engine as _;
use minijinja::value::Rest;
use minijinja::value::ValueKind;
use minijinja::{AutoEscape, Environment, Error, ErrorKind, UndefinedBehavior, Value};
use sha2::{Digest, Sha256};

use super::data::look_path;

/// Partials for `{% include %}`, relative to the checkout.
pub const TEMPLATES_DIR: &str = ".dotfiles/templates";

pub struct Renderer {
    env: Environment<'static>,
    data: Value,
}

fn failed(msg: impl Into<String>) -> Error {
    Error::new(ErrorKind::InvalidOperation, msg.into())
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// A double-quoted string that bash, TOML, git config and Ruby (Brewfile)
/// all read back as the original text.
fn quote(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 || c as u32 == 0x7f => {
                out.push_str(&format!("\\x{:02x}", c as u32))
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Plain text of a value for the quoting filters: strings as they are,
/// numbers and booleans as written.
fn text_of(value: &Value) -> String {
    match value.as_str() {
        Some(s) => s.to_string(),
        None if value.kind() == ValueKind::Bool => value.is_true().to_string(),
        None => value.to_string(),
    }
}

/// Compact JSON with sorted keys and `<`, `>`, `&` escaped, so the same data
/// always hashes the same and is safe inside any file.
pub fn to_json(value: &serde_json::Value) -> String {
    fn string(s: &str, out: &mut String) {
        out.push('"');
        for c in s.chars() {
            match c {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                '\t' => out.push_str("\\t"),
                '<' | '>' | '&' | '\u{2028}' | '\u{2029}' => {
                    out.push_str(&format!("\\u{:04x}", c as u32))
                }
                c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
                c => out.push(c),
            }
        }
        out.push('"');
    }
    fn go(value: &serde_json::Value, out: &mut String) {
        match value {
            serde_json::Value::String(s) => string(s, out),
            serde_json::Value::Array(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    go(item, out);
                }
                out.push(']');
            }
            serde_json::Value::Object(map) => {
                let mut keys: Vec<&String> = map.keys().collect();
                keys.sort();
                out.push('{');
                for (i, key) in keys.into_iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    string(key, out);
                    out.push(':');
                    go(&map[key], out);
                }
                out.push('}');
            }
            other => out.push_str(&other.to_string()),
        }
    }
    let mut out = String::new();
    go(value, &mut out);
    out
}

fn as_json(value: &Value) -> Result<serde_json::Value, Error> {
    serde_json::to_value(value).map_err(|e| failed(format!("not serializable: {e}")))
}

impl Renderer {
    /// `source` is the checkout, `home` the directory relative `stat` and
    /// `join_path` results are about, `data` the template data.
    pub fn new(source: &Path, data: &serde_json::Value) -> Result<Self> {
        let mut env = Environment::new();
        env.set_syntax(
            minijinja::syntax::SyntaxConfig::builder()
                .comment_delimiters("{##", "##}")
                .build()
                .context("template syntax")?,
        );
        env.set_keep_trailing_newline(true);
        env.set_undefined_behavior(UndefinedBehavior::Strict);
        // Nothing here is HTML; never escape by file extension.
        env.set_auto_escape_callback(|_| AutoEscape::None);
        env.set_loader(minijinja::path_loader(source.join(TEMPLATES_DIR)));
        // Booleans print as /, the spelling shell, TOML and JSON share.
        env.set_formatter(|out, state, value| {
            if value.kind() == ValueKind::Bool {
                return out
                    .write_str(if value.is_true() { "true" } else { "false" })
                    .map_err(Error::from);
            }
            minijinja::escape_formatter(out, state, value)
        });

        let root: PathBuf = source.to_path_buf();
        env.add_function("include", move |path: String| -> Result<String, Error> {
            let file = if Path::new(&path).is_absolute() {
                PathBuf::from(&path)
            } else {
                root.join(&path)
            };
            std::fs::read_to_string(&file)
                .map_err(|e| failed(format!("include {}: {e}", file.display())))
        });
        env.add_function("stat", |path: String| Path::new(&path).exists());
        env.add_function("look_path", |name: String| look_path(&name));
        env.add_function("env", |name: String| {
            std::env::var(&name).unwrap_or_default()
        });
        env.add_function("join_path", |parts: Rest<String>| -> String {
            let mut path = PathBuf::new();
            for part in parts.iter() {
                // Later absolute parts extend the path instead of replacing it.
                path.push(if path.as_os_str().is_empty() {
                    part.as_str()
                } else {
                    part.trim_start_matches('/')
                });
            }
            path.components()
                .collect::<PathBuf>()
                .to_string_lossy()
                .into_owned()
        });
        env.add_function(
            "output",
            |cmd: String, args: Rest<String>| -> Result<String, Error> {
                let out = Command::new(&cmd)
                    .args(args.iter())
                    .output()
                    .map_err(|e| failed(format!("output {cmd}: {e}")))?;
                if !out.status.success() {
                    return Err(failed(format!(
                        "output {cmd}: exit {}: {}",
                        out.status.code().unwrap_or(1),
                        String::from_utf8_lossy(&out.stderr).trim()
                    )));
                }
                Ok(String::from_utf8_lossy(&out.stdout).into_owned())
            },
        );

        env.add_filter("quote", |value: Value| quote(&text_of(&value)));
        env.add_filter("squote", |value: Value| format!("'{}'", text_of(&value)));
        env.add_filter("sha256sum", |value: Value| {
            sha256_hex(text_of(&value).as_bytes())
        });
        env.add_filter("b64enc", |value: Value| {
            base64::engine::general_purpose::STANDARD.encode(text_of(&value))
        });
        env.add_filter("to_json", |value: Value| -> Result<String, Error> {
            Ok(to_json(&as_json(&value)?))
        });
        env.add_filter("to_toml", |value: Value| -> Result<String, Error> {
            toml::to_string(&as_json(&value)?).map_err(|e| failed(format!("to_toml: {e}")))
        });

        Ok(Self {
            env,
            data: Value::from_serialize(data),
        })
    }

    /// Render template text; `name` is what error messages call it.
    pub fn render(&self, name: &str, text: &str) -> Result<String> {
        self.env
            .render_named_str(name, text, &self.data)
            .map_err(|e| {
                let mut msg = format!("{name}: {e}");
                let mut cause = &e as &dyn std::error::Error;
                while let Some(next) = cause.source() {
                    msg.push_str(&format!(": {next}"));
                    cause = next;
                }
                anyhow::anyhow!(msg)
            })
    }

    pub fn render_file(&self, path: &Path) -> Result<String> {
        let text =
            std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        self.render(&path.to_string_lossy(), &text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn renderer(data: serde_json::Value) -> (tempfile::TempDir, Renderer) {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join(TEMPLATES_DIR)).unwrap();
        std::fs::write(
            dir.path().join(TEMPLATES_DIR).join("part.sh"),
            "echo {{ name }} ${#items[@]}\n",
        )
        .unwrap();
        std::fs::write(dir.path().join("raw.txt"), "{{ not rendered }}\n").unwrap();
        let r = Renderer::new(dir.path(), &data).unwrap();
        (dir, r)
    }

    #[test]
    fn renders_like_the_templates_expect() {
        let (_d, r) = renderer(json!({ "name": "A", "is_macos": true, "list": ["x", "y"] }));
        let out = r
            .render(
                "t",
                "{## note ##}a\n{%- if is_macos %}\nmac ${#arr[@]}\n{%- endif %}\n{% for i in list %}{{ i | quote }} {% endfor %}\n",
            )
            .unwrap();
        assert_eq!(out, "a\nmac ${#arr[@]}\n\"x\" \"y\" \n");
    }

    #[test]
    fn includes_partials_and_raw_files() {
        let (_d, r) = renderer(json!({ "name": "A" }));
        assert_eq!(
            r.render("t", "{% include \"part.sh\" %}{{ include(\"raw.txt\") }}")
                .unwrap(),
            "echo A ${#items[@]}\n{{ not rendered }}\n"
        );
    }

    #[test]
    fn undefined_is_an_error_but_default_works() {
        let (_d, r) = renderer(json!({ "pkg": { "id": "x" } }));
        assert!(r.render("t", "{{ nope }}").is_err());
        assert!(r.render("t", "{% if nope %}x{% endif %}").is_err());
        assert_eq!(
            r.render("t", "{{ pkg.brew | default([]) | join(\",\") }}|{% if pkg.required | default(false) %}y{% endif %}").unwrap(),
            "|"
        );
    }

    #[test]
    fn filters() {
        let (_d, r) = renderer(json!({ "s": "a \"b\" $c", "m": { "b": "<x>", "a": [1, true] } }));
        assert_eq!(r.render("t", "{{ s | quote }}").unwrap(), r#""a \"b\" $c""#);
        assert_eq!(r.render("t", "{{ 'x' | squote }}").unwrap(), "'x'");
        assert_eq!(
            r.render("t", "{{ 1 == 1 }} {{ false | quote }}").unwrap(),
            "true \"false\""
        );
        assert_eq!(
            r.render("t", "{{ m | to_json }}").unwrap(),
            r#"{"a":[1,true],"b":"\u003cx\u003e"}"#
        );
        assert_eq!(r.render("t", "{{ 'hi' | b64enc }}").unwrap(), "aGk=");
        assert_eq!(
            r.render("t", "{{ '' | sha256sum }}").unwrap(),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            r.render("t", "{{ join_path('/a', 'b/', '/c') }}").unwrap(),
            "/a/b/c"
        );
    }

    #[test]
    fn namespaces_carry_values_out_of_loops() {
        let (_d, r) = renderer(json!({ "items": ["a", "b"] }));
        assert_eq!(
            r.render(
                "t",
                "{% set ns = namespace(all=[]) %}{% for i in items %}{% set ns.all = ns.all + [i] %}{% endfor %}{{ ns.all | join('-') }}"
            )
            .unwrap(),
            "a-b"
        );
    }
}
