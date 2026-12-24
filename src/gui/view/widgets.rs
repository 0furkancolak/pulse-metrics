use gpui::{
    Div, InteractiveElement, IntoElement, ParentElement, Pixels, Role, SharedString, Stateful,
    StatefulInteractiveElement, Styled, div, px, relative,
};

use crate::gui::theme::Colors;

const METER_HEIGHT: Pixels = px(8.0);

pub fn option_button(label: &'static str, selected: bool, colors: Colors) -> Stateful<Div> {
    div()
        .id(label)
        .role(Role::Button)
        .aria_label(label)
        .tab_index(0)
        .px_2()
        .py_1()
        .rounded_md()
        .border_1()
        .border_color(colors.border)
        .cursor_pointer()
        .bg(if selected { colors.selected } else { colors.surface })
        .hover(|style| style.bg(colors.selected))
        .focus_visible(|style| style.border_color(colors.first_series))
        .child(label)
}

/// A titled box that shares a row with others while there is room.
pub fn card(title: impl Into<SharedString>, detail: impl IntoElement, colors: Colors) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_grow_1()
        .flex_basis(px(440.0))
        .min_w_0()
        .gap_2()
        .p_3()
        .rounded_lg()
        .border_1()
        .border_color(colors.border)
        .bg(colors.surface)
        .child(div().font_weight(gpui::FontWeight::SEMIBOLD).child(title.into()))
        .child(detail)
}

pub fn legend_entry(color: gpui::Hsla, text: String) -> Div {
    div().flex().items_center().gap_1().child(div().w_3().h(px(3.0)).rounded_full().bg(color)).child(text)
}

pub fn meter(ratio: f64, colors: Colors) -> Div {
    let filled = relative(ratio.clamp(0.0, 1.0) as f32);
    div()
        .w_full()
        .h(METER_HEIGHT)
        .rounded_full()
        .bg(colors.meter_track)
        .child(div().h_full().w(filled).rounded_full().bg(colors.first_series))
}
