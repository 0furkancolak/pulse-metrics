//! Where the program keeps its files.

use std::env;
use std::path::PathBuf;

#[cfg(test)]
mod tests;

const FOLDER: &str = "pulse-metrics";
const HOME_VARIABLE: &str = if cfg!(windows) { "USERPROFILE" } else { "HOME" };

/// A place where programs keep one kind of file.
struct Location {
    /// The first of these that names an absolute path wins.
    variables: &'static [&'static str],
    below_home: &'static str,
}

const SETTINGS: Location = if cfg!(windows) {
    Location { variables: &["XDG_CONFIG_HOME", "APPDATA"], below_home: "AppData/Roaming" }
} else if cfg!(target_os = "macos") {
    Location { variables: &["XDG_CONFIG_HOME"], below_home: "Library/Application Support" }
} else {
    Location { variables: &["XDG_CONFIG_HOME"], below_home: ".config" }
};

#[cfg(feature = "gui")]
const STATE: Location = if cfg!(windows) {
    Location { variables: &["XDG_STATE_HOME", "LOCALAPPDATA"], below_home: "AppData/Local" }
} else if cfg!(target_os = "macos") {
    Location { variables: &["XDG_STATE_HOME"], below_home: "Library/Application Support" }
} else {
    Location { variables: &["XDG_STATE_HOME"], below_home: ".local/state" }
};

/// Written by the user, read by the program.
pub fn settings_file() -> Option<PathBuf> {
    Some(folder(&SETTINGS)?.join("settings.conf"))
}

/// Written by the program.
#[cfg(feature = "gui")]
pub fn state_directory() -> Option<PathBuf> {
    folder(&STATE)
}

/// The folder people look for new files in, or their home folder.
#[cfg(feature = "gui")]
pub fn downloads() -> Option<PathBuf> {
    let home = path_from(HOME_VARIABLE)?;
    let downloads = home.join("Downloads");
    Some(if downloads.is_dir() { downloads } else { home })
}

fn folder(location: &Location) -> Option<PathBuf> {
    choose(location, path_from)
}

fn choose(location: &Location, path_from: impl Fn(&str) -> Option<PathBuf>) -> Option<PathBuf> {
    let named = location.variables.iter().find_map(|variable| path_from(variable));
    let base = named.or_else(|| Some(path_from(HOME_VARIABLE)?.join(location.below_home)))?;
    Some(base.join(FOLDER))
}

fn path_from(variable: &str) -> Option<PathBuf> {
    absolute(env::var_os(variable)?.into())
}

/// A relative path would depend on the folder the program happens to be started in.
fn absolute(path: PathBuf) -> Option<PathBuf> {
    path.is_absolute().then_some(path)
}
