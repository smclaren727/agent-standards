//! A private, reproducible Git view and a persistent work tree per checkout.
use super::{process, sweep};
use crate::{Result, View, git};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    env,
    ffi::OsStr,
    fs::{self, File},
    io,
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
    process::Command,
};
use tempfile::TempDir;

fn mismatch(root: &Path, detail: &str) -> String {
    one_line(&format!(
        "slot does not match the candidate: {}: {detail}",
        root.display()
    ))
}

fn one_line(text: &str) -> String {
    text.chars()
        .map(|c| {
            if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}' | '\u{fffd}') {
                ' '
            } else {
                c
            }
        })
        .collect()
}

fn git_detail(bytes: &[u8]) -> String {
    let stderr = String::from_utf8_lossy(bytes);
    let mut detail = one_line(&stderr.trim().lines().collect::<Vec<_>>().join("; "));
    if detail.len() > 500 {
        detail.truncate(detail.floor_char_boundary(500 - '…'.len_utf8()));
        detail.push('…');
    }
    detail
}

pub struct Tree {
    pub root: PathBuf,
    pub entries: BTreeMap<Vec<u8>, (String, String)>,
    pub list: Vec<u8>,
    pub index: PathBuf,
    id: Vec<u8>,
    snapshot: TempDir,
    _snapshot_lock: Option<File>,
    _lock: File,
}

pub(crate) fn key(repo: &Path) -> String {
    format!("{:x}", Sha256::digest(repo.as_os_str().as_bytes()))[..16].to_owned()
}

pub(crate) fn cache() -> Result<PathBuf> {
    let home = || {
        env::var_os("HOME")
            .map(PathBuf::from)
            .ok_or("HOME is not set")
    };
    if cfg!(target_os = "macos") {
        return Ok(home()?.join("Library/Caches"));
    }
    if let Some(dir) = env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
    {
        return Ok(dir);
    }
    Ok(home()?.join(".cache"))
}

fn parent_path(name: &str) -> Result<PathBuf> {
    git::path(&["rev-parse", "--path-format=absolute", "--git-path", name])
}

fn alternate(path: &Path) -> Vec<u8> {
    let mut line = vec![b'"'];
    for &byte in path.as_os_str().as_bytes() {
        match byte {
            b'\n' => line.extend(b"\\n"),
            b'\\' | b'"' => line.extend([b'\\', byte]),
            _ => line.push(byte),
        }
    }
    line.extend(b"\"\n");
    line
}

fn private_git(root: &Path) -> Command {
    let mut cmd = git::command();
    cmd.current_dir(root).args([
        "-c",
        "core.hooksPath=/dev/null",
        "-c",
        "core.fsmonitor=false",
    ]);
    for (key, _) in env::vars_os() {
        if key.as_bytes().starts_with(b"GIT_") && key != "GIT_NO_REPLACE_OBJECTS" {
            cmd.env_remove(key);
        }
    }
    cmd.env("GIT_NO_LAZY_FETCH", "1");
    cmd
}

fn run(root: &Path, args: &[&str]) -> Result<Vec<u8>> {
    let out = private_git(root).args(args).output().map_err(err)?;
    if !out.status.success() {
        let detail = git_detail(&out.stderr);
        return Err(if detail.is_empty() {
            out.status.to_string()
        } else {
            detail
        });
    }
    Ok(out.stdout)
}

fn err(e: io::Error) -> String {
    e.to_string()
}

impl Tree {
    pub fn capture(repo: &Path, commit: Option<&str>) -> Result<Self> {
        let slots = cache()?.join("agstd/slots");
        fs::create_dir_all(&slots).map_err(err)?;
        let root = slots.join(key(repo));
        let lock = sweep::take(&root.with_extension("lock")).map_err(err)?;
        sweep::record(&lock, repo).map_err(err)?;

        let snapshot = tempfile::tempdir_in(slots).map_err(err)?;
        let dir = snapshot.path();
        let snapshot_lock = match File::open(dir) {
            Ok(file) => match file.try_lock() {
                Ok(()) => Some(file),
                Err(e @ fs::TryLockError::WouldBlock) => return Err(e.to_string()),
                Err(fs::TryLockError::Error(_)) => None,
            },
            Err(_) => None,
        };
        let run = |args: &[&str]| run(dir, args).map_err(|e| mismatch(&root, &e));
        let index = dir.join("candidate");
        if commit.is_none() {
            match fs::copy(parent_path("index")?, &index) {
                Ok(_) => {}
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                Err(e) => return Err(err(e)),
            }
        }
        let format = git::git(&["rev-parse", "--show-object-format"])?;
        run(&[
            "init",
            "-q",
            "--template=",
            &format!("--object-format={format}"),
        ])?;
        run(&["config", "--local", "core.useReplaceRefs", "false"])?;
        let db = dir.join(".git");
        fs::write(
            db.join("objects/info/alternates"),
            alternate(&parent_path("objects")?),
        )
        .map_err(err)?;
        if let Some(name) = commit {
            let id = git::resolve(name)?;
            fs::write(db.join("HEAD"), format!("{id}\n")).map_err(err)?;
            run(&["read-tree", &id])?;
            fs::copy(db.join("index"), &index).map_err(err)?;
        } else {
            fs::copy(parent_path("HEAD")?, db.join("HEAD")).map_err(err)?;
            if index.exists() {
                fs::copy(&index, db.join("index")).map_err(err)?;
            }
        }
        let list = run(&["ls-files", "--stage", "-z"])?;
        View::parse(repo, &list, false)?;
        let id = run(&["write-tree"])?;

        fs::remove_file(db.join("index")).map_err(err)?;
        let tree = std::str::from_utf8(&id)
            .map_err(|e| mismatch(&root, &e.to_string()))?
            .trim_end();
        run(&["read-tree", tree])?;
        let refs = git::bytes(&["for-each-ref", "--format=%(objectname) %(refname)"])?;
        let packed: Vec<u8> = refs
            .split_inclusive(|&b| b == b'\n')
            .filter(|row| {
                !row.splitn(2, |&b| b == b' ')
                    .nth(1)
                    .is_some_and(|name| name.starts_with(b"refs/replace/"))
            })
            .flatten()
            .copied()
            .collect();
        fs::write(db.join("packed-refs"), packed).map_err(err)?;
        let shallow = parent_path("shallow")?;
        if shallow.exists() {
            fs::copy(shallow, db.join("shallow")).map_err(err)?;
        }
        let mut entries = BTreeMap::new();
        let invalid = || mismatch(&root, "invalid ls-files entry");
        for row in list.split(|&b| b == 0).filter(|r| !r.is_empty()) {
            let tab = row.iter().position(|&b| b == b'\t').ok_or_else(invalid)?;
            let mut fields = std::str::from_utf8(&row[..tab])
                .map_err(|_| invalid())?
                .split_whitespace();
            let mode = fields.next().ok_or_else(invalid)?;
            let oid = fields.next().ok_or_else(invalid)?;
            entries.insert(row[tab + 1..].to_vec(), (mode.to_owned(), oid.to_owned()));
        }
        Ok(Self {
            root,
            entries,
            list,
            index,
            id,
            snapshot,
            _snapshot_lock: snapshot_lock,
            _lock: lock,
        })
    }

