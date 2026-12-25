//! One tile over the whole window.

use gpui::{Context, Div, FontWeight, ParentElement, Pixels, StatefulInteractiveElement, Styled, div, px};

use super::View;
use super::plot::mirrored_limit;
use super::tiles::{GAP, PAGE_PADDING, TILE_RADIUS, traffic_names};
use super::widgets::{SECONDARY_TEXT, ValueSize, chip, meter, secondary, value};
use crate::gui::board::{Columns, Tile};
use crate::gui::chart::Series;
use crate::gui::history::{KEPT_PROCESSES, Sample};
use crate::gui::scale::{Axis, format_known, load_axis, memory_axis, percent_axis};
use crate::gui::state::Traffic;
use crate::gui::theme::Colors;
use crate::snapshot::{Filesystem, Snapshot};
use crate::units::{format_bytes, format_count, format_percent, format_rate, printable};

const HEAT_COLUMNS: usize = 90;
const CORE_ROW_HEIGHT: Pixels = px(24.0);
const SIDE_WIDTH: Pixels = px(320.0);

/// A name and the text of its value.
type Reading = (String, String);

struct Measurement {
    readings: Vec<Reading>,
    series: Vec<Series>,
    axis: Axis,
    /// Of the visible time.
    statistics: Vec<Reading>,
}

