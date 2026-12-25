use gpui::{
    Context, Div, ElementId, Hsla, InteractiveElement, ParentElement, Pixels, Stateful,
    StatefulInteractiveElement, Styled, div, px,
};

use super::View;
use crate::gui::chart::{Chart, Fill, Series};
use crate::gui::history::Sample;
use crate::gui::scale::Axis;
use crate::gui::theme::Colors;

const MIN_CHART_HEIGHT: Pixels = px(88.0);
const AXIS_WIDTH: Pixels = px(60.0);
const AXIS_TEXT: Pixels = px(11.0);
const LABEL_HEIGHT: Pixels = px(16.0);

impl View {
    pub fn line(&self, color: Hsla, value: impl Fn(&Sample) -> Option<f64>) -> Series {
        Series { color, lines: self.dashboard.history.lines(self.dashboard.oldest_visible(), value) }
    }

    /// A chart with labels on both axes that takes whatever height its card has left.
    pub fn chart_with_axes(
        &self,
        id: &'static str,
        series: Vec<Series>,
        axis: Axis,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> Div {
        let plot = self.plot(id, series, axis.limit, colors, cx).size_full();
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
        let time_labels =
            div().pl(AXIS_WIDTH).ml_2().flex().justify_between().children(self.dashboard.range.axis_labels());
        div()
            .flex_1()
            .flex()
            .flex_col()
            .text_size(AXIS_TEXT)
            .line_height(LABEL_HEIGHT)
            .text_color(colors.muted)
            .child(
                div().flex_1().min_h(MIN_CHART_HEIGHT).flex().gap_2().child(value_labels).child(inset_plot),
            )
            .child(time_labels)
    }

    pub fn plot(
        &self,
        id: impl Into<ElementId>,
        series: Vec<Series>,
        limit: f64,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let chart = Chart {
            fill: if series.len() == 1 { Fill::Wash } else { Fill::None },
            series,
            oldest: self.dashboard.oldest_visible(),
            newest: self.dashboard.newest_visible(),
            limit,
            grid: colors.border,
            marker: self.dashboard.pointed_sample().map(|sample| (sample.unix_seconds, colors.muted)),
        };
        let view = cx.entity();
        let element = chart.into_element(move |position, cx| {
            view.update(cx, |view, cx| view.move_pointer(Some(position), cx));
        });
        let on_hover = cx.listener(|view, is_over: &bool, _, cx| {
            if !is_over {
                view.move_pointer(None, cx);
            }
        });
        div().id(id).on_hover(on_hover).child(element)
    }
}
