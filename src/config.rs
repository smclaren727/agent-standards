use crate::{CONFIG, Result, View, pattern};
use std::{collections::BTreeMap, ffi::OsStr, os::unix::ffi::OsStrExt};
use toml::{Table, Value};

pub const MODULES: [&str; 3] = ["comments", "arch_map", "workflow_lane"];
pub const LIMITS: [(&str, i64); 3] = [
    ("max_agents_bytes", 8192),
    ("max_arch_lines", 200),
    ("max_file_lines", 800),
];
pub struct Config {
    pub trunk: String,
    pub off: BTreeMap<String, Table>,
    pub limits: BTreeMap<String, i64>,
    pub paths: BTreeMap<String, Vec<String>>,
    pub policy: BTreeMap<String, String>,
    pub checks: BTreeMap<String, Table>,
    pub check_order: Vec<String>,
    pub setups: BTreeMap<String, Setup>,
    pub exceptions: Vec<Table>,
    patterns: BTreeMap<String, Glob>,
}
pub fn date(s: &str) -> bool {
    pattern!(r"^[0-9]{4}-[0-9]{2}-[0-9]{2}$").is_match(s)
        && !s.starts_with("0000")
        && chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").is_ok()
}
fn relative(s: &str) -> bool {
    !s.is_empty() && !s.starts_with('/') && !s.split('/').any(|x| x == "..")
}
fn glob(s: &str) -> Result<()> {
    if !relative(s) || s.contains(['!', '{', '[']) {
        return Err(format!("invalid glob '{s}'"));
    }
    Ok(())
}
struct Glob(regex::bytes::Regex);
impl Glob {
    fn is_match(&self, path: impl AsRef<OsStr>) -> bool {
        let bytes = path.as_ref().as_bytes();
        if bytes.is_ascii() || std::str::from_utf8(bytes).is_ok() {
            return self.0.is_match(bytes);
        }
        let mut units = Vec::with_capacity(bytes.len());
        for chunk in bytes.utf8_chunks() {
            units.extend_from_slice(chunk.valid().as_bytes());
            units.extend(chunk.invalid().iter().map(|_| 0xff));
        }
        self.0.is_match(&units)
    }
}
fn compile(glob: &str) -> Result<Glob> {
    let mut exp = String::from("(?s)^");
    let mut segments = glob.split('/').peekable();
    while let Some(part) = segments.next() {
        if part == "**" {
            exp.push_str(if segments.peek().is_some() {
                r"(?:(?:[^/]|(?-u:\xFF))+/)*"
            } else {
                "(?s-u:.*)"
            });
            continue;
        }
        for c in part.chars() {
            match c {
                '*' => exp.push_str(r"(?:[^/]|(?-u:\xFF))*"),
                '?' => exp.push_str(r"(?:[^/]|(?-u:\xFF))"),
                _ => exp.push_str(&regex::escape(&c.to_string())),
            }
        }
        if segments.peek().is_some() {
            exp.push('/')
        }
    }
    exp.push('$');
    regex::bytes::Regex::new(&exp)
        .map(Glob)
        .map_err(|_| format!("invalid glob '{glob}'"))
}
fn keys(t: &Table, prefix: &str, names: &[&str]) -> Result<()> {
    for k in t.keys() {
        if !names.contains(&k.as_str()) {
            return Err(format!("unknown key '{prefix}{k}'"));
        }
    }
    Ok(())
}
fn table(t: &Table, k: &str, names: &[&str]) -> Result<Table> {
    let Some(v) = t.get(k) else {
        return Ok(Table::new());
    };
    let section = v
        .as_table()
        .ok_or_else(|| format!("expected table '{k}'"))?;
    keys(section, &format!("{k}."), names)?;
    Ok(section.clone())
}
fn required<'a>(t: &'a Table, prefix: &str, k: &str) -> Result<&'a str> {
    let s = t
        .get(k)
        .ok_or_else(|| format!("missing key '{prefix}{k}'"))?
        .as_str()
        .ok_or_else(|| format!("expected string '{prefix}{k}'"))?;
    if s.trim().is_empty() {
        return Err(format!("empty '{prefix}{k}'"));
    }
    Ok(s)
}
fn rows<'a>(t: &'a Table, k: &str) -> Result<Vec<&'a Table>> {
    let Some(v) = t.get(k) else { return Ok(vec![]) };
    v.as_array()
        .ok_or("expected array")?
        .iter()
        .map(|v| {
            v.as_table()
                .ok_or_else(|| format!("expected table in '{k}'"))
        })
        .collect()
}
fn strings(v: &Value) -> Result<Vec<String>> {
    v.as_array()
        .ok_or("expected array")?
        .iter()
        .map(|v| {
            v.as_str()
                .map(str::to_owned)
                .ok_or("expected string".into())
        })
        .collect()
}
pub fn field<'a>(t: &'a Table, k: &str) -> &'a str {
    t[k].as_str().unwrap()
}
pub struct Setup {
    pub name: String,
    pub dir: String,
    pub cmds: Vec<Vec<String>>,
    pub inputs: Vec<String>,
    pub tools: Vec<String>,
    pub outputs: Vec<String>,
    pub env: BTreeMap<String, String>,
    pub timeout_secs: u64,
    pub table: Table,
}

