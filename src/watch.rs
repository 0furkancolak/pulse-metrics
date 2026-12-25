//! `once --watch`: a live view in a terminal, or one output after another when there is none.

mod screen;
mod session;

use std::io::{self, ErrorKind, IsTerminal};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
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

/// Drawing to a closed terminal fails, which is how the live view notices it.
const REDRAW_INTERVAL: Duration = Duration::from_secs(1);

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
    let cursor_shown = terminal.show_cursor();
    let restored = ratatui::try_restore();
    // Dropping it prints an error when the cursor could not be shown, and that print panics when
    // the terminal is gone.
    std::mem::forget(terminal);
    result.and(cursor_shown).and(restored)
}

fn repeat(
    terminal: &mut DefaultTerminal,
    collector: &mut Collector,
    session: &mut Session,
    interval: Duration,
    notifications: Switch,
) -> io::Result<()> {
    let keys = read_keys()?;
    loop {
        let next_collection = Instant::now() + interval;
        let new_alerts = session.record(collector.collect());
        if notifications == Switch::On {
            new_alerts.iter().for_each(|alert| notification::show(alert.to_string()));
        }
        loop {
            terminal.draw(|frame| screen::draw(frame, session))?;
            let remaining = next_collection.saturating_duration_since(Instant::now());
            match keys.recv_timeout(remaining.min(REDRAW_INTERVAL)) {
                Ok(key) => {
                    let key = key?;
                    if asks_to_quit(key) {
                        return Ok(());
                    }
                    react(key, session);
                }
                Err(RecvTimeoutError::Timeout) if Instant::now() < next_collection => {}
                Err(RecvTimeoutError::Timeout) => break,
                Err(RecvTimeoutError::Disconnected) => return Err(io::Error::other("reading keys ended")),
            }
        }
    }
}

/// Reads in a thread of its own, because reading from a closed terminal never returns.
fn read_keys() -> io::Result<Receiver<io::Result<KeyEvent>>> {
    let (sender, keys) = mpsc::channel();
    thread::Builder::new().spawn(move || forward_keys(&sender))?;
    Ok(keys)
}

/// A resized window is forwarded as a key without a meaning, so that the view is drawn again.
fn forward_keys(sender: &Sender<io::Result<KeyEvent>>) {
    loop {
        let key = match event::read() {
            Ok(Event::Key(key)) if key.kind == KeyEventKind::Press => Ok(key),
            Ok(Event::Resize(..)) => Ok(KeyEvent::from(KeyCode::Null)),
            Ok(_) => continue,
            Err(error) => Err(error),
        };
        let has_failed = key.is_err();
        if sender.send(key).is_err() || has_failed {
            return;
        }
    }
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
