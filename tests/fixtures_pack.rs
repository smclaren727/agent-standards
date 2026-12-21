//! Runs every case in `tests/fixtures` and every row of `commit-msg/table.toml`
//! through the real `agstd` binary, following `tests/fixtures/README.md`.
//!
//! Set `AGSTD_FIXTURE=<substring>` to run only matching names (`group/case` or
//! `commit-msg/table:<row>`). The full report is written to
//! `target/fixture-report.txt`. Cases that need a network or a real ecosystem
//! (`needs_network`, `needs_large_install`) are skipped, and reported as
//! skipped, unless `AGSTD_FX_NETWORK=1`.

#[path = "fixtures_pack/json.rs"]
mod json;
#[path = "fixtures_pack/spec.rs"]
mod spec;
#[path = "fixtures_pack/storage.rs"]
mod storage;

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::os::unix::ffi::OsStringExt;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::Value;
use spec::{Job, Stream, discover, pack};

const BIN: &str = env!("CARGO_BIN_EXE_agstd");
const MANIFEST: &str = env!("CARGO_MANIFEST_DIR");

#[derive(Clone, Debug, PartialEq)]
enum Entry {
    Dir,
    Objects(std::collections::BTreeSet<PathBuf>),
    File { mode: u32, bytes: Vec<u8> },
    Link { target: PathBuf },
    Special { mode: u32 },
}

type Snapshot = BTreeMap<String, Entry>;

enum Outcome {
    Pass,
    Skipped,
    SetupFailed(String),
    Harness(String),
    Mismatch(Vec<String>),
}

fn path_with_bin() -> OsString {
    let bin_dir = Path::new(BIN).parent().unwrap().to_path_buf();
    let mut dirs = vec![bin_dir];
    if let Some(p) = std::env::var_os("PATH") {
        dirs.extend(std::env::split_paths(&p));
    }
    std::env::join_paths(dirs).unwrap()
}

fn base_env(root: &Path) -> Vec<(String, OsString)> {
    let home = root.join("home");
    let v = |s: &str| OsString::from(s);
    vec![
        ("PATH".into(), path_with_bin()),
        ("TMPDIR".into(), root.join("tmp").into_os_string()),
        ("HOME".into(), home.clone().into_os_string()),
        (
            "GIT_CONFIG_GLOBAL".into(),
            home.join(".gitconfig").into_os_string(),
        ),
        ("GIT_CONFIG_NOSYSTEM".into(), v("1")),
        ("TZ".into(), v("UTC")),
        ("LC_ALL".into(), v("C")),
        ("GIT_AUTHOR_NAME".into(), v("Fixture Author")),
        ("GIT_AUTHOR_EMAIL".into(), v("author@example.invalid")),
        ("GIT_COMMITTER_NAME".into(), v("Fixture Committer")),
        ("GIT_COMMITTER_EMAIL".into(), v("committer@example.invalid")),
    ]
}

fn git_in(root: &Path, dir: &Path, args: &[&str]) -> Option<Vec<u8>> {
    let mut c = Command::new("git");
    c.env_clear()
        .envs(base_env(root))
        .current_dir(dir)
        .args(args);
    c.stdin(Stdio::null());
    let o = c.output().ok()?;
    o.status.success().then_some(o.stdout)
}

fn git_path_line(out: &[u8]) -> PathBuf {
    let bytes = out.strip_suffix(b"\n").unwrap_or(out);
    PathBuf::from(OsString::from_vec(bytes.to_vec()))
}

fn git_path(root: &Path, dir: &Path, which: &str) -> Option<PathBuf> {
    let out = git_in(root, dir, &["rev-parse", "--git-path", which])?;
    Some(dir.join(git_path_line(&out)))
}

fn work_trees(root: &Path, cwd: &Path) -> Vec<PathBuf> {
    let repo = root.join("repo");
    let mut trees = vec![repo.clone()];
    if let Some(out) = git_in(root, cwd, &["rev-parse", "--show-toplevel"]) {
        let top = git_path_line(&out);
        if let Ok(top) = top.canonicalize()
            && top != repo
            && top.starts_with(root)
        {
            trees.push(top);
        }
    }
    trees
}

