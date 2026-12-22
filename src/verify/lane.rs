use crate::{Config, Result, VERSION, View, git};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, fs, os::unix::ffi::OsStrExt, path::Path};

#[derive(Deserialize)]
struct Evidence<'a> {
    schema: &'a str,
    mode: &'a str,
    spec_path: &'a str,
    spec_sha: &'a str,
    original_base_sha: &'a str,
    current_base_sha: &'a str,
    baseline_run: Baseline<'a>,
    attempts: Vec<Attempt<'a>>,
    candidate_comparison: Comparison<'a>,
    prompts_used: Vec<&'a str>,
}

#[derive(Deserialize)]
#[allow(dead_code)]
struct Baseline<'a> {
    command: &'a str,
    exit_code: i32,
    passed: u64,
    failed: u64,
    skipped: u64,
}

#[derive(Deserialize)]
#[allow(dead_code)]
struct Attempt<'a> {
    attempt: i64,
    author: &'a str,
    #[serde(borrow, deserialize_with = "Option::deserialize")]
    correction_reason: Option<&'a str>,
    test_patch: &'a str,
    test_patch_sha256: &'a str,
    test_patch_files: Vec<&'a str>,
    selected_ids: Vec<&'a str>,
    failing_ids: Vec<&'a str>,
    command: &'a str,
    exit_code: i32,
    failure_classification: &'a str,
    failure_summary: &'a str,
}

#[derive(Deserialize)]
struct Comparison<'a> {
    final_patch_sha256: &'a str,
    matches_last_attempt: bool,
    post_failure_test_changes: Vec<Change<'a>>,
}

#[derive(Deserialize)]
#[allow(dead_code)]
struct Change<'a> {
    path: &'a str,
    reason: &'a str,
}

fn digest(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}

impl<'a> Evidence<'a> {
    fn parse(value: &'a Value) -> Result<Self> {
        let evidence = Self::deserialize(value).map_err(|e| e.to_string())?;
        if evidence.schema != "agstd-lane-evidence/v1"
            || !matches!(evidence.mode, "parallel" | "sequential_test_first")
            || !evidence.prompts_used.iter().any(|p| p.starts_with("lane@"))
            || !evidence
                .prompts_used
                .iter()
                .all(|p| super::prompt(p).is_some())
        {
            return Err("invalid lane evidence".into());
        }
        Ok(evidence)
    }

    fn attempt_rule(&self) -> Option<String> {
        let Some(last) = self.attempts.last() else {
            return Some("no attempts".into());
        };
        for (i, attempt) in self.attempts.iter().enumerate() {
            if attempt.attempt != i as i64 + 1 {
                return Some(format!("attempt {} is numbered {}", i + 1, attempt.attempt));
            }
        }
        if self.attempts[0].correction_reason.is_some() {
            return Some("attempt 1 has a correction_reason".into());
        }
        for attempt in &self.attempts[1..] {
            if attempt
                .correction_reason
                .is_none_or(|r| r.trim().is_empty())
            {
                return Some(format!(
                    "attempt {} has no correction_reason",
                    attempt.attempt
                ));
            }
        }
        for attempt in &self.attempts {
            if digest(attempt.test_patch.as_bytes()) != attempt.test_patch_sha256 {
                return Some(format!(
                    "attempt {}: test_patch does not match test_patch_sha256",
                    attempt.attempt
                ));
            }
        }
        if last.failure_classification != "assertion_failure" {
            return Some("the last attempt is not assertion_failure".into());
        }
        if last.exit_code == 0 {
            return Some("the last attempt exited 0".into());
        }
        if last.failing_ids.is_empty() {
            return Some("the last attempt has no failing_ids".into());
        }
        if last
            .failing_ids
            .iter()
            .any(|id| !last.selected_ids.contains(id))
        {
            return Some("the last attempt has failing_ids outside selected_ids".into());
        }
        if self.baseline_run.exit_code != 0 {
            return Some(format!(
                "baseline_run exited {}",
                self.baseline_run.exit_code
            ));
        }
        None
    }

    fn local_rule(
        &self,
        base: Option<&str>,
        version: &str,
        old: Option<&str>,
    ) -> Option<(u8, String)> {
        if base.is_some_and(|b| self.current_base_sha != b) {
            return Some((3, "current_base_sha is not the base".into()));
        }
        if let Some(rule) = self.attempt_rule() {
            return Some((5, rule));
        }
        let comparison = &self.candidate_comparison;
        let last = self.attempts.last().unwrap();
        if comparison.matches_last_attempt
            != (last.test_patch_sha256 == comparison.final_patch_sha256)
        {
            return Some((16, "matches_last_attempt is wrong".into()));
        }
        self.prompts_used
            .iter()
            .find(|p| {
                let v = super::prompt(p).unwrap().1;
                v != version && Some(v) != old
            })
            .map(|rev| {
                (
                    18,
                    format!(
                        "prompt revision {} differs from the pin {version}",
                        super::line(rev)
                    ),
                )
            })
    }

