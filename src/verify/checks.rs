pub use crate::slot::host;
use crate::{
    Config, Result, View, check,
    config::{field, host_matches},
    slot::{Outcome, Slot, process, tree::Tree},
};
use serde_json::{Value, json};
use std::{cell::OnceCell, fs, path::Path, time::Instant};

const PRESENCE: [(&str, &str); 2] = [
    ("suite", "no_tests_reason"),
    ("acceptance", "no_acceptance_reason"),
];

pub fn declarations(cfg: &Config) -> Vec<Value> {
    let builtin = |name: &str| json!({"name":name,"group":"static","kind":"check","host":"any"});
    let mut entries = vec![builtin("core")];
    for name in &cfg.check_order {
        let check = &cfg.checks[name];
        entries.push(json!({
            "name": name, "group": field(check,"group"),
            "kind": field(check,"kind"), "host": field(check,"host"),
        }));
    }
    for (kind, _) in PRESENCE {
        entries.push(builtin(&format!("{kind}_presence")));
    }
    entries
}

pub fn run(
    view: &View,
    cfg: &Config,
    head: &str,
    docs_only: bool,
    tree: &OnceCell<Result<Tree>>,
) -> Result<Vec<Value>> {
    let mut checks = declarations(cfg);
    for entry in &mut checks {
        entry["status"] = json!("pass");
        entry["duration_ms"] = json!(0);
        for key in ["exit_code", "confinement", "suite_report", "error"] {
            entry[key] = Value::Null;
        }
    }
    let start = Instant::now();
    let (_, errors) = check::diagnostics(view, cfg)?;
    let core = &mut checks[0];
    core["duration_ms"] = json!(start.elapsed().as_millis());
    core["confinement"] = json!("unconfined");
    core["exit_code"] = json!(i32::from(!errors.is_empty()));
    if !errors.is_empty() {
        issue(core, "fail", errors.join("\n"));
    }

    let host = host();
    let mut slot = None;
    for (name, entry) in cfg.check_order.iter().zip(&mut checks[1..]) {
        if process::interrupted() {
            return Err("interrupted".into());
        }
        let check = &cfg.checks[name];
        if docs_only && entry["group"] == "full" {
            entry["status"] = json!("skipped");
            entry["skip_reason"] = json!("docs_only");
            continue;
        }
        let required = field(check, "host");
        if !host_matches(required, &host) {
            issue(
                entry,
                "pending",
                format!("needs host {required}, this is {host}"),
            );
            continue;
        }
        match tree.get_or_init(|| Tree::capture(view.root, Some(head))) {
            Ok(tree) => {
                let slot = slot.get_or_insert_with(|| Slot::new(tree, cfg));
                execute(entry, slot, check);
            }
            Err(reason) => issue(entry, "incomplete", reason),
        }
    }
    if process::interrupted() {
        return Err("interrupted".into());
    }
    for ((kind, key), entry) in PRESENCE
        .into_iter()
        .zip(&mut checks[cfg.check_order.len() + 1..])
    {
        if cfg.policy[key].trim().is_empty()
            && !cfg.checks.values().any(|c| field(c, "kind") == kind)
        {
            issue(
                entry,
                "incomplete",
                format!("no {kind} check and no tests_policy.{key}"),
            );
        }
    }
    Ok(checks)
}

fn issue(entry: &mut Value, status: &str, error: impl AsRef<str>) {
    entry["status"] = json!(status);
    entry["error"] = json!(error.as_ref());
}

fn execute(entry: &mut Value, slot: &mut Slot, check: &toml::Table) {
    let dir = if field(check, "kind") == "suite" {
        match tempfile::tempdir() {
            Ok(dir) => Some(dir),
            Err(e) => return issue(entry, "incomplete", e.to_string()),
        }
    } else {
        None
    };
    let path = dir.as_ref().map(|dir| dir.path().join("report.json"));
    let report = slot.check(check, path.as_deref());
    entry["duration_ms"] = json!(report.duration_ms);
    entry["confinement"] = json!(report.confinement);
    let code = match report.outcome {
        Outcome::Incomplete(reason) => return issue(entry, "incomplete", reason),
        Outcome::Timeout => {
            return issue(
                entry,
                "fail",
                format!("timed out after {} s", check["timeout_secs"]),
            );
        }
        Outcome::Pass => 0,
        Outcome::Fail(code) => code,
    };
    entry["exit_code"] = json!(code);
    if let Some(path) = path {
        read_suite(entry, &path, code.into());
    } else if code != 0 {
        entry["status"] = json!("fail");
    }
}

fn read_suite(entry: &mut Value, path: &Path, code: i64) {
    let bytes = fs::read(path).ok();
    let report = bytes
        .as_deref()
        .and_then(|data| serde_json::from_slice::<Value>(data).ok());
    if let Some(report) = report.filter(|r| complete(r).is_some()) {
        if let Some(reason) = failure(&report, code) {
            issue(entry, "fail", reason);
        }
        entry["suite_report"] = report;
    } else {
        let reason = if bytes.is_some() {
            "invalid or incomplete suite report"
        } else {
            "no suite report"
        };
        if code == 0 {
            entry["confinement"] = Value::Null;
            issue(entry, "incomplete", reason);
        } else {
            issue(entry, "fail", reason);
        }
    }
}

const COUNTS: [&str; 6] = [
    "executed",
    "passed",
    "failed",
    "skipped",
    "todo",
    "cancelled",
];

fn counts(run: &Value) -> Option<[u64; 6]> {
    if run["completed"] != true {
        return None;
    }
    let mut values = [0; 6];
    for (i, key) in COUNTS.iter().enumerate() {
        values[i] = run["counts"][*key].as_u64()?;
    }
    (values[0] == values[1].checked_add(values[2])?).then_some(values)
}

fn complete(report: &Value) -> Option<[u64; 6]> {
    if report["schema"] != "agstd-json/v1"
        || !matches!(report.get("empty_reason")?, Value::Null | Value::String(_))
        || !matches!(report.get("selection")?, Value::Null | Value::Array(_))
    {
        return None;
    }
    let total = counts(report)?;
    if let Some(parts) = report.get("parts") {
        let mut sum = [0u64; 6];
        for part in parts.as_array()? {
            part["name"].as_str()?;
            for (acc, n) in sum.iter_mut().zip(counts(part)?) {
                *acc = acc.checked_add(n)?;
            }
        }
        if total != sum {
            return None;
        }
    }
    Some(total)
}

pub fn suite_status(report: &Value, exit_code: i64) -> &'static str {
    if complete(report).is_none() {
        "incomplete"
    } else if failure(report, exit_code).is_some() {
        "fail"
    } else {
        "pass"
    }
}

fn failure(report: &Value, exit_code: i64) -> Option<String> {
    let counts = &report["counts"];
    if exit_code != 0 {
        return Some(format!("suite exited with {exit_code}"));
    }
    if !report["selection"].is_null() {
        return Some("suite ran a selection".into());
    }
    for key in ["failed", "cancelled"] {
        if counts[key] != 0 {
            return Some(format!("{} cases {key}", counts[key]));
        }
    }
    if counts["executed"] == 0 {
        if counts["skipped"] != 0 || counts["todo"] != 0 {
            return Some("suite executed no cases and has skipped or todo cases".into());
        }
        if report["empty_reason"]
            .as_str()
            .is_none_or(|s| s.trim().is_empty())
        {
            return Some("empty suite has no reason".into());
        }
    }
    None
}
