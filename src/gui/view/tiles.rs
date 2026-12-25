//! The board and what each tile shows on it.

use gpui::{
    AnyElement, Context, Div, FontWeight, InteractiveElement, IntoElement, ParentElement, Pixels, Role,
    Stateful, StatefulInteractiveElement, Styled, div, linear_color_stop, linear_gradient,
    prelude::FluentBuilder, px, relative,
};

use super::placeholder::nothing_shown;
use super::plot::mirrored_limit;
use super::widgets::{
    SECONDARY_TEXT, ValueSize, bar, chip, icon, level_badge, level_color, ring, secondary, tooltip, value,
};
use super::{Page, View};
use crate::alerts::used_ratio;
use crate::gui::assets::Icon;
use crate::gui::board::{Columns, Placement, Tile, arrange, row_count};
use crate::gui::level::Level;
use crate::gui::scale::format_known;
use crate::gui::state::{Statistics, Traffic};
use crate::gui::theme::Colors;
use crate::ranking::ProcessOrder;
use crate::snapshot::{Battery, Filesystem, LoadAverage, Process, Snapshot};
use crate::units::{format_bytes, format_count, format_percent, format_rate, printable};

pub const TILE_RADIUS: Pixels = px(20.0);
pub const GAP: Pixels = px(12.0);
pub const PAGE_PADDING: Pixels = px(16.0);
const MIN_ROW_HEIGHT: Pixels = px(112.0);
const HEAT_COLUMNS: usize = 30;
const MAX_SPACE_ROW_HEIGHT: Pixels = px(120.0);
const LISTED_PROCESSES: usize = 6;
const SHOWN_FILESYSTEMS: usize = 3;
const GLOW_OPACITY: f32 = 0.14;
const ROW_BAR_OPACITY: f32 = 0.16;