fn walk(root: &Path, dir: &Path, snap: &mut Snapshot) -> Result<(), String> {
    let mut entries: Vec<_> = fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .collect::<Result<_, _>>()
        .map_err(|e| e.to_string())?;
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let path = e.path();
        let rel = path.strip_prefix(root).unwrap();
        if rel == Path::new("home/.gitconfig") || rel == Path::new("ids") {
            continue;
        }
        let meta = fs::symlink_metadata(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let ft = meta.file_type();
        if storage::cached(rel, ft) {
            continue;
        }
        let key = rel.to_string_lossy().to_string();
        if ft.is_dir() {
            if e.file_name() == ".git" && !rel.starts_with("home") && !rel.starts_with("tmp") {
                continue;
            }
            snap.insert(key, Entry::Dir);
            walk(root, &path, snap)?;
        } else if ft.is_symlink() {
            let target = fs::read_link(&path).map_err(|e| e.to_string())?;
            snap.insert(key, Entry::Link { target });
        } else if ft.is_file() {
            let bytes = fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            snap.insert(
                key,
                Entry::File {
                    mode: meta.mode() & 0o7777,
                    bytes,
                },
            );
        } else {
            snap.insert(key, Entry::Special { mode: meta.mode() });
        }
    }
    Ok(())
}

fn snapshot(root: &Path, trees: &[PathBuf]) -> Result<Snapshot, String> {
    let mut snap = Snapshot::new();
    walk(root, root, &mut snap)?;
    let repo = root.join("repo");
    let mut seen_configs: Vec<PathBuf> = Vec::new();
    let mut seen_own: Vec<PathBuf> = Vec::new();
    let mut seen_dirs: Vec<PathBuf> = Vec::new();
    for tree in trees {
        let suffix = if *tree == repo {
            String::new()
        } else {
            format!("@{}", tree.strip_prefix(root).unwrap().display())
        };
        if let Some(p) = git_path(root, tree, "config") {
            let id = p.canonicalize().unwrap_or_else(|_| p.clone());
            if !seen_configs.contains(&id) {
                seen_configs.push(id);
                if let Ok(bytes) = fs::read(&p) {
                    snap.insert(
                        format!(":git-config{suffix}"),
                        Entry::File { mode: 0, bytes },
                    );
                }
            }
            let own = match (p.parent(), p.file_name()) {
                (Some(d), Some(n)) => d.canonicalize().unwrap_or_else(|_| d.to_path_buf()).join(n),
                _ => p.clone(),
            };
            if !seen_own.contains(&own) {
                seen_own.push(own);
                if let Ok(meta) = fs::symlink_metadata(&p) {
                    let entry = if meta.file_type().is_symlink() {
                        fs::read_link(&p).ok().map(|target| Entry::Link { target })
                    } else {
                        fs::read(&p).ok().map(|bytes| Entry::File {
                            mode: meta.mode() & 0o7777,
                            bytes,
                        })
                    };
                    if let Some(entry) = entry {
                        snap.insert(format!(":git-config#own{suffix}"), entry);
                    }
                }
            }
        }
        let mut first_of_repo = false;
        if let Some(out) = git_in(root, tree, &["rev-parse", "--git-common-dir"]) {
            let d = tree.join(git_path_line(&out));
            let id = d.canonicalize().unwrap_or(d);
            if !seen_dirs.contains(&id) {
                let names = storage::objects(&id)
                    .map_err(|e| format!("objects in {}: {e}", id.display()))?;
                snap.insert(format!(":objects{suffix}"), Entry::Objects(names));
                seen_dirs.push(id);
                first_of_repo = true;
            }
        }
        if let Some(p) = git_path(root, tree, "index")
            && let Ok(bytes) = fs::read(&p)
        {
            snap.insert(format!(":index{suffix}"), Entry::File { mode: 0, bytes });
        }
        let mut refs = Vec::new();
        if first_of_repo {
            refs = git_in(
                root,
                tree,
                &["for-each-ref", "--format=%(refname) %(objectname)"],
            )
            .unwrap_or_default();
        }
        refs.extend(b"HEAD ");
        refs.extend(git_in(root, tree, &["symbolic-ref", "-q", "HEAD"]).unwrap_or_default());
        refs.extend(
            git_in(root, tree, &["rev-parse", "-q", "--verify", "HEAD"]).unwrap_or_default(),
        );
        snap.insert(
            format!(":refs{suffix}"),
            Entry::File {
                mode: 0,
                bytes: refs,
            },
        );
    }
    Ok(snap)
}

