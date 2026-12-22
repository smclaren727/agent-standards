use nix::{sys::wait::WaitStatus, unistd::Pid};
use std::{
    collections::{BTreeMap, BTreeSet},
    io,
};

#[cfg(target_os = "linux")]
use nix::{
    errno::Errno,
    sys::{
        prctl::set_child_subreaper,
        wait::{Id, WaitPidFlag, waitid, waitpid},
    },
    unistd::getpid,
};
#[cfg(target_os = "linux")]
use std::{
    fs,
    sync::OnceLock,
    thread,
    time::{Duration, Instant},
};

#[cfg(target_os = "linux")]
static SUBREAPER: OnceLock<bool> = OnceLock::new();

#[cfg(target_os = "linux")]
pub(super) fn enable() {
    SUBREAPER.get_or_init(|| set_child_subreaper(true).is_ok());
}

pub(super) fn own_namespace(status: &str, pid: Pid) -> bool {
    status
        .lines()
        .find_map(|line| line.strip_prefix("NStgid:"))
        .is_some_and(|values| values.trim_ascii() == pid.to_string())
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Stat {
    pub(super) parent: Pid,
    pub(super) group: Pid,
    pub(super) zombie: bool,
}

impl Stat {
    fn with_task_count(mut self, count: Option<usize>) -> Self {
        self.zombie &= count == Some(1);
        self
    }

    fn sweepable(
        &self,
        pid: Pid,
        me: Pid,
        baseline: &BTreeSet<Pid>,
        owned: &BTreeSet<Pid>,
    ) -> bool {
        self.parent == me && !baseline.contains(&pid) && !owned.contains(&pid)
    }

    pub(super) fn should_signal(&self, last_group: Option<Pid>) -> bool {
        !self.zombie && Some(self.group) != last_group
    }
}

pub(super) fn parse_stat(stat: &[u8]) -> Option<Stat> {
    let end = stat.iter().rposition(|&b| b == b')')?;
    let mut fields = std::str::from_utf8(&stat[end + 1..])
        .ok()?
        .split_ascii_whitespace();
    let state = fields.next()?;
    Some(Stat {
        parent: Pid::from_raw(fields.next()?.parse().ok()?),
        group: Pid::from_raw(fields.next()?.parse().ok()?),
        zombie: state == "Z",
    })
}

type Processes = BTreeMap<Pid, Stat>;

fn guarded(map: &Processes, me: Pid, owned: &BTreeSet<Pid>) -> Option<BTreeSet<Pid>> {
    let mut baseline = BTreeSet::new();
    for (&pid, stat) in map {
        if stat.parent == me {
            baseline.insert(pid);
        }
        if pid == me || stat.zombie || (stat.parent == me && owned.contains(&pid)) {
            continue;
        }
        let mut parent = stat.parent;
        for _ in 0..=map.len() {
            if parent == me {
                return None;
            }
            let Some(next) = map.get(&parent) else { break };
            parent = next.parent;
        }
    }
    Some(baseline)
}

fn read_stat(result: io::Result<Vec<u8>>) -> Option<Option<Stat>> {
    match result {
        Ok(bytes) => parse_stat(&bytes).map(Some),
        Err(e) if e.kind() == io::ErrorKind::NotFound || e.raw_os_error() == Some(libc::ESRCH) => {
            Some(None)
        }
        Err(_) => None,
    }
}

#[cfg(target_os = "linux")]
fn processes(strict: bool) -> Option<Processes> {
    let mut map = Processes::new();
    for entry in fs::read_dir("/proc").ok()? {
        let Ok(raw) = entry.ok()?.file_name().to_string_lossy().parse::<i32>() else {
            continue;
        };
        match read_stat(fs::read(format!("/proc/{raw}/stat"))) {
            Some(Some(mut stat)) => {
                if stat.zombie {
                    let count = fs::read_dir(format!("/proc/{raw}/task"))
                        .ok()
                        .and_then(|tasks| {
                            tasks
                                .take(2)
                                .try_fold(0, |n, task| task.ok().map(|_| n + 1))
                        });
                    stat = stat.with_task_count(count);
                }
                map.insert(Pid::from_raw(raw), stat);
            }
            None if strict => return None,
            _ => {}
        }
    }
    Some(map)
}

#[cfg(target_os = "linux")]
pub(super) fn snapshot() -> Result<BTreeSet<Pid>, &'static str> {
    let me = getpid();
    if SUBREAPER.get() != Some(&true) {
        return Err("agstd is not the child subreaper");
    }
    if !fs::read_to_string("/proc/self/status").is_ok_and(|status| own_namespace(&status, me)) {
        return Err("/proc is not this PID namespace");
    }
    let map = processes(true).ok_or("a /proc entry is unreadable")?;
    guarded(&map, me, &crate::git::OWNED_CHILDREN.lock().unwrap())
        .ok_or("a running process agstd did not start")
}