impl View {
    pub fn board(
        &self,
        snapshot: &Snapshot,
        columns: Columns,
        height: Pixels,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> Div {
        let tiles: Vec<Tile> =
            self.board.shown().into_iter().filter(|tile| has_data(*tile, snapshot)).collect();
        if tiles.is_empty() && self.page == Page::Board {
            return nothing_shown(colors).h(height);
        }
        let placements = arrange(&tiles, columns);
        let rows = row_count(&placements);
        let spacing = GAP * rows.saturating_sub(1) as f32;
        let smallest = MIN_ROW_HEIGHT * rows as f32 + spacing;
        let available = height - PAGE_PADDING * 2.0;
        let children: Vec<AnyElement> =
            placements.iter().map(|placement| self.tile(placement, snapshot, colors, cx)).collect();
        let grid = div()
            .grid()
            .grid_cols(columns.count() as u16)
            .grid_rows(rows as u16)
            .gap(GAP)
            .h(available.max(smallest))
            .children(children);
        let tray = (self.page == Page::Arranging).then(|| self.hidden_tiles(colors, cx));
        div().flex().flex_col().gap(GAP).p(PAGE_PADDING).children(tray).child(grid)
    }

    fn tile(
        &self,
        placement: &Placement,
        snapshot: &Snapshot,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let tile = placement.tile;
        let content = match tile {
            Tile::Cpu => self.cpu_tile(colors, cx),
            Tile::Memory => self.memory_tile(snapshot, colors),
            Tile::Load => self.load_tile(colors),
            Tile::Swap => self.swap_tile(snapshot, colors),
            Tile::Cores => self.core_tile(colors, cx),
            Tile::Network => self.traffic_tile(Traffic::Network, colors, cx),
            Tile::DiskActivity => self.traffic_tile(Traffic::Disk, colors, cx),
            Tile::DiskSpace => self.space_tile(&self.dashboard.described_filesystems(), colors),
            Tile::Processes => self.process_tile(colors, cx),
            Tile::Temperature => self.temperature_tile(snapshot, colors, cx),
            Tile::Battery => self.battery_tile(snapshot.battery, colors),
        };
        let frame = tile_frame(tile, colors)
            .col_start(line(placement.column))
            .col_end(line(placement.column + placement.width))
            .row_start(line(placement.row))
            .row_end(line(placement.row + placement.height))
            .child(content.size_full());
        if self.page == Page::Arranging {
            return self.movable(frame, tile, colors, cx).into_any_element();
        }
        frame
            .cursor_pointer()
            .hover(|style| style.border_color(colors.border))
            .on_click(cx.listener(move |view, _, window, cx| view.open(tile, window, cx)))
            .into_any_element()
    }

    fn cpu_tile(&self, colors: Colors, cx: &mut Context<Self>) -> Div {
        let usage = self.dashboard.described_sample().map_or(0.0, |sample| sample.cpu_ratio);
        let highest = self.dashboard.statistics(|sample| Some(sample.cpu_ratio));
        let highest = highest
            .map_or(String::new(), |Statistics { highest, .. }| format!("Peak {}", format_percent(highest)));
        let series = vec![self.area(colors, |sample| Some(sample.cpu_ratio))];
        column()
            .child(title_row(Tile::Cpu, secondary(highest, colors), colors))
            .child(value(&format_percent(usage), ValueSize::Hero, colors).text_color(colors.accent))
            .child(self.bare_chart("cpu-chart", series, 1.0, colors, cx).flex_1().min_h_0())
    }

    fn memory_tile(&self, snapshot: &Snapshot, colors: Colors) -> Div {
        let total = snapshot.memory.total_bytes;
        let used = self.dashboard.described_sample().map_or(0, |sample| sample.memory_used_bytes);
        let ratio = self.dashboard.described_sample().map_or(0.0, |sample| sample.memory_ratio(total));
        let middle = div()
            .flex()
            .flex_col()
            .items_center()
            .child(value(&format!("{:.0}%", ratio * 100.0), ValueSize::Large, colors))
            .child(secondary(format!("{} of", format_bytes(used)), colors))
            .child(secondary(format_bytes(total), colors));
        let pressure = snapshot.memory.pressure.filter(|_| self.dashboard.describes_present());
        let pressure = pressure.map(|pressure| format!("Pressure {}", pressure.name()));
        let pressure = secondary(pressure.unwrap_or_default(), colors);
        column()
            .child(title_row(Tile::Memory, pressure, colors))
            .child(ring(ratio, colors, middle).flex_1().min_h_0())
    }

    fn load_tile(&self, colors: Colors) -> Div {
        let sample = self.dashboard.described_sample();
        let cores = sample.map_or(0, |sample| sample.core_ratios.len());
        let Some(load) = sample.and_then(|sample| sample.load) else {
            return small_tile(Tile::Load, div(), "Not reported here".into(), colors);
        };
        let content = div()
            .flex()
            .justify_between()
            .items_end()
            .child(value(&format!("{:.2}", load.one_minute), ValueSize::Medium, colors))
            .child(load_bars(load, cores, colors));
        small_tile(Tile::Load, content, format!("on {}", format_count(cores, "core", "cores")), colors)
    }

    fn swap_tile(&self, snapshot: &Snapshot, colors: Colors) -> Div {
        let total = snapshot.memory.swap_total_bytes;
        if total == 0 {
            return small_tile(
                Tile::Swap,
                value("Off", ValueSize::Medium, colors),
                "No swap space".into(),
                colors,
            );
        }
        let used = self.dashboard.described_sample().map_or(0, |sample| sample.swap_used_bytes);
        let ratio = used_ratio(total, total.saturating_sub(used));
        let content = div()
            .flex()
            .justify_between()
            .items_center()
            .child(value(&format!("{:.0}%", ratio * 100.0), ValueSize::Medium, colors))
            .child(ring(ratio, colors, div()).size(px(32.0)));
        small_tile(Tile::Swap, content, format!("of {}", format_bytes(total)), colors)
    }

    fn core_tile(&self, colors: Colors, cx: &mut Context<Self>) -> Div {
        let busiest = self.dashboard.described_sample().and_then(|sample| {
            let cores = sample.core_ratios.iter().copied().enumerate();
            cores.max_by(|a, b| a.1.total_cmp(&b.1))
        });
        let busiest =
            busiest.map_or(String::new(), |(core, ratio)| format!("Busiest {core} at {:.0}%", ratio * 100.0));
        column()
            .child(title_row(Tile::Cores, secondary(busiest, colors), colors))
            .child(self.heat_map("core-heat", HEAT_COLUMNS, colors, cx).flex_1().min_h_0())
    }

    fn traffic_tile(&self, traffic: Traffic, colors: Colors, cx: &mut Context<Self>) -> Div {
        let (tile, id) = match traffic {
            Traffic::Disk => (Tile::DiskActivity, "disk-chart"),
            Traffic::Network => (Tile::Network, "network-chart"),
        };
        let sample = self.dashboard.described_sample();
        let flow = sample.and_then(|sample| self.dashboard.flow(traffic, sample));
        let (incoming, outgoing) = traffic_names(traffic);
        let series = self.mirrored(traffic, colors);
        let limit = mirrored_limit(&series).limit;
        let readings = div()
            .w(px(168.0))
            .flex_none()
            .flex()
            .flex_col()
            .justify_around()
            .child(reading(Icon::Incoming, incoming, flow.map(|flow| flow.incoming), colors))
            .child(reading(Icon::Outgoing, outgoing, flow.map(|flow| flow.outgoing), colors));
        let chart = self.bare_chart(id, series, limit, colors, cx).flex_1().min_w_0();
        column()
            .child(title_row(tile, self.device_switch(traffic, colors, cx), colors))
            .child(div().flex_1().min_h_0().flex().gap_3().child(readings).child(chart))
    }

    /// Steps through all devices together and each one alone.
    fn device_switch(&self, traffic: Traffic, colors: Colors, cx: &mut Context<Self>) -> Stateful<Div> {
        let chosen = self.dashboard.chosen_device(traffic);
        let text = chosen.map_or("All devices".to_owned(), printable);
        let id = match traffic {
            Traffic::Disk => "drive-switch",
            Traffic::Network => "interface-switch",
        };
        chip(id, text, false, colors)
            .on_click(cx.listener(move |view, _, _, cx| {
                cx.stop_propagation();
                view.switch_device(traffic, cx);
            }))
            .tooltip(tooltip("Show the next device", None, colors))
    }

    fn space_tile(&self, filesystems: &[Filesystem], colors: Colors) -> Div {
        let mut fullest_first: Vec<&Filesystem> = filesystems.iter().collect();
        fullest_first.sort_by(|a, b| space_ratio(b).total_cmp(&space_ratio(a)));
        let hidden = filesystems.len().saturating_sub(SHOWN_FILESYSTEMS);
        let note = if hidden > 0 { format!("{hidden} more") } else { String::new() };
        let rows = fullest_first.into_iter().take(SHOWN_FILESYSTEMS);
        let tile = column().child(title_row(Tile::DiskSpace, secondary(note, colors), colors));
        if filesystems.is_empty() {
            return tile.child(secondary("No disks were found.", colors));
        }
        tile.child(
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .gap_2()
                .children(rows.map(|filesystem| self.space_row(filesystem, colors))),
        )
    }

    /// The row itself is the meter.
    pub fn space_row(&self, filesystem: &Filesystem, colors: Colors) -> Div {
        let ratio = space_ratio(filesystem);
        let level = Level::of_used_ratio(ratio);
        let mountpoint = printable(&filesystem.mountpoint);
        let id = gpui::SharedString::from(format!("space {mountpoint}"));
        let name = div().id(id).flex_1().min_w_0().truncate().child(mountpoint.clone());
        let free = format!("{} free", format_bytes(filesystem.available_bytes));
        let forecast = self.dashboard.fill_forecast(&filesystem.mountpoint);
        let note = forecast.map_or(free.clone(), |forecast| forecast.describe());
        let fill = level_color(level, colors).opacity(0.28);
        div()
            .flex_1()
            .min_h(px(48.0))
            .max_h(MAX_SPACE_ROW_HEIGHT)
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h(px(28.0))
                    .rounded(px(8.0))
                    .bg(colors.raised)
                    .child(div().absolute().inset_0().child(bar(ratio, fill, px(8.0)).h_full()))
                    .child(
                        div()
                            .relative()
                            .h_full()
                            .flex()
                            .items_center()
                            .gap_2()
                            .px_3()
                            .child(name.tooltip(tooltip(mountpoint, None, colors)))
                            .child(level_badge(level, colors))
                            .child(
                                div()
                                    .flex_none()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(format!("{:.0}%", ratio * 100.0)),
                            ),
                    ),
            )
            .child(secondary(note, colors).px_3())
    }