fn changed_set(before: &Snapshot, after: &Snapshot) -> Vec<String> {
    let mut keys: Vec<&String> = before.keys().chain(after.keys()).collect();
    keys.sort();
    keys.dedup();
    let changed: Vec<&String> = keys
        .into_iter()
        .filter(|k| before.get(*k) != after.get(*k))
        .collect();
    let is_dir = |k: &str| {
        let dir_or_none = |e: Option<&Entry>| matches!(e, None | Some(Entry::Dir));
        dir_or_none(before.get(k)) && dir_or_none(after.get(k))
    };
    let mut out: Vec<String> = Vec::new();
    for k in &changed {
        if is_dir(k) {
            let prefix = format!("{k}/");
            let implied = changed
                .iter()
                .any(|o| o.starts_with(&prefix) && !is_dir(o) && !o.starts_with(':'));
            if implied {
                continue;
            }
        }
        let token = if k.starts_with(':') {
            k.split(['@', '#']).next().unwrap().to_string()
        } else {
            (*k).clone()
        };
        if !out.contains(&token) {
            out.push(token);
        }
    }
    out
}
fn read_ids(root: &Path) -> Result<BTreeMap<String, String>, String> {
    let text = fs::read_to_string(root.join("ids")).map_err(|e| format!("reading ids: {e}"))?;
    let mut ids = BTreeMap::new();
    for line in text.lines() {
        let mut it = line.split_whitespace();
        if let (Some(n), Some(s)) = (it.next(), it.next()) {
            ids.insert(n.to_string(), s.to_string());
        }
    }
    Ok(ids)
}

fn subst(text: &str, ids: &BTreeMap<String, String>) -> Result<String, String> {
    let mut out = String::new();
    let mut rest = text;
    while let Some(i) = rest.find("{{") {
        out.push_str(&rest[..i]);
        let after = &rest[i + 2..];
        let Some(j) = after.find("}}") else {
            out.push_str(&rest[i..]);
            rest = "";
            break;
        };
        let inner = &after[..j];
        let (name, short) = match inner.strip_suffix(":7") {
            Some(n) => (n, true),
            None => (inner, false),
        };
        let valid = !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
        if valid {
            let id = ids
                .get(name)
                .ok_or_else(|| format!("expected text uses unknown id '{name}'"))?;
            out.push_str(if short { &id[..7.min(id.len())] } else { id });
            rest = &after[j + 2..];
        } else {
            out.push_str("{{");
            rest = after;
        }
    }
    out.push_str(rest);
    Ok(out)
}

fn lexical(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other.as_os_str()),
        }
    }
    out
}

fn show(b: &[u8]) -> String {
    format!("{:?}", String::from_utf8_lossy(b))
}

/// Compare `got` (JSON bytes) with `want` after removing the `ignore` pointers from both.
fn compare_json(label: &str, want: Value, got: &[u8], ignore: &[String], errs: &mut Vec<String>) {
    match serde_json::from_slice::<Value>(got) {
        Ok(v) => {
            let (want, v) = (json::strip(want, ignore), json::strip(v, ignore));
            if v != want {
                errs.push(format!(
                    "{label}: JSON differs (ignoring {ignore:?}):\n      expected {want}\n      but got  {v}"
                ));
            }
        }
        Err(e) => errs.push(format!("{label}: not JSON ({e}): {}", show(got))),
    }
}

fn check_stream(
    label: &str,
    want: &Stream,
    got: &[u8],
    ids: &BTreeMap<String, String>,
    ignore: &[String],
    errs: &mut Vec<String>,
) -> Result<(), String> {
    match want {
        Stream::Exact(s) => {
            let s = subst(s, ids)?;
            if s.as_bytes() != got {
                errs.push(format!(
                    "{label}: expected {} but got {}",
                    show(s.as_bytes()),
                    show(got)
                ));
            }
        }
        Stream::Prefix(s) => {
            let s = subst(s, ids)?;
            if !got.starts_with(s.as_bytes()) {
                errs.push(format!(
                    "{label}: expected to start with {} but got {}",
                    show(s.as_bytes()),
                    show(got)
                ));
            }
        }
        Stream::Json(s) => {
            let s = subst(s, ids)?;
            let want: Value = serde_json::from_str(&s)
                .map_err(|e| format!("{label}: expected JSON is invalid: {e}"))?;
            compare_json(label, want, got, ignore, errs);
        }
    }
    Ok(())
}

