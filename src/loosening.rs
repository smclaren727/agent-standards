use crate::{
    CONFIG, Config, PIN, RULES, Result, View,
    check::{links, lock},
    config::{MODULES, field},
    git::{diff, git, resolve},
    pattern,
};
use serde_json::json;
use std::collections::BTreeSet;

fn exception_keys(c: &Config) -> BTreeSet<(&str, &str)> {
    c.exceptions
        .iter()
        .map(|e| (field(e, "rule"), field(e, "scope")))
        .collect()
}
fn summary(a: &Config, b: &Config) -> String {
    let mut out = vec![];
    for (verb, left, right) in [("added", b, a), ("removed", a, b), ("changed", b, a)] {
        for (name, item) in &left.checks {
            let other = right.checks.get(name);
            let include = if verb == "changed" {
                other.is_some_and(|v| v != item)
            } else {
                other.is_none()
            };
            if include {
                out.push(format!("{verb} check `{name}`"))
            }
        }
    }
    let old = exception_keys(a);
    let new = exception_keys(b);
    for (verb, left, right) in [("added", &new, &old), ("removed", &old, &new)] {
        for (rule, scope) in left.difference(right) {
            out.push(format!("{verb} exception `{rule}` for `{scope}`"))
        }
    }
    for (verb, raised) in [("raised", true), ("lowered", false)] {
        for (k, &value) in &b.limits {
            let prev = a.limits[k];
            if prev != value && (value > prev) == raised {
                out.push(format!("{verb} `limits.{k}` {prev} -> {value}"))
            }
        }
    }
    for (verb, disabled) in [("disabled", true), ("enabled", false)] {
        let mut names = MODULES;
        names.sort();
        for k in names {
            if a.off.contains_key(k) != disabled && b.off.contains_key(k) == disabled {
                out.push(format!("{verb} module `{k}`"))
            }
        }
    }
    for (k, v) in &b.paths {
        if a.paths[k] != *v {
            out.push(format!("changed `paths.{k}`"))
        }
    }
    for (k, v) in &b.policy {
        if a.policy[k] != *v {
            out.push(format!("changed `tests_policy.{k}`"))
        }
    }
    if a.trunk != b.trunk {
        out.push("changed `trunk`".into())
    }
    if out.is_empty() {
        "no semantic change".into()
    } else {
        out.join("; ")
    }
}
fn normalized(path: &str) -> Option<String> {
    if path.starts_with('/') {
        return None;
    }
    let mut parts = vec![];
    for part in path.split('/') {
        match part {
            "." | "" => {}
            ".." => {
                parts.pop()?;
            }
            _ => parts.push(part),
        }
    }
    Some(parts.join("/"))
}
#[derive(Default)]
struct Inventory<'a> {
    configs: Vec<&'a Config>,
    scripts: BTreeSet<String>,
    docs: BTreeSet<String>,
}
impl<'a> Inventory<'a> {
    fn add(&mut self, view: &View, cfg: Option<&'a Config>) -> Result<()> {
        if view
            .files
            .get(std::ffi::OsStr::new("AGENTS.md"))
            .is_some_and(|e| !e.link)
        {
            for target in links(&String::from_utf8_lossy(&view.read("AGENTS.md")?), false) {
                let path = target.split('#').next().unwrap();
                if !pattern!(r"^[a-zA-Z][a-zA-Z0-9+.-]*:").is_match(path)
                    && let Some(p) = normalized(path)
                {
                    self.docs.insert(p);
                }
            }
        }
        if let Some(c) = cfg {
            self.configs.push(c);
            for item in c.checks.values() {
                for arg in item["cmd"].as_array().unwrap() {
                    let s = arg.as_str().unwrap();
                    if !s.starts_with('/')
                        && (s.contains('/')
                            || pattern!(r"\.(sh|py|mjs|cjs|js|ts|rb|pl)$").is_match(s))
                        && let Some(p) = normalized(&format!("{}/{s}", field(item, "dir")))
                    {
                        self.scripts.insert(p);
                    }
                }
            }
        }
        Ok(())
    }
    fn category(&self, key: &std::ffi::OsStr) -> Option<(&'static str, &'static str)> {
        let display = key.to_string_lossy();
        let path = display.as_ref();
        let matches = |k| self.configs.iter().any(|c| c.matches(k, key));
        let name = path.rsplit('/').next().unwrap();
        if path == RULES {
            Some(("rule_change", "rules file"))
        } else if matches!(path, CONFIG | PIN) || path.starts_with(".githooks/") {
            Some(("rule_change", "hook"))
        } else if matches("test_paths") || matches("golden_paths") {
            Some(("test_change", "test file"))
        } else if self.scripts.contains(path) {
            Some(("script_change", "check script"))
        } else if path == ".gitlab-ci.yml"
            || [".github/workflows/", ".buildkite/", ".circleci/"]
                .iter()
                .any(|p| path.starts_with(p))
        {
            Some(("ci_change", "CI file"))
        } else if lock(path) {
            Some(("lockfile_tool_bump", "lockfile"))
        } else if tool(name) || matches("tool_configs") {
            Some(("config_change", "tool config"))
        } else if path == "AGENTS.md" || matches("rule_docs") || self.docs.contains(path) {
            Some(("policy_doc_change", "policy document"))
        } else {
            None
        }
    }
}
fn tool(name: &str) -> bool {
    matches!(
        name,
        "eslint.config.js"
            | "eslint.config.mjs"
            | "eslint.config.cjs"
            | "eslint.config.ts"
            | ".eslintrc"
            | ".eslintrc.js"
            | ".eslintrc.cjs"
            | ".eslintrc.json"
            | ".eslintrc.yml"
            | ".eslintrc.yaml"
            | ".eslintignore"
            | "tsconfig.json"
            | "pyproject.toml"
            | "ruff.toml"
            | ".ruff.toml"
            | "mypy.ini"
            | ".mypy.ini"
            | "setup.cfg"
            | "clippy.toml"
            | ".clippy.toml"
            | "Cargo.toml"
            | "rustfmt.toml"
            | ".rustfmt.toml"
            | ".credo.exs"
            | "flake.nix"
            | ".shellcheckrc"
            | "biome.json"
            | "biome.jsonc"
            | "pytest.ini"
            | "Makefile"
            | "justfile"
            | "Justfile"
            | "package.json"
            | "mix.exs"
    ) || pattern!(r"^(tsconfig\..*\.json|(vitest|jest)\.config\..*)$").is_match(name)
}
pub fn run(args: &[&str], id: &str, head: &View, cfg: &Config) -> Result<i32> {
    let name = match args {
        [s] | [s, "--json"] | ["--json", s] if *s == "--root" || !s.starts_with('-') => *s,
        _ => return Err("invalid loosening arguments; run agstd --help".into()),
    };
    let base = if name == "--root" {
        None
    } else {
        let sha =
            resolve(name).map_err(|_| format!("base '{name}' does not resolve to a commit"))?;
        git(&["merge-base", "--is-ancestor", &sha, id])
            .map_err(|_| format!("base '{name}' is not an ancestor of HEAD"))?;
        Some(sha)
    };
    let (report, lines) = inventory(base.as_deref(), id, head, cfg)?;
    let n = lines.len();
    if args.contains(&"--json") {
        println!("{report}");
    } else if n == 0 {
        println!("loosening (0 items).")
    } else {
        println!("loosening ({n} item{}):", if n == 1 { "" } else { "s" });
        for line in lines {
            println!("{line}")
        }
    }
    Ok(0)
}

