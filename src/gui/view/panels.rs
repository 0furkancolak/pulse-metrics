use gpui::{
    AnyElement, Context, Div, ElementId, InteractiveElement, IntoElement, ParentElement, Pixels, Stateful,
    StatefulInteractiveElement, Styled, div, px,
};

use super::View;
use super::widgets::{card, legend_entry, meter, option_button};
use crate::gui::chart::{Chart, Fill, Series};
use crate::gui::history::Sample;
use crate::gui::rates::{Flow, Rates};
use crate::gui::scale::{Axis, format_percent, format_rate, memory_axis, percent_axis, rate_axis};
use crate::gui::theme::Colors;
use crate::ranking::ProcessOrder;
use crate::snapshot::{Filesystem, Process};
use crate::units::{format_bytes, printable};

const CHART_HEIGHT: Pixels = px(128.0);
const CORE_CHART_HEIGHT: Pixels = px(28.0);
const AXIS_WIDTH: Pixels = px(72.0);
/// Insets the chart so that the outer axis labels are centered on their grid lines.
const HALF_LABEL_HEIGHT: Pixels = px(9.0);

struct FlowNames {
    title: &'static str,
    incoming: &'static str,
    outgoing: &'static str,
}

const DISK_NAMES: FlowNames = FlowNames { title: "Disk activity", incoming: "Read", outgoing: "Written" };
const NETWORK_NAMES: FlowNames =
    FlowNames { title: "Network", incoming: "Received", outgoing: "Transmitted" };

impl View {
    pub fn panels(&self, colors: Colors, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_wrap()
            .gap_3()
            .p_3()
            .child(self.cpu_panel(colors, cx))
            .child(self.memory_panel(colors, cx))
            .child(self.flow_panel(DISK_NAMES, |rates| rates.disk, colors, cx))
            .child(self.flow_panel(NETWORK_NAMES, |rates| rates.network, colors, cx))
            .child(self.filesystem_panel(colors))
            .child(self.process_panel(colors, cx))
    }