fn setups(t: &Table) -> Result<BTreeMap<String, Setup>> {
    let mut result = BTreeMap::new();
    for (i, row) in rows(t, "setup")?.into_iter().enumerate() {
        let prefix = format!("setup[{i}].");
        keys(
            row,
            &prefix,
            &[
                "name",
                "dir",
                "cmds",
                "inputs",
                "tools",
                "outputs",
                "env",
                "timeout_secs",
            ],
        )?;
        let name = required(row, &prefix, "name")?;
        if !pattern!(r"^[a-z0-9-]+$").is_match(name) {
            return Err(format!("invalid setup name '{name}'"));
        }
        if result.contains_key(name) {
            return Err(format!("duplicate setup name '{name}'"));
        }
        let error = |msg: &str| format!("setup '{name}': {msg}");
        let get = |k: &str| {
            row.get(k)
                .ok_or_else(|| format!("missing key '{prefix}{k}'"))
        };
        let dir = match row.get("dir") {
            Some(v) => v
                .as_str()
                .filter(|s| relative(s))
                .ok_or_else(|| error("invalid dir"))?,
            None => ".",
        };
        let cmds = get("cmds")?
            .as_array()
            .ok_or_else(|| error("expected cmds array"))?
            .iter()
            .map(strings)
            .collect::<Result<Vec<_>>>()?;
        if cmds.is_empty()
            || cmds
                .iter()
                .any(|cmd| cmd.first().is_none_or(String::is_empty))
        {
            return Err(error("empty cmd"));
        }
        let inputs = strings(get("inputs")?)?;
        if inputs.is_empty() {
            return Err(error("empty inputs"));
        }
        for g in &inputs {
            glob(g)?;
        }
        let outputs = strings(get("outputs")?)?;
        if outputs.is_empty() {
            return Err(error("empty outputs"));
        }
        for path in &outputs {
            if !relative(path) {
                return Err(error(&format!("invalid path '{path}'")));
            }
        }
        let tools = row
            .get("tools")
            .map(strings)
            .transpose()?
            .unwrap_or_default();
        if tools
            .iter()
            .any(|tool| tool.is_empty() || tool.contains('/'))
        {
            return Err(error("invalid tool name"));
        }
        let mut env = BTreeMap::new();
        if let Some(v) = row.get("env") {
            for (k, v) in v.as_table().ok_or_else(|| error("expected env table"))? {
                let value = v
                    .as_str()
                    .ok_or_else(|| error("expected string env value"))?;
                if value.replace("{slot}", "").contains('{') {
                    return Err(error(&format!("env '{k}' has an unknown placeholder")));
                }
                env.insert(k.clone(), value.to_owned());
            }
        }
        let timeout_secs = match row.get("timeout_secs") {
            Some(v) => v
                .as_integer()
                .filter(|&n| n >= 1)
                .ok_or_else(|| error("invalid timeout_secs"))? as u64,
            None => 600,
        };
        result.insert(
            name.into(),
            Setup {
                name: name.into(),
                dir: dir.into(),
                cmds,
                inputs,
                tools,
                outputs,
                env,
                timeout_secs,
                table: row.clone(),
            },
        );
    }
    Ok(result)
}

