//! A strip for a corner of the desktop.

use gpui::{
    Context, Div, FontWeight, ParentElement, Pixels, Size, StatefulInteractiveElement, Styled, div, px, size,
};

use super::View;
use super::widgets::{SECONDARY_TEXT, icon, icon_button, ring, secondary};
use crate::gui::assets::Icon;
use crate::gui::scale::format_known;
use crate::gui::state::Traffic;
use crate::gui::theme::Colors;
use crate::snapshot::Snapshot;
use crate::units::format_rate;

/// Below this the board has no room.
const SMALLEST_BOARD: Size<Pixels> = size(px(320.0), px(240.0));
const RING_SIZE: Pixels = px(72.0);

/// Shrinking the window by hand has the same effect as asking for the mini window.
pub fn is_too_small_for_board(window_size: Size<Pixels>) -> bool {
    window_size.width < SMALLEST_BOARD.width || window_size.height < SMALLEST_BOARD.height
}

impl View {
    pub fn mini(&self, snapshot: &Snapshot, colors: Colors, cx: &mut Context<Self>) -> Div {
        let sample = self.dashboard.described_sample();
        let cpu = sample.map_or(0.0, |sample| sample.cpu_ratio);
        let memory = sample.map_or(0.0, |sample| sample.memory_ratio(snapshot.memory.total_bytes));
        let flow = sample.and_then(|sample| self.dashboard.flow(Traffic::Network, sample));
        let rate = |arrow, color, bytes: Option<f64>| {
            div()
                .flex()
                .items_center()
                .gap_1()
                .text_size(SECONDARY_TEXT)
                .whitespace_nowrap()
                .child(icon(arrow, color).size(px(12.0)))
                .child(format_known(bytes, short_rate))
        };
        let expand = icon_button(Icon::FullSize, "Full window", Some("N"), colors)
            .on_click(cx.listener(|view, _, window, cx| view.toggle_mini(window, cx)));
        let side = div()
            .flex_1()
            .min_w_0()
            .h(RING_SIZE)
            .flex()
            .flex_col()
            .justify_between()
            .child(div().flex().justify_end().mt(px(-8.0)).child(expand))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(rate(Icon::Incoming, colors.accent, flow.map(|flow| flow.incoming)))
                    .child(rate(Icon::Outgoing, colors.second_series, flow.map(|flow| flow.outgoing))),
            );
        div()
            .size_full()
            .flex()
            .items_center()
            .gap_2()
            .px_3()
            .child(labeled_ring("CPU", cpu, colors))
            .child(labeled_ring("Memory", memory, colors))
            .child(side)
    }
}

/// Without decimals, there is no room for them.
fn short_rate(bytes_per_second: f64) -> String {
    let text = format_rate(bytes_per_second);
    match (text.split_once('.'), text.split_once(' ')) {
        (Some((whole, _)), Some((_, unit))) => format!("{whole} {unit}"),
        _ => text,
    }
}

fn labeled_ring(name: &'static str, ratio: f64, colors: Colors) -> Div {
    let number = div()
        .text_size(px(20.0))
        .line_height(px(24.0))
        .font_weight(FontWeight::SEMIBOLD)
        .child(format!("{:.0}%", ratio * 100.0));
    div()
        .flex()
        .flex_col()
        .flex_none()
        .items_center()
        .child(ring(ratio, colors, number).size(RING_SIZE))
        .child(secondary(name, colors).mt(px(-8.0)))
}
