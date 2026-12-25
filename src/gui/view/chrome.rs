//! What surrounds the panels: the toolbar, the time bar, the alerts and the status bar.

use gpui::{
    AnyElement, Context, Div, InteractiveElement, IntoElement, MouseButton, ParentElement, Pixels, Role,
    Stateful, StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px, relative,
};

use super::widgets::{
    BAR_HEIGHT, Choice, ROW_HEIGHT, SMALL_TEXT, Tip, choice, icon, icon_button, key_label, secondary, title,
};
use super::{Page, View, on_click};
use crate::gui::APP_NAME;
use crate::gui::assets::Icon;
use crate::gui::board::Columns;
use crate::gui::chart::{Chart, scrub_layer};
use crate::gui::keys::{Command, shortcut_label};
use crate::gui::state::TimeRange;
use crate::gui::theme::Colors;
use crate::snapshot::Snapshot;
use crate::units::{format_bytes, format_count, format_duration, format_percent};

/// For the buttons that macOS draws into the transparent title bar.
const WINDOW_BUTTONS_WIDTH: Pixels = px(76.0);
const SEARCH_HINT: &str = "Search processes";

impl View {
    pub fn toolbar(&self, columns: Columns, window: &Window, colors: Colors, cx: &mut Context<Self>) -> Div {
        let search = match columns {
            Columns::Narrow if !self.search_focus.is_focused(window) => {
                let tip = Tip::new(SEARCH_HINT).with_shortcut(shortcut_label(Command::SearchProcesses));
                icon_button("search-button", Icon::Search, None, tip, colors)
                    .on_click(on_click(Command::SearchProcesses, cx))
            }
            Columns::Narrow => self.search_field(window, colors, cx).w(px(140.0)),
            Columns::Medium | Columns::Wide => self.search_field(window, colors, cx).w(px(240.0)),
        };
        let more = icon_button("more", Icon::More, None, Tip::new("More actions"), colors);
        toolbar_frame(window, colors)
            .children(self.heading(colors, cx))
            .child(handle())
            .child(search)
            .child(self.pause_button(columns, colors, cx))
            .child(more.on_click(on_click(Command::ToggleMenu, cx)))
    }

    /// While there is nothing to control.
    pub fn bare_toolbar(&self, window: &Window, colors: Colors) -> Div {
        toolbar_frame(window, colors).child(title(APP_NAME)).child(handle())
    }

    /// What the window shows, and which moment all values belong to.
    fn heading(&self, colors: Colors, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let name = match self.page {
            Page::Board => "This computer",
            Page::Arranging => "Arrange panels",
            Page::Detail(tile) => tile.title(),
        };
        let back = (self.page != Page::Board).then(|| {
            let (label, command) = match self.page {
                Page::Arranging => ("Finish arranging", Command::ToggleArranging),
                _ => ("Back to all panels", Command::GoBack),
            };
            let tip = Tip::new(label).with_shortcut("Esc");
            icon_button("back", Icon::Back, None, tip, colors).on_click(on_click(command, cx))
        });
        let described = self.dashboard.described_moment();
        let moment = match (self.dashboard.is_held(), self.dashboard.pointed_sample()) {
            (true, _) => format!("Paused, {described}"),
            (false, Some(_)) => described,
            (false, None) => "Live".to_owned(),
        };
        let parts = [
            back.map(IntoElement::into_any_element),
            Some(title(name).px_1().into_any_element()),
            Some(secondary(moment, colors).into_any_element()),
        ];
        parts.into_iter().flatten().collect()
    }

    fn pause_button(&self, columns: Columns, colors: Colors, cx: &mut Context<Self>) -> Stateful<Div> {
        let (button_icon, label, tip) = if self.dashboard.is_held() {
            (Icon::Resume, "Follow live", "Go back to the present")
        } else {
            (Icon::Pause, "Pause", "Keep this moment on screen, measuring goes on")
        };
        let label = (columns != Columns::Narrow).then_some(label);
        icon_button("pause", button_icon, label, Tip::new(tip).with_shortcut("Space"), colors)
            .on_click(on_click(Command::TogglePause, cx))
    }

