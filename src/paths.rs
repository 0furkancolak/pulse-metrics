//! Where the program keeps its files.

use std::env;
use std::path::PathBuf;

#[cfg(test)]
mod tests;

const FOLDER: &str = "pulse-metrics";

/// Written by the user, read by the program.
pub fn settings_file() -> Option<PathBuf> {
    Some(base("XDG_CONFIG_HOME", ".config", home())?.join("settings.conf"))
}

/// Written by the program.
#[cfg(feature = "gui")]
pub fn state_directory() -> Option<PathBuf> {
    base("XDG_STATE_HOME", ".local/state", home())
}

/// The folder people look for new files in, or their home folder.
#[cfg(feature = "gui")]
pub fn downloads() -> Option<PathBuf> {
    let home = home()?;
    let downloads = home.join("Downloads");
    Some(if downloads.is_dir() { downloads } else { home })
}

fn home() -> Option<PathBuf> {
    absolute(env::var_os("HOME")?.into())
}

fn base(variable: &str, linux_default: &str, home: Option<PathBuf>) -> Option<PathBuf> {
    choose(env::var_os(variable).map(PathBuf::from), linux_default, home)
}

fn choose(override_path: Option<PathBuf>, linux_default: &str, home: Option<PathBuf>) -> Option<PathBuf> {
    let default = if cfg!(target_os = "macos") { "Library/Application Support" } else { linux_default };
    let base = override_path.and_then(absolute).or_else(|| Some(home?.join(default)))?;
    Some(base.join(FOLDER))
}

/// A relative path would depend on the folder the program happens to be started in.
fn absolute(path: PathBuf) -> Option<PathBuf> {
    path.is_absolute().then_some(path)
}
