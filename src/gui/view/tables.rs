//! The tables of disks, network interfaces and the heaviest processes.

use gpui::{
    AnyElement, Context, Div, InteractiveElement, IntoElement, ParentElement, Pixels, Stateful,
    StatefulInteractiveElement, Styled, div, px,
};

use super::tiles::{right_text, title_row};
use super::widgets::{
    ROW_HEIGHT, Tip, interactive, level_color, level_warning, meter, secondary, small_icon,
};
use super::{View, on_click};
use crate::alerts::used_ratio;
use crate::gui::assets::Icon;
use crate::gui::board::Tile;
use crate::gui::keys::Command;
use crate::gui::level::Level;
use crate::gui::scale::format_known;
use crate::gui::theme::Colors;
use crate::ranking::ProcessOrder;
use crate::rates::DeviceFlow;
use crate::snapshot::{Filesystem, Network, Process, Snapshot};
use crate::units::{format_bytes, format_percent, format_rate, printable};

const LISTED_DISKS: usize = 3;
const LISTED_INTERFACES: usize = 3;
const LISTED_PROCESSES: usize = 9;
const METER_WIDTH: Pixels = px(64.0);
const HEAD_HEIGHT: Pixels = px(20.0);

/// How wide a column is.
#[derive(Clone, Copy)]
pub enum Width {
    /// The names, which get what the numbers leave over.
    Rest,
    Fixed(f32),
}

impl View {
    pub fn space_tile(&self, colors: Colors) -> Div {
        let disks = self.fullest_disks();
        if disks.is_empty() {
            return div()
                .child(title_row(Tile::DiskSpace, div(), colors))
                .child(secondary("No disks were found.", colors));
        }
        let rows = disks.iter().take(LISTED_DISKS).map(|disk| {
            let free = right_text(format_bytes(disk.available_bytes));
            let used = used_share(disk, colors);
            let cells =
                row([(Width::Rest, disk_name(disk, colors)), (Width::Fixed(130.0), used), (FREE, free)]);
            let forecast = self.dashboard.fill_forecast(&disk.mountpoint);
            div().child(cells).children(forecast.map(|forecast| secondary(forecast.describe(), colors)))
        });
        div()
            .child(title_row(Tile::DiskSpace, secondary(more(disks.len(), LISTED_DISKS), colors), colors))
            .child(
                head([("Disk", Width::Rest), ("Used", Width::Fixed(130.0)), ("Free", FREE)], colors).mt_1(),
            )
            .children(rows)
    }

    /// All disks, with where they are and when they may be full.
    pub fn disk_page(&self, colors: Colors) -> Div {
        const DEVICE: Width = Width::Fixed(140.0);
        const FORMAT: Width = Width::Fixed(72.0);
        const USED: Width = Width::Fixed(130.0);
        let rows = self.fullest_disks().into_iter().map(|disk| {
            let cells = row([
                (Width::Rest, disk_name(&disk, colors)),
                (DEVICE, right_cut(printable(&disk.device), colors)),
                (FORMAT, right_cut(printable(&disk.fstype), colors)),
                (USED, used_share(&disk, colors)),
                (FREE, right_text(format_bytes(disk.available_bytes))),
                (FREE, right_text(format_bytes(disk.size_bytes))),
            ]);
            let forecast = self.dashboard.fill_forecast(&disk.mountpoint);
            let forecast = forecast.map(|forecast| secondary(forecast.describe(), colors).pb_2());
            div().border_b_1().border_color(colors.border).child(cells).children(forecast)
        });
        let names = [
            ("Disk", Width::Rest),
            ("Device", DEVICE),
            ("Format", FORMAT),
            ("Used", USED),
            ("Free", FREE),
            ("Size", FREE),
        ];
        div().child(head(names, colors)).children(rows)
    }

    fn fullest_disks(&self) -> Vec<Filesystem> {
        let mut disks = self.dashboard.described_filesystems();
        // Volumes of one container differ by a few bytes, for which rows must not trade places.
        disks.sort_by_key(|disk| std::cmp::Reverse((used_part(disk) * 100.0).round() as u64));
        disks
    }

