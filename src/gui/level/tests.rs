use super::*;

#[test]
fn levels_rise_with_usage() {
    assert_eq!(Level::of_used_ratio(0.0), Level::Normal);
    assert_eq!(Level::of_used_ratio(0.849), Level::Normal);
    assert_eq!(Level::of_used_ratio(0.85), Level::Warning);
    assert_eq!(Level::of_used_ratio(0.95), Level::Critical);
    assert_eq!(Level::of_used_ratio(1.0), Level::Critical);
}