impl View {
    pub fn detail(
        &self,
        tile: Tile,
        snapshot: &Snapshot,
        columns: Columns,
        height: Pixels,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> Div {
        let page = div().p(PAGE_PADDING).flex().gap(GAP);
        if tile == Tile::Processes {
            return page
                .h(height)
                .child(panel(colors).flex_1().child(self.process_table(columns, colors, cx)));
        }
        let main = panel(colors).flex_1().children(self.main_part(tile, snapshot, colors, cx));
        let side = panel(colors)
            .child(heading("Processes at this moment"))
            .child(self.process_bars(KEPT_PROCESSES, colors).justify_start().gap_1());
        match columns {
            Columns::Wide => page.h(height).child(main).child(side.w(SIDE_WIDTH).flex_none()),
            Columns::Medium | Columns::Narrow => page.flex_col().child(main.flex_none()).child(side),
        }
    }

    fn main_part(&self, tile: Tile, snapshot: &Snapshot, colors: Colors, cx: &mut Context<Self>) -> Vec<Div> {
        match tile {
            Tile::Cores => return self.core_rows(colors, cx),
            Tile::DiskSpace => {
                return self
                    .dashboard
                    .described_filesystems()
                    .iter()
                    .map(|disk| self.disk_details(disk, colors))
                    .collect();
            }
            _ => {}
        }
        let Some(measurement) = self.measurement(tile, snapshot, colors) else {
            return vec![secondary("This system does not report it.", colors)];
        };
        let readings = measurement.readings.into_iter().map(|(name, text)| {
            let value = value(&text, ValueSize::Large, colors);
            div().flex().flex_col().child(value).child(secondary(name, colors))
        });
        let mut parts = vec![div().flex().flex_wrap().gap_x_8().gap_y_2().children(readings)];
        parts.extend(traffic_of(tile).map(|traffic| self.device_chips(traffic, colors, cx)));
        parts.push(self.labeled_chart("detail", measurement.series, measurement.axis, colors, cx));
        parts.push(statistics_row(measurement.statistics, colors));
        if tile == Tile::Temperature && self.dashboard.describes_present() {
            parts.push(sensor_list(snapshot, colors));
        }
        parts
    }

    fn measurement(&self, tile: Tile, snapshot: &Snapshot, colors: Colors) -> Option<Measurement> {
        let sample = self.dashboard.described_sample()?;
        let memory = &snapshot.memory;
        let single = |readings, select: fn(&Sample) -> Option<f64>, axis: Axis, format: fn(f64) -> String| {
            Measurement {
                readings,
                series: vec![self.area(colors, select)],
                axis,
                statistics: self.summary("", format, select),
            }
        };
        let bytes: fn(f64) -> String = |bytes| format_bytes(bytes as u64);
        Some(match tile {
            Tile::Cpu => {
                let name = format!(
                    "average of {}",
                    format_count(sample.core_ratios.len(), "logical core", "logical cores")
                );
                let readings = vec![(name, format_percent(sample.cpu_ratio))];
                single(readings, |sample| Some(sample.cpu_ratio), percent_axis(), format_percent)
            }
            Tile::Memory => {
                let available = memory.total_bytes.saturating_sub(sample.memory_used_bytes);
                let mut readings = vec![
                    ("used".into(), format_bytes(sample.memory_used_bytes)),
                    ("available".into(), format_bytes(available)),
                ];
                let pressure = memory.pressure.filter(|_| self.dashboard.describes_present());
                readings.extend(pressure.map(|pressure| ("pressure".into(), pressure.name().into())));
                let axis = memory_axis(memory.total_bytes);
                single(readings, |sample| Some(sample.memory_used_bytes as f64), axis, bytes)
            }
            Tile::Swap => {
                let name = format!("used of {}", format_bytes(memory.swap_total_bytes));
                let readings = vec![(name, format_bytes(sample.swap_used_bytes))];
                let axis = memory_axis(memory.swap_total_bytes);
                single(readings, |sample| Some(sample.swap_used_bytes as f64), axis, bytes)
            }
            Tile::Load => {
                let load = sample.load?;
                let averages = [
                    ("1 minute", load.one_minute),
                    ("5 minutes", load.five_minutes),
                    ("15 minutes", load.fifteen_minutes),
                ];
                let readings = averages.map(|(name, average)| (name.into(), format!("{average:.2}")));
                let one_minute: fn(&Sample) -> Option<f64> = |sample| Some(sample.load?.one_minute);
                let axis = load_axis(self.area(colors, one_minute).peak());
                single(readings.into(), one_minute, axis, |load| format!("{load:.2}"))
            }
            Tile::Temperature => {
                let readings =
                    vec![("hottest sensor".into(), format_known(sample.hottest_celsius, format_celsius))];
                let axis = Axis { limit: 100.0, labels: ["100 °C", "50 °C", "0 °C"].map(String::from) };
                single(readings, |sample| sample.hottest_celsius, axis, format_celsius)
            }
            Tile::Battery => {
                let state = snapshot.battery.filter(|_| self.dashboard.describes_present());
                let state = state.map_or("charge", |battery| battery.state.name()).to_owned();
                let readings = vec![(state, format_known(sample.battery_ratio, format_percent))];
                single(readings, |sample| sample.battery_ratio, percent_axis(), format_percent)
            }
            Tile::Network => self.traffic_measurement(Traffic::Network, sample, colors),
            Tile::DiskActivity => self.traffic_measurement(Traffic::Disk, sample, colors),
            Tile::Cores | Tile::DiskSpace | Tile::Processes => return None,
        })
    }

    fn traffic_measurement(&self, traffic: Traffic, sample: &Sample, colors: Colors) -> Measurement {
        let (incoming, outgoing) = traffic_names(traffic);
        let flow = self.dashboard.flow(traffic, sample);
        let series = self.mirrored(traffic, colors);
        let Axis { limit, labels: [highest, ..] } = mirrored_limit(&series);
        let mut statistics = self
            .summary(incoming, format_rate, |sample| Some(self.dashboard.flow(traffic, sample)?.incoming));
        statistics.extend(
            self.summary(outgoing, format_rate, |sample| {
                Some(self.dashboard.flow(traffic, sample)?.outgoing)
            }),
        );
        Measurement {
            readings: vec![
                (
                    format!("{incoming}, above the middle"),
                    format_known(flow.map(|flow| flow.incoming), format_rate),
                ),
                (
                    format!("{outgoing}, below the middle"),
                    format_known(flow.map(|flow| flow.outgoing), format_rate),
                ),
            ],
            series,
            axis: Axis { limit, labels: [highest.clone(), "0".into(), highest] },
            statistics,
        }
    }

    fn summary(
        &self,
        subject: &str,
        format: fn(f64) -> String,
        select: impl Fn(&Sample) -> Option<f64>,
    ) -> Vec<Reading> {
        let Some(statistics) = self.dashboard.statistics(select) else { return Vec::new() };
        let entries =
            [("lowest", statistics.lowest), ("average", statistics.average), ("highest", statistics.highest)];
        let entries =
            entries.map(|(name, value)| (format!("{subject} {name}").trim().to_owned(), format(value)));
        entries.into()
    }

    fn device_chips(&self, traffic: Traffic, colors: Colors, cx: &mut Context<Self>) -> Div {
        let devices = self.dashboard.devices(traffic).into_iter().map(Some);
        let chips = std::iter::once(None).chain(devices).enumerate().map(|(index, device)| {
            let text = device.as_deref().map_or("All devices".to_owned(), printable);
            let is_chosen = self.dashboard.chosen_device(traffic) == device.as_deref();
            chip(("device", index), text, is_chosen, colors).on_click(cx.listener(move |view, _, _, cx| {
                view.dashboard.choose_device(traffic, device.clone());
                cx.notify();
            }))
        });
        div().flex().flex_wrap().gap_1().children(chips)
    }

    fn core_rows(&self, colors: Colors, cx: &mut Context<Self>) -> Vec<Div> {
        let ratios = self.dashboard.described_sample().map_or(&[][..], |sample| &sample.core_ratios);
        let height = CORE_ROW_HEIGHT * ratios.len() as f32;
        let labels = ratios.iter().enumerate().map(|(core, ratio)| {
            div()
                .flex_1()
                .flex()
                .items_center()
                .justify_between()
                .child(secondary(format!("Core {core}"), colors))
                .child(format!("{:.0}%", ratio * 100.0))
        });
        let labels = div().w(px(96.0)).flex_none().flex().flex_col().children(labels);
        let map = self.heat_map("detail-heat", HEAT_COLUMNS, colors, cx).flex_1().min_w_0();
        let time_labels = self.time_labels().pl(px(108.0)).text_size(SECONDARY_TEXT).text_color(colors.muted);
        vec![
            secondary("Brighter means busier. The number is the usage at the chosen moment.", colors),
            div().flex_1().min_h(height).flex().gap_3().child(labels).child(map),
            time_labels,
        ]
    }

    fn disk_details(&self, filesystem: &Filesystem, colors: Colors) -> Div {
        let device = format!(
            "{} with {}, {} of {} available",
            printable(&filesystem.device),
            printable(&filesystem.fstype),
            format_bytes(filesystem.available_bytes),
            format_bytes(filesystem.size_bytes),
        );
        self.space_row(filesystem, colors).child(secondary(device, colors).px_3())
    }
}

fn traffic_of(tile: Tile) -> Option<Traffic> {
    match tile {
        Tile::Network => Some(Traffic::Network),
        Tile::DiskActivity => Some(Traffic::Disk),
        _ => None,
    }
}

fn panel(colors: Colors) -> Div {
    div()
        .min_w_0()
        .min_h_0()
        .flex()
        .flex_col()
        .gap_4()
        .p_6()
        .overflow_hidden()
        .rounded(TILE_RADIUS)
        .bg(colors.surface)
}

fn heading(text: &'static str) -> Div {
    div().font_weight(FontWeight::SEMIBOLD).child(text)
}

fn statistics_row(statistics: Vec<Reading>, colors: Colors) -> Div {
    let entries = statistics.into_iter().map(|(name, text)| {
        let text = div().font_weight(FontWeight::SEMIBOLD).child(text);
        div().flex().flex_col().child(secondary(name, colors)).child(text)
    });
    div().flex().flex_none().flex_wrap().gap_x_8().gap_y_2().children(entries)
}

fn sensor_list(snapshot: &Snapshot, colors: Colors) -> Div {
    let rows = snapshot.temperatures.iter().map(|reading| {
        div()
            .flex()
            .items_center()
            .gap_3()
            .child(div().flex_1().min_w_0().truncate().child(printable(&reading.sensor)))
            .child(div().w(px(120.0)).child(meter(reading.celsius / 100.0, px(6.0), colors)))
            .child(div().w(px(56.0)).flex().justify_end().child(format_celsius(reading.celsius)))
    });
    div().flex().flex_col().gap_1().children(rows)
}

fn format_celsius(celsius: f64) -> String {
    format!("{celsius:.0} °C")
}
