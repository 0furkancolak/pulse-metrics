use gpui::{
    App, Bounds, DispatchPhase, Hsla, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, PathBuilder,
    Pixels, Point as Position, Styled, Window, canvas, fill, point, px, size,
};

use super::curve;
use super::history::{Period, Point};

const LINE_WIDTH: Pixels = px(2.0);
const HAIRLINE: Pixels = px(1.0);
const MARKER_SIZE: Pixels = px(8.0);
const MIN_BAR_WIDTH: Pixels = px(1.0);
/// Share of its slot that a bar fills.
const BAR_FILL: f32 = 0.7;
const WASH_OPACITY: f32 = 0.16;
/// Points closer than this are joined by straight lines, a curve would look the same.
const SMOOTH_FROM: Pixels = px(3.0);

#[derive(Clone, Copy, PartialEq)]
pub enum Direction {
    Up,
    /// Below a baseline in the middle, which the upward series of the chart share.
    Down,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Mark {
    /// A line with a faint area between it and the baseline.
    Area,
    Bars,
}

pub struct Series {
    pub color: Hsla,
    pub direction: Direction,
    pub mark: Mark,
    pub lines: Vec<Vec<Point>>,
}

impl Series {
    pub fn peak(&self) -> f64 {
        self.lines.iter().flatten().map(|point| point.value).fold(0.0, f64::max)
    }

    fn at(&self, moment: f64) -> Option<Point> {
        let distance = |point: &Point| (point.unix_seconds - moment).abs();
        let points = self.lines.iter().flatten().copied();
        points.min_by(|a, b| distance(a).total_cmp(&distance(b)))
    }
}

pub struct Chart {
    pub series: Vec<Series>,
    pub period: Period,
    pub limit: f64,
    /// Heights of horizontal lines, from 0 at the top to 1 at the bottom.
    pub grid_positions: &'static [f32],
    pub grid: Hsla,
    /// The moment of the shared time cursor.
    pub marker: Option<(f64, Hsla)>,
}

impl Chart {
    pub fn into_element(self) -> impl IntoElement {
        canvas(|_, _, _| (), move |bounds, (), window, _| self.paint(bounds, window)).size_full()
    }

    fn paint(&self, bounds: Bounds<Pixels>, window: &mut Window) {
        for position in self.grid_positions {
            let top = bounds.top() + (bounds.size.height - HAIRLINE) * *position;
            let line = Bounds::new(point(bounds.left(), top), size(bounds.size.width, HAIRLINE));
            window.paint_quad(fill(line, self.grid));
        }
        for series in &self.series {
            for line in &series.lines {
                let positions: Vec<_> =
                    line.iter().map(|point| self.position(*point, series.direction, bounds)).collect();
                match series.mark {
                    Mark::Area => {
                        paint_wash(&positions, self.baseline(bounds), series.color, window);
                        paint_line(&positions, series.color, window);
                    }
                    Mark::Bars => paint_bars(&positions, self.baseline(bounds), series.color, window),
                }
            }
        }
        if let Some((moment, color)) = self.marker {
            self.paint_marker(moment, color, bounds, window);
        }
    }

    fn paint_marker(&self, moment: f64, color: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
        let left = self.position(Point { unix_seconds: moment, value: 0.0 }, Direction::Up, bounds).x;
        let line = Bounds::new(point(left, bounds.top()), size(HAIRLINE, bounds.size.height));
        window.paint_quad(fill(line, color.opacity(0.6)));
        for series in self.series.iter().filter(|series| series.mark == Mark::Area) {
            if let Some(value) = series.at(moment) {
                let center = self.position(value, series.direction, bounds);
                let dot = Bounds::centered_at(center, size(MARKER_SIZE, MARKER_SIZE));
                window.paint_quad(fill(dot, color).corner_radii(MARKER_SIZE / 2.0));
            }
        }
    }

    fn is_mirrored(&self) -> bool {
        self.series.iter().any(|series| series.direction == Direction::Down)
    }

