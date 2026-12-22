mod daemon;
mod disposition;
#[cfg(target_os = "macos")]
mod libproc;
#[cfg(any(target_os = "linux", test))]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
use crate::Result;
pub use daemon::Run;
use nix::{
    sys::signal::{Signal, killpg},
    unistd::Pid,
};
use std::sync::{Arc, LazyLock};
use std::{
    collections::BTreeMap,
    env, io,
    os::unix::process::{CommandExt, ExitStatusExt},
    path::Path,
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, Instant},
};

static INTERRUPTED: LazyLock<Arc<AtomicBool>> = LazyLock::new(Default::default);

#[cfg(target_os = "linux")]
pub fn enable_subreaper() {
    linux::enable();
}

pub fn watch_interrupts() -> Result<()> {
    for signal in [libc::SIGINT, libc::SIGTERM, libc::SIGHUP] {
        if signal != libc::SIGTERM
            && disposition::inherited_ignore(signal).map_err(|e| e.to_string())?
        {
            continue;
        }
        signal_hook::flag::register(signal, Arc::clone(&INTERRUPTED)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn interrupted() -> bool {
    INTERRUPTED.load(Ordering::Relaxed)
}

pub fn run(
    run: &mut Run,
    dir: &Path,
    cmd: &[String],
    vars: &BTreeMap<String, String>,
    timeout: Duration,
) -> Result<Option<i32>> {
    if interrupted() {
        return Err("interrupted".into());
    }
    let tmp = tempfile::tempdir().map_err(|e| e.to_string())?;
    let mut command = Command::new(&cmd[0]);
    for (key, _) in env::vars_os() {
        if key.as_encoded_bytes().starts_with(b"GIT_") {
            command.env_remove(key);
        }
    }
    command
        .args(&cmd[1..])
        .current_dir(dir)
        .envs(vars)
        .env("AGSTD_RUN", &run.token)
        .env("PWD", dir.canonicalize().map_err(|e| e.to_string())?)
        .env("TMPDIR", tmp.path())
        .stdin(Stdio::null())
        .stdout(io::stderr())
        .stderr(Stdio::inherit())
        .process_group(0);
    #[cfg(target_os = "linux")]
    if run.last_group.is_none() {
        run.take_baseline();
    }
    let mut child = command.spawn().map_err(|e| {
        if e.kind() == io::ErrorKind::NotFound && dir.is_dir() {
            format!("{}: not found", cmd[0])
        } else {
            format!("{}: {e}", cmd[0])
        }
    })?;
    let group = Pid::from_raw(child.id() as i32);
    run.last_group = Some(group);
    let start = Instant::now();
    #[cfg(target_os = "macos")]
    if let Some(recorder) = &mut run.recorder {
        recorder.start(group);
    }
    let result = loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                break Ok(Some(
                    status
                        .code()
                        .unwrap_or_else(|| 128 + status.signal().unwrap_or(0)),
                ));
            }
            Err(e) => break Err(e.to_string()),
            Ok(None) if interrupted() || start.elapsed() >= timeout => break Ok(None),
            Ok(None) => {
                #[cfg(target_os = "macos")]
                if let Some(recorder) = &mut run.recorder {
                    recorder.poll();
                    continue;
                }
                #[cfg(target_os = "linux")]
                if let Some(baseline) = &run.baseline {
                    linux::reap(baseline, group);
                }
                thread::sleep(Duration::from_millis(5));
            }
        }
    };
    let _ = killpg(group, Signal::SIGKILL);
    let waited = child.wait();

    waited.map_err(|e| e.to_string())?;
    result
}
