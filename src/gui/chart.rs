use gpui::{
    App, Bounds, DispatchPhase, Hsla, IntoElement, MouseMoveEvent, PathBuilder, Pixels, Point as Position,
    Styled, Window, canvas, fill, point, px, size,
};

use super::curve;
use super::history::Point;

const LINE_WIDTH: Pixels = px(2.0);
const HAIRLINE: Pixels = px(1.0);
const WASH_OPACITY: f32 = 0.12;
/// Points closer than this are joined by straight lines, a curve would look the same.
const SMOOTH_FROM: Pixels = px(3.0);
/// Top, middle and bottom, where the axis labels are.
const GRID_POSITIONS: [f32; 3] = [0.0, 0.5, 1.0];

pub struct Series {
    pub color: Hsla,
    pub lines: Vec<Vec<Point>>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Fill {
    None,
    /// A faint area below the line, only readable with a single series.
    Wash,
}

pub struct Chart {
    pub series: Vec<Series>,
    pub oldest: f64,
    pub newest: f64,
    pub limit: f64,
    pub fill: Fill,
    pub grid: Hsla,
    /// A vertical line at the moment the pointer is at.
    pub marker: Option<(f64, Hsla)>,
}

impl Chart {
    /// `on_pointer` receives the pointer's horizontal position over the chart, from 0 to 1.
    pub fn into_element(self, on_pointer: impl Fn(f64, &mut App) + 'static) -> impl IntoElement {
        canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                self.paint(bounds, window);
                report_pointer(bounds, window, on_pointer);
            },
        )
        .size_full()
    }

    fn paint(&self, bounds: Bounds<Pixels>, window: &mut Window) {
        for position in GRID_POSITIONS {
            let top = bounds.top() + (bounds.size.height - HAIRLINE) * position;
            let line = Bounds::new(point(bounds.left(), top), size(bounds.size.width, HAIRLINE));
            window.paint_quad(fill(line, self.grid));
        }
        for series in &self.series {
            for line in &series.lines {
                let positions: Vec<_> = line.iter().map(|point| self.position(*point, bounds)).collect();
                if self.fill == Fill::Wash {
                    paint_wash(&positions, bounds.bottom(), series.color, window);
                }
                paint_line(&positions, series.color, window);
            }
        }
        if let Some((moment, color)) = self.marker {
            let left = self.position(Point { unix_seconds: moment, value: 0.0 }, bounds).x;
            let line = Bounds::new(point(left, bounds.top()), size(HAIRLINE, bounds.size.height));
            window.paint_quad(fill(line, color));
        }
    }

    fn position(&self, data: Point, bounds: Bounds<Pixels>) -> Position<Pixels> {
        let across = (data.unix_seconds - self.oldest) / (self.newest - self.oldest);
        let up = (data.value / self.limit).clamp(0.0, 1.0);
        point(
            bounds.left() + bounds.size.width * across as f32,
            bounds.bottom() - bounds.size.height * up as f32,
        )
    }
}

fn paint_line(positions: &[Position<Pixels>], color: Hsla, window: &mut Window) {
    let [first, ..] = positions else { return };
    let mut path = PathBuilder::stroke(LINE_WIDTH);
    path.move_to(*first);
    connect(&mut path, positions);
    paint(path, color, window);
}

fn paint_wash(positions: &[Position<Pixels>], bottom: Pixels, color: Hsla, window: &mut Window) {
    let [first, .., last] = positions else { return };
    let mut path = PathBuilder::fill();
    path.move_to(point(first.x, bottom));
    path.line_to(*first);
    connect(&mut path, positions);
    path.line_to(point(last.x, bottom));
    path.close();
    paint(path, color.opacity(WASH_OPACITY), window);
}

/// Continues a path that is already at the first position.
fn connect(path: &mut PathBuilder, positions: &[Position<Pixels>]) {
    let [first, rest @ .., last] = positions else { return };
    let average_distance = (last.x - first.x) / (rest.len() + 1) as f32;
    if average_distance < SMOOTH_FROM {
        positions[1..].iter().for_each(|position| path.line_to(*position));
        return;
    }
    for (position, controls) in positions[1..].iter().zip(curve::smooth(positions)) {
        path.cubic_bezier_to(*position, controls.first, controls.second);
    }
}

/// A path without any area, such as a single point, cannot be built and has nothing to show.
fn paint(path: PathBuilder, color: Hsla, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn report_pointer(bounds: Bounds<Pixels>, window: &mut Window, report: impl Fn(f64, &mut App) + 'static) {
    let visible = bounds.intersect(&window.content_mask().bounds);
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
        if phase == DispatchPhase::Bubble && visible.contains(&event.position) {
            report(f64::from((event.position.x - bounds.left()) / bounds.size.width), cx);
        }
    });
}
