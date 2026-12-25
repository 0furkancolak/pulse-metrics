//! The board and what each panel shows on it.

use gpui::{
    AnyElement, Context, Div, FontWeight, InteractiveElement, IntoElement, ParentElement, Pixels, Role,
    Stateful, StatefulInteractiveElement, Styled, div, px,
};

use super::plot::traffic_axis;
use super::widgets::{Choice, Tip, choice, secondary, small_icon, swatch, title};
use super::{Page, View};
use crate::alerts::used_ratio;
use crate::gui::assets::Icon;
use crate::gui::board::{Columns, Placement, Tile, arrange, row_count};
use crate::gui::scale::{format_known, memory_axis, percent_axis};
use crate::gui::state::Traffic;
use crate::gui::theme::Colors;
use crate::snapshot::{Battery, Snapshot};
use crate::units::{format_bytes, format_count, format_percent, format_rate, printable};

/// The width of the borders where panels meet.
const LINE: Pixels = px(1.0);
const MIN_ROW_HEIGHT: Pixels = px(80.0);
/// More do not fit, the page of the cores has all of them.
const LISTED_CORES: usize = 10;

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
            return self.nothing_shown(colors, cx).h(height);
        }
        let placements = arrange(&tiles, columns);
        let rows = row_count(&placements);
        let smallest = MIN_ROW_HEIGHT * rows as f32;
        let children: Vec<AnyElement> =
            placements.iter().map(|placement| self.tile(placement, snapshot, colors, cx)).collect();
        let has_tiles = !tiles.is_empty();
        // The ground shows through the gaps, which draws every border exactly once.
        let grid = has_tiles.then(|| {
            div()
                .grid()
                .flex_1()
                .grid_cols(columns.count() as u16)
                .grid_rows(rows as u16)
                .gap(LINE)
                .bg(colors.border)
                .min_h(smallest)
                .children(children)
        });
        let tray = (self.page == Page::Arranging).then(|| self.hidden_tiles(colors, cx));
        div().flex().flex_col().min_h(height).children(tray).children(grid)
    }

    fn tile(
        &self,
        placement: &Placement,
        snapshot: &Snapshot,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let tile = placement.tile;
        let frame = tile_frame(tile, colors)
            .col_start(line(placement.column))
            .col_end(line(placement.column + placement.width))
            .row_start(line(placement.row))
            .row_end(line(placement.row + placement.height));
        if self.page == Page::Arranging {
            return self.movable(frame, tile, colors, cx).into_any_element();
        }
        let content = match tile {
            Tile::Cpu => self.cpu_tile(colors, cx),
            Tile::Memory => self.memory_tile(snapshot, colors, cx),
            Tile::Load => self.load_tile(colors),
            Tile::Swap => self.swap_tile(snapshot, colors),
            Tile::Cores => self.core_tile(colors, cx),
            Tile::Network => self.traffic_tile(Traffic::Network, colors, cx),
            Tile::DiskActivity => self.traffic_tile(Traffic::Disk, colors, cx),
            Tile::Interfaces => self.interface_tile(snapshot, colors),
            Tile::DiskSpace => self.space_tile(colors),
            Tile::Processes => self.process_tile(snapshot, colors, cx),
            Tile::Temperature => self.temperature_tile(snapshot, colors),
            Tile::Battery => self.battery_tile(snapshot.battery, colors),
        };
        frame
            .cursor_pointer()
            .on_click(cx.listener(move |view, _, window, cx| view.open(tile, window, cx)))
            .child(content.size_full())
            .into_any_element()
    }

    fn cpu_tile(&self, colors: Colors, cx: &mut Context<Self>) -> Div {
        let usage = self.dashboard.described_sample().map_or(0.0, |sample| sample.cpu_ratio);
        let highest = self.dashboard.statistics(|sample| Some(sample.cpu_ratio));
        let highest = highest.map(|statistics| format!("highest {}", format_percent(statistics.highest)));
        let series = vec![self.series(colors.accent, |sample| Some(sample.cpu_ratio))];
        column()
            .child(value_row(Tile::Cpu, format_percent(usage), highest.unwrap_or_default(), colors))
            .child(self.labeled_chart("cpu-chart", series, percent_axis(), colors, cx))
    }

    fn memory_tile(&self, snapshot: &Snapshot, colors: Colors, cx: &mut Context<Self>) -> Div {
        let total = snapshot.memory.total_bytes;
        let used = self.dashboard.described_sample().map_or(0, |sample| sample.memory_used_bytes);
        let pressure = snapshot.memory.pressure.filter(|_| self.dashboard.describes_present());
        let pressure = pressure.map(|pressure| format!(", pressure {}", pressure.name()));
        let note = format!("used of {}{}", format_bytes(total), pressure.unwrap_or_default());
        let series = vec![self.series(colors.accent, |sample| Some(sample.memory_used_bytes as f64))];
        column().child(value_row(Tile::Memory, format_bytes(used), note, colors)).child(self.labeled_chart(
            "memory-chart",
            series,
            memory_axis(total),
            colors,
            cx,
        ))
    }

    fn load_tile(&self, colors: Colors) -> Div {
        let load = self.dashboard.described_sample().and_then(|sample| sample.load);
        let Some(load) = load else {
            return small_tile(Tile::Load, "-".into(), "Not reported here".into(), colors);
        };
        let earlier = format!("5 min {:.2}, 15 min {:.2}", load.five_minutes, load.fifteen_minutes);
        small_tile(Tile::Load, format!("{:.2}", load.one_minute), earlier, colors)
    }

    fn swap_tile(&self, snapshot: &Snapshot, colors: Colors) -> Div {
        let total = snapshot.memory.swap_total_bytes;
        if total == 0 {
            return small_tile(Tile::Swap, "None".into(), "No swap space in use".into(), colors);
        }
        let used = self.dashboard.described_sample().map_or(0, |sample| sample.swap_used_bytes);
        let share = used_ratio(total, total.saturating_sub(used));
        let note = format!("{:.0}% of {}", share * 100.0, format_bytes(total));
        small_tile(Tile::Swap, format_bytes(used), note, colors)
    }

    fn temperature_tile(&self, snapshot: &Snapshot, colors: Colors) -> Div {
        let celsius = self.dashboard.described_sample().and_then(|sample| sample.hottest_celsius);
        let hottest = snapshot.temperatures.iter().max_by(|a, b| a.celsius.total_cmp(&b.celsius));
        let hottest = hottest.filter(|_| self.dashboard.describes_present());
        let sensor = hottest.map_or("Hottest sensor".into(), |reading| printable(&reading.sensor));
        small_tile(Tile::Temperature, format_known(celsius, format_celsius), sensor, colors)
    }

    fn battery_tile(&self, battery: Option<Battery>, colors: Colors) -> Div {
        let charge = self.dashboard.described_sample().and_then(|sample| sample.battery_ratio);
        let state = battery.filter(|_| self.dashboard.describes_present());
        let state = state.map_or(String::new(), |battery| battery.state.name().to_owned());
        let charge = format_known(charge, |charge| format!("{:.0}%", charge * 100.0));
        small_tile(Tile::Battery, charge, state, colors)
    }

    fn core_tile(&self, colors: Colors, cx: &mut Context<Self>) -> Div {
        let count = self.dashboard.described_sample().map_or(0, |sample| sample.core_ratios.len());
        let hidden = count.saturating_sub(LISTED_CORES);
        let note = match hidden {
            0 => "usage of each, 0 to 100%".to_owned(),
            hidden => format!("{hidden} more"),
        };
        let rows = self.core_rows(LISTED_CORES, colors, cx);
        column().child(title_row(Tile::Cores, secondary(note, colors), colors)).child(rows)
    }

    /// One line chart per core with its usage at the described moment.
    pub fn core_rows(&self, count: usize, colors: Colors, cx: &mut Context<Self>) -> Div {
        let ratios = self.dashboard.described_sample().map_or(&[][..], |sample| &sample.core_ratios);
        let rows = ratios.iter().take(count).enumerate().map(|(core, ratio)| {
            div()
                .flex()
                .flex_1()
                .min_h(px(20.0))
                .items_center()
                .gap_3()
                .child(secondary(format!("Core {core}"), colors).w(px(48.0)).flex_none())
                .child(self.core_chart(core, colors, cx).flex_1().min_w_0().h_full().pt(px(6.0)))
                .child(right_text(format!("{:.0}%", ratio * 100.0)).w(px(40.0)))
        });
        div().flex_1().min_h_0().flex().flex_col().children(rows)
    }

    fn traffic_tile(&self, traffic: Traffic, colors: Colors, cx: &mut Context<Self>) -> Div {
        let (tile, id) = match traffic {
            Traffic::Disk => (Tile::DiskActivity, "disk-chart"),
            Traffic::Network => (Tile::Network, "network-chart"),
        };
        let series = self.traffic_series(traffic, colors);
        let axis = traffic_axis(&series);
        column()
            .child(title_row(tile, self.device_switch(traffic, colors, cx), colors))
            .child(self.traffic_values(traffic, colors))
            .child(self.labeled_chart(id, series, axis, colors, cx))
    }

    /// The current rates, which also say what the two lines of the chart are.
    pub fn traffic_values(&self, traffic: Traffic, colors: Colors) -> Div {
        let sample = self.dashboard.described_sample();
        let flow = sample.and_then(|sample| self.dashboard.flow(traffic, sample));
        let (incoming, outgoing) = traffic_names(traffic);
        let value = |color, name, rate: Option<f64>| {
            div()
                .flex()
                .items_center()
                .gap_1p5()
                .whitespace_nowrap()
                .child(swatch(color))
                .child(title(format_known(rate, format_rate)))
                .child(secondary(name, colors))
        };
        div()
            .flex()
            .flex_none()
            .overflow_hidden()
            .gap_4()
            .child(value(colors.accent, incoming, flow.map(|flow| flow.incoming)))
            .child(value(colors.muted, outgoing, flow.map(|flow| flow.outgoing)))
    }

    /// Steps through all devices together and each one alone.
    fn device_switch(&self, traffic: Traffic, colors: Colors, cx: &mut Context<Self>) -> Stateful<Div> {
        let text = self.dashboard.chosen_device(traffic).map_or(all_devices(traffic).to_owned(), printable);
        let id = match traffic {
            Traffic::Disk => "drive-switch",
            Traffic::Network => "interface-switch",
        };
        choice(id, text, Choice::Other, colors)
            // Its text ends where the chart ends.
            .mr(px(-8.0))
            .on_click(cx.listener(move |view, _, _, cx| {
                cx.stop_propagation();
                view.switch_device(traffic, cx);
            }))
            .tooltip(Tip::new("Show the next device alone").show(colors))
    }

    fn process_tile(&self, snapshot: &Snapshot, colors: Colors, cx: &mut Context<Self>) -> Div {
        let count = snapshot.processes.as_ref().map_or(0, Vec::len);
        let note = format!("all {}", format_count(count, "process", "processes"));
        column()
            .child(title_row(Tile::Processes, secondary(note, colors), colors))
            .child(self.top_process_table(colors, cx))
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
        .group(tile.key())
        .relative()
        .min_w_0()
        .min_h_0()
        .px_3()
        .py(px(7.0))
        .overflow_hidden()
        .border_1()
        .border_color(colors.panel)
        .bg(colors.panel)
        .focus_visible(|style| style.border_color(colors.accent))
}

