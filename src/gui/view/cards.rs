use gpui::{
    Context, Div, Hsla, InteractiveElement, ParentElement, Pixels, StatefulInteractiveElement, Styled, div,
    px,
};

use super::View;
use super::widgets::{SECONDARY_TEXT, card, icon, large_value, level_badge, meter, secondary, tooltip};
use crate::gui::assets::Icon;
use crate::gui::chart::Series;
use crate::gui::layout::Columns;
use crate::gui::level::Level;
use crate::gui::scale::{load_axis, memory_axis, percent_axis, rate_axis};
use crate::gui::theme::Colors;
use crate::rates::{Flow, Rates};
use crate::snapshot::{Filesystem, Snapshot};
use crate::units::{format_bytes, format_percent, format_rate, printable};

const MIN_CORE_CHART_HEIGHT: Pixels = px(32.0);

struct FlowNames {
    icon: Icon,
    title: &'static str,
    incoming: &'static str,
    outgoing: &'static str,
}

const DISK: FlowNames =
    FlowNames { icon: Icon::DiskActivity, title: "Disk activity", incoming: "Read", outgoing: "Written" };
const NETWORK: FlowNames =
    FlowNames { icon: Icon::Network, title: "Network", incoming: "Received", outgoing: "Sent" };

impl View {
    pub fn cards(
        &self,
        snapshot: &Snapshot,
        columns: Columns,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> Div {
        let grid = div()
            .grid()
            .grid_cols(columns.count())
            .gap_3()
            .child(self.cpu_card(colors, cx))
            .child(self.memory_card(snapshot, colors, cx))
            .child(self.load_card(colors, cx))
            .child(self.flow_card(NETWORK, |rates| rates.network, colors, cx))
            .child(self.flow_card(DISK, |rates| rates.disk, colors, cx))
            .child(filesystem_card(&snapshot.filesystems, colors))
            .child(self.process_card(colors, cx).col_span(columns.process_span()))
            .child(self.core_card(colors, cx).col_span(columns.core_span()));
        div().flex().flex_col().gap_3().p_4().child(grid).children(self.own_usage(colors))
    }

    fn cpu_card(&self, colors: Colors, cx: &mut Context<Self>) -> Div {
        let sample = self.dashboard.described_sample();
        let usage = sample.map_or(String::new(), |sample| format_percent(sample.cpu_ratio));
        let core_count = sample.map_or(0, |sample| sample.core_ratios.len());
        let line = self.line(colors.accent, |sample| Some(sample.cpu_ratio));
        card(Icon::Cpu, "CPU", self.moment(colors), colors)
            .child(large_value(usage))
            .child(secondary(format!("average of {core_count} logical cores"), colors))
            .child(self.chart_with_axes("cpu", vec![line], percent_axis(), colors, cx))
    }

    fn memory_card(&self, snapshot: &Snapshot, colors: Colors, cx: &mut Context<Self>) -> Div {
        let total = snapshot.memory.total_bytes;
        let used = self.dashboard.described_sample().map_or(0, |sample| sample.memory_used_bytes);
        let ratio = used as f64 / total.max(1) as f64;
        let line = self.line(colors.accent, |sample| Some(sample.memory_used_bytes as f64));
        let note = div()
            .flex()
            .gap_2()
            .child(level_badge(Level::of_used_ratio(ratio), colors))
            .child(self.moment(colors));
        card(Icon::Memory, "Memory", note, colors)
            .child(large_value(format_bytes(used)))
            .child(secondary(format!("{} of {} used", format_percent(ratio), format_bytes(total)), colors))
            .child(self.chart_with_axes("memory", vec![line], memory_axis(total), colors, cx))
    }

    fn load_card(&self, colors: Colors, cx: &mut Context<Self>) -> Div {
        let card = card(Icon::Load, "Load", self.moment(colors), colors);
        let Some(load) = self.dashboard.described_sample().and_then(|sample| sample.load) else {
            return card.child(secondary("This system does not report its load.", colors));
        };
        let line = self.line(colors.accent, |sample| Some(sample.load?.one_minute));
        let axis = load_axis(peak(&line));
        let averages =
            format!("5 min {:.2}, 15 min {:.2} on average", load.five_minutes, load.fifteen_minutes);
        card.child(large_value(format!("{:.2}", load.one_minute)))
            .child(secondary(averages, colors))
            .child(self.chart_with_axes("load", vec![line], axis, colors, cx))
    }

    fn flow_card(
        &self,
        names: FlowNames,
        select: fn(&Rates) -> Flow,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> Div {
        let flow = self.dashboard.described_sample().and_then(|sample| sample.rates.as_ref()).map(select);
        let incoming = self.line(colors.accent, move |sample| Some(select(sample.rates.as_ref()?).incoming));
        let outgoing =
            self.line(colors.second_series, move |sample| Some(select(sample.rates.as_ref()?).outgoing));
        let axis = rate_axis(peak(&incoming).max(peak(&outgoing)));
        let values = div()
            .flex()
            .gap_4()
            .child(direction(
                Icon::Incoming,
                names.incoming,
                flow.map(|flow| flow.incoming),
                colors.accent,
                colors,
            ))
            .child(direction(
                Icon::Outgoing,
                names.outgoing,
                flow.map(|flow| flow.outgoing),
                colors.second_series,
                colors,
            ));
        card(names.icon, names.title, self.moment(colors), colors).child(values).child(self.chart_with_axes(
            names.title,
            vec![incoming, outgoing],
            axis,
            colors,
            cx,
        ))
    }

    fn core_card(&self, colors: Colors, cx: &mut Context<Self>) -> Div {
        let core_count = self.dashboard.described_sample().map_or(0, |sample| sample.core_ratios.len());
        let charts = (0..core_count).map(|core| self.core_chart(core, colors, cx));
        let grid = div().flex_1().flex().flex_wrap().gap_x_4().gap_y_3().children(charts);
        card(Icon::Cores, "CPU cores", self.moment(colors), colors).child(grid)
    }

    fn core_chart(&self, core: usize, colors: Colors, cx: &mut Context<Self>) -> Div {
        let usage = self.dashboard.described_sample().and_then(|sample| sample.core_ratios.get(core));
        let line = self.line(colors.accent, move |sample| sample.core_ratios.get(core).copied());
        let usage = usage.map_or(String::new(), |ratio| format!("{:.0}%", ratio * 100.0));
        div()
            .flex_grow_1()
            .flex_basis(px(120.0))
            .flex()
            .flex_col()
            .gap_1()
            .text_size(SECONDARY_TEXT)
            .line_height(px(16.0))
            .child(
                div().flex().justify_between().child(secondary(format!("Core {core}"), colors)).child(usage),
            )
            .child(
                self.plot(("core", core), vec![line], percent_axis().limit, colors, cx)
                    .flex_1()
                    .min_h(MIN_CORE_CHART_HEIGHT),
            )
    }

    /// The moment the pointer is at. Without a pointer everything shown is current.
    fn moment(&self, colors: Colors) -> Div {
        let text = self.dashboard.pointed_sample().map(|_| self.dashboard.described_moment());
        div().flex_none().children(text.map(|text| secondary(text, colors)))
    }

    fn own_usage(&self, colors: Colors) -> Option<Div> {
        let process = self.dashboard.process(std::process::id())?;
        let memory = format_bytes(process.resident_bytes);
        let cpu = format_percent(process.cpu_ratio);
        Some(secondary(format!("This window uses {cpu} of one core and {memory} of memory."), colors))
    }
}

fn direction(
    arrow: Icon,
    name: &'static str,
    bytes_per_second: Option<f64>,
    series: Hsla,
    colors: Colors,
) -> Div {
    let value = bytes_per_second.map_or("Measuring".to_owned(), format_rate);
    let name = div().flex().items_center().gap_1().child(icon(arrow, series)).child(secondary(name, colors));
    div().flex_1().min_w_0().flex().flex_col().gap_2().child(large_value(value)).child(name)
}

fn filesystem_card(filesystems: &[Filesystem], colors: Colors) -> Div {
    let card = card(Icon::DiskSpace, "Disk space", div(), colors);
    if filesystems.is_empty() {
        return card.child(secondary("No disks were found.", colors));
    }
    card.gap_4().children(filesystems.iter().map(|filesystem| filesystem_row(filesystem, colors)))
}

fn filesystem_row(filesystem: &Filesystem, colors: Colors) -> Div {
    let used = filesystem.size_bytes.saturating_sub(filesystem.available_bytes);
    let ratio = used as f64 / filesystem.size_bytes.max(1) as f64;
    let mountpoint = printable(&filesystem.mountpoint);
    let (available, size) = (format_bytes(filesystem.available_bytes), format_bytes(filesystem.size_bytes));
    let name = div()
        .id(gpui::SharedString::from(mountpoint.clone()))
        .flex_1()
        .min_w_0()
        .truncate()
        .child(mountpoint.clone())
        .tooltip(tooltip(mountpoint, None, colors));
    let heading = div()
        .flex()
        .items_center()
        .gap_2()
        .child(name)
        .child(level_badge(Level::of_used_ratio(ratio), colors))
        .child(div().flex_none().child(format!("{:.0}%", ratio * 100.0)));
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(heading)
        .child(meter(ratio, colors))
        .child(secondary(format!("{available} available of {size}"), colors))
}

fn peak(series: &Series) -> f64 {
    series.lines.iter().flatten().map(|point| point.value).fold(0.0, f64::max)
}
