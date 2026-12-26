use super::*;

const HOME: &str = if cfg!(windows) { r"C:\Users\someone" } else { "/home/someone" };
const CUSTOM: &str = if cfg!(windows) { r"D:\custom" } else { "/custom" };

fn settings_folder(variables: &[(&str, &str)]) -> Option<PathBuf> {
    choose(&SETTINGS, |wanted| {
        let (_, value) = variables.iter().find(|(name, _)| *name == wanted)?;
        absolute(value.into())
    })
}

#[test]
fn an_absolute_override_wins() {
    let chosen = settings_folder(&[(HOME_VARIABLE, HOME), ("XDG_CONFIG_HOME", CUSTOM)]);
    assert_eq!(chosen, Some(PathBuf::from(CUSTOM).join(FOLDER)));
}

#[test]
fn relative_or_missing_overrides_fall_back_to_the_home_folder() {
    let default = settings_folder(&[(HOME_VARIABLE, HOME)]).unwrap();
    assert!(default.starts_with(HOME) && default.ends_with(FOLDER));
    let relative = settings_folder(&[(HOME_VARIABLE, HOME), ("XDG_CONFIG_HOME", "relative")]);
    assert_eq!(relative, Some(default));
    assert_eq!(settings_folder(&[]), None);
}

#[cfg(windows)]
#[test]
fn a_moved_profile_folder_is_followed() {
    let chosen = settings_folder(&[(HOME_VARIABLE, HOME), ("APPDATA", CUSTOM)]);
    assert_eq!(chosen, Some(PathBuf::from(CUSTOM).join(FOLDER)));
}