pub fn inventory(
    base: Option<&str>,
    id: &str,
    head: &View,
    cfg: &Config,
) -> Result<(serde_json::Value, Vec<String>)> {
    let old = base
        .as_ref()
        .map(|sha| View::tree(head.root, sha))
        .transpose()?;
    let prior = old
        .as_ref()
        .filter(|v| v.exists(CONFIG))
        .map(Config::read)
        .transpose()
        .map_err(|_| "agstd.toml at base is invalid")?;
    let mut inventory = Inventory::default();
    inventory.add(head, Some(cfg))?;
    if let Some(v) = &old {
        inventory.add(v, prior.as_ref())?
    }
    let mut items = vec![];
    for c in diff(base, id, false)? {
        let display = c.path.to_string_lossy();
        let path = display.as_ref();
        let old_path = c.old.as_deref().map(std::ffi::OsStr::to_string_lossy);
        let Some((matched, (category, noun))) = std::iter::once(c.path.as_os_str())
            .chain(c.old.as_deref())
            .find_map(|p| inventory.category(p).map(|item| (p, item)))
        else {
            continue;
        };
        let matched = matched.to_str().unwrap_or_default();
        let kind = c.kind;
        let identical = kind == "renamed" && c.identical && category == "test_change";
        let effect = if matches!(matched, CONFIG | PIN | RULES)
            || identical
            || category == "test_change" && matches!(kind, "added" | "deleted")
        {
            "known"
        } else {
            "unknown"
        };
        let description = match matched {
            CONFIG => prior
                .as_ref()
                .map(|a| summary(a, cfg))
                .unwrap_or_else(|| "adopted agstd.toml".into()),
            PIN => {
                let prev = old
                    .as_ref()
                    .filter(|v| v.exists(PIN))
                    .map(|v| v.read(PIN))
                    .transpose()?
                    .map(|s| format!("{} -> ", String::from_utf8_lossy(&s).trim()))
                    .unwrap_or_default();
                format!("pin {prev}{}", crate::VERSION)
            }
            _ if noun == "lockfile" => "lockfile changed; tool versions not parsed".into(),
            _ if identical => "test file renamed, content identical".into(),
            _ => match c.counts {
                Some((added, removed)) => format!("{noun} {kind}, +{added} -{removed}"),
                None => format!("{noun} {kind}, binary"),
            },
        };
        let from = old_path
            .as_ref()
            .map(|p| format!("{p} -> "))
            .unwrap_or_default();
        let line = format!("- [{category}] {kind} {from}{path} (effect={effect}): {description}");
        let value = json!({"category":category,"path":path,"old_path":old_path,"change":kind,"effect":effect,"summary":description,"added":c.counts.map(|n|n.0),"removed":c.counts.map(|n|n.1)});
        items.push(((category, c.path, kind), line, value));
    }
    items.sort_by(|a, b| a.0.cmp(&b.0));
    let (lines, values): (Vec<_>, Vec<_>) = items
        .into_iter()
        .map(|(_, line, value)| (line, value))
        .unzip();
    let report = json!({"schema":"agstd-loosening/v1","candidate":id,"base":base,"previous_config":if prior.is_some(){"present"}else{"absent"},"items":values});
    Ok((report, lines))
}