    fn process_tile(&self, colors: Colors, cx: &mut Context<Self>) -> Div {
        column()
            .gap_1()
            .child(title_row(Tile::Processes, self.order_chips(colors, cx), colors))
            .child(self.process_bars(LISTED_PROCESSES, colors).flex_1().min_h_0())
    }

    fn order_chips(&self, colors: Colors, cx: &mut Context<Self>) -> Div {
        let chip = |id, label, shortcut, order| {
            chip(id, label, self.dashboard.process_order == order, colors)
                .on_click(cx.listener(move |view, _, _, cx| {
                    cx.stop_propagation();
                    view.order_processes(order, cx);
                }))
                .tooltip(tooltip(label, Some(shortcut), colors))
        };
        div().flex().gap_1().child(chip("by-cpu", "By CPU", "C", ProcessOrder::Cpu)).child(chip(
            "by-memory",
            "By memory",
            "M",
            ProcessOrder::Memory,
        ))
    }

    /// The heaviest processes of the described moment, each on a bar of its share.
    pub fn process_bars(&self, count: usize, colors: Colors) -> Div {
        let processes = self.dashboard.top_processes(count);
        if processes.is_empty() {
            return div().child(secondary("Not remembered for this moment.", colors));
        }
        let order = self.dashboard.process_order;
        let largest = processes.first().map_or(0.0, |process| weight(process, order));
        let rows = processes.iter().map(|process| {
            let share = if largest > 0.0 { weight(process, order) / largest } else { 0.0 };
            process_bar(process, share, colors)
        });
        div().flex().flex_col().justify_between().children(rows)
    }

