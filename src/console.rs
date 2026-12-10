// Read console output mode without changing the host or opening a visible window.
#[cfg(windows)]
pub fn enabled() -> bool {
    use std::{fs::OpenOptions, os::windows::io::AsRawHandle};
    #[link(name = "kernel32")]
    extern "system" {
        fn GetConsoleMode(handle: *mut std::ffi::c_void, mode: *mut u32) -> i32;
    }
    let Ok(console) = OpenOptions::new().read(true).write(true).open("CONOUT$") else {
        return false;
    };
    let mut mode = 0u32;
    // SAFETY: the file owns a live handle and mode points to writable u32 storage.
    let ok = unsafe { GetConsoleMode(console.as_raw_handle(), &mut mode) };
    ok != 0 && mode & 0x0004 != 0
}

#[cfg(not(windows))]
pub fn enabled() -> bool {
    false
}
