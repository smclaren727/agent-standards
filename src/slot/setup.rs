use super::{process, tree::Tree};
use crate::{Config, Result, config::Setup};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashMap},
    env,
    ffi::OsStr,
    fs, io,
    os::unix::{ffi::OsStrExt, fs::MetadataExt},
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime},
};

pub fn prepare(
    tree: &Tree,
    config: &Config,
    needs: &[String],
    keep: &[PathBuf],
    done: &mut HashMap<String, Result<()>>,
) -> Result<BTreeMap<String, String>> {
    let mut check_env = BTreeMap::new();
    for name in needs {
        let setup = &config.setups[name];
        let vars = setup
            .env
            .iter()
            .map(|(key, value)| {
                (
                    key.clone(),
                    value.replace("{slot}", &tree.root.to_string_lossy()),
                )
            })
            .collect();
        done.entry(name.clone())
            .or_insert_with(|| ensure(tree, config, setup, &vars, keep))
            .clone()?;
        check_env.extend(vars);
    }
    Ok(check_env)
}

fn ensure(
    tree: &Tree,
    config: &Config,
    setup: &Setup,
    vars: &BTreeMap<String, String>,
    keep: &[PathBuf],
) -> Result<()> {
    let name = &setup.name;
    let id = identity(tree, config, setup)?;
    let stamps = tree.root.with_extension("stamps");
    let stamp = stamps.join(name);
    let outputs: Vec<PathBuf> = setup
        .outputs
        .iter()
        .map(|p| tree.root.join(p).components().collect())
        .collect();
    let caches: Vec<_> = config.paths["cache_dirs"]
        .iter()
        .map(|p| tree.root.join(p))
        .collect();
    let failure = || format!("setup '{name}' failed");
    let reason = match fs::read_to_string(&stamp) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => "first run",
        Err(_) => return Err(failure()),
        Ok(old) if old.lines().next() != Some(&id) => "identity changed",
        Ok(old) => {
            let time = stamp
                .metadata()
                .and_then(|m| m.modified())
                .map_err(|_| failure())?;
            if let Some(expected) = old.lines().nth(1)
                && let Ok((digest, newest)) = output_list(&outputs, &caches)
                && digest == expected
                && newest <= time
            {
                return Ok(());
            }
            "outputs changed"
        }
    };

    eprintln!("setup {name}: ran ({reason})");
    if let Err(e) = fs::remove_file(&stamp)
        && e.kind() != io::ErrorKind::NotFound
    {
        return Err(failure());
    }
    for path in &outputs {
        remove_output(&tree.root, path).map_err(|_| failure())?;
    }
    let dir = tree.root.join(&setup.dir);
    let limit = Duration::from_secs(setup.timeout_secs);
    let start = Instant::now();
    let mut run = process::Run::new(format!("setup {name}")).map_err(|_| failure())?;
    for cmd in &setup.cmds {
        let remaining = limit.checked_sub(start.elapsed()).ok_or_else(failure)?;
        if process::run(&mut run, &dir, cmd, vars, remaining) != Ok(Some(0)) {
            return Err(failure());
        }
    }
    drop(run);
    tree.sync(keep)?;
    let contents = match output_list(&outputs, &caches) {
        Ok((digest, _)) => format!("{id}\n{digest}"),
        Err(_) => id,
    };
    fs::create_dir_all(stamps)
        .and_then(|()| fs::write(stamp, contents))
        .map_err(|_| failure())
}

fn remove_output(root: &Path, path: &Path) -> io::Result<()> {
    if path == root || path.starts_with(root.join(".git")) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    for parent in path.ancestors().skip(1).take_while(|p| *p != root) {
        if parent.is_symlink() {
            return Err(io::ErrorKind::InvalidInput.into());
        }
    }
    match path.symlink_metadata() {
        Ok(m) if m.is_dir() => fs::remove_dir_all(path),
        Ok(_) => fs::remove_file(path),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
    }
}

fn output_list(outputs: &[PathBuf], caches: &[PathBuf]) -> io::Result<(String, SystemTime)> {
    let mut hash = Sha256::new();
    let mut newest = SystemTime::UNIX_EPOCH;
    for root in outputs {
        if !root.symlink_metadata()?.is_dir() {
            return Err(io::ErrorKind::NotADirectory.into());
        }
        let mut entries = BTreeMap::new();
        let mut pending = vec![root.clone()];
        while let Some(dir) = pending.pop() {
            for child in fs::read_dir(dir)? {
                let path = child?.path();
                if caches.contains(&path) {
                    continue;
                }
                let meta = path.symlink_metadata()?;
                let kind = if meta.is_dir() {
                    pending.push(path.clone());
                    b'd'
                } else {
                    newest = newest.max(meta.modified()?);
                    if meta.is_symlink() { b'l' } else { b'f' }
                };
                entries.insert(path.strip_prefix(root).unwrap().to_owned(), kind);
            }
        }
        hash.update([0]);
        for (path, kind) in entries {
            hash.update([kind]);
            hash.update(path.as_os_str().as_bytes());
            hash.update([0]);
        }
    }
    Ok((format!("{:x}", hash.finalize()), newest))
}

fn identity(tree: &Tree, config: &Config, setup: &Setup) -> Result<String> {
    let mut hash = Sha256::new();
    let mut add = |bytes: &[u8]| {
        hash.update((bytes.len() as u64).to_be_bytes());
        hash.update(bytes);
    };
    add(b"agstd-setup-v2");
    add(setup.table.to_string().as_bytes());
    for (path, (mode, blob)) in &tree.entries {
        if setup
            .inputs
            .iter()
            .any(|glob| config.matches_path(glob, OsStr::from_bytes(path)))
        {
            add(path);
            add(mode.as_bytes());
            add(blob.as_bytes());
        }
    }
    for tool in &setup.tools {
        let (path, meta) = tool_info(tool, &tree.root.join(&setup.dir))
            .ok_or_else(|| format!("setup '{}': tool '{tool}' not found", setup.name))?;
        add(path.as_os_str().as_bytes());
        add(&meta.len().to_be_bytes());
        add(&meta.mtime().to_be_bytes());
        add(&meta.mtime_nsec().to_be_bytes());
    }
    let info = nix::sys::utsname::uname().map_err(|errno| io::Error::from(errno).to_string())?;
    for field in [info.sysname(), info.release(), info.machine()] {
        add(field.as_bytes());
    }
    Ok(format!("{:x}", hash.finalize()))
}

fn tool_info(tool: &str, dir: &Path) -> Option<(PathBuf, fs::Metadata)> {
    env::split_paths(&env::var_os("PATH")?).find_map(|entry| {
        let path = dir.join(entry).join(tool).canonicalize().ok()?;
        let meta = path.metadata().ok()?;
        (meta.is_file() && meta.mode() & 0o111 != 0).then_some((path, meta))
    })
}
