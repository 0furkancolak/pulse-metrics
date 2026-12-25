use super::*;

#[test]
fn a_little_is_visible_and_almost_full_is_not_full() {
    assert_eq!(lit_ticks(0.0, 40), 0);
    assert_eq!(lit_ticks(0.001, 40), 1);
    assert_eq!(lit_ticks(0.5, 40), 20);
    assert_eq!(lit_ticks(0.99, 40), 39);
    assert_eq!(lit_ticks(1.7, 40), 40);
}

#[test]
fn small_rings_keep_enough_ticks_to_read() {
    assert_eq!(tick_count(px(4.0)), MIN_TICKS);
    assert!(tick_count(px(80.0)) > 40);
}
