//! What fills the window while there is nothing measured to show.

use gpui::{
    AnyElement, Context, Div, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div, px,
};

use super::widgets::{Tip, primary_button, title};
use super::{View, on_click};
use crate::gui::keys::Command;
use crate::gui::theme::Colors;

pub fn loading(colors: Colors) -> Div {
    let explanation = "This window shows how busy the processor, memory, disks and network of this computer \
        are, and which processes cause it. The first values appear in about a second.";
    message("Taking the first measurement", explanation.into(), None, colors)
}

impl View {
    pub fn nothing_shown(&self, colors: Colors, cx: &mut Context<Self>) -> Div {
        let tip = Tip::new("Arrange panels").with_shortcut("L");
        let arrange = primary_button("Choose panels", tip, colors);
        let arrange = arrange.on_click(on_click(Command::ToggleArranging, cx));
        let explanation = "Measuring goes on. The panels can be shown again at any time.".into();
        message("Every panel is hidden", explanation, Some(arrange.into_any_element()), colors)
    }

    pub fn failure(&self, problem: &str, colors: Colors, cx: &mut Context<Self>) -> Div {
        let tip = Tip::new("Start measuring again").with_shortcut("R");
        let retry = primary_button("Try again", tip, colors).on_click(on_click(Command::Retry, cx));
        message("Measuring is not possible", problem.to_owned(), Some(retry.into_any_element()), colors)
    }
}

fn message(heading: &'static str, explanation: String, action: Option<AnyElement>, colors: Colors) -> Div {
    div()
        .w_full()
        .flex_1()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_2()
        .p_4()
        .child(title(heading).flex_none().max_w_full())
        .child(div().flex_none().max_w(px(420.0)).text_center().text_color(colors.muted).child(explanation))
        .children(action.map(|action| div().pt_2().child(action)))
}
