use gpui::{
    Context, Div, ElementId, InteractiveElement, IntoElement, ParentElement, Pixels, Stateful,
    StatefulInteractiveElement, Styled, div, px,
};

use super::View;
use crate::gui::chart::{Chart, Direction, Mark, Series, hover_layer};
use crate::gui::heat::HeatMap;
use crate::gui::history::Sample;
use crate::gui::scale::{Axis, rate_axis};
use crate::gui::state::Traffic;
use crate::gui::theme::Colors;

const MIN_DETAIL_HEIGHT: Pixels = px(200.0);
const AXIS_WIDTH: Pixels = px(68.0);
const AXIS_TEXT: Pixels = px(11.0);
const LABEL_HEIGHT: Pixels = px(16.0);
/// Top, middle and bottom, where the axis labels are.
const LABELED_LINES: &[f32] = &[0.0, 0.5, 1.0];
const MIDDLE_LINE: &[f32] = &[0.5];

impl View {
    pub fn area(&self, colors: Colors, value: impl Fn(&Sample) -> Option<f64>) -> Series {
        Series {
            color: colors.accent,
            direction: Direction::Up,
            mark: Mark::Area,
            lines: self.dashboard.history.lines(self.dashboard.visible(), value),
        }
    }

    /// Incoming above and outgoing below the middle. Disks work in bursts, which bars show better.
    pub fn mirrored(&self, traffic: Traffic, colors: Colors) -> Vec<Series> {
        let mark = match traffic {
            Traffic::Disk => Mark::Bars,
            Traffic::Network => Mark::Area,
        };
        let flow = |sample: &Sample| self.dashboard.flow(traffic, sample);
        let incoming = self.area(colors, |sample| Some(flow(sample)?.incoming));
        let outgoing = self.area(colors, |sample| Some(flow(sample)?.outgoing));
        vec![
            Series { mark, ..incoming },
            Series { mark, color: colors.second_series, direction: Direction::Down, ..outgoing },
        ]
    }

    /// A chart without labels, for tiles that name their value elsewhere.
    pub fn bare_chart(
        &self,
        id: &'static str,
        series: Vec<Series>,
        limit: f64,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let is_mirrored = series.iter().any(|series| series.direction == Direction::Down);
        let grid_positions = if is_mirrored { MIDDLE_LINE } else { &[] };
        let chart = self.chart(series, limit, grid_positions, colors);
        self.with_time_cursor(id, chart.into_element(), cx)
    }

    pub fn labeled_chart(
        &self,
        id: &'static str,
        series: Vec<Series>,
        axis: Axis,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> Div {
        let chart = self.chart(series, axis.limit, LABELED_LINES, colors);
        let plot = self.with_time_cursor(id, chart.into_element(), cx).size_full();
        // Half a label of space centers the outer labels on their grid lines.
        let inset_plot = div().flex_1().min_w_0().py(LABEL_HEIGHT / 2.0).child(plot);
        let value_labels = div()
            .w(AXIS_WIDTH)
            .flex_none()
            .flex()
            .flex_col()
            .justify_between()
            .items_end()
            .children(axis.labels);
        div()
            .flex_1()
            .min_h(MIN_DETAIL_HEIGHT)
            .flex()
            .flex_col()
            .text_size(AXIS_TEXT)
            .line_height(LABEL_HEIGHT)
            .text_color(colors.muted)
            .child(div().flex_1().min_h_0().flex().gap_2().child(value_labels).child(inset_plot))
            .child(self.time_labels().pl(AXIS_WIDTH).ml_2())
    }

    pub fn time_labels(&self) -> Div {
        div().flex().flex_none().justify_between().children(self.dashboard.time_labels())
    }

    pub fn heat_map(
        &self,
        id: &'static str,
        max_columns: usize,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let visible = self.dashboard.visible();
        let marker = self.dashboard.pointed_sample().map(|sample| {
            let position = (sample.unix_seconds - visible.start) / visible.seconds();
            (position, colors.ink)
        });
        let map = HeatMap {
            rows: self.dashboard.core_heat(max_columns),
            hot: colors.accent,
            empty: colors.raised,
            marker,
        };
        self.with_time_cursor(id, map.into_element(), cx)
    }

    fn chart(
        &self,
        series: Vec<Series>,
        limit: f64,
        grid_positions: &'static [f32],
        colors: Colors,
    ) -> Chart {
        Chart {
            series,
            period: self.dashboard.visible(),
            limit,
            grid_positions,
            grid: colors.border,
            marker: self.dashboard.pointed_sample().map(|sample| (sample.unix_seconds, colors.ink)),
        }
    }

    /// Everything that shows time moves the same cursor.
    fn with_time_cursor(
        &self,
        id: impl Into<ElementId>,
        content: impl IntoElement,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let view = cx.entity();
        let layer = hover_layer(move |position, cx| {
            view.update(cx, |view, cx| view.move_cursor(Some(position), cx));
        });
        let on_hover = cx.listener(|view, is_over: &bool, _, cx| {
            if !is_over {
                view.move_cursor(None, cx);
            }
        });
        div().id(id).relative().on_hover(on_hover).child(content).child(layer)
    }
}

pub fn mirrored_limit(series: &[Series]) -> Axis {
    rate_axis(series.iter().map(Series::peak).fold(0.0, f64::max))
}