    pub fn interface_tile(&self, snapshot: &Snapshot, colors: Colors) -> Div {
        const RATE: Width = Width::Fixed(100.0);
        let mut networks = self.busiest_interfaces(snapshot);
        networks.retain(|(_, flow)| flow.is_some());
        let rows = networks.iter().take(LISTED_INTERFACES).map(|(network, flow)| {
            row([
                (Width::Rest, div().truncate().child(printable(&network.interface))),
                (RATE, right_text(format_known(flow.map(|flow| flow.flow.incoming), format_rate))),
                (RATE, right_text(format_known(flow.map(|flow| flow.flow.outgoing), format_rate))),
            ])
        });
        let names = [("Interface", Width::Rest), ("Received", RATE), ("Sent", RATE)];
        div()
            .child(title_row(
                Tile::Interfaces,
                secondary(more(networks.len(), LISTED_INTERFACES), colors),
                colors,
            ))
            .child(head(names, colors).mt_1())
            .children(rows)
    }

    /// All interfaces, with their totals since they came up.
    pub fn interface_page(&self, snapshot: &Snapshot, colors: Colors) -> Div {
        const NUMBER: Width = Width::Fixed(104.0);
        let rows = self.busiest_interfaces(snapshot).into_iter().map(|(network, flow)| {
            let errors = network.received.errors.saturating_add(network.transmitted.errors);
            let cells = [
                format_known(flow.map(|flow| flow.flow.incoming), format_rate),
                format_known(flow.map(|flow| flow.flow.outgoing), format_rate),
                format_bytes(network.received.bytes),
                format_bytes(network.transmitted.bytes),
                errors.to_string(),
            ];
            let name = (Width::Rest, div().truncate().child(printable(&network.interface)));
            let cells = cells.map(|text| (NUMBER, right_text(text)));
            row(std::iter::once(name).chain(cells)).border_b_1().border_color(colors.border)
        });
        let names = [
            ("Interface", Width::Rest),
            ("Received", NUMBER),
            ("Sent", NUMBER),
            ("Received in all", NUMBER),
            ("Sent in all", NUMBER),
            ("Errors", NUMBER),
        ];
        div().child(head(names, colors)).children(rows)
    }

    /// Those without a rate of their own, such as the loopback interface, come last.
    fn busiest_interfaces<'a>(
        &'a self,
        snapshot: &'a Snapshot,
    ) -> Vec<(&'a Network, Option<&'a DeviceFlow>)> {
        let rates = self.dashboard.described_sample().and_then(|sample| sample.rates.as_ref());
        let flows = rates.map_or(&[][..], |rates| &rates.interfaces);
        let flow_of = |network: &Network| flows.iter().find(|flow| flow.name == network.interface);
        let mut networks: Vec<_> =
            snapshot.networks.iter().map(|network| (network, flow_of(network))).collect();
        networks.sort_by_key(|(network, flow)| {
            let total = network.received.bytes.saturating_add(network.transmitted.bytes);
            (flow.is_none(), std::cmp::Reverse(total))
        });
        networks
    }

    /// The heaviest processes of the described moment.
    pub fn top_process_table(&self, colors: Colors, cx: &mut Context<Self>) -> Div {
        const SHARE: Width = Width::Fixed(64.0);
        const NUMBER: Width = Width::Fixed(72.0);
        let processes = self.dashboard.top_processes(LISTED_PROCESSES);
        let order = self.dashboard.process_order;
        let largest = processes.first().map_or(0.0, |process| weight(process, order));
        let rows = processes.iter().map(|process| {
            let share = if largest > 0.0 { weight(process, order) / largest } else { 0.0 };
            row([
                (Width::Rest, cut_name(("process", process.pid as usize), &process.name, colors)),
                (SHARE, meter(share, colors.accent, colors).w(METER_WIDTH)),
                (NUMBER, right_text(format_percent(process.cpu_ratio))),
                (NUMBER, right_text(format_bytes(process.resident_bytes))),
            ])
        });
        let headings = [
            (Width::Rest, div().child("Name")),
            (SHARE, div()),
            (NUMBER, self.order_heading("CPU", "C", ProcessOrder::Cpu, colors, cx)),
            (NUMBER, self.order_heading("Memory", "M", ProcessOrder::Memory, colors, cx)),
        ];
        let empty = processes.is_empty().then(|| secondary("Not remembered for this moment.", colors).py_2());
        div().child(head_frame(colors).children(headings.map(cell))).children(rows).children(empty)
    }

    fn order_heading(
        &self,
        name: &'static str,
        shortcut: &'static str,
        order: ProcessOrder,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> Div {
        let is_chosen = self.dashboard.process_order == order;
        let explanation = format!("Heaviest by {name} first");
        let button = interactive(("order", order as usize), explanation.clone(), colors)
            .gap_1()
            .hover(|style| style.text_color(colors.text))
            .children(is_chosen.then(|| small_icon(Icon::Incoming, colors.accent)))
            .child(name)
            .tooltip(Tip::new(explanation).with_shortcut(shortcut).show(colors))
            .on_click(on_click(Command::OrderProcesses(order), cx));
        let color = if is_chosen { colors.text } else { colors.muted };
        div().flex().justify_end().text_color(color).child(button)
    }
}

