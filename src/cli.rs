use std::fmt;
use std::net::{Ipv4Addr, SocketAddr};
use std::time::Duration;

#[cfg(test)]
mod tests;

const DEFAULT_PORT: u16 = 9185;
const DEFAULT_INTERVAL: Duration = Duration::from_secs(5);
const MIN_INTERVAL_SECONDS: u64 = 1;
const MAX_INTERVAL_SECONDS: u64 = 3600;

pub const USAGE: &str = "\
Usage:
  metrics-agent once                 Print a readable summary and exit
  metrics-agent serve [OPTIONS]      Collect periodically and serve /metrics

Options for serve:
  --listen <IP:PORT>     Address to listen on (default 127.0.0.1:9185, port 0 picks a free one)
  --interval <SECONDS>   Time between collections, 1 to 3600 (default 5)

  -h, --help             Show this help
  -V, --version          Show the version
";

#[derive(Debug, PartialEq)]
pub enum Command {
    Once,
    Serve(ServeOptions),
    Help,
    Version,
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
        }
    }
}

pub fn parse(mut args: impl Iterator<Item = String>) -> Result<Command, UsageError> {
    let name = args.next().ok_or(UsageError::MissingCommand)?;
    match name.as_str() {
        "serve" => parse_serve(args),
        "once" => reject_extra(args, Command::Once),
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
