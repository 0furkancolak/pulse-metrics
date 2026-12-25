use super::*;

#[test]
fn a_program_inside_an_app_is_recognised() {
    for path in
        ["/Applications/pulse-metrics.app/Contents/MacOS/pulse-metrics", "/x/My App.app/Contents/MacOS/a"]
    {
        assert!(is_inside_app_bundle(Path::new(path)), "{path}");
    }
}

#[test]
fn other_places_are_not_an_app() {
    for path in [
        "/usr/local/bin/pulse-metrics",
        "/x/pulse-metrics.app/pulse-metrics",
        "/x/pulse-metrics.app/Contents/Resources/pulse-metrics",
        "/x/pulse-metrics/Contents/MacOS/pulse-metrics",
        "/MacOS/pulse-metrics",
        "pulse-metrics",
    ] {
        assert!(!is_inside_app_bundle(Path::new(path)), "{path}");
    }
}
