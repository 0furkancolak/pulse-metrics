//! What surrounds the board: controls above it, the remembered hour below it.

use gpui::{
    Context, Div, FontWeight, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div, px,
    relative,
};

use super::widgets::{
    CONTROL_HEIGHT, SECONDARY_TEXT, SECTION_TEXT, button_group, group_button, icon, icon_button, secondary,
    text_button,
};
use super::{Page, View};
use crate::gui::APP_NAME;
use crate::gui::assets::Icon;
use crate::gui::board::Columns;
use crate::gui::chart::{Chart, scrub_layer};
use crate::gui::export::Format;
use crate::gui::state::TimeRange;
use crate::gui::theme::Colors;
use crate::units::format_duration;

impl View {
    pub fn header(&self, columns: Columns, colors: Colors, cx: &mut Context<Self>) -> Div {
        let (range, window) = (self.range_buttons(colors, cx), self.window_buttons(colors, cx));
        let controls = div().flex().items_center().gap_2();
        let controls = match columns {
            Columns::Narrow => vec![window, range],
            Columns::Medium | Columns::Wide => vec![controls.child(range).child(window)],
        };
        div()
            .flex()
            .flex_none()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap_x_4()
            .gap_y_2()
            .px_4()
            .pt_3()
            .child(self.heading(columns, colors, cx))
            .children(controls)
    }

    fn heading(&self, columns: Columns, colors: Colors, cx: &mut Context<Self>) -> Div {
        let (start, title) = match self.page {
            Page::Detail(tile) => {
                let back = icon_button(Icon::Back, "Back to the panel", Some("Esc"), colors);
                let back = back.on_click(cx.listener(|view, _, window, cx| view.go_back(window, cx)));
                (back.into_any_element(), tile.title())
            }
            Page::Board | Page::Arranging => (icon(Icon::App, colors.accent).into_any_element(), APP_NAME),
        };
        let uptime = self.dashboard.latest().and_then(|snapshot| snapshot.uptime_seconds);
        let uptime = uptime.filter(|_| columns == Columns::Wide);
        div()
            .flex()
            .h(CONTROL_HEIGHT)
            .items_center()
            .gap_2()
            .child(start)
            .child(div().text_size(SECTION_TEXT).font_weight(FontWeight::SEMIBOLD).child(title))
            .child(self.moment(colors))
            .children(uptime.map(|seconds| secondary(format!("Up {}", format_duration(seconds)), colors)))
    }

