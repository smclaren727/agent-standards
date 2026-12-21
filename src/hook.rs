use crate::{
    Config, Result, View, check,
    config::{field, host_matches},
    git,
    slot::{Outcome, Slot, process, tree::Tree},
};
use std::path::Path;

pub fn run(root: &Path) -> Result<i32> {
    process::watch_interrupts()?;
    #[cfg(target_os = "linux")]
    process::enable_subreaper();
    let tree = Tree::capture(root, None);
    let result = tree
        .as_ref()
        .map_err(Clone::clone)
        .and_then(|tree| pre_commit(root, tree));
    if result.is_err() && process::interrupted() {
        Ok(130)
    } else {
        result
    }
}

fn pre_commit(root: &Path, tree: &Tree) -> Result<i32> {
    let index = View::parse(root, &tree.list, false)?;
    index.pin(true)?;
    let cfg = Config::read(&index)?;
    let mut failures = check::failures(&index, &cfg)?;
    let host = crate::slot::host();
    let mut incomplete = false;
    let mut slot = Slot::new(tree, &cfg);
    for name in &cfg.check_order {
        let check = &cfg.checks[name];
        if field(check, "group") != "static" {
            continue;
        }
        let required = field(check, "host");
        if !host_matches(required, &host) {
            println!("run {name}: skipped: needs host {required}, this is {host}");
            continue;
        }
        let report = slot.check(check, None);
        if process::interrupted() {
            return Ok(130);
        }
        if !matches!(report.outcome, Outcome::Pass) {
            failures += 1;
        }
        let status = match report.outcome {
            Outcome::Pass => "pass".into(),
            Outcome::Fail(code) => format!("fail, exit {code}"),
            Outcome::Timeout => format!("fail, timed out after {} s", check["timeout_secs"]),
            Outcome::Incomplete(reason) => {
                incomplete = true;
                format!("incomplete: {reason}")
            }
        };
        match report.confinement {
            Some(mode) => println!("run {name}: {status} ({mode})"),
            None => println!("run {name}: {status}"),
        }
    }
    if process::interrupted() {
        return Ok(130);
    }
    if failures == 0 {
        println!("hook: ok");
        return Ok(0);
    }
    let count = unchecked(&tree.index)?;
    if process::interrupted() {
        return Ok(130);
    }
    if count > 0 {
        println!("note: {count} unstaged or untracked paths were not checked; see git status");
    }
    println!("hook: {failures} failed");
    Ok(if incomplete { 2 } else { 1 })
}

fn unchecked(index: &Path) -> Result<usize> {
    let output = git::command()
        .args([
            "--no-optional-locks",
            "-c",
            "core.fsmonitor=false",
            "status",
            "--porcelain=v1",
            "-z",
            "--no-renames",
            "--untracked-files=all",
        ])
        .env("GIT_INDEX_FILE", index)
        .output()
        .map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err("git status failed".into());
    }
    Ok(output
        .stdout
        .split(|&b| b == 0)
        .filter(|row| row.len() > 1 && row[1] != b' ')
        .count())
}
