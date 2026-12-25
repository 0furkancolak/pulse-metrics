use super::*;

#[test]
fn label_values_are_escaped() {
    assert_eq!(escape_label_value("a\\b\"c\nd"), r#"a\\b\"c\nd"#);
    assert_eq!(escape_label_value(r"\n"), r"\\n");
    assert_eq!(escape_label_value("Yedek Diski ü"), "Yedek Diski ü");
}

#[test]
fn header_is_written_once_for_all_samples() {
    let mut out = Exposition::default();
    let samples = [("eth0", 1), ("lo", 2)].map(|(name, value)| (vec![("interface", name.into())], value));
    out.family(Kind::Counter, "bytes_total", "Bytes.", samples);
    let expected = "# HELP bytes_total Bytes.\n# TYPE bytes_total counter\n\
                    bytes_total{interface=\"eth0\"} 1\nbytes_total{interface=\"lo\"} 2\n";
    assert_eq!(out.into_text(), expected);
}

#[test]
fn several_labels_are_separated_by_commas() {
    let labels = [("a", "1".to_owned()), ("b", "2".to_owned())];
    assert_eq!(format_labels(&labels), r#"{a="1",b="2"}"#);
}

#[test]
fn a_family_without_samples_is_left_out() {
    let mut out = Exposition::default();
    out.family(Kind::Gauge, "empty", "Nothing.", Vec::<(Vec<Label>, u64)>::new());
    assert_eq!(out.into_text(), "");
}
