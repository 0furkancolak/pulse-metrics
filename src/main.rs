mod agent;
mod cli;
mod collector;
#[cfg_attr(not(feature = "gui"), path = "gui_unavailable.rs")]
mod gui;
mod json;
mod page;
mod prometheus;
mod ranking;
mod server;
mod snapshot;
mod summary;
#[cfg(test)]
mod test_directory;
mod units;

use std::env;
use std::process::ExitCode;

use cli::Command;

const RUNTIME_FAILURE: u8 = 1;
const USAGE_FAILURE: u8 = 2;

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
        Command::Once(options) => agent::print_once(&options),
        Command::Serve(options) => agent::serve(&options),
        Command::Gui => gui::run(),
        Command::Help => agent::print(cli::USAGE),
        Command::Version => agent::print(concat!("pulse-metrics ", env!("CARGO_PKG_VERSION"), "\n")),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            agent::log(&format!("error: {error}"));
            ExitCode::from(RUNTIME_FAILURE)
        }
    }
}
