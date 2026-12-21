//! Removing the slots of other checkouts (S11).
use super::process;
use std::{
    ffi::OsStr,
    fs::{self, File, TryLockError},
    io::{self, Write},
    os::unix::{
        ffi::OsStrExt,
        fs::{MetadataExt, PermissionsExt},
    },
    path::Path,
    thread,
    time::Duration,
};

const TEMP_GRACE: Duration = Duration::from_secs(3600);
const UNUSED: Duration = Duration::from_secs(14 * 24 * 60 * 60);

/// Opens and locks `path`, waiting for another run, and returns only a lock on
/// the file that is still at `path`, so a run never shares a slot with one that
/// took a lock file created after a cleanup removed the old one.
pub fn take(path: &Path) -> io::Result<File> {
    take_until(path, process::interrupted)
}

fn take_until(path: &Path, mut interrupted: impl FnMut() -> bool) -> io::Result<File> {
    let mut announced = false;
    loop {
        if interrupted() {
            return Err(io::ErrorKind::Interrupted.into());
        }
        let file = File::options().create(true).append(true).open(path)?;
        match file.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => {
                if !announced {
                    eprintln!("slot busy: waiting for {}", path.display());
                    announced = true;
                }
                thread::sleep(Duration::from_millis(25));
                continue;
            }
            Err(TryLockError::Error(e)) => return Err(e),
        }
        if interrupted() {
            return Err(io::ErrorKind::Interrupted.into());
        }
        if still_at(&file, path)? {
            return Ok(file);
        }
    }
}

pub fn record(lock: &File, repo: &Path) -> io::Result<()> {
    let mut record = repo.as_os_str().as_bytes().to_vec();
    write!(record, "\0{}", repo.metadata()?.dev())?;
    lock.set_len(0)?;
    let mut writer = lock;
    writer.write_all(&record)
}

fn still_at(file: &File, path: &Path) -> io::Result<bool> {
    let held = file.metadata()?;
    match fs::metadata(path) {
        Ok(now) => Ok(now.dev() == held.dev() && now.ino() == held.ino()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}

/// Removes every other slot whose checkout is gone or that has gone unused for
/// 14 days, skipping any slot whose lock another run holds. Reports each on
/// stderr and never fails the run.
pub fn sweep(own: &Path) {
    let Some(slots) = own.parent() else { return };
    let Ok(entries) = fs::read_dir(slots) else {
        return;
    };
    let own_key = own.file_name();
    let mut temps = Vec::new();
    let mut keys: Vec<String> = entries
        .filter_map(|entry| {
            let entry = entry.ok()?;
            if entry.file_name().as_bytes().starts_with(b".tmp") {
                temps.push(entry.path());
                return None;
            }
            let name = entry.file_name().into_string().ok()?;
            let key = name.strip_suffix(".lock")?;
            (key.len() == 16 && key.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))
                .then(|| key.to_owned())
        })
        .filter(|key| own_key != Some(OsStr::new(key)))
        .collect();
    keys.sort();
    for key in keys {
        if process::interrupted() {
            return;
        }
        let lock = slots.join(format!("{key}.lock"));
        if !matches!(judge(&lock), Ok(Some(_))) {
            continue;
        }
        let Ok(file) = File::options().append(true).open(&lock) else {
            continue;
        };
        if file.try_lock().is_err() || !still_at(&file, &lock).unwrap_or(false) {
            continue;
        }
        let Ok(Some((reason, recorded))) = judge(&lock) else {
            continue;
        };
        let name = if recorded.is_empty() {
            key.clone()
        } else {
            String::from_utf8_lossy(&recorded).into_owned()
        };
        let line = match remove(slots, &key, &lock) {
            Ok(()) => format!("slot removed: {name} ({reason})"),
            Err(e) => format!("slot not removed: {name}: {e}"),
        };
        let _ = writeln!(io::stderr(), "{line}");
    }
    temps.sort();
    for path in temps {
        if process::interrupted() {
            return;
        }
        if let Err(e) = remove_temp(&path) {
            let _ = writeln!(io::stderr(), "slot not removed: {}: {e}", path.display());
        }
    }
}

fn remove_temp(path: &Path) -> io::Result<()> {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return Ok(());
    };
    if !meta.is_dir() || !meta.modified()?.elapsed().is_ok_and(|age| age > TEMP_GRACE) {
        return Ok(());
    }
    let dir = match File::open(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        other => other?,
    };
    if dir.try_lock().is_err()
        || !still_at(&dir, path)?
        || !dir
            .metadata()?
            .modified()?
            .elapsed()
            .is_ok_and(|age| age > TEMP_GRACE)
    {
        return Ok(());
    }
    writable(path)?;
    fs::remove_dir_all(path)?;
    let _ = writeln!(
        io::stderr(),
        "slot removed: {} (stale temp)",
        path.display()
    );
    Ok(())
}