pub fn host_matches(declared: &str, concrete: &str) -> bool {
    declared == "any"
        || declared == concrete
        || concrete
            .split_once('-')
            .is_some_and(|(family, _)| family == declared)
}

fn checks(
    t: &Table,
    setups: &BTreeMap<String, Setup>,
    order: &mut Vec<String>,
) -> Result<BTreeMap<String, Table>> {
    let mut result = BTreeMap::new();
    for (i, row) in rows(t, "checks")?.into_iter().enumerate() {
        let prefix = format!("checks[{i}].");
        keys(
            row,
            &prefix,
            &[
                "name",
                "kind",
                "group",
                "cmd",
                "dir",
                "host",
                "timeout_secs",
                "workflow",
                "enforces",
                "outside_inputs",
                "needs",
            ],
        )?;
        let name = required(row, &prefix, "name")?;
        if result.contains_key(name) {
            return Err(format!("duplicate check name '{name}'"));
        }
        let group = required(row, &prefix, "group")?;
        let kind = required(row, &prefix, "kind")?;
        let error = |msg: &str| format!("check '{name}': {msg}");
        if !matches!(group, "static" | "full")
            || !matches!(kind, "check" | "suite" | "acceptance")
            || group == "static" && kind != "check"
        {
            return Err(error(&format!(
                "kind '{kind}' is not allowed in group '{group}'"
            )));
        }
        let cmd = strings(
            row.get("cmd")
                .ok_or_else(|| format!("missing key '{prefix}cmd'"))?,
        )?;
        if cmd.first().is_none_or(String::is_empty) {
            return Err(error("empty cmd"));
        }
        let mut item = row.clone();
        if let Some(value) = item.remove("enforces") {
            let list = strings(&value).map_err(|_| error("invalid enforces"))?;
            if let Some(other) = list.iter().find(|s| *s != "comments") {
                return Err(error(&format!("unknown module '{other}' in enforces")));
            }
            if !list.is_empty() {
                item.insert("enforces".into(), Value::Array(vec!["comments".into()]));
            }
        }
        for (k, v) in [("dir", "."), ("host", "any"), ("workflow", "")] {
            if item.entry(k).or_insert(v.into()).as_str().is_none() {
                return Err(error("expected string"));
            }
        }
        if !relative(field(&item, "dir")) {
            return Err(error("invalid dir"));
        }
        if !matches!(
            field(&item, "host"),
            "any"
                | "linux"
                | "macos"
                | "linux-x86_64"
                | "linux-arm64"
                | "macos-arm64"
                | "macos-x86_64"
        ) {
            return Err(error("invalid host"));
        }
        if (kind == "acceptance") == field(&item, "workflow").trim().is_empty() {
            return Err(error("invalid workflow"));
        }
        let timeout = if group == "static" { 30 } else { 600 };
        if item
            .entry("timeout_secs")
            .or_insert(Value::Integer(timeout))
            .as_integer()
            .is_none_or(|n| n < 1)
        {
            return Err(error("invalid timeout_secs"));
        }
        strings(item.entry("outside_inputs").or_insert(Value::Array(vec![])))?;
        for need in strings(item.entry("needs").or_insert(Value::Array(vec![])))? {
            if !setups.contains_key(&need) {
                return Err(error(&format!("needs unknown setup '{need}'")));
            }
        }
        order.push(name.into());
        result.insert(name.into(), item);
    }
    for (i, name) in order.iter().enumerate() {
        let a = field(&result[name], "host");
        for other in &order[i + 1..] {
            let b = field(&result[other], "host");
            if !host_matches(a, b) && !host_matches(b, a) {
                return Err(format!(
                    "checks need hosts '{a}' and '{b}'; no one host runs both"
                ));
            }
        }
    }
    Ok(result)
}
impl Config {
    pub fn read(view: &View) -> Result<Self> {
        let data = view.read(CONFIG)?;
        Self::parse(view, &data).map_err(|e| format!("{CONFIG}: {e}"))
    }
    fn parse(view: &View, data: &[u8]) -> Result<Self> {
        let t: Table = toml::from_slice(data).map_err(|_| "invalid TOML")?;
        keys(
            &t,
            "",
            &[
                "trunk",
                "modules",
                "limits",
                "paths",
                "tests_policy",
                "checks",
                "setup",
                "exceptions",
            ],
        )?;
        let trunk = required(&t, "", "trunk")?.to_string();
        if trunk.contains(char::is_whitespace) {
            return Err("invalid trunk".into());
        }
        let modules = table(
            &t,
            "modules",
            &["comments", "arch_map", "workflow_lane", "model_verify"],
        )?;
        let mut off = BTreeMap::new();
        for (k, v) in modules {
            if k == "model_verify" {
                if v != Value::Boolean(false) {
                    return Err("modules.model_verify = true is not supported in v0".into());
                }
            } else if v != Value::Boolean(true) {
                if v == Value::Boolean(false) {
                    return Err(format!(
                        "modules.{k} = false; switch a module off with a table"
                    ));
                }
                let m = v.as_table().ok_or("invalid module")?;
                let prefix = format!("modules.{k}.");
                keys(m, &prefix, &["enabled", "reason", "source", "date"])?;
                for name in ["reason", "source", "date"] {
                    required(m, &prefix, name)?;
                }
                if m.get("enabled").and_then(Value::as_bool) != Some(false)
                    || !date(field(m, "date"))
                {
                    return Err(format!("invalid module '{k}'"));
                }
                off.insert(k, m.clone());
            }
        }
        let l = table(&t, "limits", &LIMITS.map(|(k, _)| k))?;
        let mut limits = BTreeMap::new();
        for (k, default) in LIMITS {
            let n = match l.get(k) {
                Some(v) => v.as_integer().filter(|n| *n > 0).ok_or("invalid limit")?,
                None => default,
            };
            limits.insert(k.to_owned(), n);
        }
        let names = [
            "test_paths",
            "golden_paths",
            "test_reads",
            "rule_docs",
            "size_exempt",
            "tool_configs",
            "cache_dirs",
        ];
        let p = table(&t, "paths", &names)?;
        let mut paths = BTreeMap::new();
        for k in names {
            let mut list = match p.get(k) {
                Some(v) => strings(v)?,
                None if k == "test_paths" => vec!["tests/**".into()],
                None => vec![],
            };
            for g in &list {
                if k == "cache_dirs" {
                    if !relative(g) {
                        return Err(format!("invalid cache dir '{g}'"));
                    }
                } else {
                    glob(g)?;
                }
            }
            list.sort();
            list.dedup();
            paths.insert(k.into(), list);
        }
        let names = ["no_tests_reason", "no_acceptance_reason"];
        let policy_table = table(&t, "tests_policy", &names)?;
        let mut policy = BTreeMap::new();
        for k in names {
            let s = match policy_table.get(k) {
                None => "",
                Some(v) => v.as_str().ok_or("invalid tests_policy")?,
            };
            policy.insert(k.into(), s.into());
        }
        let setups = setups(&t)?;
        let mut check_order = Vec::new();
        let mut cfg = Self {
            trunk,
            off,
            limits,
            paths,
            policy,
            checks: checks(&t, &setups, &mut check_order)?,
            check_order,
            setups,
            exceptions: vec![],
            patterns: BTreeMap::new(),
        };
        for (i, e) in rows(&t, "exceptions")?.into_iter().enumerate() {
            cfg.validate_exception(view, i, e)?;
            cfg.exceptions.push(e.clone());
        }
        for (k, default) in LIMITS {
            let n = cfg.limits[k];
            let rule = format!("limits.{k}");
            if n > default && !cfg.exceptions.iter().any(|e| field(e, "rule") == rule) {
                return Err(format!("{rule} is raised to {n} with no exception"));
            }
        }
        for g in &cfg.paths["size_exempt"] {
            if !cfg
                .exceptions
                .iter()
                .any(|e| field(e, "rule") == "paths.size_exempt" && field(e, "scope") == g)
            {
                return Err(format!("size_exempt '{g}' has no exception"));
            }
        }
        for g in cfg
            .paths
            .iter()
            .filter(|(k, _)| k.as_str() != "cache_dirs")
            .flat_map(|(_, patterns)| patterns)
            .chain(cfg.setups.values().flat_map(|s| &s.inputs))
            .map(String::as_str)
            .chain(cfg.exceptions.iter().map(|e| field(e, "scope")))
        {
            cfg.patterns.insert(g.into(), compile(g)?);
        }
        Ok(cfg)
    }
    fn validate_exception(&self, view: &View, i: usize, e: &Table) -> Result<()> {
        let prefix = format!("exceptions[{i}].");
        let names = ["rule", "scope", "date", "source", "instead"];
        keys(e, &prefix, &names)?;
        for k in names {
            required(e, &prefix, k)?;
        }
        let rule = field(e, "rule");
        let scope = field(e, "scope");
        let source = field(e, "source");
        let d = field(e, "date");
        let fail = |msg: &str| format!("exception '{rule}': {msg}");
        let module = match rule {
            "comments.build_data" => Some("comments"),
            "limits.max_arch_lines" => Some("arch_map"),
            "limits.max_file_lines" | "limits.max_agents_bytes" | "paths.size_exempt" => None,
            _ => return Err(fail("unknown rule")),
        };
        if let Some(m) = module
            && self.off.contains_key(m)
        {
            return Err(fail(&format!("module '{m}' is disabled")));
        }
        glob(scope)?;
        if !date(d) {
            return Err(fail(&format!("date '{d}' is not a valid date")));
        }
        if !source.starts_with("https://") && (!relative(source) || !view.source_exists(source)) {
            return Err(fail(&format!("source '{source}' does not exist")));
        }
        if rule == "limits.max_agents_bytes" && scope != "AGENTS.md"
            || rule == "limits.max_arch_lines" && scope != "ARCHITECTURE.md"
            || rule == "paths.size_exempt" && !self.paths["size_exempt"].iter().any(|g| g == scope)
        {
            return Err(fail("invalid scope"));
        }
        if let Some(k) = rule.strip_prefix("limits.")
            && LIMITS
                .iter()
                .any(|&(key, n)| k == key && self.limits[k] <= n)
        {
            return Err(fail("limit is not raised"));
        }
        Ok(())
    }
    pub fn matches_path(&self, glob: &str, path: &OsStr) -> bool {
        self.patterns[glob].is_match(path)
    }
    pub fn matches(&self, key: &str, path: &OsStr) -> bool {
        self.paths[key].iter().any(|g| self.matches_path(g, path))
    }
    pub fn rules(&self) -> String {
        macro_rules! rules {
            ($file:literal) => {
                include_str!(concat!("../tests/fixtures/rules/", $file, ".md"))
            };
        }
        let mut text = match MODULES.map(|k| !self.off.contains_key(k)) {
            [true, true, true] => rules!("comments-arch_map-workflow_lane"),
            [true, true, false] => rules!("comments-arch_map"),
            [true, false, true] => rules!("comments-workflow_lane"),
            [true, false, false] => rules!("comments"),
            [false, true, true] => rules!("arch_map-workflow_lane"),
            [false, true, false] => rules!("arch_map"),
            [false, false, true] => rules!("workflow_lane"),
            [false, false, false] => rules!("none"),
        }
        .to_owned();
        for (k, n) in LIMITS {
            let unit = if k == "max_agents_bytes" {
                "bytes"
            } else {
                "lines"
            };
            let original = format!("{} {unit}", number(n));
            let value = self.limits[k];
            let replacement = if value > n {
                format!("{original} (up to {} by exception)", number(value))
            } else {
                format!("{} {unit}", number(value))
            };
            text = text.replace(&original, &replacement);
        }
        text
    }
}
fn number(n: i64) -> String {
    if n < 1000 {
        n.to_string()
    } else {
        format!("{},{:03}", number(n / 1000), n % 1000)
    }
}

#[cfg(test)]
mod tests;
