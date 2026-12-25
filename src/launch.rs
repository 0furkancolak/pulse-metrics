//! How the program was started.

use std::env;
use std::path::Path;

#[cfg(test)]
mod tests;

/// Finder and the Dock start the program of an app without arguments, so it has to know by its own
/// place that somebody wants the window and not the usage text.
pub fn is_from_app_bundle() -> bool {
    env::current_exe().is_ok_and(|program| is_inside_app_bundle(&program))
}

fn is_inside_app_bundle(program: &Path) -> bool {
    let mut folders = program.ancestors().skip(1);
    let mut next_is = |expected: &str| folders.next().is_some_and(|folder| folder.ends_with(expected));
    next_is("MacOS")
        && next_is("Contents")
        && folders.next().is_some_and(|folder| folder.extension().is_some_and(|extension| extension == "app"))
}