const FREE: Width = Width::Fixed(80.0);

fn cell((width, content): (Width, Div)) -> Div {
    match width {
        Width::Rest => content.flex_1().min_w_0(),
        Width::Fixed(pixels) => content.w(px(pixels)).flex_none(),
    }
}

pub fn row(cells: impl IntoIterator<Item = (Width, Div)>) -> Div {
    div().flex().flex_none().h(ROW_HEIGHT).items_center().gap_2().children(cells.into_iter().map(cell))
}

fn head_frame(colors: Colors) -> Div {
    div()
        .flex()
        .flex_none()
        .h(HEAD_HEIGHT)
        .items_center()
        .gap_2()
        .border_b_1()
        .border_color(colors.border)
        .text_size(px(12.0))
        .text_color(colors.muted)
}

fn head(names: impl IntoIterator<Item = (&'static str, Width)>, colors: Colors) -> Div {
    let cells = names.into_iter().map(|(name, width)| match width {
        Width::Rest => cell((width, div().child(name))),
        Width::Fixed(_) => cell((width, right_text(name.to_owned()))),
    });
    head_frame(colors).children(cells)
}

/// How many rows a short table leaves out.
fn more(count: usize, listed: usize) -> String {
    match count.saturating_sub(listed) {
        0 => String::new(),
        hidden => format!("{hidden} more"),
    }
}

fn right_cut(text: String, colors: Colors) -> Div {
    div().flex().justify_end().child(secondary(text, colors))
}

/// A name that may be too long for its column, with all of it in a tooltip.
fn cut_name(id: impl Into<gpui::ElementId>, name: &str, colors: Colors) -> Div {
    let name = printable(name);
    let text: Stateful<Div> = div().id(id).truncate().child(name.clone());
    div().child(text.tooltip(Tip::new(name).show(colors)))
}

fn disk_name(disk: &Filesystem, colors: Colors) -> Div {
    let id = gpui::SharedString::from(format!("disk {}", disk.mountpoint));
    cut_name(id, &disk.mountpoint, colors)
}

fn used_part(disk: &Filesystem) -> f64 {
    used_ratio(disk.size_bytes, disk.available_bytes)
}

fn used_share(disk: &Filesystem, colors: Colors) -> Div {
    let ratio = used_part(disk);
    let level = Level::of_used_ratio(ratio);
    let warning: Option<AnyElement> = level_warning(level, colors).map(IntoElement::into_any_element);
    div()
        .flex()
        .items_center()
        .justify_end()
        .gap_2()
        .children(warning)
        .child(meter(ratio, level_color(level, colors), colors).w(METER_WIDTH))
        .child(right_text(format!("{:.0}%", ratio * 100.0)).w(px(34.0)))
}

fn weight(process: &Process, order: ProcessOrder) -> f64 {
    match order {
        ProcessOrder::Cpu => process.cpu_ratio,
        ProcessOrder::Memory => process.resident_bytes as f64,
    }
}
