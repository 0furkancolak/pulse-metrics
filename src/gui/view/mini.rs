//! A strip for a corner of the desktop.

use gpui::{
    Context, Div, ParentElement, Pixels, Size, StatefulInteractiveElement, Styled, Window, div, px, size,
};

use super::chrome::{handle, toolbar_frame};
use super::tiles::right_text;
use super::widgets::{Tip, icon_button, level_color, meter, secondary, small_icon};
use super::{View, on_click};
use crate::gui::assets::Icon;
use crate::gui::keys::Command;
use crate::gui::level::Level;
use crate::gui::scale::format_known;
use crate::gui::state::Traffic;
use crate::gui::theme::Colors;
use crate::snapshot::Snapshot;
use crate::units::format_rate;

/// Below this the panels have no room.
const SMALLEST_BOARD: Size<Pixels> = size(px(320.0), px(240.0));

/// Shrinking the window by hand has the same effect as asking for the mini window.
pub fn is_too_small_for_board(window_size: Size<Pixels>) -> bool {
    window_size.width < SMALLEST_BOARD.width || window_size.height < SMALLEST_BOARD.height
}

impl View {
    pub fn mini(&self, snapshot: &Snapshot, window: &Window, colors: Colors, cx: &mut Context<Self>) -> Div {
        let sample = self.dashboard.described_sample();
        let cpu = sample.map_or(0.0, |sample| sample.cpu_ratio);
        let memory = sample.map_or(0.0, |sample| sample.memory_ratio(snapshot.memory.total_bytes));
        let flow = sample.and_then(|sample| self.dashboard.flow(Traffic::Network, sample));
        let rate = |arrow, bytes: Option<f64>| {
            div()
                .flex()
                .items_center()
                .gap_1()
                .whitespace_nowrap()
                .child(small_icon(arrow, colors.muted))
                .child(format_known(bytes, format_rate))
        };
        let tip = Tip::new("Full window").with_shortcut("N");
        let expand = icon_button("full-size", Icon::FullSize, None, tip, colors)
            .on_click(on_click(Command::ToggleMini, cx));
        let traffic = div()
            .flex()
            .flex_1()
            .justify_end()
            .gap_3()
            .child(rate(Icon::Incoming, flow.map(|flow| flow.incoming)))
            .child(rate(Icon::Outgoing, flow.map(|flow| flow.outgoing)));
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(toolbar_frame(window, colors).child(handle()).child(expand))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .flex_col()
                    .justify_around()
                    .px_3()
                    .py_1()
                    .child(share_row("CPU", cpu, colors))
                    .child(share_row("Memory", memory, colors))
                    .child(row("Network", colors).child(traffic)),
            )
    }
}

fn row(name: &'static str, colors: Colors) -> Div {
    div().flex().items_center().gap_2().child(secondary(name, colors).w(px(52.0)).flex_none())
}

fn share_row(name: &'static str, ratio: f64, colors: Colors) -> Div {
    let color = level_color(Level::of_used_ratio(ratio), colors);
    row(name, colors)
        .child(meter(ratio, color, colors).flex_1())
        .child(right_text(format!("{:.0}%", ratio * 100.0)).w(px(40.0)))
}
