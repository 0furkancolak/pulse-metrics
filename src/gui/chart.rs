use gpui::{
    App, Bounds, DispatchPhase, Hsla, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, PathBuilder,
    Pixels, Point as Position, Styled, Window, canvas, fill, point, px, size,
};

use super::history::{Period, Point};

const LINE_WIDTH: Pixels = px(1.5);
const HAIRLINE: Pixels = px(1.0);
const MARKER_SIZE: Pixels = px(7.0);
const AREA_OPACITY: f32 = 0.08;

#[derive(Clone, Copy, PartialEq)]
pub enum Area {
    /// Tints what lies below the line. Only readable for one line of a chart.
    Tinted,
    Empty,
}

pub struct Series {
    pub color: Hsla,
    pub area: Area,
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
                let positions: Vec<_> = line.iter().map(|point| self.position(*point, bounds)).collect();
                if series.area == Area::Tinted {
                    paint_area(&positions, bounds.bottom(), series.color, window);
                }
                paint_line(&positions, series.color, window);
            }
        }
        if let Some((moment, color)) = self.marker {
            self.paint_marker(moment, color, bounds, window);
        }
    }

    fn paint_marker(&self, moment: f64, color: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
        let left = self.position(Point { unix_seconds: moment, value: 0.0 }, bounds).x;
        let line = Bounds::new(point(left, bounds.top()), size(HAIRLINE, bounds.size.height));
        window.paint_quad(fill(line, color.opacity(0.6)));
        for series in &self.series {
            if let Some(value) = series.at(moment) {
                let center = self.position(value, bounds);
                let dot = Bounds::centered_at(center, size(MARKER_SIZE, MARKER_SIZE));
                window.paint_quad(fill(dot, series.color).corner_radii(MARKER_SIZE / 2.0));
            }
        }
    }

    fn position(&self, data: Point, bounds: Bounds<Pixels>) -> Position<Pixels> {
        let across = (data.unix_seconds - self.period.start) / self.period.seconds();
        let share = (data.value / self.limit).clamp(0.0, 1.0) as f32;
        // Half a line stays inside, otherwise the highest and lowest values would be cut off.
        let height = bounds.size.height - LINE_WIDTH;
        let top = bounds.bottom() - LINE_WIDTH / 2.0 - height * share;
        point(bounds.left() + bounds.size.width * across as f32, top)
    }
}

fn paint_line(positions: &[Position<Pixels>], color: Hsla, window: &mut Window) {
    let [first, rest @ ..] = positions else { return };
    let mut path = PathBuilder::stroke(LINE_WIDTH);
    path.move_to(*first);
    rest.iter().for_each(|position| path.line_to(*position));
    paint(path, color, window);
}

fn paint_area(positions: &[Position<Pixels>], bottom: Pixels, color: Hsla, window: &mut Window) {
    let [first, .., last] = positions else { return };
    let mut path = PathBuilder::fill();
    path.move_to(point(first.x, bottom));
    positions.iter().for_each(|position| path.line_to(*position));
    path.line_to(point(last.x, bottom));
    path.close();
    paint(path, color.opacity(AREA_OPACITY), window);
}

/// A path without any area, such as a single point, cannot be built and has nothing to show.
fn paint(path: PathBuilder, color: Hsla, window: &mut Window) {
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
