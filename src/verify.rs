mod checks;
mod lane;
mod saved;

use crate::{
    CONFIG, Config, Result, VERSION, View,
    git::{self, git, resolve},
    loosening, message,
    slot::{process, tree::Tree},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    cell::OnceCell,
    ffi::OsStr,
    fs,
    io::{ErrorKind, Write},
    os::unix::{ffi::OsStrExt, fs::MetadataExt},
    path::{Path, PathBuf},
};

const SCHEMA: &str = "agstd-verify-result/v1";
const KINDS: [&str; 4] = [
    "branch_head",
    "landed_commit",
    "integration_candidate",
    "root_commit",
];
#[derive(Default)]
struct Options<'a> {
    base: Option<&'a str>,
    kind: Option<&'a str>,
    title: Option<&'a str>,
    out: Option<&'a str>,
    saved: Option<&'a str>,
    offline: bool,
    prompts: Vec<&'a str>,
}

fn prompt(s: &str) -> Option<(&str, &str)> {
    let token = |v: &str| !v.is_empty() && !v.contains('@') && !v.contains(char::is_whitespace);
    let (topic, revision) = s.split_once('@')?;
    let version = match revision.split_once("+skill:") {
        Some((version, skill)) => {
            let (id, rev) = skill.split_once('@')?;
            if !token(id) || !token(rev) {
                return None;
            }
            version
        }
        None => revision,
    };
    (crate::docs::known_topic(topic) && token(version) && !version.contains('+'))
        .then_some((topic, version))
}

fn parse<'a>(args: &[&'a str]) -> Option<Options<'a>> {
    let mut opt = Options::default();
    let mut topics = std::collections::BTreeSet::new();
    let mut args = args.iter().copied();
    while let Some(arg) = args.next() {
        match arg {
            "--offline" if !opt.offline => opt.offline = true,
            "--out" if opt.out.is_none() => opt.out = Some(args.next()?),
            "--check-result" if opt.saved.is_none() => opt.saved = Some(args.next()?),
            "--candidate-kind" if opt.kind.is_none() => {
                opt.kind = Some(args.next().filter(|v| KINDS.contains(v))?)
            }
            "--pr-title" if opt.title.is_none() => opt.title = Some(args.next()?),
            "--prompt-rev" => {
                let rev = args.next()?;
                if !topics.insert(prompt(rev)?.0) {
                    return None;
                }
                opt.prompts.push(rev);
            }
            s if opt.base.is_none() && (s == "--root" || !s.starts_with('-')) => opt.base = Some(s),
            _ => return None,
        }
    }
    if opt.saved.is_some() && (opt.out.is_some() || !opt.prompts.is_empty()) {
        return None;
    }
    if opt.offline {
        if opt.saved.is_none() || opt.base.is_some() || opt.title.is_some() || opt.kind.is_some() {
            return None;
        }
    } else {
        opt.base?;
    }
    Some(opt)
}