    fn baseline(&self, bounds: Bounds<Pixels>) -> Pixels {
        if self.is_mirrored() { bounds.center().y } else { bounds.bottom() }
    }

    fn position(&self, data: Point, direction: Direction, bounds: Bounds<Pixels>) -> Position<Pixels> {
        let across = (data.unix_seconds - self.period.start) / self.period.seconds();
        let share = (data.value / self.limit).clamp(0.0, 1.0) as f32;
        let baseline = self.baseline(bounds);
        // Half a line stays inside, otherwise the highest and lowest values would be cut off.
        let height = baseline - bounds.top() - LINE_WIDTH / 2.0;
        let top = match direction {
            Direction::Up => baseline - LINE_WIDTH / 2.0 - (height - LINE_WIDTH / 2.0) * share,
            Direction::Down => baseline + LINE_WIDTH / 2.0 + (height - LINE_WIDTH / 2.0) * share,
        };
        point(bounds.left() + bounds.size.width * across as f32, top)
    }
}

fn paint_line(positions: &[Position<Pixels>], color: Hsla, window: &mut Window) {
    let [first, ..] = positions else { return };
    let mut path = PathBuilder::stroke(LINE_WIDTH);
    path.move_to(*first);
    connect(&mut path, positions);
    paint(path, color, window);
}

fn paint_wash(positions: &[Position<Pixels>], baseline: Pixels, color: Hsla, window: &mut Window) {
    let [first, .., last] = positions else { return };
    let mut path = PathBuilder::fill();
    path.move_to(point(first.x, baseline));
    path.line_to(*first);
    connect(&mut path, positions);
    path.line_to(point(last.x, baseline));
    path.close();
    paint(path, color.opacity(WASH_OPACITY), window);
}

fn paint_bars(positions: &[Position<Pixels>], baseline: Pixels, color: Hsla, window: &mut Window) {
    let [first, .., last] = positions else { return };
    let slot = (last.x - first.x) / (positions.len() - 1) as f32;
    let width = (slot * BAR_FILL).max(MIN_BAR_WIDTH);
    for end in positions {
        let (top, bottom) = (end.y.min(baseline), end.y.max(baseline));
        let bar = Bounds::new(point(end.x - width / 2.0, top), size(width, bottom - top));
        window.paint_quad(fill(bar, color).corner_radii((width / 2.0).min(px(2.0))));
    }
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
pub fn paint(path: PathBuilder, color: Hsla, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

/// An invisible layer that reports the pointer's horizontal position over it, from 0 to 1.
pub fn hover_layer(report: impl Fn(f64, &mut App) + 'static) -> impl IntoElement {
    let listen = move |bounds: Bounds<Pixels>, (), window: &mut Window, _: &mut App| {
        let visible = bounds.intersect(&window.content_mask().bounds);
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
            if phase == DispatchPhase::Bubble && visible.contains(&event.position) {
                report(position_across(event.position, bounds), cx);
            }
        });
    };
    canvas(|_, _, _| (), listen).absolute().inset_0().size_full()
}

/// Reports where it is pressed, and where the pressed pointer moves afterwards.
pub fn scrub_layer(report: impl Fn(f64, &mut App) + Clone + 'static) -> impl IntoElement {
    let listen = move |bounds: Bounds<Pixels>, (), window: &mut Window, _: &mut App| {
        let on_press = report.clone();
        window.on_mouse_event(move |event: &MouseDownEvent, phase, _, cx| {
            if phase == DispatchPhase::Bubble && bounds.contains(&event.position) {
                on_press(position_across(event.position, bounds), cx);
            }
        });
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
            let is_pressed = event.pressed_button == Some(MouseButton::Left);
            if phase == DispatchPhase::Bubble && is_pressed && bounds.contains(&event.position) {
                report(position_across(event.position, bounds), cx);
            }
        });
    };
    canvas(|_, _, _| (), listen).absolute().inset_0().size_full()
}

fn position_across(position: Position<Pixels>, bounds: Bounds<Pixels>) -> f64 {
    f64::from((position.x - bounds.left()) / bounds.size.width)
}
