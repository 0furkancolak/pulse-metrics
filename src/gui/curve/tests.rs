use gpui::px;

use super::*;

fn points(heights: &[f32]) -> Vec<Point<Pixels>> {
    heights.iter().enumerate().map(|(index, y)| point(px(index as f32 * 10.0), px(*y))).collect()
}

#[test]
fn too_few_points_have_no_segments() {
    assert!(smooth(&[]).is_empty());
    assert!(smooth(&points(&[5.0])).is_empty());
}

#[test]
fn a_straight_line_stays_straight() {
    let controls = smooth(&points(&[0.0, 30.0, 60.0]));
    assert_eq!(controls.len(), 2);
    assert!((f32::from(controls[0].first.y) - 10.0).abs() < 0.001);
    assert!((f32::from(controls[1].second.y) - 50.0).abs() < 0.001);
}

#[test]
fn the_curve_never_leaves_the_range_of_its_neighbors() {
    let points = points(&[0.0, 0.0, 100.0, 3.0, 4.0, 90.0, 90.0, 10.0]);
    for (pair, controls) in points.windows(2).zip(smooth(&points)) {
        let (low, high) = (pair[0].y.min(pair[1].y), pair[0].y.max(pair[1].y));
        assert!(controls.first.y >= low && controls.first.y <= high, "{pair:?} {controls:?}");
        assert!(controls.second.y >= low && controls.second.y <= high, "{pair:?} {controls:?}");
    }
}

#[test]
fn points_at_the_same_moment_do_not_break_the_curve() {
    let same = point(px(1.0), px(1.0));
    assert!(f32::from(smooth(&[same, same])[0].first.y).is_finite());
}
