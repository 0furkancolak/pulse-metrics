use super::*;

#[test]
fn an_absolute_override_wins() {
    let home = Some(PathBuf::from("/home/someone"));
    assert_eq!(choose(Some("/custom".into()), ".config", home), Some("/custom/pulse-metrics".into()));
}

#[test]
fn relative_or_missing_overrides_fall_back_to_the_home_folder() {
    let home = Some(PathBuf::from("/home/someone"));
    let default = choose(None, ".config", home.clone()).unwrap();
    assert!(default.starts_with("/home/someone") && default.ends_with(FOLDER));
    assert_eq!(choose(Some("relative".into()), ".config", home), Some(default));
    assert_eq!(choose(None, ".config", None), None);
}
