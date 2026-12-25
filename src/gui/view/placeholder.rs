//! What fills the window while there is nothing measured to show.

use gpui::{Context, Div, FontWeight, ParentElement, StatefulInteractiveElement, Styled, div, px};

use super::View;
use super::widgets::{SECTION_TEXT, icon, primary_button};
use crate::gui::assets::Icon;
use crate::gui::theme::Colors;

pub fn loading(colors: Colors) -> Div {
    message(Icon::App, "Taking the first measurement", "The charts appear in about a second.".into(), colors)
}

impl View {
    pub fn failure(&self, problem: &str, colors: Colors, cx: &mut Context<Self>) -> Div {
        message(Icon::Critical, "Measuring is not possible", problem.to_owned(), colors).child(
            primary_button(Icon::Retry, "Try again", "R", colors)
                .on_click(cx.listener(|view, _, _, cx| view.retry(cx))),
        )
    }
}

fn message(message_icon: Icon, title: &'static str, explanation: String, colors: Colors) -> Div {
    let mark = div()
        .flex()
        .items_center()
        .justify_center()
        .size(px(48.0))
        .rounded_full()
        .border_1()
        .border_color(colors.border)
        .bg(colors.surface)
        .child(icon(message_icon, colors.muted).size(px(24.0)));
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_3()
        .p_6()
        .child(mark)
        .child(div().text_size(SECTION_TEXT).font_weight(FontWeight::SEMIBOLD).child(title))
        .child(div().max_w(px(420.0)).text_center().text_color(colors.muted).child(explanation))
}
