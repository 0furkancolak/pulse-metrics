use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Color, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph, RenderDirection, Row, Sparkline, Table};

use super::session::Session;
use crate::alerts::used_ratio;
use crate::ranking::ProcessOrder;
use crate::rates::DeviceFlow;
use crate::snapshot::{Filesystem, Process, Snapshot};
use crate::units::{
    format_bytes, format_count, format_duration, format_percent, format_rate, format_running_time, printable,
};

#[cfg(test)]
mod tests;

const ACCENT: Color = Color::Cyan;
const WARNING: Color = Color::Yellow;
const CPU_CHART_HEIGHT: u16 = 5;
const BAR_WIDTH: usize = 20;
const MIN_PROCESS_HEIGHT: u16 = 4;

pub fn draw(frame: &mut Frame, session: &Session) {
    let Some(snapshot) = &session.latest else { return };
    let gauges = gauge_lines(snapshot);
    let devices = device_lines(session, snapshot);
    let alerts: Vec<Line> =
        session.alerts.iter().map(|alert| Line::from(format!("! {alert}")).fg(WARNING).bold()).collect();
    let areas = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(alerts.len() as u16),
        Constraint::Length(CPU_CHART_HEIGHT),
        Constraint::Length(gauges.len() as u16 + 1),
        Constraint::Length(devices.len() as u16 + 1),
        Constraint::Min(MIN_PROCESS_HEIGHT),
        Constraint::Length(1),
    ]);
    let [heading, alert_area, chart, gauge_area, device_area, processes, keys] = areas.areas(frame.area());

    frame.render_widget(heading_line(snapshot), heading);
    frame.render_widget(Paragraph::new(alerts), alert_area);
    draw_cpu(frame, session, snapshot, chart);
    frame.render_widget(Paragraph::new(gauges), gauge_area);
    frame.render_widget(Paragraph::new(devices), device_area);
    draw_processes(frame, session, processes);
    frame.render_widget(Line::from("Q quit   C by CPU   M by memory").dim(), keys);
}

fn heading_line(snapshot: &Snapshot) -> Line<'static> {
    let uptime = snapshot.uptime_seconds.map(|seconds| format!("up {}", format_duration(seconds)));
    let load = snapshot.load.as_ref().map(|load| {
        format!("load {:.2} {:.2} {:.2}", load.one_minute, load.five_minutes, load.fifteen_minutes)
    });
    let battery = snapshot
        .battery
        .as_ref()
        .map(|battery| format!("battery {:.0}% {}", battery.charge_ratio * 100.0, battery.state.name()));
    let hottest = snapshot.temperatures.iter().map(|reading| reading.celsius).reduce(f64::max);
    let hottest = hottest.map(|celsius| format!("{celsius:.0} °C"));
    let details: Vec<String> = [uptime, load, battery, hottest].into_iter().flatten().collect();
    Line::from(vec![Span::from("Pulse Metrics  ").bold(), Span::from(details.join("   "))])
}

fn draw_cpu(frame: &mut Frame, session: &Session, snapshot: &Snapshot, area: Rect) {
    let title = format!(
        "CPU {} on {}",
        format_percent(snapshot.cpu.average_ratio),
        format_count(snapshot.cpu.core_ratios.len(), "core", "cores")
    );
    let chart = Sparkline::default()
        .block(Block::new().title(Line::from(title).bold()))
        .data(session.cpu_history.iter().copied())
        .direction(RenderDirection::RightToLeft)
        .max(100)
        .style(Style::new().fg(ACCENT));
    frame.render_widget(chart, area);
}

fn gauge_lines(snapshot: &Snapshot) -> Vec<Line<'static>> {
    let memory = &snapshot.memory;
    let mut lines = vec![gauge_line("Memory", memory.total_bytes, memory.available_bytes)];
    if memory.swap_total_bytes > 0 {
        lines.push(gauge_line("Swap", memory.swap_total_bytes, memory.swap_free_bytes));
    }
    lines.extend(snapshot.filesystems.iter().map(
        |Filesystem { mountpoint, size_bytes, available_bytes, .. }| {
            gauge_line(&printable(mountpoint), *size_bytes, *available_bytes)
        },
    ));
    lines
}

fn gauge_line(name: &str, total: u64, available: u64) -> Line<'static> {
    let ratio = used_ratio(total, available);
    let filled = ((ratio * BAR_WIDTH as f64).round() as usize).min(BAR_WIDTH);
    let space = format!("  {} of {} free", format_bytes(available), format_bytes(total));
    Line::from(vec![
        Span::from("█".repeat(filled)).fg(ACCENT),
        Span::from("░".repeat(BAR_WIDTH - filled)).dim(),
        Span::from(format!(" {:>6}  ", format_percent(ratio))),
        Span::from(name.to_owned()).bold(),
        Span::from(space).dim(),
    ])
}

fn device_lines(session: &Session, snapshot: &Snapshot) -> Vec<Line<'static>> {
    let Some(rates) = &session.rates else {
        // Keeps the space, so that the view does not jump at the second measurement.
        let count = snapshot.drives.len() + snapshot.networks.len();
        return vec![Line::default(); count.saturating_sub(1)];
    };
    let line = |device: &DeviceFlow, incoming: &str, outgoing: &str| {
        Line::from(vec![
            Span::from(format!("{:>12}/s {incoming}  ", format_bytes(device.flow.incoming.round() as u64))),
            Span::from(format!("{:>12} {outgoing}  ", format_rate(device.flow.outgoing))),
            Span::from(printable(&device.name)).bold(),
        ])
    };
    let drives = rates.drives.iter().map(|drive| line(drive, "read", "written"));
    let interfaces = rates.interfaces.iter().map(|interface| line(interface, "in  ", "out    "));
    drives.chain(interfaces).collect()
}

fn draw_processes(frame: &mut Frame, session: &Session, area: Rect) {
    let mark = |order, name: &str| {
        let chosen = if session.process_order == order { "▼" } else { "" };
        Line::from(format!("{name}{chosen}")).alignment(Alignment::Right)
    };
    let heading = Row::new([
        Line::from("PID").alignment(Alignment::Right),
        mark(ProcessOrder::Cpu, "CPU"),
        mark(ProcessOrder::Memory, "MEMORY"),
        Line::from("RUNNING").alignment(Alignment::Right),
        Line::from("NAME"),
    ]);
    let widths = [
        Constraint::Length(8),
        Constraint::Length(8),
        Constraint::Length(11),
        Constraint::Length(16),
        Constraint::Min(8),
    ];
    let rows = session.top_processes().iter().map(process_row).collect::<Vec<_>>();
    frame.render_widget(Table::new(rows, widths).header(heading.dim()), area);
}

fn process_row(process: &Process) -> Row<'static> {
    let right = |text: String| Line::from(text).alignment(Alignment::Right);
    Row::new([
        right(process.pid.to_string()),
        right(format_percent(process.cpu_ratio)),
        right(format_bytes(process.resident_bytes)),
        right(format_running_time(process.running_seconds)),
        Line::from(printable(&process.name)),
    ])
}
