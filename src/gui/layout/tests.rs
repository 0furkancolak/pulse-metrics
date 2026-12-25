use super::*;

#[test]
fn a_wider_window_shows_more_columns() {
    assert_eq!(Columns::for_width(340.0), Columns::One);
    assert_eq!(Columns::for_width(599.0), Columns::One);
    assert_eq!(Columns::for_width(700.0), Columns::Two);
    assert_eq!(Columns::for_width(1200.0), Columns::Three);
}

#[test]
fn processes_and_cores_fill_whole_rows() {
    for columns in [Columns::One, Columns::Two, Columns::Three] {
        let taken = columns.process_span() + columns.core_span();
        assert_eq!(taken % columns.count(), 0, "{columns:?}");
    }
}
