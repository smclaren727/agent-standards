use crate::{Config, PIN, RULES, Result, VERSION, View, git};
use std::{
    env, fs,
    io::{self, Write},
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
};

macro_rules! starter{($($p:literal),*)=>{[$(($p,include_bytes!(concat!("../tests/fixtures/starter/tree/",$p)) as &[u8])),*]}}
pub const STARTER: [(&str, &[u8]); 9] = starter!(
    ".agstd-version",
    "agstd.toml",
    "AGENTS.md",
    "docs/agstd.md",
    "BACKLOG.md",
    "ROADMAP.md",
    "GLOSSARY.md",
    ".githooks/pre-commit",
    ".githooks/commit-msg"
);

fn executable(path: &Path) -> bool {
    path.metadata()
        .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o100 != 0)
}
fn activation(root: &Path) -> Result<bool> {
    if git::path(&["rev-parse", "--absolute-git-dir"])?
        != git::path(&["rev-parse", "--path-format=absolute", "--git-common-dir"])?
    {
        return Err(
            "linked worktree: core.hooksPath is shared with the main checkout; use --no-activate"
                .into(),
        );
    }
    let settings = git::bytes(&["config", "--show-scope", "--null", "--list"])?;
    let settings = String::from_utf8_lossy(&settings);
    let mut active = false;
    let mut fields = settings.split_terminator('\0');
    while let (Some(scope), Some(pair)) = (fields.next(), fields.next()) {
        let (key, value) = pair.split_once('\n').unwrap_or((pair, ""));
        if key.eq_ignore_ascii_case("core.hooksPath") {
            if value != ".githooks" {
                return Err(format!(
                    "core.hooksPath is set to '{value}' ({scope}); use --no-activate"
                ));
            }
            active = true;
        }
    }
    if active {
        return Ok(false);
    }
    let hooks = git::path(&["rev-parse", "--path-format=absolute", "--git-path", "hooks"])?;
    if hooks.exists() {
        let mut files = fs::read_dir(&hooks)
            .map_err(|e| e.to_string())?
            .collect::<io::Result<Vec<_>>>()
            .map_err(|e| e.to_string())?;
        files.sort_by_key(|f| f.file_name());
        for file in files {
            let p = file.path();
            if !p.to_string_lossy().ends_with(".sample") && executable(&p) {
                return Err(format!(
                    "active hook {} would be disabled; use --no-activate",
                    p.strip_prefix(root).unwrap_or(&p).display()
                ));
            }
        }
    }
    Ok(true)
}
pub fn init(root: &Path, activate: bool) -> Result<i32> {
    let missing: Vec<_> = STARTER
        .iter()
        .map(|x| x.0)
        .filter(|p| root.join(p).symlink_metadata().is_err())
        .collect();
    if !missing.is_empty() && missing.len() != 9 {
        return Err(format!(
            "{} of 9 agstd files present; missing: {}",
            9 - missing.len(),
            missing.join(", ")
        ));
    }
    if missing.is_empty() {
        for (p, _) in &STARTER[7..] {
            if !executable(&root.join(p)) {
                return Err(format!("{p} is not executable"));
            }
        }
    }
    let activate = activate && activation(root)?;
    let mut tx = Transaction::with_failure_point();
    if missing.is_empty() {
        tx.lines
            .push("all nine files present; none rewritten".into())
    } else {
        for (p, data) in STARTER {
            tx.write(root, p, data, true)?;
        }
    }
    if activate {
        let config =
            git::path(&["rev-parse", "--path-format=absolute", "--git-common-dir"])?.join("config");
        let config = config_target(config).map_err(|e| e.to_string())?;
        let undo = match fs::metadata(&config) {
            Ok(meta) => Undo::Replaced(
                config.canonicalize().map_err(|e| e.to_string())?,
                fs::read(&config).map_err(|e| e.to_string())?,
                meta.permissions().mode(),
            ),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Undo::Created(config),
            Err(e) => return Err(e.to_string()),
        };
        git::git(&["config", "--local", "core.hooksPath", ".githooks"])?;
        tx.undo.push(undo);
        tx.record("activated core.hooksPath = .githooks".into())?;
    }
    tx.finish()
}
fn config_target(mut path: PathBuf) -> io::Result<PathBuf> {
    for _ in 0..40 {
        match path.symlink_metadata() {
            Ok(meta) if meta.is_symlink() => {
                path = path.parent().unwrap().join(fs::read_link(&path)?);
            }
            Ok(_) => return Ok(path),
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(path),
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::other("too many config symlinks"))
}
pub fn upgrade(view: View, sync: bool) -> Result<i32> {
    let root = view.root;
    let old = view.pin(sync).map_err(|s| {
        if s.contains(" pins ") {
            format!("{s}; run agstd upgrade")
        } else {
            s
        }
    })?;
    let cfg = Config::read(&view)?;
    let mut tx = Transaction::with_failure_point();
    if !sync {
        tx.lines.push(if old == VERSION {
            format!("pin already {VERSION}")
        } else {
            let verb = if old.starts_with("v0.0.") {
                "upgraded"
            } else {
                "downgraded"
            };
            format!("{verb} {old} -> {VERSION}")
        });
    }
    tx.write(root, RULES, cfg.rules().as_bytes(), false)?;
    if !sync {
        tx.write(root, PIN, format!("{VERSION}\n").as_bytes(), false)?;
    }
    if tx.count == 0 {
        tx.lines.push("nothing to write".into())
    }
    tx.finish()
}
fn atomic(path: &Path, data: &[u8], mode: u32, new: bool) -> io::Result<()> {
    let mut temp = tempfile::NamedTempFile::new_in(path.parent().unwrap())?;
    temp.write_all(data)?;
    temp.as_file()
        .set_permissions(fs::Permissions::from_mode(mode))?;
    if new {
        temp.persist_noclobber(path)?;
    } else {
        temp.persist(path)?;
    }
    Ok(())
}
enum Undo {
    Dir(PathBuf),
    Created(PathBuf),
    Replaced(PathBuf, Vec<u8>, u32),
}
#[derive(Default)]
struct Transaction {
    undo: Vec<Undo>,
    lines: Vec<String>,
    count: usize,
    fail_after: Option<usize>,
}
impl Transaction {
    fn with_failure_point() -> Self {
        Self {
            fail_after: env::var("AGSTD_TEST_FAIL_AFTER_WRITE")
                .ok()
                .and_then(|s| s.parse().ok()),
            undo: vec![],
            lines: vec![],
            count: 0,
        }
    }

    fn record(&mut self, line: String) -> Result<()> {
        self.count += 1;
        self.lines.push(line);
        if self.fail_after == Some(self.count) {
            return Err(format!(
                "forced failure after write {}; rolled back",
                self.count
            ));
        }
        Ok(())
    }
    fn write(&mut self, root: &Path, p: &str, data: &[u8], init: bool) -> Result<()> {
        let path = root.join(p);
        let mut dir = root.to_owned();
        for part in Path::new(p).parent().unwrap().components() {
            dir.push(part);
            if dir.is_symlink() {
                return Err(format!("{p} is a symlink"));
            }
            if !dir.exists() {
                fs::create_dir(&dir).map_err(|e| e.to_string())?;
                self.undo.push(Undo::Dir(dir.clone()))
            }
        }
        if path.is_symlink() {
            return Err(format!("{p} is a symlink"));
        }
        let mut mode = if p.starts_with(".githooks/") {
            0o755
        } else {
            0o644
        };
        let undo = if !init && path.exists() {
            let old = fs::read(&path).map_err(|e| e.to_string())?;
            if old == data {
                return Ok(());
            }
            mode = path
                .metadata()
                .map_err(|e| e.to_string())?
                .permissions()
                .mode();
            Undo::Replaced(path.clone(), old, mode)
        } else {
            Undo::Created(path.clone())
        };
        atomic(&path, data, mode, init).map_err(|e| e.to_string())?;
        self.undo.push(undo);
        self.record(format!("wrote {p}"))
    }
    fn finish(mut self) -> Result<i32> {
        self.undo.clear();
        for line in &self.lines {
            println!("{line}")
        }
        Ok(0)
    }
}
impl Drop for Transaction {
    fn drop(&mut self) {
        for undo in self.undo.drain(..).rev() {
            match undo {
                Undo::Dir(path) => {
                    let _ = fs::remove_dir(path);
                }
                Undo::Created(path) => {
                    let _ = fs::remove_file(path);
                }
                Undo::Replaced(path, data, mode) => {
                    let _ = atomic(&path, &data, mode, false);
                }
            }
        }
    }
}
pub fn month(root: &Path, p: &str, data: &[u8]) -> Result<i32> {
    let mut tx = Transaction::default();
    tx.write(root, p, data, false)?;
    if tx.count == 0 {
        tx.lines.push(format!("unchanged {p}"))
    }
    tx.finish()
}