fn column() -> Div {
    div().flex().flex_col().gap_1()
}

fn tile_name(tile: Tile, colors: Colors) -> Div {
    let opens =
        small_icon(Icon::Later, colors.muted).group_hover(tile.key(), |style| style.text_color(colors.text));
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap_1()
        .child(div().font_weight(FontWeight::SEMIBOLD).child(tile.title()))
        .child(opens)
}

pub fn title_row(tile: Tile, note: impl IntoElement, colors: Colors) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_between()
        .gap_2()
        .h(px(20.0))
        .child(tile_name(tile, colors))
        .child(note)
}

/// The name, the current value and what else is worth knowing about it.
fn value_row(tile: Tile, value: String, note: String, colors: Colors) -> Div {
    let value = div()
        .flex()
        .min_w_0()
        .items_center()
        .gap_2()
        .child(title(value).flex_none())
        .child(secondary(note, colors));
    title_row(tile, value, colors)
}

fn small_tile(tile: Tile, value: String, note: String, colors: Colors) -> Div {
    column()
        .gap_0()
        .justify_between()
        .child(title_row(tile, div(), colors))
        .child(title(value).flex_none())
        .child(secondary(note, colors).flex_none())
}

pub fn right_text(text: String) -> Div {
    div().flex().flex_none().justify_end().child(text)
}

pub fn traffic_names(traffic: Traffic) -> (&'static str, &'static str) {
    match traffic {
        Traffic::Disk => ("read", "written"),
        Traffic::Network => ("received", "sent"),
    }
}

pub fn all_devices(traffic: Traffic) -> &'static str {
    match traffic {
        Traffic::Disk => "All drives",
        Traffic::Network => "All interfaces",
    }
}

pub fn format_celsius(celsius: f64) -> String {
    format!("{celsius:.0} °C")
}
