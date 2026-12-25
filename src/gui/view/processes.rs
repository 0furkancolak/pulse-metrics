use gpui::{
    Context, Div, ElementId, InteractiveElement, ParentElement, Pixels, StatefulInteractiveElement, Styled,
    div, px,
};

use super::View;
use super::widgets::{button_group, card, group_button, secondary, tooltip};
use crate::gui::assets::Icon;
use crate::gui::scale::format_percent;
use crate::gui::theme::Colors;
use crate::ranking::ProcessOrder;
use crate::snapshot::Process;
use crate::units::{format_bytes, printable};

const ROW_HEIGHT: Pixels = px(32.0);
const NUMBER_WIDTH: Pixels = px(76.0);
const ROW_HOVER_OPACITY: f32 = 0.05;

impl View {
    pub fn process_card(&self, colors: Colors, cx: &mut Context<Self>) -> Div {
        let processes = self.dashboard.top_processes();
        let card = card(Icon::Processes, "Top processes", self.order_buttons(colors, cx), colors);
        if processes.is_empty() {
            return card.child(secondary("No processes were found.", colors));
        }
        let rows = processes.iter().map(|process| process_row(process, colors));
        card.child(div().flex().flex_col().child(heading_row(colors)).children(rows))
    }

    fn order_buttons(&self, colors: Colors, cx: &mut Context<Self>) -> Div {
        let button = |label, shortcut, order| {
            group_button(label, shortcut, self.dashboard.process_order == order, colors)
                .on_click(cx.listener(move |view, _, _, cx| view.order_processes(order, cx)))
        };
        let buttons =
            [button("By CPU", "C", ProcessOrder::Cpu), button("By memory", "M", ProcessOrder::Memory)];
        button_group(buttons, colors)
    }
}

fn heading_row(colors: Colors) -> Div {
    let number = |text| number_cell().child(secondary(text, colors));
    row()
        .border_b_1()
        .border_color(colors.border)
        .child(div().flex_1().child(secondary("Name", colors)))
        .child(number("PID"))
        .child(number("CPU"))
        .child(number("Memory"))
}

fn process_row(process: &Process, colors: Colors) -> Div {
    let name = printable(&process.name);
    row()
        .rounded(px(6.0))
        .hover(|style| style.bg(colors.ink.opacity(ROW_HOVER_OPACITY)))
        .child(
            div()
                .id(ElementId::from(("process", process.pid as usize)))
                .flex_1()
                .min_w_0()
                .truncate()
                .child(name.clone())
                .tooltip(tooltip(name, None, colors)),
        )
        .child(number_cell().text_color(colors.muted).child(process.pid.to_string()))
        .child(number_cell().child(format_percent(process.cpu_ratio)))
        .child(number_cell().child(format_bytes(process.resident_bytes)))
}

fn row() -> Div {
    div().h(ROW_HEIGHT).flex().flex_none().items_center().gap_2().px_2()
}

fn number_cell() -> Div {
    div().w(NUMBER_WIDTH).flex_none().flex().justify_end()
}