/// Check one `result_json` file (a path relative to `R/repo`) written by `--out`.
fn check_result_file(
    job: &Job,
    repo: &Path,
    ids: &BTreeMap<String, String>,
    path: &str,
    want: &str,
    errs: &mut Vec<String>,
) -> Result<(), String> {
    let label = format!("result_json {path}");
    let want: Value = serde_json::from_str(&subst(want, ids)?)
        .map_err(|e| format!("{label}: expected JSON is invalid: {e}"))?;
    let ignore = job
        .spec
        .result_json_ignore
        .get(path)
        .cloned()
        .unwrap_or_default();
    let bytes = match fs::read(repo.join(path)) {
        Ok(b) => b,
        Err(e) => {
            errs.push(format!("{label}: cannot read the file: {e}"));
            return Ok(());
        }
    };
    compare_json(&label, want, &bytes, &ignore, errs);
    if job.spec.check_result_digest
        && let Ok(v) = serde_json::from_slice::<Value>(&bytes)
        && let Err(e) = json::check_digest(&label, &v)
    {
        errs.push(e);
    }
    Ok(())
}

fn network_enabled() -> bool {
    std::env::var("AGSTD_FX_NETWORK").is_ok_and(|v| v == "1")
}

fn run_job(job: &Job) -> Outcome {
    if job.spec.needs_network && !network_enabled() {
        return Outcome::Skipped;
    }
    let tmp = match tempfile::Builder::new().prefix("agstd-fx-").tempdir() {
        Ok(t) => t,
        Err(e) => return Outcome::Harness(format!("tempdir: {e}")),
    };
    let root = match tmp.path().canonicalize() {
        Ok(r) => r,
        Err(e) => return Outcome::Harness(format!("canonicalize: {e}")),
    };
    run_in(job, &root)
}

