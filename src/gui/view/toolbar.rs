use gpui::{
    Context, Div, FontWeight, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div, px,
};

use super::View;
use super::widgets::{APP_TITLE_TEXT, button_group, group_button, icon, icon_button, secondary};
use crate::gui::APP_NAME;
use crate::gui::assets::Icon;
use crate::gui::layout::Columns;
use crate::gui::state::TimeRange;
use crate::gui::theme::Colors;
use crate::units::format_duration;

impl View {
    pub fn toolbar(&self, columns: Columns, colors: Colors, cx: &mut Context<Self>) -> impl IntoElement {
        // One column leaves no room for more than the controls.
        let uptime = if columns == Columns::One { None } else { self.uptime(colors) };
        div()
            .flex()
            .flex_none()
            .flex_wrap()
            .items_center()
            .gap_x_4()
            .gap_y_2()
            .px_4()
            .py_3()
            .border_b_1()
            .border_color(colors.border)
            .bg(colors.surface)
            .child(app_title(colors))
            .child(
                div()
                    .flex()
                    .flex_grow_1()
                    .justify_end()
                    .items_center()
                    .gap_3()
                    .children(uptime)
                    .child(self.range_buttons(colors, cx))
                    .child(
                        icon_button(self.theme.icon(), self.theme.label(), "T", colors)
                            .on_click(cx.listener(|view, _, _, cx| view.switch_theme(cx))),
                    ),
            )
    }

    fn range_buttons(&self, colors: Colors, cx: &mut Context<Self>) -> Div {
        let buttons = TimeRange::ALL.map(|range| {
            group_button(range.label(), range.shortcut(), self.dashboard.range == range, colors)
                .on_click(cx.listener(move |view, _, _, cx| view.show_range(range, cx)))
        });
        button_group(buttons, colors)
    }

    fn uptime(&self, colors: Colors) -> Option<Div> {
        let seconds = self.dashboard.latest()?.uptime_seconds?;
        let text = format!("Up {}", format_duration(seconds));
        Some(
            div()
                .flex()
                .min_w_0()
                .items_center()
                .gap_1()
                .child(icon(Icon::Uptime, colors.muted).size(px(14.0)))
                .child(secondary(text, colors)),
        )
    }
}

fn app_title(colors: Colors) -> Div {
    let mark = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(28.0))
        .rounded(px(6.0))
        .bg(colors.accent)
        .child(icon(Icon::App, colors.on_accent));
    let name = div().text_size(APP_TITLE_TEXT).font_weight(FontWeight::SEMIBOLD).line_height(px(28.0));
    div().flex().flex_none().items_center().gap_2().child(mark).child(name.child(APP_NAME))
}