    fn temperature_tile(&self, snapshot: &Snapshot, colors: Colors, cx: &mut Context<Self>) -> Div {
        let celsius = self.dashboard.described_sample().and_then(|sample| sample.hottest_celsius);
        let text = format_known(celsius, |celsius| format!("{celsius:.0} °C"));
        let is_present = self.dashboard.describes_present();
        let hottest = snapshot
            .temperatures
            .iter()
            .max_by(|a, b| a.celsius.total_cmp(&b.celsius))
            .filter(|_| is_present);
        let sensor = hottest.map_or(String::new(), |reading| printable(&reading.sensor));
        let series = vec![self.area(colors, |sample| sample.hottest_celsius)];
        let chart = self.bare_chart("temperature-chart", series, 100.0, colors, cx);
        let content = div()
            .flex()
            .gap_3()
            .child(value(&text, ValueSize::Medium, colors))
            .child(chart.flex_1().min_w_0());
        small_tile(Tile::Temperature, content, sensor, colors)
    }

    fn battery_tile(&self, battery: Option<Battery>, colors: Colors) -> Div {
        let charge = self.dashboard.described_sample().and_then(|sample| sample.battery_ratio);
        let text = format_known(charge, |charge| format!("{:.0}%", charge * 100.0));
        let content = div()
            .flex()
            .justify_between()
            .items_center()
            .child(value(&text, ValueSize::Medium, colors))
            .children(charge.map(|charge| battery_shape(charge, colors)));
        let state = battery.filter(|_| self.dashboard.describes_present());
        let state = state.map_or(String::new(), |battery| battery.state.name().to_owned());
        small_tile(Tile::Battery, content, state, colors)
    }
}

fn has_data(tile: Tile, snapshot: &Snapshot) -> bool {
    match tile {
        Tile::Temperature => !snapshot.temperatures.is_empty(),
        Tile::Battery => snapshot.battery.is_some(),
        _ => true,
    }
}

/// Grid lines are counted from one.
fn line(index: usize) -> i16 {
    index as i16 + 1
}

fn tile_frame(tile: Tile, colors: Colors) -> Stateful<Div> {
    div()
        .id(tile.key())
        .role(Role::Button)
        .aria_label(tile.title())
        .tab_index(0)
        .relative()
        .min_w_0()
        .min_h_0()
        .p_4()
        .overflow_hidden()
        .rounded(TILE_RADIUS)
        .border_1()
        .border_color(colors.surface)
        .bg(colors.surface)
        .when(tile == Tile::Cpu, |frame| {
            let glow = linear_color_stop(colors.surface.blend(colors.accent.opacity(GLOW_OPACITY)), 0.0);
            frame.bg(linear_gradient(160.0, glow, linear_color_stop(colors.surface, 0.7)))
        })
        .focus_visible(|style| style.border_color(colors.ink))
}

