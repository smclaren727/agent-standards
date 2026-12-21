use nix::{
    sys::signal::{Signal, kill},
    unistd::{Pid, getpid, getppid},
};
use std::{
    fs,
    io::{self, Read, Write},
};

pub struct Run {
    pub token: String,
    pub(super) last_group: Option<Pid>,
    #[cfg(target_os = "linux")]
    pub(super) baseline: Option<std::collections::BTreeSet<Pid>>,
    #[cfg(target_os = "macos")]
    pub(super) recorder: Option<super::macos::Recorder>,
    label: String,
}

impl Run {
    pub fn new(label: String) -> crate::Result<Self> {
        let mut bytes = [0; 16];
        fs::File::open("/dev/urandom")
            .and_then(|mut f| f.read_exact(&mut bytes))
            .map_err(|e| e.to_string())?;
        Ok(Self {
            token: format!("{:032x}", u128::from_ne_bytes(bytes)),
            last_group: None,
            #[cfg(target_os = "linux")]
            baseline: None,
            #[cfg(target_os = "macos")]
            recorder: super::macos::Recorder::new(),
            label,
        })
    }
}

#[cfg(target_os = "linux")]
impl Run {
    pub(super) fn take_baseline(&mut self) {
        self.baseline = match super::linux::snapshot() {
            Ok(baseline) => Some(baseline),
            Err(reason) => {
                let _ = writeln!(
                    io::stderr(),
                    "leftovers of {} not swept: {reason}",
                    self.label
                );
                None
            }
        };
    }
}

impl Drop for Run {
    fn drop(&mut self) {
        let me = getpid();
        let parent = getppid();
        let signal = |pid: Pid, name: &str| {
            if pid.as_raw() > 0 && pid != me && pid != parent && kill(pid, Signal::SIGKILL).is_ok()
            {
                let _ = writeln!(
                    io::stderr(),
                    "killed {pid} {}: outlived {}",
                    name.replace(['\n', '\r'], " "),
                    self.label
                );
                true
            } else {
                false
            }
        };
        #[cfg(target_os = "linux")]
        if let Some(baseline) = &self.baseline {
            super::linux::sweep(baseline, self.last_group, signal);
        }
        #[cfg(target_os = "macos")]
        super::macos::sweep(
            self.recorder.as_ref(),
            &format!("AGSTD_RUN={}", self.token),
            self.last_group,
            signal,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::super::linux::{own_namespace, parse_stat};
    use super::*;

    #[test]
    fn namespace_requires_one_matching_tgid() {
        let pid = Pid::from_raw(500);
        assert!(own_namespace("Pid:\t500\nNStgid:\t500\nNSpid:\t500\n", pid));
        assert!(!own_namespace("NStgid:\t501\n", pid));
        assert!(!own_namespace("NStgid:\t500\t500\n", pid));
        assert!(!own_namespace("Pid:\t500\n", pid));
    }

    #[test]
    fn group_follows_the_last_closing_parenthesis() {
        let stat = parse_stat(b"123 (a ) b) S 45 67 89").unwrap();
        assert_eq!(stat.parent, Pid::from_raw(45));
        assert_eq!(stat.group, Pid::from_raw(67));
        assert!(!stat.zombie);
        assert!(parse_stat(b"123 (a) Z 45 67").unwrap().zombie);
        assert!(parse_stat(b"123 (a) Z 45").is_none());
    }

    #[test]
    fn sweep_excludes_only_the_last_command_group_and_zombies() {
        let live = parse_stat(b"123 (worker) S 45 67").unwrap();
        let zombie = parse_stat(b"124 (worker) Z 45 67").unwrap();
        assert!(!live.should_signal(Some(live.group)));
        let next = Some(Pid::from_raw(68));
        assert!(live.should_signal(next));
        assert!(!zombie.should_signal(next));
    }
}
