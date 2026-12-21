use super::libproc::{children, unique_ids};
use nix::{
    sys::event::{EvFlags, EventFilter, FilterFlag, KEvent, Kqueue},
    sys::signal::{Signal, kill as signal},
    unistd::{Pid, geteuid, getpgid, getpid, getppid},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    thread,
    time::{Duration, Instant},
};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

fn watch(pid: Pid) -> KEvent {
    KEvent::new(
        pid.as_raw() as usize,
        EventFilter::EVFILT_PROC,
        EvFlags::EV_ADD | EvFlags::EV_CLEAR,
        FilterFlag::NOTE_FORK,
        0,
        0,
    )
}

pub(super) struct Recorder {
    queue: Kqueue,
    seen: BTreeMap<Pid, u64>,
}

impl Recorder {
    pub(super) fn new() -> Option<Self> {
        Some(Self {
            queue: Kqueue::new().ok()?,
            seen: BTreeMap::new(),
        })
    }

    pub(super) fn start(&mut self, root: Pid) {
        if let Ok((id, _)) = unique_ids(root) {
            self.record(root, id);
            self.discover(root);
        }
    }

    fn record(&mut self, pid: Pid, id: u64) {
        self.seen.insert(pid, id);
        let _ = self.queue.kevent(&[watch(pid)], &mut [], None);
    }

    fn discover(&mut self, root: Pid) {
        let mut pending = vec![root];
        while let Some(parent) = pending.pop() {
            let Some(&expected) = self.seen.get(&parent) else {
                continue;
            };
            let Ok(pids) = children(parent) else { continue };
            for pid in pids {
                if let Ok((id, parent_id)) = unique_ids(pid)
                    && parent_id == expected
                    && self.seen.get(&pid) != Some(&id)
                {
                    self.record(pid, id);
                    pending.push(pid);
                }
            }
        }
    }

    pub(super) fn poll(&mut self) {
        let mut events = [watch(Pid::from_raw(0)); 32];
        let timeout = libc::timespec {
            tv_sec: 0,
            tv_nsec: 5_000_000,
        };
        let start = Instant::now();
        if let Ok(n) = self.queue.kevent(&[], &mut events, Some(timeout)) {
            for event in &events[..n] {
                if event.fflags().contains(FilterFlag::NOTE_FORK) {
                    self.discover(Pid::from_raw(event.ident() as i32));
                }
            }
        } else {
            thread::sleep(Duration::from_millis(5).saturating_sub(start.elapsed()));
        }
    }
}

fn same(pid: Pid, expected: u64) -> bool {
    unique_ids(pid).is_ok_and(|(id, _)| id == expected)
}

fn await_stops(ids: &[sysinfo::Pid], deadline: Instant) {
    while Instant::now() < deadline {
        let Ok(mut current) = System::new() else {
            return;
        };
        current.refresh_processes_specifics(
            ProcessesToUpdate::Some(ids),
            true,
            ProcessRefreshKind::nothing(),
        );
        if current.processes().values().all(|p| {
            matches!(
                p.status(),
                sysinfo::ProcessStatus::Stop | sysinfo::ProcessStatus::Zombie
            )
        }) {
            break;
        }
        thread::sleep(Duration::from_millis(1));
    }
}

fn stop_tree(
    system: &mut System,
    recorder: &Recorder,
    outside_group: impl Fn(Pid) -> bool,
) -> BTreeMap<Pid, (u64, String)> {
    let mut stopped = BTreeMap::new();
    let mut candidates = recorder.seen.clone();
    let deadline = Instant::now() + Duration::from_secs(1);
    while !candidates.is_empty() {
        let mut added = Vec::new();
        for (pid, expected) in std::mem::take(&mut candidates) {
            if pid == getpid() || pid == getppid() || !outside_group(pid) {
                continue;
            }
            let id = sysinfo::Pid::from_u32(pid.as_raw() as u32);
            system.refresh_processes_specifics(
                ProcessesToUpdate::Some(&[id]),
                true,
                ProcessRefreshKind::nothing(),
            );
            if let Some(process) = system.process(id)
                && process.status() != sysinfo::ProcessStatus::Zombie
                && same(pid, expected)
                && signal(pid, Signal::SIGSTOP).is_ok()
            {
                stopped.insert(
                    pid,
                    (expected, process.name().to_string_lossy().into_owned()),
                );
                added.push(id);
            }
        }
        if added.is_empty() {
            break;
        }
        await_stops(&added, deadline);
        for (&parent, &(expected, _)) in &stopped {
            let Ok(pids) = children(parent) else { continue };
            for pid in pids {
                if let Ok((id, parent_id)) = unique_ids(pid)
                    && parent_id == expected
                    && !stopped.get(&pid).is_some_and(|(old, _)| *old == id)
                {
                    candidates.insert(pid, id);
                }
            }
        }
    }
    stopped
}

pub(super) fn sweep(
    recorder: Option<&Recorder>,
    marker: &str,
    last_group: Option<Pid>,
    mut kill: impl FnMut(Pid, &str) -> bool,
) {
    let mut killed = BTreeSet::new();
    let outside_group = |pid| getpgid(Some(pid)).is_ok_and(|group| Some(group) != last_group);
    let Ok(mut system) = System::new() else {
        return;
    };
    if let Some(recorder) = recorder {
        let stopped = stop_tree(&mut system, recorder, outside_group);
        for (&pid, &(expected, ref name)) in &stopped {
            if outside_group(pid) && same(pid, expected) && kill(pid, name) {
                killed.insert(pid);
            }
        }
        for (pid, (expected, _)) in stopped {
            if !killed.contains(&pid) && !unique_ids(pid).is_ok_and(|(id, _)| id != expected) {
                let _ = signal(pid, Signal::SIGCONT);
            }
        }
    }
    let refresh = ProcessRefreshKind::nothing()
        .with_user(UpdateKind::Always)
        .with_cmd(UpdateKind::Always)
        .with_environ(UpdateKind::Always);
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, refresh);
    let uid = geteuid().as_raw();
    let matches = |process: &sysinfo::Process| {
        process.effective_user_id().is_some_and(|id| **id == uid)
            && process
                .environ()
                .iter()
                .chain(process.cmd())
                .any(|entry| entry == marker)
    };
    for (&id, process) in system.processes() {
        if !matches(process) {
            continue;
        }
        let pid = Pid::from_raw(id.as_u32() as i32);
        if killed.contains(&pid) || !outside_group(pid) {
            continue;
        }
        let Ok(mut current) = System::new() else {
            continue;
        };
        current.refresh_processes_specifics(ProcessesToUpdate::Some(&[id]), true, refresh);
        if let Some(process) = current.process(id).filter(|p| matches(p)) {
            kill(pid, &process.name().to_string_lossy());
        }
    }
}
