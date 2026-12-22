use crate::{PIN, Result, VERSION, pattern};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    ffi::{OsStr, OsString},
    fs,
    io::{self, BufRead, BufReader, Read, Write},
    os::unix::ffi::{OsStrExt, OsStringExt},
    os::unix::fs::PermissionsExt,
    path::Path,
    process::{Child, ChildStdout, Command, Stdio},
};

pub fn command() -> Command {
    let mut cmd = Command::new("git");
    cmd.env("GIT_NO_REPLACE_OBJECTS", "1")
        .env_remove("GIT_LITERAL_PATHSPECS")
        .env_remove("GIT_GLOB_PATHSPECS")
        .env_remove("GIT_NOGLOB_PATHSPECS")
        .env_remove("GIT_ICASE_PATHSPECS");
    cmd
}

pub fn bytes(args: &[&str]) -> Result<Vec<u8>> {
    let out = command()
        .arg("--no-optional-locks")
        .env("GIT_NO_LAZY_FETCH", "1")
        .args(args)
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(format!("git {} failed", args[0]));
    }
    Ok(out.stdout)
}
pub fn git(args: &[&str]) -> Result<String> {
    let mut text = String::from_utf8(bytes(args)?).map_err(|_| "invalid UTF-8 in Git output")?;
    if text.ends_with('\n') {
        text.pop();
    }
    Ok(text)
}
pub fn path(args: &[&str]) -> Result<std::path::PathBuf> {
    let mut data = bytes(args)?;
    if data.last() == Some(&b'\n') {
        data.pop();
    }
    Ok(OsString::from_vec(data).into())
}
pub fn resolve(name: &str) -> Result<String> {
    git(&[
        "rev-parse",
        "--verify",
        "--end-of-options",
        &format!("{name}^{{commit}}"),
    ])
}

#[cfg(target_os = "linux")]
pub(crate) static OWNED_CHILDREN: std::sync::Mutex<BTreeSet<nix::unistd::Pid>> =
    std::sync::Mutex::new(BTreeSet::new());

struct Batch(Child, BufReader<ChildStdout>);
impl Batch {
    fn start() -> io::Result<Self> {
        let mut child = command()
            .args(["--no-optional-locks", "cat-file", "--batch"])
            .env("GIT_NO_LAZY_FETCH", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        #[cfg(target_os = "linux")]
        OWNED_CHILDREN
            .lock()
            .unwrap()
            .insert(nix::unistd::Pid::from_raw(child.id() as i32));
        let out = BufReader::new(child.stdout.take().unwrap());
        Ok(Self(child, out))
    }
    fn read(&mut self, id: &str) -> io::Result<Vec<u8>> {
        let input = self.0.stdin.as_mut().unwrap();
        writeln!(input, "{id}")?;
        input.flush()?;
        let out = &mut self.1;
        let mut header = String::new();
        out.read_line(&mut header)?;
        let invalid = io::ErrorKind::InvalidData;
        let size = header
            .strip_prefix(id)
            .and_then(|s| s.strip_prefix(" blob "))
            .and_then(|s| s.strip_suffix('\n'))
            .filter(|s| s.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|s| s.parse::<usize>().ok())
            .ok_or(invalid)?;
        let mut data = Vec::new();
        out.by_ref().take(size as u64).read_to_end(&mut data)?;
        let mut end = [0];
        out.read_exact(&mut end)?;
        if data.len() != size || end[0] != b'\n' {
            return Err(invalid.into());
        }
        Ok(data)
    }
}
impl Drop for Batch {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
        #[cfg(target_os = "linux")]
        OWNED_CHILDREN
            .lock()
            .unwrap()
            .remove(&nix::unistd::Pid::from_raw(self.0.id() as i32));
    }
}

