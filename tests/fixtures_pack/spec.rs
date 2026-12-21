//! Loading the pack: every `case.toml` (strictly, per `tests/fixtures/README.md`)
//! and every row of `commit-msg/table.toml`.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const MANIFEST: &str = env!("CARGO_MANIFEST_DIR");

pub struct Job {
    pub name: String,
    pub case_dir: PathBuf,
    pub setup: PathBuf,
    pub spec: Spec,
}

pub struct Spec {
    pub program: String,
    pub args: Vec<String>,
    pub cwd: String,
    pub env: Vec<(String, String)>,
    pub exit: i64,
    pub stdout: Stream,
    pub stderr: Stream,
    /// RFC 6901 pointers removed from both sides of the `stdout_json` comparison.
    pub stdout_json_ignore: Vec<String>,
    /// File (relative to `R/repo`) and its expected JSON text.
    pub result_json: Vec<(String, String)>,
    pub result_json_ignore: BTreeMap<String, Vec<String>>,
    pub check_result_digest: bool,
    pub changes: Vec<String>,
    pub files: Vec<(String, String)>,
    pub modes: Vec<(String, String)>,
    pub message: Option<String>,
    /// Set for a case that needs a network or a real ecosystem.
    pub needs_network: bool,
}

pub enum Stream {
    Exact(String),
    Prefix(String),
    Json(String),
}

pub fn pack() -> PathBuf {
    Path::new(MANIFEST).join("tests").join("fixtures")
}

const CASE_KEYS: &[&str] = &[
    "description",
    "setup",
    "program",
    "args",
    "cwd",
    "env",
    "exit",
    "stdout",
    "stderr",
    "stdout_prefix",
    "stderr_prefix",
    "stdout_json",
    "stdout_json_ignore",
    "result_json",
    "result_json_ignore",
    "check_result_digest",
    "needs_network",
    "needs_large_install",
    "changes",
    "files",
    "modes",
];

const ROW_KEYS: &[&str] = &[
    "name",
    "message",
    "hook_exit",
    "hook_stderr",
    "verify_exit",
    "changelog",
];

fn only_keys(t: &toml::Table, allowed: &[&str], what: &str) -> Result<(), String> {
    for k in t.keys() {
        if !allowed.contains(&k.as_str()) {
            return Err(format!("{what}: unknown key `{k}`"));
        }
    }
    Ok(())
}

fn opt_str(t: &toml::Table, key: &str) -> Result<Option<String>, String> {
    match t.get(key) {
        None => Ok(None),
        Some(v) => v
            .as_str()
            .map(|s| Some(s.to_string()))
            .ok_or_else(|| format!("`{key}` must be a string")),
    }
}

fn opt_bool(t: &toml::Table, key: &str) -> Result<bool, String> {
    match t.get(key) {
        None => Ok(false),
        Some(v) => v
            .as_bool()
            .ok_or_else(|| format!("`{key}` must be true or false")),
    }
}

fn opt_int(t: &toml::Table, key: &str) -> Result<i64, String> {
    match t.get(key) {
        None => Ok(0),
        Some(v) => v
            .as_integer()
            .ok_or_else(|| format!("`{key}` must be an integer")),
    }
}

fn str_list(v: &toml::Value, key: &str) -> Result<Vec<String>, String> {
    v.as_array()
        .ok_or_else(|| format!("`{key}` must be an array of strings"))?
        .iter()
        .map(|x| {
            x.as_str()
                .map(str::to_string)
                .ok_or_else(|| format!("`{key}` must hold only strings"))
        })
        .collect()
}

fn opt_list(t: &toml::Table, key: &str) -> Result<Vec<String>, String> {
    t.get(key).map_or(Ok(Vec::new()), |v| str_list(v, key))
}

fn pairs(t: &toml::Table, key: &str) -> Result<Vec<(String, String)>, String> {
    let Some(v) = t.get(key) else {
        return Ok(Vec::new());
    };
    let m = v
        .as_table()
        .ok_or_else(|| format!("`{key}` must be a table"))?;
    m.iter()
        .map(|(k, v)| {
            v.as_str()
                .map(|s| (k.clone(), s.to_string()))
                .ok_or_else(|| format!("`{key}.{k}` must be a string"))
        })
        .collect()
}

fn stream(t: &toml::Table, key: &str, json: bool) -> Result<Stream, String> {
    let exact = opt_str(t, key)?;
    let prefix = opt_str(t, &format!("{key}_prefix"))?;
    let js = if json {
        opt_str(t, &format!("{key}_json"))?
    } else {
        None
    };
    match (exact, prefix, js) {
        (None, None, None) => Ok(Stream::Exact(String::new())),
        (Some(s), None, None) => Ok(Stream::Exact(s)),
        (None, Some(s), None) => Ok(Stream::Prefix(s)),
        (None, None, Some(s)) => Ok(Stream::Json(s)),
        _ => Err(format!(
            "give only one of `{key}`, `{key}_prefix` and `{key}_json`"
        )),
    }
}

fn resolve_setup(case_dir: &Path, setup: Option<String>) -> PathBuf {
    match setup {
        Some(s) => match s.strip_prefix("@pack/") {
            Some(rest) => pack().join(rest),
            None => case_dir.join(s),
        },
        None => case_dir.join("setup.sh"),
    }
}