    /// Which moment all values belong to.
    fn moment(&self, colors: Colors) -> Div {
        let described = self.dashboard.described_moment();
        let is_pointed = self.dashboard.pointed_sample().is_some();
        let (color, text) = match (self.dashboard.is_held(), is_pointed) {
            (true, _) => (colors.warning, format!("Paused, {described}")),
            (false, true) => (colors.ink, described),
            (false, false) => (colors.accent, "Live".to_owned()),
        };
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(6.0))
            .h(px(24.0))
            .px_2()
            .rounded_full()
            .bg(colors.surface)
            .text_size(SECONDARY_TEXT)
            .child(div().size(px(6.0)).rounded_full().bg(color))
            .child(text)
    }

    fn range_buttons(&self, colors: Colors, cx: &mut Context<Self>) -> Div {
        let buttons = TimeRange::ALL.map(|range| {
            group_button(range.label(), range.shortcut(), self.dashboard.range == range, colors)
                .on_click(cx.listener(move |view, _, _, cx| view.show_range(range, cx)))
        });
        button_group(buttons, colors)
    }

    fn window_buttons(&self, colors: Colors, cx: &mut Context<Self>) -> Div {
        let (hold_icon, hold_label) =
            if self.dashboard.is_held() { (Icon::Resume, "Follow live") } else { (Icon::Pause, "Pause") };
        let hold = icon_button(hold_icon, hold_label, Some("Space"), colors)
            .on_click(cx.listener(|view, _, _, cx| view.toggle_hold(cx)));
        let (arrange_icon, arrange_label) = if self.page == Page::Arranging {
            (Icon::Done, "Finish arranging")
        } else {
            (Icon::Arrange, "Arrange tiles")
        };
        let arrange = icon_button(arrange_icon, arrange_label, Some("L"), colors)
            .on_click(cx.listener(|view, _, _, cx| view.toggle_arranging(cx)));
        let mini = icon_button(Icon::Mini, "Mini window", Some("N"), colors)
            .on_click(cx.listener(|view, _, window, cx| view.toggle_mini(window, cx)));
        let theme = icon_button(self.theme.icon(), self.theme.label(), Some("T"), colors)
            .on_click(cx.listener(|view, _, _, cx| view.switch_theme(cx)));
        div().flex().flex_none().child(hold).child(arrange).child(mini).child(theme)
    }

    /// Alerts and messages, which push the board down instead of covering it.
    pub fn banners(&self, colors: Colors, cx: &mut Context<Self>) -> Div {
        let alerts = self.dashboard.alerts.iter().map(|alert| {
            banner(Icon::Warning, alert.to_string(), colors)
                .bg(colors.warning)
                .text_color(colors.page)
                .font_weight(FontWeight::SEMIBOLD)
        });
        let notice = self.notice.as_ref().map(|notice| {
            let close = icon_button(Icon::Close, "Dismiss", None, colors)
                .on_click(cx.listener(|view, _, _, cx| view.dismiss_notice(cx)));
            banner(Icon::App, notice.clone(), colors).bg(colors.raised).child(close)
        });
        div().flex().flex_col().flex_none().gap_1().px_4().pt_2().children(alerts).children(notice)
    }

    pub fn footer(&self, columns: Columns, colors: Colors, cx: &mut Context<Self>) -> Div {
        let timeline = self.timeline(colors, cx).into_any_element();
        let save = |label, explanation, shortcut, format| {
            text_button(label, explanation, Some(shortcut), colors)
                .on_click(cx.listener(move |view, _, _, cx| view.export(format, cx)))
        };
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap_3()
            .px_4()
            .py_2()
            .bg(colors.surface)
            .children((columns != Columns::Narrow).then(|| secondary("Last hour", colors).flex_none()))
            .child(timeline)
            .child(
                div()
                    .flex()
                    .flex_none()
                    .gap_1()
                    .child(save("Save CSV", "Save the visible time as CSV", "S", Format::Csv))
                    .child(save("Save JSON", "Save the visible time as JSON", "J", Format::Json)),
            )
    }

    /// CPU usage of everything remembered, with a frame around what the board shows.
    fn timeline(&self, colors: Colors, cx: &mut Context<Self>) -> impl IntoElement {
        let remembered = self.dashboard.remembered();
        let visible = self.dashboard.visible();
        let across =
            |moment: f64| ((moment - remembered.start) / remembered.seconds()).clamp(0.0, 1.0) as f32;
        let (left, right) = (across(visible.start), across(visible.end));
        let mut series = self.area(colors, |sample| Some(sample.cpu_ratio));
        series.lines = self.dashboard.history.lines(remembered, |sample| Some(sample.cpu_ratio));
        series.color = colors.muted;
        let chart = Chart {
            series: vec![series],
            period: remembered,
            limit: 1.0,
            grid_positions: &[1.0],
            grid: colors.border,
            marker: None,
        };
        let frame = div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(relative(left))
            .w(relative(right - left))
            .min_w(px(6.0))
            .rounded(px(4.0))
            .border_1()
            .border_color(colors.accent)
            .bg(colors.accent.opacity(0.14));
        let view = cx.entity();
        let scrub = scrub_layer(move |position, cx| view.update(cx, |view, cx| view.look_at(position, cx)));
        div()
            .relative()
            .flex_1()
            .min_w_0()
            .h(px(36.0))
            .cursor_pointer()
            .child(chart.into_element())
            .child(frame)
            .child(scrub)
    }
}

fn banner(banner_icon: Icon, text: String, colors: Colors) -> Div {
    let ink = if banner_icon == Icon::Warning { colors.page } else { colors.accent };
    div()
        .flex()
        .items_center()
        .gap_2()
        .min_h(px(36.0))
        .px_3()
        .rounded(px(12.0))
        .child(icon(banner_icon, ink))
        .child(div().flex_1().min_w_0().child(text))
}
