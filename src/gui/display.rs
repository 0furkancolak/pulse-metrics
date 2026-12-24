//! GPUI silently runs without windows when Linux has no display server, which would look like a
//! hang.

use std::io;

#[cfg(target_os = "linux")]
pub fn ensure_available() -> io::Result<()> {
    let is_set = |name| std::env::var_os(name).is_some_and(|value| !value.is_empty());
    if ["WAYLAND_DISPLAY", "WAYLAND_SOCKET", "DISPLAY"].into_iter().any(is_set) {
        return Ok(());
    }
    Err(io::Error::other("cannot open a window: neither WAYLAND_DISPLAY nor DISPLAY is set"))
}

#[cfg(not(target_os = "linux"))]
pub fn ensure_available() -> io::Result<()> {
    Ok(())
}
