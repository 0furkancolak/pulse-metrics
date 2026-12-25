mod agent;
mod alerts;
mod cli;
mod collector;
#[cfg_attr(not(feature = "gui"), path = "gui_unavailable.rs")]
mod gui;
mod json;
mod notification;
mod page;
mod paths;
mod prometheus;
mod ranking;
mod rates;
mod server;
mod settings;
mod snapshot;
mod summary;
#[cfg(test)]
mod test_directory;
mod units;
mod watch;

use std::env;
use std::process::ExitCode;

use agent::Outcome;
use cli::Command;

const RUNTIME_FAILURE: u8 = 1;
const USAGE_FAILURE: u8 = 2;
const LIMIT_EXCEEDED: u8 = 3;

fn main() -> ExitCode {
    let args = env::args_os().skip(1).map(|arg| arg.to_string_lossy().into_owned());
    let command = match cli::parse(args) {
        Ok(command) => command,
        Err(error) => {
            agent::log(&format!("error: {error}\n\n{}", cli::USAGE));
            return ExitCode::from(USAGE_FAILURE);
        }
    };

    let result = match command {
        Command::Once(options) => agent::once(&options),
        Command::Serve(options) => agent::serve(&options).map(|()| Outcome::Fine),
        Command::Gui => gui::run().map(|()| Outcome::Fine),
        Command::Help => agent::print(cli::USAGE).map(|()| Outcome::Fine),
        Command::Version => {
            let version = concat!("pulse-metrics ", env!("CARGO_PKG_VERSION"), "\n");
            agent::print(version).map(|()| Outcome::Fine)
        }
    };
    match result {
        Ok(Outcome::Fine) => ExitCode::SUCCESS,
        Ok(Outcome::LimitExceeded) => ExitCode::from(LIMIT_EXCEEDED),
        Err(error) => {
            agent::log(&format!("error: {error}"));
            ExitCode::from(RUNTIME_FAILURE)
        }
    }
}
