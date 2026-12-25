//! A ring of ticks, open at the bottom, that lights up like an instrument.

use std::f32::consts::PI;

use gpui::{Bounds, Hsla, IntoElement, PathBuilder, Pixels, Point, Styled, Window, canvas, point, px};

use super::chart::paint;

/// Clockwise from the right, so the ring starts at the bottom left.
const START_ANGLE: f32 = 0.75 * PI;
const SWEEP_ANGLE: f32 = 1.5 * PI;
/// Distance between ticks along the ring. Large rings get more of them.
const TICK_DISTANCE: Pixels = px(8.0);
const TICK_WIDTH: Pixels = px(3.0);
const MIN_TICKS: usize = 12;
/// Length of a tick compared to the radius.
const TICK_LENGTH: f32 = 0.16;

pub struct Gauge {
    pub ratio: f64,
    pub lit: Hsla,
    pub unlit: Hsla,
}

impl Gauge {
    pub fn into_element(self) -> impl IntoElement {
        canvas(|_, _, _| (), move |bounds, (), window, _| self.paint(bounds, window)).size_full()
    }

    fn paint(&self, bounds: Bounds<Pixels>, window: &mut Window) {
        let radius = bounds.size.width.min(bounds.size.height) / 2.0;
        let count = tick_count(radius);
        let lit_count = lit_ticks(self.ratio, count);
        let (mut lit, mut unlit) = (PathBuilder::stroke(TICK_WIDTH), PathBuilder::stroke(TICK_WIDTH));
        for index in 0..count {
            let angle = START_ANGLE + SWEEP_ANGLE * index as f32 / (count - 1) as f32;
            let path = if index < lit_count { &mut lit } else { &mut unlit };
            path.move_to(on_circle(bounds.center(), radius * (1.0 - TICK_LENGTH), angle));
            path.line_to(on_circle(bounds.center(), radius, angle));
        }
        paint(unlit, self.unlit, window);
        paint(lit, self.lit, window);
    }
}

fn tick_count(radius: Pixels) -> usize {
    ((radius * SWEEP_ANGLE / TICK_DISTANCE) as usize).max(MIN_TICKS)
}

/// Anything above zero lights at least one tick, and only a full ring means full.
fn lit_ticks(ratio: f64, count: usize) -> usize {
    let exact = ratio.clamp(0.0, 1.0) * count as f64;
    if exact > 0.0 { (exact as usize).max(1) } else { 0 }
}

fn on_circle(center: Point<Pixels>, radius: Pixels, angle: f32) -> Point<Pixels> {
    point(center.x + radius * angle.cos(), center.y + radius * angle.sin())
}

#[cfg(test)]
mod tests;