    pub fn sync(&self, keep: &[PathBuf]) -> Result<()> {
        for (name, (mode, _)) in &self.entries {
            if mode == "160000" {
                return Err(format!(
                    "candidate holds a submodule at {}",
                    String::from_utf8_lossy(name)
                ));
            }
        }
        let mut normalized = Vec::new();
        for dir in keep {
            let path = dir
                .components()
                .filter(|part| *part != std::path::Component::CurDir)
                .collect::<PathBuf>();
            if self.entries.keys().any(|key| {
                let file = Path::new(OsStr::from_bytes(key));
                file.starts_with(&path) || path.starts_with(file)
            }) {
                return Err(format!("{} is tracked in the candidate", dir.display()));
            }
            if path.as_os_str().is_empty() || path.starts_with(".git") {
                return Err(mismatch(
                    &self.root,
                    &format!("invalid kept path {}", dir.display()),
                ));
            }
            normalized.push(path);
        }
        self.restore(&normalized)
            .map_err(|e| mismatch(&self.root, &e))
    }

    fn restore(&self, keep: &[PathBuf]) -> Result<()> {
        fs::create_dir_all(&self.root).map_err(err)?;
        self.clean(Path::new(""), keep).map_err(err)?;
        copy_dir(&self.snapshot.path().join(".git"), &self.root.join(".git")).map_err(err)?;

        private_git(&self.root)
            .args(["update-index", "--refresh"])
            .output()
            .map_err(err)?;
        run(&self.root, &["checkout-index", "-a", "-f", "-u"])?;
        let diff = run(&self.root, &["diff-files", "--name-only", "-z"])?;
        let count = diff.iter().filter(|&&byte| byte == 0).count();
        if count > 0 {
            return Err(format!("{count} paths differ"));
        }
        let actual = run(&self.root, &["write-tree"])?;
        if actual != self.id {
            return Err(format!(
                "tree {} is not {}",
                String::from_utf8_lossy(&actual).trim(),
                String::from_utf8_lossy(&self.id).trim()
            ));
        }
        Ok(())
    }

    fn clean(&self, relative: &Path, keep: &[PathBuf]) -> io::Result<()> {
        for item in fs::read_dir(self.root.join(relative))? {
            let item = item?;
            let path = relative.join(item.file_name());
            let tracked = self.entries.contains_key(path.as_os_str().as_bytes());
            if item.file_type()?.is_dir() {
                if path == Path::new(".git") || tracked {
                    fs::remove_dir_all(item.path())?;
                } else if !keep.contains(&path) {
                    self.clean(&path, keep)?;
                    if fs::read_dir(item.path())?.next().is_none() {
                        fs::remove_dir(item.path())?;
                    }
                }
            } else if !tracked {
                fs::remove_file(item.path())?;
            }
        }
        Ok(())
    }
}

fn copy_dir(src: &Path, dest: &Path) -> io::Result<()> {
    fs::create_dir(dest)?;
    for item in fs::read_dir(src)? {
        let item = item?;
        let target = dest.join(item.file_name());
        if item.file_type()?.is_dir() {
            copy_dir(&item.path(), &target)?;
        } else {
            fs::copy(item.path(), target)?;
        }
    }
    Ok(())
}

impl Drop for Tree {
    fn drop(&mut self) {
        if !process::interrupted() {
            sweep::sweep(&self.root);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mismatch_is_one_line() {
        let path = Path::new(OsStr::from_bytes(b"a\r\n\xffb"));
        assert_eq!(
            mismatch(path, "x\0\x1b\t\u{7f}\u{2028}y"),
            "slot does not match the candidate: a   b: x     y"
        );
        assert_eq!(git_detail(b"a\xff\rb\nc"), "a  b; c");
    }

    #[test]
    fn git_detail_respects_utf8_and_byte_limit() {
        let exact = "é".repeat(250);
        assert_eq!(git_detail(exact.as_bytes()), exact);
        assert_eq!(
            git_detail(format!("{exact}x").as_bytes()),
            format!("{}…", "é".repeat(248))
        );
    }
}
