//! One panel over the whole window.

use gpui::{Context, Div, FontWeight, ParentElement, Pixels, StatefulInteractiveElement, Styled, div, px};

use super::View;
use super::plot::traffic_axis;
use super::tiles::{all_devices, format_celsius, right_text, traffic_names};
use super::widgets::{Choice, SMALL_TEXT, choice, meter, secondary, title};
use crate::gui::board::{Columns, Tile};
use crate::gui::chart::Series;
use crate::gui::history::Sample;
use crate::gui::scale::{Axis, format_known, load_axis, memory_axis, percent_axis};
use crate::gui::state::Traffic;
use crate::gui::theme::Colors;
use crate::snapshot::Snapshot;
use crate::units::{format_bytes, format_count, format_percent, format_rate, printable};

const SIDE_WIDTH: Pixels = px(360.0);
const MIN_CHART_HEIGHT: Pixels = px(220.0);
const MIN_CORE_HEIGHT: Pixels = px(28.0);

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
        let explanation = secondary(explanation(tile), colors).flex_none();
        let whole_page = match tile {
            Tile::Processes => return div().h(height).child(self.process_table(columns, colors, cx)),
            Tile::DiskSpace => Some(self.disk_page(colors)),
            Tile::Interfaces => Some(self.interface_page(snapshot, colors)),
            _ => None,
        };
        if let Some(page) = whole_page {
            return part().child(explanation).child(page);
        }
        let main = part().flex_1().child(explanation).children(self.main_part(tile, snapshot, colors, cx));
        let side = part()
            .border_color(colors.border)
            .child(div().font_weight(FontWeight::SEMIBOLD).child("Processes at this moment"))
            .child(self.top_process_table(colors, cx));
        match columns {
            Columns::Wide => {
                let side = side.w(SIDE_WIDTH).flex_none().border_l_1();
                div().flex().min_h(height).child(main).child(side)
            }
            Columns::Medium | Columns::Narrow => {
                div().flex().flex_col().child(main.flex_none()).child(side.border_t_1())
            }
        }
    }

    fn main_part(&self, tile: Tile, snapshot: &Snapshot, colors: Colors, cx: &mut Context<Self>) -> Vec<Div> {
        if tile == Tile::Cores {
            let count = self.dashboard.described_sample().map_or(0, |sample| sample.core_ratios.len());
            let rows = self.core_rows(count, colors, cx).min_h(MIN_CORE_HEIGHT * count as f32);
            let time_labels = self.time_labels().px(px(60.0)).text_size(SMALL_TEXT).text_color(colors.muted);
            return vec![rows, time_labels];
        }
        let Some(measurement) = self.measurement(tile, snapshot, colors) else {
            return vec![secondary("This system does not report it.", colors)];
        };
        let mut parts = vec![match traffic_of(tile) {
            Some(traffic) => div()
                .flex()
                .flex_wrap()
                .justify_between()
                .gap_2()
                .child(self.traffic_values(traffic, colors))
                .child(self.device_choices(traffic, colors, cx)),
            None => readings_row(measurement.readings, colors),
        }];
        let chart = self.labeled_chart("detail", measurement.series, measurement.axis, colors, cx);
        parts.push(chart.min_h(MIN_CHART_HEIGHT));
        parts.push(readings_row(measurement.statistics, colors));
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
                series: vec![self.series(colors.accent, select)],
                axis,
                statistics: self.summary("", format, select),
            }
        };
        let bytes: fn(f64) -> String = |bytes| format_bytes(bytes as u64);
        Some(match tile {
            Tile::Cpu => {
                let cores = format_count(sample.core_ratios.len(), "logical core", "logical cores");
                let readings = vec![(format!("average of {cores}"), format_percent(sample.cpu_ratio))];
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
                let axis = load_axis(self.series(colors.accent, one_minute).peak());
                single(readings.into(), one_minute, axis, |load| format!("{load:.2}"))
            }
            Tile::Temperature => {
                let hottest = format_known(sample.hottest_celsius, format_celsius);
                let axis = Axis { limit: 100.0, labels: ["100 °C", "50 °C", "0 °C"].map(String::from) };
                let readings = vec![("hottest sensor".into(), hottest)];
                single(readings, |sample| sample.hottest_celsius, axis, format_celsius)
            }
            Tile::Battery => {
                let state = snapshot.battery.filter(|_| self.dashboard.describes_present());
                let state = state.map_or("charge", |battery| battery.state.name()).to_owned();
                let readings = vec![(state, format_known(sample.battery_ratio, format_percent))];
                single(readings, |sample| sample.battery_ratio, percent_axis(), format_percent)
            }
            Tile::Network => self.traffic_measurement(Traffic::Network, colors),
            Tile::DiskActivity => self.traffic_measurement(Traffic::Disk, colors),
            Tile::Cores | Tile::DiskSpace | Tile::Interfaces | Tile::Processes => return None,
        })
    }

    fn traffic_measurement(&self, traffic: Traffic, colors: Colors) -> Measurement {
        let (incoming, outgoing) = traffic_names(traffic);
        let flow = |sample: &Sample| self.dashboard.flow(traffic, sample);
        let series = self.traffic_series(traffic, colors);
        let mut statistics = self.summary(incoming, format_rate, |sample| Some(flow(sample)?.incoming));
        statistics.extend(self.summary(outgoing, format_rate, |sample| Some(flow(sample)?.outgoing)));
        Measurement { readings: Vec::new(), axis: traffic_axis(&series), series, statistics }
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
        entries.map(|(name, value)| (format!("{subject} {name}").trim().to_owned(), format(value))).into()
    }

    fn device_choices(&self, traffic: Traffic, colors: Colors, cx: &mut Context<Self>) -> Div {
        let devices = self.dashboard.devices(traffic).into_iter().map(Some);
        let choices = std::iter::once(None).chain(devices).enumerate().map(|(index, device)| {
            let text = device.as_deref().map_or(all_devices(traffic).to_owned(), printable);
            let is_chosen = Choice::when(self.dashboard.chosen_device(traffic) == device.as_deref());
            choice(("device", index), text, is_chosen, colors).on_click(cx.listener(move |view, _, _, cx| {
                view.dashboard.choose_device(traffic, device.clone());
                cx.notify();
            }))
        });
        div().flex().flex_wrap().gap_1().children(choices)
    }
}