fn lstat(path: &Path) -> Result<Option<fs::Metadata>> {
    match fs::symlink_metadata(path) {
        Ok(meta) => Ok(Some(meta)),
        Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

fn tracked_output(root: &Path, path: &Path, dest: Option<&fs::Metadata>) -> Result<bool> {
    let mut args = vec!["ls-files", "-z", "--full-name"];
    if resolve("HEAD").is_ok() {
        args.push("--with-tree=HEAD");
    }
    args.extend(["--", ":/"]);
    let names = git::bytes(&args)?;
    for name in names.split(|&b| b == 0).filter(|name| !name.is_empty()) {
        let tracked = root.join(OsStr::from_bytes(name));
        if tracked == path {
            return Ok(true);
        }
        if let Some(dest) = dest
            && let Some(meta) = lstat(&tracked)?
            && (meta.dev(), meta.ino()) == (dest.dev(), dest.ino())
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn output_path(name: &str) -> Result<PathBuf> {
    let path = Path::new(name);
    let file = path.file_name().ok_or("invalid --out path")?;
    let dir = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let path = dir.canonicalize().map_err(|e| e.to_string())?.join(file);
    let dest = lstat(&path)?;
    if dest.as_ref().is_some_and(fs::Metadata::is_dir)
        || path.components().any(|part| part.as_os_str() == ".git")
    {
        return Err("invalid --out path".into());
    }
    for flag in ["--git-dir", "--git-common-dir"] {
        if let Ok(dir) = git::path(&["rev-parse", "--path-format=absolute", flag])
            && path.starts_with(dir)
        {
            return Err("--out is inside Git metadata".into());
        }
    }
    let Ok(root) = git::path(&["rev-parse", "--show-toplevel"]) else {
        return Ok(path);
    };
    if tracked_output(&root, &path, dest.as_ref())? {
        return Err("--out is tracked".into());
    }
    Ok(path)
}

pub fn run(args: &[&str]) -> Result<i32> {
    let opts = parse(args).ok_or("invalid verify arguments; run agstd --help")?;
    if let Some(file) = opts.saved {
        return saved::check(file, &opts);
    }
    let out = opts.out.map(output_path).transpose()?;
    process::watch_interrupts()?;
    #[cfg(target_os = "linux")]
    process::enable_subreaper();
    let git_version = git(&["--version"]).unwrap_or_default();
    let mut result = json!({
        "schema":SCHEMA,"agstd_version":VERSION,"agstd_build":env!("AGSTD_BUILD"),"candidate":null,"error":null,
        "environment":{"host":checks::host(),"hooks":{"proves_hooks_ran":false},
            "outside_inputs":[],"tool_versions":{"git":git_version.split_whitespace().nth(2)}},
        "checks":[],"commit_headers":null,"loosening":null,"exceptions":[],
        "prompts_used":opts.prompts,"test_first_evidence":null
    });
    let tree = OnceCell::new();
    let mut reasons = lane::Reasons::default();
    let outcome = inspect(&opts, &mut result, Some(&tree), &mut reasons);
    if process::interrupted() {
        eprintln!("agstd: interrupted");
        return Ok(130);
    }
    let status = match outcome {
        Ok(status) => {
            if status != "pass" {
                print_reasons(&opts, &result, reasons);
            }
            status
        }
        Err((code, message)) => {
            let message = message.replace(['\n', '\r'], " ");
            eprintln!("agstd: error: {message}");
            result["error"] = json!({"code":code,"message":message});
            "incomplete"
        }
    };
    result["status"] = json!(status);
    let docs = status == "pass" && result["coverage_claim"] == "docs_only";
    if !docs {
        result["coverage_claim"] = json!(coverage(status));
    }
    result["result_digest"] = json!(saved::result_digest(&result)?);
    let text = serde_json::to_string_pretty(&result).unwrap();
    publish(out, &text, status, docs, process::interrupted)
}

fn line(text: &str) -> String {
    text.lines()
        .next()
        .unwrap_or_default()
        .replace(char::is_control, " ")
}

fn more(count: usize) -> String {
    if count == 0 {
        String::new()
    } else {
        format!(" (+{count} more)")
    }
}

fn print_reasons(opts: &Options, result: &Value, reasons: lane::Reasons) {
    let mut err = std::io::stderr().lock();
    let unrelated = result["candidate"]["base_is_ancestor"] == false;
    if unrelated {
        let _ = writeln!(
            err,
            "verify: fail: base {} is not an ancestor of HEAD",
            line(opts.base.unwrap())
        );
    }
    for check in result["checks"].as_array().unwrap() {
        let status = check["status"].as_str().unwrap();
        if matches!(status, "pass" | "skipped") {
            continue;
        }
        let name = line(check["name"].as_str().unwrap());
        if let Some(error) = check["error"].as_str() {
            let rest = error.lines().skip(1).filter(|s| !s.is_empty()).count();
            let _ = writeln!(
                err,
                "verify: {status}: check {name}: {}{}",
                line(error),
                more(rest)
            );
        } else {
            let _ = writeln!(
                err,
                "verify: fail: check {name}: exit {}",
                check["exit_code"]
            );
        }
    }
    let headers = &result["commit_headers"];
    let mut invalid = headers["commits"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["valid"] == false);
    if let Some(commit) = invalid.next() {
        let sha = &commit["sha"].as_str().unwrap()[..7];
        let header = line(commit["header"].as_str().unwrap());
        let _ = writeln!(
            err,
            "verify: fail: commit {sha}: not a valid header: {header}{}",
            more(invalid.count())
        );
    }
    if headers["pr_title_valid"] == false {
        let _ = writeln!(err, "verify: fail: pr title: not a valid header");
    } else if headers["breaking_preserved"] == false {
        let _ = writeln!(
            err,
            "verify: fail: pr title: the range has a breaking change and the title has no breaking mark"
        );
    }
    if unrelated {
        return;
    }
    let mut mismatches = opts.prompts.iter().filter_map(|rev| {
        let (_, version) = prompt(rev)?;
        (version != VERSION && Some(version) != reasons.base_pin.as_deref())
            .then_some((rev, version))
    });
    if let Some((rev, version)) = mismatches.next() {
        let _ = writeln!(
            err,
            "verify: fail: prompt revision {}: {} differs from the pin {VERSION}{}",
            line(rev),
            line(version),
            more(mismatches.count())
        );
    }
    if let Some((spec, file)) = reasons.missing.first() {
        let _ = writeln!(
            err,
            "verify: incomplete: lane evidence: {} is missing for {}{}",
            line(file),
            line(spec),
            more(reasons.missing.len() - 1)
        );
    }
    for (file, rule) in reasons.inconsistent {
        let _ = writeln!(err, "verify: fail: lane evidence: {}: {rule}", line(&file));
    }
}

fn publish(
    out: Option<PathBuf>,
    text: &str,
    status: &str,
    docs: bool,
    interrupted: impl FnOnce() -> bool,
) -> Result<i32> {
    if let Some(path) = out {
        let mut temp =
            tempfile::NamedTempFile::new_in(path.parent().unwrap()).map_err(|e| e.to_string())?;
        writeln!(temp, "{text}").map_err(|e| e.to_string())?;
        if interrupted() {
            eprintln!("agstd: interrupted");
            return Ok(130);
        }
        temp.persist(path).map_err(|e| e.to_string())?;
        let suffix = if docs { " (documentation only)" } else { "" };
        eprintln!("verify: {status}{suffix}");
    } else {
        if interrupted() {
            eprintln!("agstd: interrupted");
            return Ok(130);
        }
        println!("{text}")
    }
    Ok(match status {
        "pass" => 0,
        "incomplete" => 2,
        _ => 1,
    })
}

fn digest(bytes: &[u8]) -> String {
    format!("sha256:{:x}", Sha256::digest(bytes))
}
fn coverage(status: &str) -> &'static str {
    match status {
        "pass" => "full",
        "pending" => "partial",
        _ => "none",
    }
}
fn worst<'a>(parts: impl Iterator<Item = &'a str>) -> &'static str {
    let mut status = "pass";
    for part in parts {
        match part {
            "incomplete" => return "incomplete",
            "fail" => status = "fail",
            "pending" if status == "pass" => status = "pending",
            _ => {}
        }
    }
    status
}

type Stop = (&'static str, String);
fn history(message: String) -> Stop {
    ("history", message)
}
fn docs_only(cfg: &Config, changes: &[git::Change]) -> bool {
    !changes.is_empty()
        && changes.iter().all(|c| {
            c.path.as_bytes().ends_with(b".md")
                && !["test_paths", "golden_paths", "test_reads"]
                    .iter()
                    .any(|k| cfg.matches(k, &c.path))
        })
}
fn inspect(
    opts: &Options,
    result: &mut Value,
    tree_slot: Option<&OnceCell<Result<Tree>>>,
    reasons: &mut lane::Reasons,
) -> std::result::Result<&'static str, Stop> {
    let root = git::path(&["rev-parse", "--show-toplevel"])
        .map_err(|_| ("not_a_repo", "not a Git repository".into()))?;
    View::index(&root, false).map_err(|e| ("unmerged", e))?;
    let head = resolve("HEAD").map_err(|_| ("no_commits", "HEAD has no commits".into()))?;
    let view = View::tree(&root, &head).map_err(history)?;
    view.pin(true).map_err(|e| ("pin", e))?;
    let cfg = Config::read(&view).map_err(|e| ("config", e))?;
    let name = opts.base.unwrap();
    let shallow = git(&["rev-parse", "--is-shallow-repository"]).map_err(history)? == "true";
    let base = if name == "--root" {
        if shallow {
            return Err(history("history is too shallow for --root".into()));
        }
        None
    } else {
        Some(resolve(name).map_err(|_| {
            (
                if shallow { "history" } else { "base" },
                format!("base '{name}' does not resolve to a commit"),
            )
        })?)
    };
    let merge = base
        .as_ref()
        .and_then(|b| git(&["merge-base", b, &head]).ok());
    let ancestor = base.as_ref().map(|b| Some(b) == merge.as_ref());
    let range = base
        .as_ref()
        .map_or_else(|| head.clone(), |b| format!("{b}..{head}"));
    let commits = git(&["rev-list", "--reverse", &range, "--"]).map_err(history)?;
    if shallow {
        let file = git::path(&["rev-parse", "--git-path", "shallow"]).map_err(history)?;
        let boundaries = fs::read_to_string(file).map_err(|e| history(e.to_string()))?;
        if commits
            .lines()
            .any(|sha| boundaries.lines().any(|b| b == sha))
        {
            return Err(history("history is too shallow to verify the range".into()));
        }
    }
    let kind = if base.is_none() {
        "root_commit"
    } else if let Some(k) = opts.kind {
        k
    } else if resolve(&format!("refs/heads/{}", cfg.trunk)).as_ref() == Ok(&head) {
        "landed_commit"
    } else {
        "branch_head"
    };
    let tree = git(&["rev-parse", &format!("{head}^{{tree}}")]).map_err(history)?;
    let config_digest = digest(&view.read(CONFIG).map_err(history)?);
    let candidate = json!({"kind":kind,"sha":head,"tree":tree,"base_sha":base,
        "merge_base_sha":merge,"base_is_ancestor":ancestor,"range_commits":commits.lines().count(),
        "pr_title":opts.title,"config_digest":config_digest});
    let headers = headers(&commits, opts.title).map_err(history)?;
    if ancestor == Some(false) {
        result["candidate"] = candidate;
        result["commit_headers"] = headers;
        result["test_first_evidence"] = json!({"mode":"not_applicable","reason":"no_spec_build"});
        return Ok("fail");
    }
    let changes = git::lane_changes(base.as_deref(), &head).map_err(history)?;
    let docs = docs_only(&cfg, &changes);
    result["coverage_claim"] = json!(if docs { "docs_only" } else { "full" });
    reasons.base_pin = base
        .as_deref()
        .and_then(|b| View::tree(&root, b).ok()?.pin(false).ok());
    let (evidence, lane_status) =
        lane::evaluate(&view, &cfg, &head, base.as_deref(), &changes, reasons)
            .map_err(|e| ("evidence", e))?;
    let checks = if let Some(slot) = tree_slot {
        checks::run(&view, &cfg, &head, docs, slot).map_err(history)?
    } else {
        checks::declarations(&cfg)
    };
    let header_status = if headers["valid"] == false || headers["breaking_preserved"] == false {
        "fail"
    } else {
        "pass"
    };
    let prompt_status = if opts.prompts.iter().all(|p| {
        prompt(p).is_some_and(|(_, v)| v == VERSION || Some(v) == reasons.base_pin.as_deref())
    }) {
        "pass"
    } else {
        "fail"
    };
    let status = worst(checks.iter().filter_map(|c| c["status"].as_str()).chain([
        header_status,
        lane_status,
        prompt_status,
    ]));
    if tree_slot.is_some() {
        if let Ok((report, _)) = loosening::inventory(base.as_deref(), &head, &view, &cfg) {
            result["loosening"] = report;
        }
        result["exceptions"] = json!(cfg.exceptions);
        let inputs: Vec<_> = cfg
            .check_order
            .iter()
            .flat_map(|n| cfg.checks[n]["outside_inputs"].as_array().unwrap())
            .collect();
        result["environment"]["outside_inputs"] = json!(inputs);
        if let Some(prompts) = evidence["prompts_used"].as_array() {
            let used = result["prompts_used"].as_array_mut().unwrap();
            for rev in prompts {
                if !used.contains(rev) {
                    used.push(rev.clone());
                }
            }
        }
    }
    result["candidate"] = candidate;
    result["commit_headers"] = headers;
    result["test_first_evidence"] = evidence;
    result["checks"] = Value::Array(checks);
    Ok(status)
}

fn headers(commits: &str, title: Option<&str>) -> Result<Value> {
    let mut rows = vec![];
    let title_valid = title.map(|s| message::parse_title(s).is_some());
    let mut valid = title_valid != Some(false);
    let mut breaking = false;
    for sha in commits.lines() {
        let bytes = git::bytes(&["log", "-1", "--encoding=UTF-8", "--format=%B", sha, "--"])?;
        let text = String::from_utf8_lossy(&bytes);
        let msg = message::parse(&text);
        let ok = msg.kind.is_some();
        let header = if ok { msg.header } else { msg.subject };
        rows.push(json!({"sha":sha,"header":header,"valid":ok,"breaking":msg.breaking}));
        valid &= ok;
        breaking |= msg.breaking;
    }
    let preserved =
        title.map(|s| !breaking || message::parse_title(s).is_some_and(|(_, mark)| mark));
    Ok(
        json!({"valid":valid,"commits":rows,"pr_title_valid":title_valid,"breaking_preserved":preserved}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interrupt_at_publication_preserves_previous_result() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("result");
        fs::write(&path, "previous").unwrap();
        let code = publish(Some(path.clone()), "new", "pass", false, || {
            assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
            true
        })
        .unwrap();
        assert_eq!(code, 130);
        assert_eq!(fs::read_to_string(path).unwrap(), "previous");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
        assert_eq!(publish(None, "new", "pass", false, || true).unwrap(), 130);
    }

    #[test]
    fn output_respects_filesystem_case_sensitivity() {
        let name = "cArGo.ToMl";
        if Path::new(name).try_exists().unwrap() {
            assert_eq!(output_path(name).unwrap_err(), "--out is tracked");
        } else {
            output_path(name).unwrap();
        }
    }

    #[test]
    fn output_rejects_hard_link_to_tracked_file() {
        let dir = tempfile::tempdir_in(".").unwrap();
        let alias = dir.path().join("report.json");
        fs::hard_link("Cargo.toml", &alias).unwrap();
        assert_eq!(
            output_path(alias.to_str().unwrap()).unwrap_err(),
            "--out is tracked"
        );
    }

    #[test]
    fn output_rejects_unicode_alias_of_tracked_file() {
        let alias = "src/ſlot.rs";
        if !Path::new(alias).try_exists().unwrap() {
            return;
        }
        assert_eq!(output_path(alias).unwrap_err(), "--out is tracked");
    }

    #[test]
    fn invalid_or_repeated_prompt_topics_are_usage_errors() {
        for rev in [
            "unknown@v1",
            "lane@",
            "lane@v1+skill:@r",
            "lane@v1+skill:id@",
            "lane@v1+other:id@r",
            "lane@v1@r",
            "lane@v1+skill:id@r@r",
        ] {
            assert!(parse(&["--root", "--prompt-rev", rev]).is_none(), "{rev}");
        }
        for rev in ["lane@v1", "lane@v2+skill:id@r"] {
            assert!(parse(&["--root", "--prompt-rev", "lane@v1", "--prompt-rev", rev]).is_none());
        }
    }
}
