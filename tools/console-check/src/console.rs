//! The one `unsafe` surface of the program (C001-ADR-014 rule 3): the process IDs attached to the
//! caller's console, through `GetConsoleProcessList`. No function that changes a console is
//! declared or called.

#![allow(unsafe_code)]

#[link(name = "kernel32")]
unsafe extern "system" {
    /// `DWORD GetConsoleProcessList(LPDWORD lpdwProcessList, DWORD dwProcessCount)`: fills the
    /// list with up to `count` process IDs and returns the number attached, or 0 on failure (the
    /// caller has no console).
    fn GetConsoleProcessList(list: *mut u32, count: u32) -> u32;
}

/// The process IDs attached to the caller's console, or `None` when it has no console. Retries
/// with a larger buffer when more processes are attached than the buffer holds.
pub fn attached() -> Option<Vec<u32>> {
    let mut buffer = vec![0u32; 64];
    loop {
        let capacity = u32::try_from(buffer.len()).unwrap_or(u32::MAX);
        // SAFETY: `buffer` is a live, writable allocation of `capacity` u32 values; the function
        // writes at most `capacity` of them and keeps no pointer after it returns.
        let count = unsafe { GetConsoleProcessList(buffer.as_mut_ptr(), capacity) };
        if count == 0 {
            return None;
        }
        let Ok(len) = usize::try_from(count) else {
            return None;
        };
        if count <= capacity {
            buffer.truncate(len);
            return Some(buffer);
        }
        buffer.resize(len, 0);
    }
}
