//! Smooth curves that never leave the range of the values they connect.

use gpui::{Pixels, Point, point};

#[cfg(test)]
mod tests;

/// The two control points of one cubic Bézier segment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Controls {
    pub first: Point<Pixels>,
    pub second: Point<Pixels>,
}

/// One entry per pair of neighboring points, which must be ordered from left to right.
pub fn smooth(points: &[Point<Pixels>]) -> Vec<Controls> {
    let slopes: Vec<f32> = points.windows(2).map(|pair| slope(pair[0], pair[1])).collect();
    let tangent_at = |index: usize| {
        let before = index.checked_sub(1).and_then(|previous| slopes.get(previous));
        match (before, slopes.get(index)) {
            (Some(before), Some(after)) => tangent(*before, *after),
            (Some(only), None) | (None, Some(only)) => *only,
            (None, None) => 0.0,
        }
    };
    let segments = points.windows(2).enumerate();
    segments
        .map(|(index, pair)| {
            let third = (pair[1].x - pair[0].x) / 3.0;
            Controls {
                first: point(pair[0].x + third, pair[0].y + third * tangent_at(index)),
                second: point(pair[1].x - third, pair[1].y - third * tangent_at(index + 1)),
            }
        })
        .collect()
}

fn slope(from: Point<Pixels>, to: Point<Pixels>) -> f32 {
    let distance = f32::from(to.x - from.x);
    if distance > 0.0 { f32::from(to.y - from.y) / distance } else { 0.0 }
}

/// The harmonic mean stays below twice the gentler slope, which is what prevents overshoot. Peaks
/// and valleys are flat.
fn tangent(before: f32, after: f32) -> f32 {
    if before * after <= 0.0 { 0.0 } else { 2.0 * before * after / (before + after) }
}
