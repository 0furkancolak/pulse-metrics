//! `once --watch`: a live view in a terminal, or one output after another when there is none.

mod screen;
mod session;

use std::io::{self, ErrorKind, IsTerminal};
use std::thread;
use std::time::{Duration, Instant};

use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::agent::{self, FIRST_CPU_WINDOW};
use crate::cli::{OnceOptions, OutputFormat};
use crate::collector::{Collector, ProcessScope};
use crate::notification;
use crate::ranking::ProcessOrder;
use crate::settings::{Settings, Switch};
use session::Session;

pub fn run(options: &OnceOptions, interval: Duration, settings: &Settings) -> io::Result<()> {
    if options.format == OutputFormat::Text && io::stdout().is_terminal() {
        show_live(options, interval, settings)
    } else {
        print_repeatedly(options, interval)
    }
}

/// Useful for a pipe: a script gets one JSON object per line.
fn print_repeatedly(options: &OnceOptions, interval: Duration) -> io::Result<()> {
    let scope = options.top_processes.map_or(ProcessScope::OwnOnly, |_| ProcessScope::All);
    let mut collector = Collector::new(scope)?;
    thread::sleep(FIRST_CPU_WINDOW);
    loop {
        let started = Instant::now();
        match agent::write_to_stdout(&agent::render(&collector.collect(), options)) {
            Err(error) if error.kind() == ErrorKind::BrokenPipe => return Ok(()),
            result => result?,
        }
        thread::sleep(interval.saturating_sub(started.elapsed()));
    }
}

fn show_live(options: &OnceOptions, interval: Duration, settings: &Settings) -> io::Result<()> {
    if settings.notifications == Switch::On {
        notification::check_available()?;
    }
    let mut collector = Collector::new(ProcessScope::All)?;
    thread::sleep(FIRST_CPU_WINDOW);
    let mut session = Session::new(options.top_processes, settings.thresholds.clone());
    let mut terminal = ratatui::try_init()?;
    let result = repeat(&mut terminal, &mut collector, &mut session, interval, settings.notifications);
    ratatui::try_restore()?;
    result
}

fn repeat(
    terminal: &mut DefaultTerminal,
    collector: &mut Collector,
    session: &mut Session,
    interval: Duration,
    notifications: Switch,
) -> io::Result<()> {
    loop {
        let next_collection = Instant::now() + interval;
        let new_alerts = session.record(collector.collect());
        if notifications == Switch::On {
            new_alerts.iter().for_each(|alert| notification::show(alert.to_string()));
        }
        loop {
            terminal.draw(|frame| screen::draw(frame, session))?;
            match wait_for_key(next_collection)? {
                Some(key) if asks_to_quit(key) => return Ok(()),
                Some(key) => react(key, session),
                None => break,
            }
        }
    }
}

/// Returns nothing when the time is up. A resized window also ends the wait early, as a key
/// without a meaning, so that the view is drawn again.
fn wait_for_key(deadline: Instant) -> io::Result<Option<KeyEvent>> {
    while event::poll(deadline.saturating_duration_since(Instant::now()))? {
        match event::read()? {
            Event::Key(key) if key.kind == KeyEventKind::Press => return Ok(Some(key)),
            Event::Resize(..) => return Ok(Some(KeyEvent::from(KeyCode::Null))),
            _ => {}
        }
    }
    Ok(None)
}

fn asks_to_quit(key: KeyEvent) -> bool {
    let is_interrupt = key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL);
    is_interrupt || matches!(key.code, KeyCode::Char('q') | KeyCode::Esc)
}

fn react(key: KeyEvent, session: &mut Session) {
    match key.code {
        KeyCode::Char('c') => session.process_order = ProcessOrder::Cpu,
        KeyCode::Char('m') => session.process_order = ProcessOrder::Memory,
        _ => {}
    }
}