    fn search_field(&self, window: &Window, colors: Colors, cx: &mut Context<Self>) -> Stateful<Div> {
        let is_active = self.search_focus.is_focused(window);
        let query = self.dashboard.process_list.query();
        let hint = div().min_w_0().truncate().text_color(colors.muted).child(SEARCH_HINT);
        // The end of a long text is where the caret is.
        let typed = div().min_w_0().overflow_hidden().whitespace_nowrap().text_ellipsis_start();
        let caret = div().w(px(1.0)).h(px(16.0)).flex_none().bg(colors.text);
        let keys = if is_active { "Esc".to_owned() } else { shortcut_label(Command::SearchProcesses) };
        div()
            .id("search")
            .role(Role::SearchInput)
            .aria_label(SEARCH_HINT)
            .track_focus(&self.search_focus)
            .on_key_down(cx.listener(Self::type_into_search))
            .on_click(cx.listener(|view, _, window, cx| view.search_processes(window, cx)))
            .cursor_text()
            .flex()
            .flex_none()
            .h(ROW_HEIGHT)
            .items_center()
            .gap_2()
            .px_2()
            .rounded(px(4.0))
            .border_1()
            .border_color(if is_active { colors.accent } else { colors.border })
            .bg(colors.panel)
            .child(icon(Icon::Search, colors.muted))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .when(!query.is_empty(), |line| line.child(typed.child(query.to_owned())))
                    .when(is_active, |line| line.child(caret))
                    .when(query.is_empty(), |line| line.child(hint)),
            )
            .child(key_label(keys, colors))
    }

    /// The remembered hour, and how much of it the charts show.
    pub fn time_bar(&self, columns: Columns, colors: Colors, cx: &mut Context<Self>) -> Div {
        let is_narrow = columns == Columns::Narrow;
        let ranges = TimeRange::ALL.map(|range| {
            let command = Command::ShowRange(range);
            let tip = Tip::new(format!("Show {}", range.label())).with_shortcut(shortcut_label(command));
            choice(range.label(), range.label(), Choice::when(self.dashboard.range == range), colors)
                .flex_none()
                .tooltip(tip.show(colors))
                .on_click(on_click(command, cx))
        });
        div()
            .flex()
            .flex_none()
            .h(BAR_HEIGHT)
            .items_center()
            .gap_3()
            .px_3()
            .border_b_1()
            .border_color(colors.border)
            .bg(colors.window)
            .children((!is_narrow).then(|| secondary("CPU in the last hour", colors).flex_none()))
            .child(self.timeline(colors, cx))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .children((!is_narrow).then(|| secondary("Charts show", colors).pr_2()))
                    .children(ranges),
            )
    }

    /// CPU usage of everything remembered, with a frame around what the charts show.
    fn timeline(&self, colors: Colors, cx: &mut Context<Self>) -> impl IntoElement {
        let remembered = self.dashboard.remembered();
        let visible = self.dashboard.visible();
        let across =
            |moment: f64| ((moment - remembered.start) / remembered.seconds()).clamp(0.0, 1.0) as f32;
        let (left, right) = (across(visible.start), across(visible.end));
        let mut series = self.series(colors.muted, |sample| Some(sample.cpu_ratio));
        series.lines = self.dashboard.history.lines(remembered, |sample| Some(sample.cpu_ratio));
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
            .border_1()
            .border_color(colors.accent);
        let view = cx.entity();
        let scrub = scrub_layer(move |position, cx| view.update(cx, |view, cx| view.look_at(position, cx)));
        div()
            .id("timeline")
            .relative()
            .flex_1()
            .min_w_0()
            .h(ROW_HEIGHT)
            .cursor_pointer()
            .tooltip(Tip::new("Click a moment to look back at it").show(colors))
            .child(chart.into_element())
            .child(frame)
            .child(scrub)
    }

    /// One line for each exceeded limit, which pushes the panels down instead of covering them.
    pub fn alerts(&self, colors: Colors) -> Option<Div> {
        let row = |text: String| {
            div()
                .flex()
                .items_center()
                .gap_2()
                .min_h(ROW_HEIGHT)
                .px_3()
                .child(icon(Icon::Warning, colors.warning))
                .child(div().flex_1().min_w_0().child(text))
        };
        let alerts = &self.dashboard.alerts;
        (!alerts.is_empty()).then(|| {
            div()
                .flex_none()
                .border_b_1()
                .border_color(colors.border)
                .text_color(colors.warning)
                .children(alerts.iter().map(|alert| row(alert.to_string())))
        })
    }

    pub fn status_bar(
        &self,
        snapshot: &Snapshot,
        columns: Columns,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> Div {
        let uptime = snapshot.uptime_seconds.map(|seconds| format!("up {}", format_duration(seconds)));
        let processes = snapshot.processes.as_ref().map(Vec::len);
        let processes = processes.map(|count| format_count(count, "process", "processes"));
        let facts = [Some("Measured every second".to_owned()), uptime, processes];
        let facts: Vec<String> = facts.into_iter().flatten().collect();
        let own_usage = self.own_usage().filter(|_| columns != Columns::Narrow);
        div()
            .flex()
            .flex_none()
            .h(ROW_HEIGHT)
            .items_center()
            .justify_between()
            .gap_4()
            .px_3()
            .overflow_hidden()
            .border_t_1()
            .border_color(colors.border)
            .bg(colors.window)
            .text_size(SMALL_TEXT)
            .text_color(colors.muted)
            .child(div().min_w_0().truncate().child(facts.join(", ")))
            .map(|bar| match &self.notice {
                Some(notice) => bar.child(notice_line(notice, colors, cx)),
                None => bar.children(own_usage.map(|usage| div().flex_none().child(usage))),
            })
    }

    fn own_usage(&self) -> Option<String> {
        let process = self.dashboard.process(std::process::id())?;
        let (cpu, memory) = (format_percent(process.cpu_ratio), format_bytes(process.resident_bytes));
        Some(format!("This window uses {cpu} CPU and {memory}"))
    }
}

