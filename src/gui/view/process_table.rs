//! Every process, with a search field and columns to order by.

use std::ops::Range;

use gpui::{
    ClipboardItem, Context, Div, InteractiveElement, KeyDownEvent, ParentElement, StatefulInteractiveElement,
    Styled, Window, div, px, uniform_list,
};

use super::View;
use super::widgets::{ROW_HEIGHT, SMALL_TEXT, interactive, meter, secondary, small_icon};
use crate::gui::assets::Icon;
use crate::gui::board::Columns;
use crate::gui::keys::typed_text;
use crate::gui::processes::{Column, Direction};
use crate::gui::theme::Colors;
use crate::snapshot::Process;
use crate::units::{format_bytes, format_count, format_percent, format_running_time, printable};

impl View {
    pub fn process_table(&self, columns: Columns, colors: Colors, cx: &mut Context<Self>) -> Div {
        let shown = shown_columns(columns);
        let processes = self.dashboard.listed_processes();
        let count = format_count(processes.len(), "process", "processes");
        let note = match self.dashboard.process_list.query() {
            "" => format!("{count} right now. A click on a column orders them."),
            query => format!("{count} with \"{query}\" in the name or as PID. Escape clears the search."),
        };
        let headings: Vec<Div> =
            shown.iter().map(|column| self.column_heading(*column, colors, cx)).collect();
        let row_count = processes.len();
        let table =
            div().size_full().flex().flex_col().child(secondary(note, colors).flex_none().px_4().py_2());
        let table = table.child(
            div()
                .flex()
                .flex_none()
                .gap_2()
                .px_4()
                .border_b_1()
                .border_color(colors.border)
                .children(headings),
        );
        if processes.is_empty() {
            return table.child(div().p_4().text_color(colors.muted).child("No process matches."));
        }
        let rows = move |range: Range<usize>, _: &mut Window, _: &mut gpui::App| {
            let visible = processes.get(range).unwrap_or_default();
            visible.iter().map(|process| process_row(process, shown, colors)).collect::<Vec<_>>()
        };
        table.child(
            uniform_list("processes", row_count, rows).track_scroll(&self.table_scroll).flex_1().min_h_0(),
        )
    }

    pub fn type_into_search(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        let list = &mut self.dashboard.process_list;
        match (keystroke.key.as_str(), typed_text(keystroke)) {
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
        let color = if direction.is_some() { colors.text } else { colors.muted };
        let button = interactive(column.title(), format!("Order by {}", column.title()), colors)
            .h(px(24.0))
            .gap_1()
            .text_size(SMALL_TEXT)
            .text_color(color)
            .hover(|style| style.text_color(colors.text))
            .on_click(cx.listener(move |view, _, _, cx| {
                view.dashboard.process_list.order_by(column);
                cx.notify();
            }))
            .child(column.title())
            .children(arrow.map(|arrow| small_icon(arrow, colors.accent)));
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
        Column::Running => div().text_color(colors.muted).child(format_running_time(process.running_seconds)),
    };
    div()
        .w_full()
        .h(ROW_HEIGHT)
        .flex()
        .items_center()
        .gap_2()
        .px_4()
        .hover(|style| style.bg(colors.hover))
        .children(shown.iter().map(|column| cell(*column).child(content(*column))))
}

/// Several cores can be busy at once, so the bar is full at one of them.
fn cpu_cell(ratio: f64, colors: Colors) -> Div {
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(meter(ratio, colors.accent, colors).w(px(40.0)))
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