fn parse_case(group: &str, t: &toml::Table) -> Result<Spec, String> {
    only_keys(t, CASE_KEYS, "case.toml")?;
    let program = opt_str(t, "program")?.unwrap_or_else(|| "agstd".into());
    if !["agstd", "git", "sh"].contains(&program.as_str()) {
        return Err(format!(
            "`program` must be agstd, git or sh, not {program:?}"
        ));
    }
    let needs_network = opt_bool(t, "needs_network")? | opt_bool(t, "needs_large_install")?;
    if needs_network && group != "network" {
        return Err("only cases in network/ may set needs_network or needs_large_install".into());
    }
    let stdout = stream(t, "stdout", true)?;
    let stdout_json_ignore = opt_list(t, "stdout_json_ignore")?;
    if !stdout_json_ignore.is_empty() && !matches!(stdout, Stream::Json(_)) {
        return Err("`stdout_json_ignore` needs `stdout_json`".into());
    }
    let result_json = pairs(t, "result_json")?;
    let mut result_json_ignore = BTreeMap::new();
    if let Some(v) = t.get("result_json_ignore") {
        let m = v.as_table().ok_or("`result_json_ignore` must be a table")?;
        for (k, v) in m {
            if !result_json.iter().any(|(p, _)| p == k) {
                return Err(format!(
                    "`result_json_ignore` names {k:?}, not in `result_json`"
                ));
            }
            result_json_ignore.insert(k.clone(), str_list(v, "result_json_ignore")?);
        }
    }
    let check_result_digest = opt_bool(t, "check_result_digest")?;
    if check_result_digest && result_json.is_empty() && !matches!(stdout, Stream::Json(_)) {
        return Err("`check_result_digest` needs `stdout_json` or `result_json`".into());
    }
    let changes = opt_list(t, "changes")?;
    for change in &changes {
        if change.starts_with(':')
            && !matches!(
                change.as_str(),
                ":git-config" | ":index" | ":refs" | ":objects"
            )
        {
            return Err(format!("unknown changes token {change:?}"));
        }
    }
    Ok(Spec {
        program,
        args: opt_list(t, "args")?,
        cwd: opt_str(t, "cwd")?.unwrap_or_else(|| "repo".into()),
        env: pairs(t, "env")?,
        exit: opt_int(t, "exit")?,
        stdout,
        stderr: stream(t, "stderr", false)?,
        stdout_json_ignore,
        result_json,
        result_json_ignore,
        check_result_digest,
        changes,
        files: pairs(t, "files")?,
        modes: pairs(t, "modes")?,
        message: None,
        needs_network,
    })
}

fn dirs_with_case(group: &Path) -> Result<Vec<PathBuf>, String> {
    let mut dirs: Vec<PathBuf> = fs::read_dir(group)
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.join("case.toml").is_file())
        .collect();
    dirs.sort();
    Ok(dirs)
}

fn file_name(p: &Path) -> String {
    p.file_name().unwrap().to_string_lossy().to_string()
}

pub fn discover() -> Result<Vec<Job>, String> {
    let mut jobs = Vec::new();
    let root = pack();
    let mut groups: Vec<PathBuf> = fs::read_dir(&root)
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    groups.sort();
    for group in groups {
        let gname = file_name(&group);
        for dir in dirs_with_case(&group)? {
            let name = format!("{gname}/{}", file_name(&dir));
            let text =
                fs::read_to_string(dir.join("case.toml")).map_err(|e| format!("{name}: {e}"))?;
            let t: toml::Table = text
                .parse()
                .map_err(|e| format!("{name}: case.toml: {e}"))?;
            let spec = parse_case(&gname, &t).map_err(|e| format!("{name}: {e}"))?;
            let setup = resolve_setup(
                &dir,
                opt_str(&t, "setup").map_err(|e| format!("{name}: {e}"))?,
            );
            jobs.push(Job {
                name,
                setup,
                case_dir: dir,
                spec,
            });
        }
    }
    jobs.extend(discover_table(&root)?);
    Ok(jobs)
}

fn discover_table(root: &Path) -> Result<Vec<Job>, String> {
    let table_dir = root.join("commit-msg");
    let table_path = table_dir.join("table.toml");
    if !table_path.is_file() {
        return Ok(Vec::new());
    }
    let text = fs::read_to_string(&table_path).map_err(|e| e.to_string())?;
    let t: toml::Table = text
        .parse()
        .map_err(|e| format!("commit-msg/table.toml: {e}"))?;
    only_keys(&t, &["setup", "rows"], "commit-msg/table.toml")?;
    let setup = resolve_setup(
        &table_dir,
        opt_str(&t, "setup").map_err(|e| format!("commit-msg/table.toml: {e}"))?,
    );
    let mut jobs = Vec::new();
    let rows = t
        .get("rows")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    for row in rows {
        let r = row.as_table().ok_or("table row is not a table")?;
        let rname = opt_str(r, "name")?.ok_or("table row without name")?;
        let what = format!("commit-msg/table:{rname}");
        only_keys(r, ROW_KEYS, &what)?;
        let spec = Spec {
            program: "agstd".into(),
            args: vec!["hook".into(), "commit-msg".into(), "../msg".into()],
            cwd: "repo".into(),
            env: Vec::new(),
            exit: opt_int(r, "hook_exit").map_err(|e| format!("{what}: {e}"))?,
            stdout: Stream::Exact(String::new()),
            stderr: Stream::Exact(
                opt_str(r, "hook_stderr")
                    .map_err(|e| format!("{what}: {e}"))?
                    .unwrap_or_default(),
            ),
            stdout_json_ignore: Vec::new(),
            result_json: Vec::new(),
            result_json_ignore: BTreeMap::new(),
            check_result_digest: false,
            changes: Vec::new(),
            files: Vec::new(),
            modes: Vec::new(),
            message: Some(opt_str(r, "message")?.unwrap_or_default()),
            needs_network: false,
        };
        jobs.push(Job {
            name: what,
            case_dir: table_dir.clone(),
            setup: setup.clone(),
            spec,
        });
    }
    Ok(jobs)
}