    fn git_rule(
        &self,
        root: &Path,
        head: &str,
        base: &str,
        spec: &str,
        globs: &[String],
        before: u8,
    ) -> Result<Option<String>> {
        let original = self.original_base_sha;
        if self.spec_path != spec {
            return Ok(Some(format!("spec_path is not {}", super::line(spec))));
        }
        if self.spec_sha != git::git(&["rev-parse", &format!("{head}:{spec}")])? {
            return Ok(Some(format!(
                "spec_sha is not the candidate's blob at {}",
                super::line(spec)
            )));
        }
        if before <= 4 {
            return Ok(None);
        }
        if original != base
            && (git::resolve(original).as_deref() != Ok(original)
                || git::git(&["merge-base", "--is-ancestor", original, base]).is_err())
        {
            return Ok(Some(
                "original_base_sha is not an ancestor of the base".into(),
            ));
        }
        if before <= 15 {
            return Ok(None);
        }
        let paths: Vec<_> = globs.iter().map(|g| format!(":(glob){g}")).collect();
        let empty = empty_tree()?;
        let mut diff = git::command();
        diff.current_dir(root)
            .env_remove("GIT_EXTERNAL_DIFF")
            .env_remove("GIT_DIFF_OPTS")
            .arg(format!("--attr-source={empty}"))
            .env("LC_ALL", "C")
            .env("GIT_ATTR_NOSYSTEM", "1")
            .args([
                "-c",
                "core.quotePath=true",
                "-c",
                "diff.suppressBlankEmpty=false",
                "-c",
                "core.bigFileThreshold=512m",
                "-c",
                "core.looseCompression=1",
                "-c",
                "core.attributesFile=/dev/null",
                "-c",
                "diff.default.binary=auto",
                "-c",
                "diff.default.xfuncname=^[a-zA-Z_$].*",
                "diff",
                "--binary",
                "--full-index",
                "--no-color",
                "--no-ext-diff",
                "--no-textconv",
                "--no-renames",
                "--no-relative",
                "--diff-algorithm=myers",
                "--indent-heuristic",
                "-U3",
                "--inter-hunk-context=0",
                "--src-prefix=a/",
                "--dst-prefix=b/",
                "-O/dev/null",
                "--submodule=short",
                "--ignore-submodules=none",
            ])
            .args([original, head, "--"])
            .args(&paths);
        let output = diff.output().map_err(|e| e.to_string())?;
        if !output.status.success() {
            return Err(git_failure(
                "cannot compare candidate tests",
                &output.stderr,
            ));
        }
        let comparison = &self.candidate_comparison;
        if digest(&output.stdout) != comparison.final_patch_sha256 {
            return Ok(Some(
                "final_patch_sha256 does not match the candidate's tests".into(),
            ));
        }
        if before <= 17 || comparison.matches_last_attempt {
            return Ok(None);
        }
        let patch = self.attempts.last().unwrap().test_patch;
        let expected = comparison
            .post_failure_test_changes
            .iter()
            .map(|c| c.path.as_bytes())
            .collect();
        let matches =
            replay(root, original, head, &paths, patch, expected).map_err(|e| e.to_string())?;
        Ok((!matches)
            .then(|| "post_failure_test_changes does not list the changed test paths".into()))
    }
}

fn empty_tree() -> Result<String> {
    git::git(&["hash-object", "-t", "tree", "--stdin"])
}

fn git_failure(reason: &str, stderr: &[u8]) -> String {
    let mut detail =
        String::from_utf8_lossy(&stderr[..stderr.len().min(500)]).replace(char::is_control, " ");
    detail.truncate(detail.floor_char_boundary(500));
    let detail = detail.trim();
    if detail.is_empty() {
        reason.to_owned()
    } else {
        format!("{reason}: {detail}")
    }
}