pub fn toolbar_frame(window: &Window, colors: Colors) -> Div {
    let has_window_buttons = cfg!(target_os = "macos") && !window.is_fullscreen();
    div()
        .flex()
        .flex_none()
        .h(BAR_HEIGHT)
        .pl(if has_window_buttons { WINDOW_BUTTONS_WIDTH } else { px(8.0) })
        .pr_2()
        .items_center()
        .gap_1()
        .border_b_1()
        .border_color(colors.border)
        .bg(colors.window)
}

/// Free space that moves the window, as a title bar does.
pub fn handle() -> Div {
    div().h_full().flex_1().min_w(px(8.0)).when(cfg!(target_os = "macos"), |handle| {
        handle.on_mouse_down(MouseButton::Left, |event, window, _| {
            if event.click_count > 1 {
                window.titlebar_double_click();
            } else {
                window.start_window_move();
            }
        })
    })
}

fn notice_line(notice: &str, colors: Colors, cx: &mut Context<View>) -> Stateful<Div> {
    let close = icon_button("dismiss", Icon::Close, None, Tip::new("Dismiss"), colors)
        .size(px(20.0))
        .min_w(px(20.0))
        .on_click(on_click(Command::DismissNotice, cx));
    let text = notice.to_owned();
    div()
        .id("notice")
        .min_w_0()
        .flex()
        .items_center()
        .gap_1()
        .text_color(colors.text)
        .child(div().min_w_0().truncate().child(text.clone()))
        .tooltip(Tip::new(text).show(colors))
        .child(close)
}
