//! Every process, with a search field and columns to order by.

use std::ops::Range;

use gpui::{
    ClipboardItem, Context, Div, InteractiveElement, KeyDownEvent, ParentElement, Pixels, Role, Stateful,
    StatefulInteractiveElement, Styled, Window, div, px, uniform_list,
};

use super::View;
use super::widgets::{CONTROL_HEIGHT, SECONDARY_TEXT, bar, icon, interactive, secondary};
use crate::gui::assets::Icon;
use crate::gui::board::Columns;
use crate::gui::processes::{Column, Direction};
use crate::gui::theme::Colors;
use crate::snapshot::Process;
use crate::units::{format_bytes, format_count, format_duration, format_percent, printable};

const ROW_HEIGHT: Pixels = px(32.0);
const ROW_HOVER_OPACITY: f32 = 0.05;

impl View {
    pub fn process_table(&self, columns: Columns, colors: Colors, cx: &mut Context<Self>) -> Div {
        let shown = shown_columns(columns);
        let processes = self.dashboard.listed_processes();
        let count = format!("{} now", format_count(processes.len(), "process", "processes"));
        let headings: Vec<Div> =
            shown.iter().map(|column| self.column_heading(*column, colors, cx)).collect();
        let row_count = processes.len();
        let table = div()
            .size_full()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap_3()
                    .child(self.search_field(colors, cx))
                    .child(secondary(count, colors))
                    .children(self.own_usage(colors).filter(|_| columns != Columns::Narrow)),
            )
            .child(
                div()
                    .flex()
                    .flex_none()
                    .gap_2()
                    .px_2()
                    .border_b_1()
                    .border_color(colors.border)
                    .children(headings),
            );
        if processes.is_empty() {
            let message = format!(
                "Nothing matches \"{}\". Escape clears the search.",
                self.dashboard.process_list.query()
            );
            return table.child(div().p_4().text_color(colors.muted).child(message));
        }
        let rows = move |range: Range<usize>, _: &mut Window, _: &mut gpui::App| {
            let visible = processes.get(range).unwrap_or_default();
            visible.iter().map(|process| process_row(process, shown, colors)).collect::<Vec<_>>()
        };
        table.child(
            uniform_list("processes", row_count, rows).track_scroll(&self.table_scroll).flex_1().min_h_0(),
        )
    }

    fn own_usage(&self, colors: Colors) -> Option<Div> {
        let process = self.dashboard.process(std::process::id())?;
        let memory = format_bytes(process.resident_bytes);
        let cpu = format_percent(process.cpu_ratio);
        Some(secondary(format!("This window: {cpu}, {memory}"), colors))
    }

    fn search_field(&self, colors: Colors, cx: &mut Context<Self>) -> Stateful<Div> {
        let query = self.dashboard.process_list.query();
        let text = if query.is_empty() {
            div().text_color(colors.muted).child("Name or PID")
        } else {
            div().child(query.to_owned())
        };
        let caret = div().w(px(1.0)).h(px(16.0)).flex_none().bg(colors.accent);
        div()
            .id("search")
            .role(Role::SearchInput)
            .aria_label("Search processes")
            .track_focus(&self.search_focus)
            .on_key_down(cx.listener(Self::type_into_search))
            .cursor_text()
            .flex()
            .flex_1()
            .min_w(px(120.0))
            .max_w(px(360.0))
            .h(CONTROL_HEIGHT)
            .items_center()
            .gap_2()
            .px_3()
            .rounded(px(10.0))
            .border_1()
            .border_color(colors.border)
            .bg(colors.page)
            .focus(|style| style.border_color(colors.accent))
            .child(icon(Icon::Search, colors.muted))
            .child(
                div()
                    .flex()
                    .items_center()
                    .min_w_0()
                    .overflow_hidden()
                    .child(text.whitespace_nowrap())
                    .child(caret),
            )
    }

    fn type_into_search(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        let list = &mut self.dashboard.process_list;
        match (keystroke.key.as_str(), &keystroke.key_char) {
            ("backspace", _) => list.erase_last(),
            ("v", _) if keystroke.modifiers.secondary(cx) => {
                let pasted = cx.read_from_clipboard().as_ref().and_then(ClipboardItem::text);
                list.type_text(&pasted.unwrap_or_default());
            }
            (_, Some(text)) => list.type_text(text),
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
    }

    fn column_heading(&self, column: Column, colors: Colors, cx: &mut Context<Self>) -> Div {
        let direction = self.dashboard.process_list.direction_of(column);
        let arrow = direction.map(|direction| match direction {
            Direction::Ascending => Icon::Outgoing,
            Direction::Descending => Icon::Incoming,
        });
        let ink = if direction.is_some() { colors.ink } else { colors.muted };
        let button = interactive(column.title(), format!("Order by {}", column.title()), colors)
            .h(px(28.0))
            .gap_1()
            .rounded(px(6.0))
            .text_size(SECONDARY_TEXT)
            .text_color(ink)
            .hover(|style| style.text_color(colors.ink))
            .on_click(cx.listener(move |view, _, _, cx| {
                view.dashboard.process_list.order_by(column);
                cx.notify();
            }))
            .child(column.title())
            .children(arrow.map(|arrow| icon(arrow, colors.accent).size(px(12.0))));
        cell(column).child(button)
    }
}

/// A narrow window only has room for what people look for most.
fn shown_columns(columns: Columns) -> &'static [Column] {
    match columns {
        Columns::Narrow => &[Column::Name, Column::Cpu, Column::Memory],
        Columns::Medium | Columns::Wide => &Column::ALL,
    }
}

fn process_row(process: &Process, shown: &[Column], colors: Colors) -> Div {
    let content = |column: Column| match column {
        Column::Name => div().min_w_0().truncate().child(printable(&process.name)),
        Column::Pid => div().text_color(colors.muted).child(process.pid.to_string()),
        Column::Cpu => cpu_cell(process.cpu_ratio, colors),
        Column::Memory => div().child(format_bytes(process.resident_bytes)),
        Column::Running => div().text_color(colors.muted).child(format_duration(process.running_seconds)),
    };
    div()
        .w_full()
        .h(ROW_HEIGHT)
        .flex()
        .items_center()
        .gap_2()
        .px_2()
        .rounded(px(8.0))
        .hover(|style| style.bg(colors.ink.opacity(ROW_HOVER_OPACITY)))
        .children(shown.iter().map(|column| cell(*column).child(content(*column))))
}

/// Several cores can be busy at once, so the bar is full at one of them.
fn cpu_cell(ratio: f64, colors: Colors) -> Div {
    let track = div().w(px(40.0)).rounded_full().bg(colors.raised);
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(track.child(bar(ratio, colors.accent, px(2.0)).h(px(4.0))))
        .child(div().w(px(52.0)).flex().justify_end().child(format_percent(ratio)))
}

fn cell(column: Column) -> Div {
    let cell = div().flex().items_center();
    match column {
        Column::Name => cell.flex_1().min_w_0(),
        Column::Pid => cell.w(px(72.0)).flex_none().justify_end(),
        Column::Cpu => cell.w(px(104.0)).flex_none().justify_end(),
        Column::Memory => cell.w(px(84.0)).flex_none().justify_end(),
        Column::Running => cell.w(px(128.0)).flex_none().justify_end(),
    }
}