fn replay(
    root: &Path,
    original: &str,
    head: &str,
    paths: &[String],
    patch: &str,
    expected: BTreeSet<&[u8]>,
) -> std::io::Result<bool> {
    let temp = tempfile::tempdir()?;
    let objects = temp.path().join("objects");
    fs::create_dir(&objects)?;
    let source = git::path(&[
        "rev-parse",
        "--path-format=absolute",
        "--git-path",
        "objects",
    ])
    .map_err(std::io::Error::other)?;
    let git = || {
        let mut command = git::command();
        command
            .current_dir(root)
            .env("GIT_INDEX_FILE", temp.path().join("index"))
            .env("GIT_OBJECT_DIRECTORY", &objects)
            .env("GIT_ALTERNATE_OBJECT_DIRECTORIES", &source);
        command
    };
    let file = temp.path().join("attempt.patch");
    fs::write(&file, patch)?;
    let read = git().args(["read-tree", original]).output()?;
    if !read.status.success() {
        return Err(std::io::Error::other(git_failure(
            "cannot read original base",
            &read.stderr,
        )));
    }
    if !git()
        .args(["apply", "--cached"])
        .arg(file)
        .output()?
        .status
        .success()
    {
        return Ok(false);
    }
    let diff = git()
        .args([
            "diff",
            "--cached",
            "--no-renames",
            "--name-only",
            "-z",
            head,
            "--",
        ])
        .args(paths)
        .output()?;
    if !diff.status.success() {
        return Err(std::io::Error::other(git_failure(
            "cannot compare last attempt",
            &diff.stderr,
        )));
    }
    let actual = diff
        .stdout
        .split(|&b| b == 0)
        .filter(|s| !s.is_empty())
        .collect::<BTreeSet<_>>();
    Ok(actual == expected)
}

pub fn consistent(
    value: &Value,
    base: Option<&str>,
    version: &str,
    old: Option<&str>,
) -> Result<bool> {
    match value["mode"].as_str() {
        Some("not_applicable")
            if matches!(
                value["reason"].as_str(),
                Some("workflow_lane_disabled" | "no_spec_build")
            ) =>
        {
            Ok(true)
        }
        Some("undeclared") => Ok(false),
        _ => Ok(Evidence::parse(value)?
            .local_rule(base, version, old)
            .is_none()),
    }
}

#[derive(Default)]
pub(super) struct Reasons {
    pub(super) base_pin: Option<String>,
    pub(super) missing: Vec<(String, String)>,
    pub(super) inconsistent: Vec<(String, String)>,
}

pub fn evaluate(
    view: &View,
    cfg: &Config,
    head: &str,
    base: Option<&str>,
    changes: &[git::Change],
    reasons: &mut Reasons,
) -> Result<(Value, &'static str)> {
    let na = |reason: &str| (json!({"mode":"not_applicable","reason":reason}), "pass");
    if cfg.off.contains_key("workflow_lane") {
        return Ok(na("workflow_lane_disabled"));
    }
    if changes
        .iter()
        .all(|c| c.path.as_bytes().starts_with(b"docs/"))
    {
        return Ok(na("no_spec_build"));
    }
    fn spec_stem(path: &str) -> Option<&str> {
        path.strip_prefix("docs/specs/")?
            .strip_suffix(".md")
            .filter(|s| !s.is_empty() && !s.contains('/'))
    }
    let mut renamed = BTreeSet::new();
    if base.is_some() {
        for change in git::diff(base, head, true)? {
            if let Some(old) = change.old
                && old.to_str().and_then(spec_stem).is_some()
            {
                renamed.insert(change.path);
            }
        }
    }
    let mut result = None;
    for change in changes.iter().filter(|c| c.kind == "added") {
        let Some(spec) = change.path.to_str() else {
            continue;
        };
        let Some(stem) = spec_stem(spec) else {
            continue;
        };
        if renamed.contains(&change.path) {
            continue;
        }
        let file = format!("docs/evidence/{stem}.json");
        if !view.exists(&file) {
            reasons.missing.push((spec.to_owned(), file));
            result = Some((json!({"mode":"undeclared"}), "incomplete"));
            continue;
        }
        let malformed = || format!("{file} is malformed");
        let value: Value = serde_json::from_slice(&view.read(&file)?).map_err(|_| malformed())?;
        let evidence = Evidence::parse(&value).map_err(|_| malformed())?;
        let empty;
        let base = match base {
            Some(b) => b,
            None => {
                empty = empty_tree()?;
                &empty
            }
        };
        let local = evidence.local_rule(Some(base), VERSION, reasons.base_pin.as_deref());
        let before = local.as_ref().map_or(u8::MAX, |(n, _)| *n);
        let git = evidence.git_rule(
            view.root,
            head,
            base,
            spec,
            &cfg.paths["test_paths"],
            before,
        );
        let rule = match local {
            Some((_, rule)) => Some(git.ok().flatten().unwrap_or(rule)),
            None => git?,
        };
        let valid = rule.is_none();
        if let Some(rule) = rule {
            reasons.inconsistent.push((file, rule));
        }
        if result.is_none() || (!valid && matches!(result, Some((_, "pass")))) {
            result = Some((value, if valid { "pass" } else { "fail" }));
        }
    }
    Ok(result.unwrap_or_else(|| na("no_spec_build")))
}