fn run_in(job: &Job, root: &Path) -> Outcome {
    let repo = root.join("repo");
    for d in [
        repo.clone(),
        root.join("tmp"),
        root.join(storage::SLOTS),
        root.join(storage::SLOTS).with_file_name("facts"),
    ] {
        if let Err(e) = fs::create_dir_all(&d) {
            return Outcome::Harness(format!("mkdir {}: {e}", d.display()));
        }
    }
    if let Err(e) =
        fs::write(root.join("home").join(".gitconfig"), b"").and(fs::write(root.join("ids"), b""))
    {
        return Outcome::Harness(format!("writing home/ids: {e}"));
    }
    if !job.setup.is_file() {
        return Outcome::Harness(format!("setup script missing: {}", job.setup.display()));
    }
    let mut setup = Command::new("bash");
    setup
        .env_clear()
        .envs(base_env(root))
        .env("FIXTURE_ROOT", root)
        .env("FIXTURE_IDS", root.join("ids"))
        .env("FIXTURE_CASE", &job.case_dir)
        .env("FIXTURE_PACK", pack())
        .arg(&job.setup)
        .current_dir(&repo)
        .stdin(Stdio::null());
    match setup.output() {
        Ok(o) if o.status.success() => {}
        Ok(o) => {
            return Outcome::SetupFailed(format!(
                "setup exited {:?}: {}",
                o.status.code(),
                String::from_utf8_lossy(&o.stderr).trim_end()
            ));
        }
        Err(e) => return Outcome::SetupFailed(format!("could not run setup: {e}")),
    }
    let ids = match read_ids(root) {
        Ok(i) => i,
        Err(e) => return Outcome::Harness(e),
    };
    if let Some(m) = &job.spec.message
        && let Err(e) = fs::write(root.join("msg"), m.as_bytes())
    {
        return Outcome::Harness(format!("writing msg: {e}"));
    }
    let trees = work_trees(root, &root.join(&job.spec.cwd));
    let before = match snapshot(root, &trees) {
        Ok(s) => s,
        Err(e) => return Outcome::Harness(format!("snapshot: {e}")),
    };
    let program: OsString = match job.spec.program.as_str() {
        "agstd" => BIN.into(),
        other => other.into(),
    };
    let mut args = Vec::new();
    for a in &job.spec.args {
        match subst(a, &ids) {
            Ok(s) => args.push(s),
            Err(e) => return Outcome::Harness(e),
        }
    }
    let mut cmd = Command::new(program);
    cmd.env_clear()
        .envs(base_env(root))
        .env("FIXTURE_ROOT", root)
        .env("FIXTURE_IDS", root.join("ids"))
        .env("FIXTURE_CASE", &job.case_dir)
        .env("FIXTURE_PACK", pack());
    cmd.env_remove("XDG_CACHE_HOME");
    for (k, v) in &job.spec.env {
        match subst(v, &ids) {
            Ok(s) => cmd.env(k, s),
            Err(e) => return Outcome::Harness(e),
        };
    }
    cmd.env_remove("GIT_AUTHOR_DATE")
        .env_remove("GIT_COMMITTER_DATE");
    cmd.args(&args)
        .current_dir(root.join(&job.spec.cwd))
        .stdin(Stdio::null());
    let out = match cmd.output() {
        Ok(o) => o,
        Err(e) => return Outcome::Harness(format!("could not run {}: {e}", job.spec.program)),
    };
    let after = match snapshot(root, &trees) {
        Ok(s) => s,
        Err(e) => return Outcome::Harness(format!("snapshot: {e}")),
    };

    let mut errs = Vec::new();
    let code = out.status.code().map(i64::from).unwrap_or(-1);
    if code != job.spec.exit {
        errs.push(format!("exit: expected {} but got {code}", job.spec.exit));
    }
    for (label, want, got) in [
        ("stdout", &job.spec.stdout, &out.stdout),
        ("stderr", &job.spec.stderr, &out.stderr),
    ] {
        let ignore: &[String] = if label == "stdout" {
            &job.spec.stdout_json_ignore
        } else {
            &[]
        };
        if let Err(e) = check_stream(label, want, got, &ids, ignore, &mut errs) {
            return Outcome::Harness(e);
        }
    }

    if job.spec.check_result_digest
        && matches!(job.spec.stdout, Stream::Json(_))
        && let Ok(v) = serde_json::from_slice::<Value>(&out.stdout)
        && let Err(e) = json::check_digest("stdout", &v)
    {
        errs.push(e);
    }
    for (path, want) in &job.spec.result_json {
        if let Err(e) = check_result_file(job, &repo, &ids, path, want, &mut errs) {
            return Outcome::Harness(e);
        }
    }

    let mut want_changes: Vec<String> = Vec::new();
    for c in &job.spec.changes {
        if c.starts_with(':') {
            want_changes.push(c.clone());
        } else {
            let abs = lexical(&repo.join(c));
            match abs.strip_prefix(root) {
                Ok(r) => want_changes.push(r.to_string_lossy().to_string()),
                Err(_) => return Outcome::Harness(format!("changes path escapes the root: {c}")),
            }
        }
    }
    want_changes.sort();
    want_changes.dedup();
    let got_changes = changed_set(&before, &after);
    if want_changes != got_changes {
        let shown = |v: &[String]| -> Vec<String> {
            v.iter()
                .map(|k| k.strip_prefix("repo/").unwrap_or(k).to_string())
                .collect()
        };
        let missing: Vec<&String> = want_changes
            .iter()
            .filter(|k| !got_changes.contains(k))
            .collect();
        let extra: Vec<&String> = got_changes
            .iter()
            .filter(|k| !want_changes.contains(k))
            .collect();
        errs.push(format!(
            "changes: expected {:?} but got {:?} (missing {:?}, unexpected {:?}; paths relative to repo, siblings as the root-relative path)",
            shown(&want_changes),
            shown(&got_changes),
            missing,
            extra
        ));
    }

    for (path, src) in &job.spec.files {
        let target = repo.join(path);
        let actual = fs::symlink_metadata(&target)
            .ok()
            .map(|_| fs::read(&target));
        if src == "@absent" {
            if actual.is_some() {
                errs.push(format!("files: {path}: expected absent but it exists"));
            }
            continue;
        }
        let src_path = match src.strip_prefix("@pack/") {
            Some(rest) => pack().join(rest),
            None => job.case_dir.join(src),
        };
        let raw = match fs::read(&src_path) {
            Ok(b) => b,
            Err(e) => return Outcome::Harness(format!("files source {src}: {e}")),
        };
        let want = match String::from_utf8(raw.clone()) {
            Ok(s) => match subst(&s, &ids) {
                Ok(s) => s.into_bytes(),
                Err(e) => return Outcome::Harness(format!("files source {src}: {e}")),
            },
            Err(_) => raw,
        };
        match actual {
            None => errs.push(format!(
                "files: {path}: expected it to exist but it is absent"
            )),
            Some(Err(e)) => errs.push(format!("files: {path}: cannot read: {e}")),
            Some(Ok(got)) if got != want => {
                errs.push(format!(
                    "files: {path}: expected {} but got {}",
                    show(&want),
                    show(&got)
                ));
            }
            Some(Ok(_)) => {}
        }
    }

    for (path, want) in &job.spec.modes {
        match fs::symlink_metadata(repo.join(path)) {
            Ok(m) => {
                let got = format!("{:o}", m.permissions().mode() & 0o777);
                if &got != want {
                    errs.push(format!("modes: {path}: expected {want} but got {got}"));
                }
            }
            Err(e) => errs.push(format!("modes: {path}: cannot stat: {e}")),
        }
    }

    if errs.is_empty() {
        Outcome::Pass
    } else {
        Outcome::Mismatch(errs)
    }
}

