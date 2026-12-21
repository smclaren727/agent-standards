#[allow(unsafe_code)]
pub(super) fn inherited_ignore(signal: libc::c_int) -> std::io::Result<bool> {
    let mut previous = std::mem::MaybeUninit::<libc::sigaction>::uninit();
    unsafe {
        if libc::sigaction(signal, std::ptr::null(), previous.as_mut_ptr()) != 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok((*previous.as_ptr()).sa_sigaction == libc::SIG_IGN)
    }
}