fn judge(lock: &Path) -> io::Result<Option<(&'static str, Vec<u8>)>> {
    let meta = fs::metadata(lock)?;
    let record = fs::read(lock)?;
    let mut fields = record.splitn(2, |&b| b == 0);
    let recorded = fields.next().unwrap();
    let path = Path::new(OsStr::from_bytes(recorded));
    if path.is_absolute()
        && fs::symlink_metadata(path).is_err_and(|e| e.kind() == io::ErrorKind::NotFound)
        && fields.next().is_none_or(|device| {
            ancestor_device(path).is_some_and(|id| id.to_string().as_bytes() == device)
        })
    {
        return Ok(Some(("checkout gone", recorded.to_vec())));
    }
    let unused = meta.modified()?.elapsed().is_ok_and(|age| age > UNUSED);
    Ok(unused.then(|| ("unused 14 days", recorded.to_vec())))
}

fn ancestor_device(path: &Path) -> Option<u64> {
    for ancestor in path.ancestors().skip(1) {
        match ancestor.metadata() {
            Ok(meta) => return Some(meta.dev()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(_) => return None,
        }
    }
    None
}

fn remove(slots: &Path, key: &str, lock: &Path) -> io::Result<()> {
    for dir in [slots.join(format!("{key}.stamps")), slots.join(key)] {
        match fs::symlink_metadata(&dir) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e),
            Ok(_) => {}
        }
        writable(&dir)?;
        fs::remove_dir_all(&dir)?;
    }
    if let Some(base) = slots.parent()
        && let dir = base.join("facts")
        && dir.symlink_metadata().is_ok_and(|m| m.is_dir())
        && let path = dir.join(key)
        && path.symlink_metadata().is_ok_and(|m| m.is_file())
        && let Err(e) = fs::remove_file(path)
        && e.kind() != io::ErrorKind::NotFound
    {
        return Err(e);
    }
    fs::remove_file(lock)
}

fn writable(path: &Path) -> io::Result<()> {
    let meta = fs::symlink_metadata(path)?;
    if !meta.is_dir() {
        return Ok(());
    }
    let mode = meta.permissions().mode();
    if mode & 0o700 != 0o700 {
        fs::set_permissions(path, fs::Permissions::from_mode(mode | 0o700))?;
    }
    for entry in fs::read_dir(path)? {
        writable(&entry?.path())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::take;
    use std::{fs, sync::mpsc, thread, time::Duration};

    #[test]
    fn interrupt_at_acquisition_releases_lock() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("slot.lock");
        let result = super::take_until(&path, || path.exists() && take_would_block(&path));
        assert_eq!(result.unwrap_err().kind(), std::io::ErrorKind::Interrupted);
        let probe = fs::File::open(&path).unwrap();
        let deadline = std::time::Instant::now() + Duration::from_secs(2);
        loop {
            match probe.try_lock() {
                Ok(()) => break,
                Err(super::TryLockError::WouldBlock) if std::time::Instant::now() < deadline => {
                    thread::sleep(Duration::from_millis(1));
                }
                Err(e) => panic!("lock not released: {e}"),
            }
        }
    }

    #[test]
    fn take_relocks_when_the_lock_file_was_replaced() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("0123456789abcdef.lock");
        let first = take(&path).unwrap();
        let (sent, got) = mpsc::channel();
        let waiter = {
            let path = path.clone();
            thread::spawn(move || {
                let file = take(&path).unwrap();
                sent.send(()).unwrap();
                file
            })
        };
        thread::sleep(Duration::from_millis(100));
        fs::remove_file(&path).unwrap();
        drop(first);
        got.recv_timeout(Duration::from_secs(5)).unwrap();
        let held = waiter.join().unwrap();
        assert!(super::still_at(&held, &path).unwrap());
        assert!(take_would_block(&path));
    }

    fn take_would_block(path: &std::path::Path) -> bool {
        match fs::File::open(path).unwrap().try_lock() {
            Ok(()) => false,
            Err(super::TryLockError::WouldBlock) => true,
            Err(super::TryLockError::Error(e)) => panic!("lock probe failed: {e}"),
        }
    }
}
