//! The console window that Windows opens beside a program started from the Start menu.

use windows_sys::Win32::System::Console::{FreeConsole, GetConsoleProcessList};

/// Closes the console if nobody else uses it. In a terminal the shell shares it, and it stays.
pub fn close_if_unshared() {
    let mut process_ids = [0; 2];
    // SAFETY: the pointer and the length describe the same local array.
    let process_count = unsafe { GetConsoleProcessList(process_ids.as_mut_ptr(), process_ids.len() as u32) };
    if process_count == 1 {
        // SAFETY: takes no arguments. Output written later is dropped by the standard library.
        unsafe { FreeConsole() };
    }
}