fn report_path() -> PathBuf {
    let base = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(MANIFEST).join("target"));
    base.join("fixture-report.txt")
}

#[test]
fn fixture_pack() {
    let jobs = discover().unwrap_or_else(|e| panic!("harness: cannot load the fixture pack: {e}"));
    let filter = std::env::var("AGSTD_FIXTURE").unwrap_or_default();
    let total_found = jobs.len();
    let jobs: Vec<Job> = jobs
        .into_iter()
        .filter(|j| j.name.contains(&filter))
        .collect();
    let cases = jobs.iter().filter(|j| j.spec.message.is_none()).count();
    let rows = jobs.len() - cases;
    assert!(
        !jobs.is_empty(),
        "AGSTD_FIXTURE={filter:?} matched none of {total_found} names"
    );

    let next = AtomicUsize::new(0);
    let results: Mutex<Vec<(usize, Outcome)>> = Mutex::new(Vec::new());
    let workers = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4)
        .min(8);
    std::thread::scope(|s| {
        for _ in 0..workers {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::SeqCst);
                    if i >= jobs.len() {
                        break;
                    }
                    let outcome = run_job(&jobs[i]);
                    results.lock().unwrap().push((i, outcome));
                }
            });
        }
    });
    let mut results = results.into_inner().unwrap();
    results.sort_by_key(|(i, _)| *i);

    let mut report = String::new();
    let (mut setup_failed, mut harness, mut mismatch, mut skipped) = (0, 0, 0, 0);
    let mut failing = Vec::new();
    for (i, outcome) in &results {
        let name = &jobs[*i].name;
        match outcome {
            Outcome::Pass => {}
            Outcome::Skipped => {
                skipped += 1;
                report.push_str(&format!("SKIPPED {name} (needs AGSTD_FX_NETWORK=1)\n"));
            }
            Outcome::SetupFailed(m) => {
                setup_failed += 1;
                failing.push(name.clone());
                report.push_str(&format!("SETUP FAILED {name}\n    {m}\n"));
            }
            Outcome::Harness(m) => {
                harness += 1;
                failing.push(name.clone());
                report.push_str(&format!("HARNESS ERROR {name}\n    {m}\n"));
            }
            Outcome::Mismatch(errs) => {
                mismatch += 1;
                failing.push(name.clone());
                report.push_str(&format!("MISMATCH {name}\n"));
                for e in errs {
                    report.push_str(&format!("    {e}\n"));
                }
            }
        }
    }
    let summary = format!(
        "{} of {} failed ({cases} cases, {rows} table rows): {setup_failed} setup failed, {harness} harness errors, {mismatch} result mismatches; {skipped} skipped",
        failing.len(),
        jobs.len()
    );
    report.push_str(&format!("\n{summary}\n"));
    let path = report_path();
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let _ = fs::write(&path, &report);
    if !failing.is_empty() {
        let names: Vec<&str> = failing.iter().map(String::as_str).collect();
        panic!(
            "{summary}\nreport: {}\nfailing:\n  {}",
            path.display(),
            names.join("\n  ")
        );
    }
}