fn column() -> Div {
    div().flex().flex_col().gap_2()
}

fn title_row(tile: Tile, note: impl IntoElement, colors: Colors) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_between()
        .gap_2()
        .h(px(20.0))
        .child(
            div()
                .flex_none()
                .text_size(SECONDARY_TEXT)
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(colors.ink)
                .child(tile.title()),
        )
        .child(note)
}

fn small_tile(tile: Tile, content: impl IntoElement, note: String, colors: Colors) -> Div {
    column()
        .gap_0()
        .justify_between()
        .child(title_row(tile, div(), colors))
        .child(content)
        .child(secondary(note, colors))
}

pub fn traffic_names(traffic: Traffic) -> (&'static str, &'static str) {
    match traffic {
        Traffic::Disk => ("read", "written"),
        Traffic::Network => ("received", "sent"),
    }
}

fn reading(arrow: Icon, name: &'static str, bytes_per_second: Option<f64>, colors: Colors) -> Div {
    let color = if arrow == Icon::Incoming { colors.accent } else { colors.second_series };
    let text = bytes_per_second.map_or("Measuring".to_owned(), format_rate);
    div()
        .flex()
        .items_center()
        .gap_1()
        .whitespace_nowrap()
        .child(icon(arrow, color).size(px(12.0)))
        .child(div().text_size(px(16.0)).font_weight(FontWeight::SEMIBOLD).child(text))
        .child(secondary(name, colors).flex_none())
}

/// One bar for each average. Full height means one runnable process per core.
fn load_bars(load: LoadAverage, cores: usize, colors: Colors) -> Div {
    let averages = [load.one_minute, load.five_minutes, load.fifteen_minutes];
    let bars = averages.map(|average| {
        let share = (average / cores.max(1) as f64).clamp(0.04, 1.0) as f32;
        div()
            .w(px(8.0))
            .h_full()
            .flex()
            .flex_col()
            .justify_end()
            .rounded(px(4.0))
            .bg(colors.raised)
            .child(div().h(relative(share)).rounded(px(4.0)).bg(colors.accent))
    });
    div().flex().flex_none().gap_1().h(px(32.0)).children(bars)
}

fn battery_shape(charge: f64, colors: Colors) -> Div {
    let body = div()
        .w(px(44.0))
        .h(px(20.0))
        .p(px(2.0))
        .rounded(px(6.0))
        .border_1()
        .border_color(colors.muted)
        .child(bar(charge, colors.accent, px(4.0)).h_full());
    let cap = div().w(px(2.0)).h(px(8.0)).rounded(px(1.0)).bg(colors.muted);
    div().flex().flex_none().items_center().gap(px(2.0)).child(body).child(cap)
}

fn space_ratio(filesystem: &Filesystem) -> f64 {
    used_ratio(filesystem.size_bytes, filesystem.available_bytes)
}

fn weight(process: &Process, order: ProcessOrder) -> f64 {
    match order {
        ProcessOrder::Cpu => process.cpu_ratio,
        ProcessOrder::Memory => process.resident_bytes as f64,
    }
}

fn process_bar(process: &Process, share: f64, colors: Colors) -> Div {
    let name = printable(&process.name);
    let id = ("process-bar", process.pid as usize);
    let number = |text| div().w(px(76.0)).flex_none().flex().justify_end().child(text);
    let fill = bar(share, colors.accent.opacity(ROW_BAR_OPACITY), px(6.0)).h_full();
    div().relative().h(px(24.0)).flex_none().child(div().absolute().inset_0().child(fill)).child(
        div()
            .relative()
            .h_full()
            .flex()
            .items_center()
            .px_2()
            .child(
                div()
                    .id(id)
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(name.clone())
                    .tooltip(tooltip(name, None, colors)),
            )
            .child(number(format_percent(process.cpu_ratio)))
            .child(number(format_bytes(process.resident_bytes)).text_color(colors.muted)),
    )
}
