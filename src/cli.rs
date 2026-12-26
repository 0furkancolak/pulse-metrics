use std::fmt;
use std::net::{Ipv4Addr, SocketAddr};
use std::time::Duration;

#[cfg(test)]
mod tests;

const MAX_TOP_PROCESSES: usize = 100;
const DEFAULT_PORT: u16 = 9185;
const DEFAULT_INTERVAL: Duration = Duration::from_secs(5);
const DEFAULT_WATCH_INTERVAL: Duration = Duration::from_secs(2);
const MIN_INTERVAL_SECONDS: u64 = 1;
const MAX_INTERVAL_SECONDS: u64 = 3600;

pub const USAGE: &str = "\
Usage:
  pulse-metrics once [OPTIONS]       Print a readable summary and exit
  pulse-metrics serve [OPTIONS]      Collect periodically and serve /metrics
  pulse-metrics gui                  Open a window with live charts, --gui does the same

Options for once:
  --top <N>              Also list the N processes using the most CPU and memory, 1 to 100
  --json                 Print JSON instead of text
  --watch                Keep measuring in a live view until Q or Ctrl-C is pressed
  --interval <SECONDS>   Time between measurements with --watch, 1 to 3600 (default 2)

Options for serve:
  --listen <IP:PORT>     Address to listen on (default 127.0.0.1:9185, port 0 picks a free one)
  --interval <SECONDS>   Time between collections, 1 to 3600 (default 5)

Limits set in the settings file are checked by once, which then exits with status 3.
Settings file: ~/.config/pulse-metrics/settings.conf, on macOS
~/Library/Application Support/pulse-metrics/settings.conf, on Windows
%APPDATA%\\pulse-metrics\\settings.conf

  -h, --help             Show this help
  -V, --version          Show the version
";

#[derive(Debug, PartialEq)]
pub enum Command {
    Once(OnceOptions),
    Serve(ServeOptions),
    Gui,
    Help,
    Version,
}

#[derive(Debug, Default, PartialEq)]
pub struct OnceOptions {
    pub format: OutputFormat,
    pub top_processes: Option<usize>,
    pub repeat: Repeat,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum Repeat {
    #[default]
    Never,
    Every(Duration),
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum OutputFormat {
    #[default]
    Text,
    Json,
}

#[derive(Debug, PartialEq)]
pub struct ServeOptions {
    pub listen: SocketAddr,
    pub interval: Duration,
}

impl Default for ServeOptions {
    fn default() -> Self {
        Self { listen: SocketAddr::from((Ipv4Addr::LOCALHOST, DEFAULT_PORT)), interval: DEFAULT_INTERVAL }
    }
}

#[derive(Debug, PartialEq)]
pub enum UsageError {
    MissingCommand,
    UnknownArgument(String),
    MissingValue(&'static str),
    InvalidListen(String),
    InvalidInterval(String),
    InvalidTop(String),
    IntervalWithoutWatch,
}

impl fmt::Display for UsageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingCommand => write!(f, "a command is required"),
            Self::UnknownArgument(argument) => write!(f, "unknown argument {argument:?}"),
            Self::MissingValue(option) => write!(f, "{option} needs a value"),
            Self::InvalidListen(value) => {
                write!(f, "--listen needs an IP address and port such as 127.0.0.1:9185, got {value:?}")
            }
            Self::InvalidInterval(value) => write!(
                f,
                "--interval needs whole seconds from {MIN_INTERVAL_SECONDS} to {MAX_INTERVAL_SECONDS}, got {value:?}"
            ),
            Self::IntervalWithoutWatch => write!(f, "once uses --interval only together with --watch"),
            Self::InvalidTop(value) => {
                write!(f, "--top needs a whole number from 1 to {MAX_TOP_PROCESSES}, got {value:?}")
            }
        }
    }
}

pub fn parse(mut args: impl Iterator<Item = String>) -> Result<Command, UsageError> {
    let name = args.next().ok_or(UsageError::MissingCommand)?;
    match name.as_str() {
        "serve" => parse_serve(args),
        "once" => parse_once(args),
        "gui" | "--gui" => parse_gui(args),
        "-h" | "--help" => reject_extra(args, Command::Help),
        "-V" | "--version" => reject_extra(args, Command::Version),
        _ => Err(UsageError::UnknownArgument(name)),
    }
}

fn reject_extra(mut args: impl Iterator<Item = String>, command: Command) -> Result<Command, UsageError> {
    match args.next() {
        Some(extra) => Err(UsageError::UnknownArgument(extra)),
        None => Ok(command),
    }
}

fn parse_once(mut args: impl Iterator<Item = String>) -> Result<Command, UsageError> {
    let mut options = OnceOptions::default();
    let mut interval = None;
    let mut watches = false;
    while let Some(argument) = args.next() {
        match argument.as_str() {
            "--json" => options.format = OutputFormat::Json,
            "--watch" => watches = true,
            "--interval" => interval = Some(parse_interval(args.next())?),
            "--top" => options.top_processes = Some(parse_top(args.next())?),
            "-h" | "--help" => return Ok(Command::Help),
            _ => return Err(UsageError::UnknownArgument(argument)),
        }
    }
    options.repeat = match (watches, interval) {
        (true, interval) => Repeat::Every(interval.unwrap_or(DEFAULT_WATCH_INTERVAL)),
        (false, None) => Repeat::Never,
        (false, Some(_)) => return Err(UsageError::IntervalWithoutWatch),
    };
    Ok(Command::Once(options))
}

fn parse_gui(mut args: impl Iterator<Item = String>) -> Result<Command, UsageError> {
    match args.next().as_deref() {
        None => Ok(Command::Gui),
        Some("-h" | "--help") => Ok(Command::Help),
        Some(extra) => Err(UsageError::UnknownArgument(extra.to_owned())),
    }
}

fn parse_top(value: Option<String>) -> Result<usize, UsageError> {
    let value = value.ok_or(UsageError::MissingValue("--top"))?;
    match value.parse() {
        Ok(count @ 1..=MAX_TOP_PROCESSES) => Ok(count),
        _ => Err(UsageError::InvalidTop(value)),
    }
}

fn parse_serve(mut args: impl Iterator<Item = String>) -> Result<Command, UsageError> {
    let mut options = ServeOptions::default();
    while let Some(argument) = args.next() {
        match argument.as_str() {
            "--listen" => options.listen = parse_listen(args.next())?,
            "--interval" => options.interval = parse_interval(args.next())?,
            "-h" | "--help" => return Ok(Command::Help),
            _ => return Err(UsageError::UnknownArgument(argument)),
        }
    }
    Ok(Command::Serve(options))
}

fn parse_listen(value: Option<String>) -> Result<SocketAddr, UsageError> {
    let value = value.ok_or(UsageError::MissingValue("--listen"))?;
    value.parse().map_err(|_| UsageError::InvalidListen(value))
}

fn parse_interval(value: Option<String>) -> Result<Duration, UsageError> {
    let value = value.ok_or(UsageError::MissingValue("--interval"))?;
    match value.parse() {
        Ok(seconds @ MIN_INTERVAL_SECONDS..=MAX_INTERVAL_SECONDS) => Ok(Duration::from_secs(seconds)),
        _ => Err(UsageError::InvalidInterval(value)),
    }
}