#[derive(Default)]
pub struct Entry {
    pub link: bool,
    pub executable: bool,
    pub(crate) oid: Option<String>,
}
pub struct View<'a> {
    pub root: &'a Path,
    pub files: BTreeMap<OsString, Entry>,
    pub(crate) staged: bool,
    index: bool,
    disk: bool,
    batch: RefCell<Option<Batch>>,
}
impl<'a> View<'a> {
    pub fn with_disk_reads(mut self) -> Self {
        self.disk = true;
        self
    }
    pub fn index(root: &'a Path, work: bool) -> Result<Self> {
        let list = bytes(&["ls-files", "--full-name", "--stage", "-z", "--", ":/"])?;
        Self::parse(root, &list, work)
    }
    pub fn tree(root: &'a Path, id: &str) -> Result<Self> {
        let mut view = Self::parse(root, &bytes(&["ls-tree", "-rz", "--full-tree", id])?, false)?;
        view.staged = false;
        view.index = false;
        Ok(view)
    }
    pub(crate) fn parse(root: &'a Path, list: &[u8], work: bool) -> Result<Self> {
        let mut files = BTreeMap::new();
        let mut conflicts = BTreeSet::new();
        for row in list.split(|&b| b == 0).filter(|r| !r.is_empty()) {
            let tab = row
                .iter()
                .position(|&b| b == b'\t')
                .ok_or("invalid Git entry")?;
            let info = std::str::from_utf8(&row[..tab]).map_err(|_| "invalid Git entry")?;
            let path = OsStr::from_bytes(&row[tab + 1..]);
            let fields: Vec<_> = info.split_whitespace().collect();
            let [mode, middle, last] = fields[..] else {
                return Err("invalid Git mode".into());
            };
            if matches!(last, "1" | "2" | "3") {
                conflicts.insert(path);
                continue;
            }
            if mode == "160000" {
                continue;
            }
            let entry = Entry {
                link: mode == "120000",
                executable: mode == "100755",
                oid: Some(if middle == "blob" { last } else { middle }.into()),
            };
            files.insert(path.to_owned(), entry);
        }
        if !conflicts.is_empty() {
            return Err(format!(
                "unmerged index entries: {}",
                conflicts
                    .into_iter()
                    .map(OsStr::to_string_lossy)
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        if work {
            let mut tracked = BTreeMap::new();
            for path in files.into_keys() {
                if let Some(entry) = disk_entry(root, &path)? {
                    tracked.insert(path, entry);
                }
            }
            files = tracked;
        }
        Ok(Self {
            root,
            files,
            staged: !work,
            index: true,
            disk: false,
            batch: RefCell::new(None),
        })
    }
    pub fn missing(&self, path: &OsStr, fallback: &str) -> String {
        if self.index && !self.disk && exact_file(self.root, path) {
            format!("not tracked; run git add :/{}", path.to_string_lossy())
        } else {
            fallback.into()
        }
    }
    pub fn exists(&self, path: &str) -> bool {
        if self.disk {
            self.root.join(path).exists()
        } else {
            self.files.contains_key(OsStr::new(path))
        }
    }
    pub fn source_exists(&self, path: &str) -> bool {
        let mut name = std::path::PathBuf::new();
        for part in path.split('/') {
            match part {
                "" | "." => continue,
                ".." => return false,
                _ => name.push(part),
            }
        }
        if name.as_os_str().is_empty() {
            return self.disk || !self.files.is_empty();
        }
        let directory = path.ends_with('/') || path.ends_with("/.");
        if self.disk {
            return disk_metadata(self.root, name.as_os_str())
                .is_ok_and(|meta| meta.is_some_and(|m| !directory || m.is_dir()));
        }
        if self.files.contains_key(name.as_os_str()) {
            return !directory;
        }
        let mut prefix = name.into_os_string();
        prefix.push("/");
        self.files
            .range(prefix.clone()..)
            .next()
            .is_some_and(|(key, _)| key.as_bytes().starts_with(prefix.as_bytes()))
    }
    pub fn read(&self, path: &str) -> Result<Vec<u8>> {
        self.read_path(OsStr::new(path))
    }
    pub fn read_path(&self, path: &OsStr) -> Result<Vec<u8>> {
        let display = path.to_string_lossy();
        let local;
        let entry = if self.disk {
            local = disk_entry(self.root, path)?;
            local.as_ref()
        } else {
            self.files.get(path)
        }
        .ok_or_else(|| format!("{display} is {}", self.missing(path, "missing")))?;
        if entry.link {
            return Err(format!("{display} is a symlink"));
        }
        if let Some(id) = &entry.oid {
            let mut process = match self.batch.take() {
                Some(process) => process,
                None => Batch::start().map_err(|_| "git cat-file failed")?,
            };
            let data = process.read(id).map_err(|_| "git cat-file failed")?;
            self.batch.replace(Some(process));
            Ok(data)
        } else {
            fs::read(self.root.join(path)).map_err(|_| format!("cannot read {display}"))
        }
    }
    pub fn pin(&self, enforce: bool) -> Result<String> {
        let data = self.read(PIN)?;
        let s = String::from_utf8_lossy(&data);
        if !pattern!(r"^v(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\n$").is_match(&s) {
            return Err(format!("{PIN} is malformed"));
        }
        let tag = s.trim_end();
        if enforce && tag != VERSION {
            return Err(format!("{PIN} pins {tag} but this is agstd {VERSION}"));
        }
        Ok(tag.into())
    }
}
fn exact_file(root: &Path, path: &OsStr) -> bool {
    if !matches!(disk_entry(root, path), Ok(Some(_))) {
        return false;
    }
    let mut parent = root.to_owned();
    for name in Path::new(path) {
        if !fs::read_dir(&parent).is_ok_and(|mut entries| {
            entries.any(|entry| entry.is_ok_and(|e| e.file_name() == name))
        }) {
            return false;
        }
        parent.push(name);
    }
    true
}
fn disk_entry(root: &Path, path: &OsStr) -> Result<Option<Entry>> {
    Ok(disk_metadata(root, path)?
        .filter(|m| m.is_file() || m.is_symlink())
        .map(|m| Entry {
            link: m.is_symlink(),
            executable: m.is_file() && m.permissions().mode() & 0o100 != 0,
            oid: None,
        }))
}
fn disk_metadata(root: &Path, path: &OsStr) -> Result<Option<fs::Metadata>> {
    let mut full = root.to_owned();
    let mut parts = Path::new(path).components().peekable();
    while let Some(part) = parts.next() {
        full.push(part);
        let m = match full.symlink_metadata() {
            Ok(m) => m,
            Err(e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
                ) =>
            {
                return Ok(None);
            }
            Err(_) => return Err(format!("cannot inspect {}", path.to_string_lossy())),
        };
        if parts.peek().is_none() {
            return Ok(Some(m));
        }
        if !m.is_dir() {
            return Ok(None);
        }
    }
    Ok(None)
}

pub struct Change {
    pub path: OsString,
    pub old: Option<OsString>,
    pub kind: &'static str,
    pub counts: Option<(u64, u64)>,
    pub identical: bool,
}
pub fn diff(base: Option<&str>, id: &str, specs: bool) -> Result<Vec<Change>> {
    diff_paths(base, id, specs, "-M")
}

pub fn lane_changes(base: Option<&str>, id: &str) -> Result<Vec<Change>> {
    diff_paths(base, id, false, "--no-renames")
}

fn diff_paths(base: Option<&str>, id: &str, specs: bool, renames: &str) -> Result<Vec<Change>> {
    let empty;
    let before = match base {
        Some(id) => id,
        None => {
            empty = git(&["hash-object", "-t", "tree", "--stdin"])?;
            &empty
        }
    };
    let counts = !specs && renames == "-M";
    let mut args = vec![
        "diff-tree",
        "--no-commit-id",
        "-r",
        "-z",
        "--raw",
        "--no-abbrev",
        renames,
    ];
    if counts {
        args.push("--numstat");
    }
    args.extend([before, id, "--"]);
    if specs {
        args.push(":(top)docs/specs/");
    }
    let data = bytes(&args)?;
    let mut fields = data.split(|&b| b == 0).filter(|p| !p.is_empty()).peekable();
    let mut changes = Vec::new();
    while let Some(raw) = fields.next_if(|p| p.starts_with(b":")) {
        let meta = std::str::from_utf8(raw)
            .map_err(|_| "invalid diff")?
            .split_whitespace()
            .collect::<Vec<_>>();
        let [_, _, old_id, new_id, status] = meta[..] else {
            return Err("invalid diff".into());
        };
        let kind = match status.as_bytes()[0] {
            b'A' => "added",
            b'D' => "deleted",
            b'R' => "renamed",
            _ => "modified",
        };
        let mut path = || {
            fields
                .next()
                .map(|p| OsStr::from_bytes(p).to_owned())
                .ok_or("invalid diff")
        };
        let old = if kind == "renamed" {
            Some(path()?)
        } else {
            None
        };
        changes.push(Change {
            path: path()?,
            old,
            kind,
            counts: None,
            identical: old_id == new_id,
        });
    }
    if counts {
        for change in &mut changes {
            let mut stat = fields
                .next()
                .ok_or("missing numstat")?
                .splitn(3, |&b| b == b'\t');
            let mut count = || {
                let value = stat.next().ok_or("invalid numstat")?;
                if value == b"-" {
                    Ok(None)
                } else {
                    std::str::from_utf8(value)
                        .ok()
                        .and_then(|n| n.parse().ok())
                        .map(Some)
                        .ok_or("invalid numstat")
                }
            };
            change.counts = count()?.zip(count()?);
            let mut path = stat.next();
            if let Some(old) = &change.old {
                if path != Some(&[][..]) || fields.next() != Some(old.as_bytes()) {
                    return Err("invalid rename counts".into());
                }
                path = fields.next();
            }
            if path != Some(change.path.as_bytes()) {
                return Err("invalid diff counts".into());
            }
        }
    }
    changes.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(changes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch_drop_stops_a_writer_with_unread_output() {
        let mut child = Command::new("yes").stdout(Stdio::piped()).spawn().unwrap();
        let mut out = BufReader::new(child.stdout.take().unwrap());
        out.read_exact(&mut [0]).unwrap();
        let batch = Batch(child, out);
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            drop(batch);
            let _ = tx.send(());
        });
        rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
    }

    #[test]
    fn index_reads_exact_bytes_and_recovers_after_missing_blob() {
        const CHILD: &str = "AGSTD_INDEX_READS_CHILD";
        if std::env::var_os(CHILD).is_none() {
            let repo = tempfile::tempdir().unwrap();
            let out = Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "git::tests::index_reads_exact_bytes_and_recovers_after_missing_blob",
                ])
                .current_dir(repo.path())
                .env(CHILD, repo.path())
                .env_remove("GIT_DIR")
                .env_remove("GIT_WORK_TREE")
                .env_remove("GIT_INDEX_FILE")
                .output()
                .unwrap();
            let log = String::from_utf8_lossy(&out.stdout) + String::from_utf8_lossy(&out.stderr);
            assert!(out.status.success(), "{log}");
            return;
        }

        let root = std::env::current_dir().unwrap();
        assert_eq!(
            root,
            Path::new(&std::env::var_os(CHILD).unwrap())
                .canonicalize()
                .unwrap()
        );
        let mut cases = vec![
            ("empty".to_owned(), Vec::new()),
            ("unterminated".to_owned(), b"no final newline".to_vec()),
            ("binary".to_owned(), b"one\n\0two\n\xff".to_vec()),
        ];
        for i in 0..50 {
            cases.push((format!("file-{i}"), format!("value {i}\n").into_bytes()));
        }
        for (name, bytes) in &cases {
            fs::write(root.join(name), bytes).unwrap();
        }
        for args in [["init", "-q"], ["add", "."]] {
            let status = command().args(args).status().unwrap();
            assert!(status.success());
        }

        let mut view = View::index(&root, false).unwrap();
        for i in 0..2 * cases.len() {
            let (name, expected) = &cases[(i * 17) % cases.len()];
            let actual = view.read_path(OsStr::new(name)).unwrap();
            assert_eq!(&actual, expected, "{name}");
        }

        let missing = OsStr::new("empty");
        let entry = view.files.get_mut(missing).unwrap();
        entry.oid = Some("1".repeat(entry.oid.as_ref().unwrap().len()));
        let error = view.read_path(missing).unwrap_err();
        assert_eq!(error, "git cat-file failed");
        let bytes = view.read_path(OsStr::new("binary")).unwrap();
        assert_eq!(bytes, b"one\n\0two\n\xff");
    }
}
