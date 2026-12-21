use nix::unistd::Pid;
use std::io;

#[allow(unsafe_code)]
pub(super) fn children(pid: Pid) -> io::Result<Vec<Pid>> {
    const PROC_PPID_ONLY: u32 = 6;
    let mut buffer = vec![0i32; 64];
    loop {
        let size = size_of_val(buffer.as_slice()) as i32;
        let bytes = unsafe {
            libc::proc_listpids(
                PROC_PPID_ONLY,
                pid.as_raw() as u32,
                buffer.as_mut_ptr().cast(),
                size,
            )
        };
        if bytes < 0 {
            return Err(io::Error::last_os_error());
        }
        if bytes < size {
            buffer.truncate(bytes as usize / size_of::<i32>());
            return Ok(buffer
                .into_iter()
                .filter(|&p| p > 0)
                .map(Pid::from_raw)
                .collect());
        }
        buffer.resize(buffer.len() * 2, 0);
    }
}

#[allow(unsafe_code)]
pub(super) fn unique_ids(pid: Pid) -> io::Result<(u64, u64)> {
    const PROC_PIDUNIQIDENTIFIERINFO: i32 = 17;
    #[derive(Default)]
    #[repr(C)]
    struct Info {
        p_uuid: [u8; 16],
        p_uniqueid: u64,
        p_puniqueid: u64,
        p_idversion: i32,
        p_orig_ppidversion: i32,
        reserved: [u64; 2],
    }
    const _: () = assert!(size_of::<Info>() == 56);
    let mut info = Info::default();
    let size = size_of::<Info>() as i32;
    let bytes = unsafe {
        libc::proc_pidinfo(
            pid.as_raw(),
            PROC_PIDUNIQIDENTIFIERINFO,
            0,
            std::ptr::from_mut(&mut info).cast(),
            size,
        )
    };
    if bytes != size {
        return Err(io::Error::last_os_error());
    }
    Ok((info.p_uniqueid, info.p_puniqueid))
}