fn reaped_pid(result: nix::Result<WaitStatus>) -> Option<Pid> {
    match result {
        Ok(WaitStatus::Exited(pid, _) | WaitStatus::Signaled(pid, _, _)) => Some(pid),
        _ => None,
    }
}

/// Reaps adopted children that have exited, so they do not linger as zombies.
/// `command` is the running command, which its own waiter reaps. nix answers
/// `EINVAL` for a child that a real-time signal killed.
#[cfg(target_os = "linux")]
pub(super) fn reap(baseline: &BTreeSet<Pid>, command: Pid) {
    let exited = WaitPidFlag::WEXITED | WaitPidFlag::WNOHANG | WaitPidFlag::WNOWAIT;
    let peek = waitid(Id::All, exited);
    let undecodable = peek == Err(Errno::EINVAL);
    if !undecodable && reaped_pid(peek).is_none_or(|pid| pid == command) {
        return;
    }
    let me = getpid();
    let owned = crate::git::OWNED_CHILDREN.lock().unwrap().clone();
    for (pid, stat) in processes(false).unwrap_or_default() {
        if stat.zombie && pid != command && stat.sweepable(pid, me, baseline, &owned) {
            let _ = waitpid(pid, Some(WaitPidFlag::WNOHANG));
        }
    }
}

#[cfg(target_os = "linux")]
fn pause(deadline: Instant) {
    thread::sleep(
        deadline
            .saturating_duration_since(Instant::now())
            .min(Duration::from_millis(5)),
    );
}

