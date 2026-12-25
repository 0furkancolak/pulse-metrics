use gpui::{
    Context, Div, ElementId, Hsla, InteractiveElement, IntoElement, ParentElement, Pixels, Stateful,
    StatefulInteractiveElement, Styled, div, px,
};

use super::View;
use super::widgets::SMALL_TEXT;
use crate::gui::chart::{Area, Chart, Series, hover_layer};
use crate::gui::history::Sample;
use crate::gui::scale::{Axis, rate_axis};
use crate::gui::state::Traffic;
use crate::gui::theme::Colors;

const AXIS_WIDTH: Pixels = px(60.0);
const LABEL_HEIGHT: Pixels = px(16.0);
/// Top, middle and bottom, where the axis labels are.
const LABELED_LINES: &[f32] = &[0.0, 0.5, 1.0];
const BASELINE: &[f32] = &[1.0];

impl View {
    pub fn series(&self, color: Hsla, value: impl Fn(&Sample) -> Option<f64>) -> Series {
        let lines = self.dashboard.history.lines(self.dashboard.visible(), value);
        Series { color, area: Area::Tinted, lines }
    }

    /// Incoming in the accent color and outgoing in gray, from the same baseline.
    pub fn traffic_series(&self, traffic: Traffic, colors: Colors) -> Vec<Series> {
        let flow = |sample: &Sample| self.dashboard.flow(traffic, sample);
        let incoming = self.series(colors.accent, |sample| Some(flow(sample)?.incoming));
        let outgoing = self.series(colors.muted, |sample| Some(flow(sample)?.outgoing));
        vec![Series { area: Area::Empty, ..outgoing }, Series { area: Area::Empty, ..incoming }]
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
            .min_h_0()
            .flex()
            .flex_col()
            .text_size(SMALL_TEXT)
            .line_height(LABEL_HEIGHT)
            .text_color(colors.muted)
            .child(div().flex_1().min_h_0().flex().gap_2().child(value_labels).child(inset_plot))
            .child(self.time_labels().pl(AXIS_WIDTH).ml_2())
    }

    pub fn time_labels(&self) -> Div {
        div().flex().flex_none().justify_between().children(self.dashboard.time_labels())
    }

    /// The usage of one core, for a row that names its value beside it.
    pub fn core_chart(&self, core: usize, colors: Colors, cx: &mut Context<Self>) -> Stateful<Div> {
        let series = self.series(colors.accent, |sample| sample.core_ratios.get(core).copied());
        let chart = self.chart(vec![series], 1.0, BASELINE, colors);
        self.with_time_cursor(("core", core), chart.into_element(), cx)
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
            marker: self.dashboard.pointed_sample().map(|sample| (sample.unix_seconds, colors.text)),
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

pub fn traffic_axis(series: &[Series]) -> Axis {
    rate_axis(series.iter().map(Series::peak).fold(0.0, f64::max))
}