/// Says in words what a page shows.
fn explanation(tile: Tile) -> &'static str {
    match tile {
        Tile::Cpu => "How busy all cores are together. Point at the chart to see an earlier moment.",
        Tile::Memory => "Memory that programs cannot get back at once. Files kept for speed are not counted.",
        Tile::Load => "How many programs run or wait to run, on average. The chart shows the last minute.",
        Tile::Swap => "Memory that was moved to the disk to make room.",
        Tile::Cores => "How busy each core is, from 0 to 100%.",
        Tile::Network => "What this computer receives and sends. Traffic with itself is not counted.",
        Tile::Interfaces => "What each network interface moves now, and in all since it came up.",
        Tile::DiskSpace => "The fullest disk first. Volumes that share one container share their free space.",
        Tile::DiskActivity => "What is read from and written to the drives.",
        Tile::Processes => "Every running process.",
        Tile::Temperature => "The hottest sensor over time, and all of them now.",
        Tile::Battery => "How full the battery is.",
    }
}

fn traffic_of(tile: Tile) -> Option<Traffic> {
    match tile {
        Tile::Network => Some(Traffic::Network),
        Tile::DiskActivity => Some(Traffic::Disk),
        _ => None,
    }
}

fn part() -> Div {
    div().min_w_0().flex().flex_col().gap_3().px_4().py_3()
}

fn readings_row(readings: Vec<Reading>, colors: Colors) -> Div {
    let entries = readings
        .into_iter()
        .map(|(name, text)| div().flex().flex_col().child(secondary(name, colors)).child(title(text)));
    div().flex().flex_none().flex_wrap().gap_x_8().gap_y_2().children(entries)
}

fn sensor_list(snapshot: &Snapshot, colors: Colors) -> Div {
    let rows = snapshot.temperatures.iter().map(|reading| {
        div()
            .flex()
            .items_center()
            .gap_3()
            .child(div().flex_1().min_w_0().truncate().child(printable(&reading.sensor)))
            .child(meter(reading.celsius / 100.0, colors.accent, colors).w(px(120.0)))
            .child(right_text(format_celsius(reading.celsius)).w(px(56.0)))
    });
    div().flex().flex_none().flex_col().gap_1().children(rows)
}