#[cfg(target_os = "linux")]
pub(super) fn sweep(
    baseline: &BTreeSet<Pid>,
    last_group: Option<Pid>,
    mut kill: impl FnMut(Pid, &str) -> bool,
) {
    let me = getpid();
    let deadline = Instant::now() + Duration::from_secs(1);
    while Instant::now() < deadline
        && processes(false).is_some_and(|map| {
            map.values()
                .any(|stat| !stat.zombie && Some(stat.group) == last_group)
        })
    {
        pause(deadline);
    }
    let deadline = Instant::now() + Duration::from_secs(1);
    let mut signaled = BTreeSet::new();
    while Instant::now() < deadline {
        let Some(map) = processes(false) else { return };
        let mut pending = Vec::new();
        let owned = crate::git::OWNED_CHILDREN.lock().unwrap().clone();
        for (pid, stat) in map {
            if !stat.sweepable(pid, me, baseline, &owned) {
                continue;
            }
            if stat.should_signal(last_group)
                && !signaled.contains(&pid)
                && let Ok(name) = fs::read(format!("/proc/{pid}/comm"))
                && kill(pid, String::from_utf8_lossy(&name).trim_end())
            {
                signaled.insert(pid);
            }
            pending.push(pid);
        }
        if pending.is_empty() {
            break;
        }
        for pid in pending {
            if let Some(reaped) = reaped_pid(waitpid(pid, Some(WaitPidFlag::WNOHANG))) {
                signaled.remove(&reaped);
            }
        }
        pause(deadline);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_reaped_children_release_their_pid() {
        use nix::{errno::Errno, sys::signal::Signal};
        let pid = Pid::from_raw(42);
        assert_eq!(reaped_pid(Ok(WaitStatus::Exited(pid, 1))), Some(pid));
        assert_eq!(
            reaped_pid(Ok(WaitStatus::Signaled(pid, Signal::SIGKILL, false))),
            Some(pid)
        );
        assert_eq!(reaped_pid(Ok(WaitStatus::StillAlive)), None);
        assert_eq!(
            reaped_pid(Ok(WaitStatus::Stopped(pid, Signal::SIGSTOP))),
            None
        );
        assert_eq!(reaped_pid(Err(Errno::ECHILD)), None);
    }

    fn baseline(rows: &[(i32, i32, bool)]) -> Option<BTreeSet<Pid>> {
        let map = rows
            .iter()
            .map(|&(pid, parent, zombie)| {
                (
                    Pid::from_raw(pid),
                    Stat {
                        parent: Pid::from_raw(parent),
                        group: Pid::from_raw(pid),
                        zombie,
                    },
                )
            })
            .collect();
        guarded(&map, Pid::from_raw(1), &[Pid::from_raw(2)].into())
    }

    #[test]
    fn zombie_leader_with_workers_is_running_for_guard_and_sweep() {
        for (count, running) in [(Some(1), false), (Some(2), true), (None, true)] {
            let stat = parse_stat(b"3 (worker) Z 1 67")
                .unwrap()
                .with_task_count(count);
            assert_eq!(stat.should_signal(None), running);
            assert_eq!(baseline(&[(3, 1, stat.zombie)]).is_none(), running);
        }
        assert!(
            parse_stat(b"3 (worker) S 1 67")
                .unwrap()
                .with_task_count(Some(1))
                .should_signal(None)
        );
    }

    #[test]
    fn only_new_unowned_children_are_swept() {
        let [me, existing, git, daemon] = [1, 2, 3, 4].map(Pid::from_raw);
        let baseline = [existing].into();
        let owned = [git].into();
        let child = parse_stat(b"4 (worker) S 1 67").unwrap();
        assert!(!child.sweepable(existing, me, &baseline, &owned));
        assert!(!child.sweepable(git, me, &baseline, &owned));
        assert!(child.sweepable(daemon, me, &baseline, &owned));
        assert!(!child.sweepable(daemon, git, &baseline, &owned));
    }

    #[test]
    fn foreign_child_disables_sweep() {
        assert_eq!(baseline(&[(3, 1, false)]), None);
    }

    #[test]
    fn live_grandchild_through_zombie_disables_sweep() {
        assert_eq!(baseline(&[(3, 1, true), (4, 3, false)]), None);
    }

    #[test]
    fn owned_child_cannot_vouch_for_its_child() {
        assert_eq!(baseline(&[(2, 1, false), (3, 2, false)]), None);
    }

    #[test]
    fn zombie_stays_in_baseline() {
        assert_eq!(baseline(&[(3, 1, true)]), Some([Pid::from_raw(3)].into()));
    }

    #[test]
    fn only_owned_direct_children_pass() {
        assert_eq!(
            baseline(&[(2, 1, false), (5, 4, false)]),
            Some([Pid::from_raw(2)].into())
        );
    }

    #[test]
    fn unreadable_or_malformed_stat_disables_sweep() {
        assert_eq!(read_stat(Err(io::ErrorKind::PermissionDenied.into())), None);
        assert_eq!(read_stat(Ok(vec![])), None);
        assert_eq!(read_stat(Err(io::ErrorKind::NotFound.into())), Some(None));
        assert_eq!(
            read_stat(Err(io::Error::from_raw_os_error(libc::ESRCH))),
            Some(None)
        );
    }
}
