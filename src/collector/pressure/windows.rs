use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};

use windows_sys::Win32::System::Memory::{
    CreateMemoryResourceNotification, LowMemoryResourceNotification, QueryMemoryResourceNotification,
};

use crate::snapshot::MemoryPressure;

#[cfg(test)]
mod tests;

/// Windows only tells programs whether memory is low, so there is no third level.
pub fn read() -> Option<MemoryPressure> {
    // SAFETY: the function takes no pointer and returns a new handle or null.
    let handle = unsafe { CreateMemoryResourceNotification(LowMemoryResourceNotification) };
    if handle.is_null() {
        return None;
    }
    // SAFETY: the handle was just created and nothing else owns it.
    let notification = unsafe { OwnedHandle::from_raw_handle(handle) };
    let mut is_low = 0;
    // SAFETY: the handle is open and the pointer is valid for the whole call.
    let succeeded =
        unsafe { QueryMemoryResourceNotification(notification.as_raw_handle(), &mut is_low) } != 0;
    let pressure = if is_low != 0 { MemoryPressure::Warning } else { MemoryPressure::Normal };
    succeeded.then_some(pressure)
}