    fn cpu_panel(&self, colors: Colors, cx: &mut Context<Self>) -> Div {
        let sample = self.dashboard.described_sample();
        let usage = sample.map_or(String::new(), |sample| format_percent(sample.cpu_ratio));
        let core_count = sample.map_or(0, |sample| sample.core_ratios.len());
        let line = self.line(colors.first_series, |sample| Some(sample.cpu_ratio));
        card("CPU", self.detail(usage, colors), colors)
            .child(self.chart_with_axes("cpu", vec![line], percent_axis(), Fill::Wash, colors, cx))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .children((0..core_count).map(|core| self.core_chart(core, colors, cx))),
            )
    }

    fn core_chart(&self, core: usize, colors: Colors, cx: &mut Context<Self>) -> Div {
        let usage = self.dashboard.described_sample().and_then(|sample| sample.core_ratios.get(core));
        let line = self.line(colors.first_series, move |sample| sample.core_ratios.get(core).copied());
        div()
            .flex_grow_1()
            .flex_basis(px(88.0))
            .text_xs()
            .child(
                div()
                    .flex()
                    .justify_between()
                    .child(div().text_color(colors.muted).child(format!("Core {core}")))
                    .child(usage.map_or(String::new(), |ratio| format!("{:.0}%", ratio * 100.0))),
            )
            .child(
                self.plot(("core", core), vec![line], percent_axis().limit, Fill::Wash, colors, cx)
                    .h(CORE_CHART_HEIGHT),
            )
    }

    fn memory_panel(&self, colors: Colors, cx: &mut Context<Self>) -> Div {
        let total = self.dashboard.latest().map_or(0, |snapshot| snapshot.memory.total_bytes);
        let usage = self.dashboard.described_sample().map_or(String::new(), |sample| {
            format!("{} used of {}", format_bytes(sample.memory_used_bytes), format_bytes(total))
        });
        let line = self.line(colors.first_series, |sample| Some(sample.memory_used_bytes as f64));
        card("Memory", self.detail(usage, colors), colors).child(self.chart_with_axes(
            "memory",
            vec![line],
            memory_axis(total),
            Fill::Wash,
            colors,
            cx,
        ))
    }

    fn flow_panel(
        &self,
        names: FlowNames,
        select: fn(Rates) -> Flow,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> Div {
        let flow = self.dashboard.described_sample().and_then(|sample| sample.rates).map(select);
        let entry = |name: &str, color, value: Option<f64>| {
            let value = value.map_or(String::new(), format_rate);
            legend_entry(color, format!("{name} {value}"))
        };
        let legend = div()
            .flex()
            .flex_wrap()
            .gap_x_4()
            .child(entry(names.incoming, colors.first_series, flow.map(|flow| flow.incoming)))
            .child(entry(names.outgoing, colors.second_series, flow.map(|flow| flow.outgoing)))
            .child(self.moment(colors));

        let incoming = self.line(colors.first_series, move |sample| Some(select(sample.rates?).incoming));
        let outgoing = self.line(colors.second_series, move |sample| Some(select(sample.rates?).outgoing));
        let axis = rate_axis(peak(&incoming).max(peak(&outgoing)));
        card(names.title, legend, colors).child(self.chart_with_axes(
            names.title,
            vec![incoming, outgoing],
            axis,
            Fill::None,
            colors,
            cx,
        ))
    }

    fn filesystem_panel(&self, colors: Colors) -> Div {
        let filesystems = self.dashboard.latest().map_or(&[][..], |snapshot| &snapshot.filesystems);
        card("Disk space", div(), colors)
            .children(filesystems.iter().map(|filesystem| filesystem_row(filesystem, colors)))
    }

    fn process_panel(&self, colors: Colors, cx: &mut Context<Self>) -> Div {
        let order_button = |label, order| option_button(label, self.dashboard.process_order == order, colors);
        let buttons = div()
            .flex()
            .gap_2()
            .child(
                order_button("By CPU", ProcessOrder::Cpu)
                    .on_click(cx.listener(|view, _, _, cx| view.order_processes(ProcessOrder::Cpu, cx))),
            )
            .child(
                order_button("By memory", ProcessOrder::Memory)
                    .on_click(cx.listener(|view, _, _, cx| view.order_processes(ProcessOrder::Memory, cx))),
            );
        let headings = ["Process", "PID", "CPU", "Memory"].map(String::from);
        card("Top processes", buttons, colors)
            .child(table_row(headings).text_color(colors.muted))
            .children(self.dashboard.top_processes().iter().map(process_row))
    }

    fn detail(&self, text: String, colors: Colors) -> Div {
        div().flex().gap_x_4().child(text).child(self.moment(colors))
    }

    fn moment(&self, colors: Colors) -> Div {
        div().text_color(colors.muted).child(self.dashboard.described_moment())
    }

    fn line(&self, color: gpui::Hsla, value: impl Fn(&Sample) -> Option<f64>) -> Series {
        Series { color, lines: self.dashboard.history.lines(self.dashboard.oldest_visible(), value) }
    }

    fn chart_with_axes(
        &self,
        id: &'static str,
        series: Vec<Series>,
        axis: Axis,
        fill: Fill,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let plot = self.plot(id, series, axis.limit, fill, colors, cx).size_full();
        let inset_plot = div().flex_1().min_w_0().py(HALF_LABEL_HEIGHT).child(plot);
        let value_labels =
            div().w(AXIS_WIDTH).flex().flex_col().justify_between().items_end().children(axis.labels);
        let time_labels =
            div().pl(AXIS_WIDTH).ml_2().flex().justify_between().children(self.dashboard.range.axis_labels());
        div()
            .text_xs()
            .text_color(colors.muted)
            .child(div().h(CHART_HEIGHT).flex().gap_2().child(value_labels).child(inset_plot))
            .child(time_labels)
            .into_any_element()
    }

    fn plot(
        &self,
        id: impl Into<ElementId>,
        series: Vec<Series>,
        limit: f64,
        fill: Fill,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let chart = Chart {
            series,
            oldest: self.dashboard.oldest_visible(),
            newest: self.dashboard.newest_visible(),
            limit,
            fill,
            grid: colors.grid,
            marker: self.dashboard.pointed_sample().map(|sample| (sample.unix_seconds, colors.muted)),
        };
        let view = cx.entity();
        let element = chart.into_element(move |position, cx| {
            view.update(cx, |view, cx| view.move_pointer(Some(position), cx));
        });
        let on_hover = cx.listener(|view, is_over: &bool, _, cx| {
            if !is_over {
                view.move_pointer(None, cx);
            }
        });
        div().id(id).on_hover(on_hover).child(element)
    }
}

fn peak(series: &Series) -> f64 {
    series.lines.iter().flatten().map(|point| point.value).fold(0.0, f64::max)
}

fn filesystem_row(filesystem: &Filesystem, colors: Colors) -> Div {
    let used = filesystem.size_bytes.saturating_sub(filesystem.available_bytes);
    let space = format!(
        "{} available of {}",
        format_bytes(filesystem.available_bytes),
        format_bytes(filesystem.size_bytes)
    );
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .flex()
                .justify_between()
                .gap_4()
                .child(div().min_w_0().truncate().child(printable(&filesystem.mountpoint)))
                .child(div().flex_shrink_0().text_color(colors.muted).child(space)),
        )
        .child(meter(used as f64 / filesystem.size_bytes as f64, colors))
}

fn process_row(process: &Process) -> Div {
    table_row([
        printable(&process.name),
        process.pid.to_string(),
        format_percent(process.cpu_ratio),
        format_bytes(process.resident_bytes),
    ])
}

fn table_row([name, pid, cpu, memory]: [String; 4]) -> Div {
    let number = |text: String| div().w(px(72.0)).flex_shrink_0().text_right().child(text);
    div()
        .flex()
        .gap_2()
        .child(div().flex_1().min_w_0().truncate().child(name))
        .child(number(pid))
        .child(number(cpu))
        .child(number(memory))
}
