use std::io;

/// Stands in for the window in builds without the `gui` feature.
pub fn run() -> io::Result<()> {
    Err(io::Error::other(
        "this build has no window; install one that does with: cargo install --path . --locked --features gui",
    ))
}
