//! Which key does what in the window.

use gpui::{Action, Keystroke};

use super::export::Format;
use super::state::{Step, TimeRange};
use super::update_bar::{CHECKS_LABEL, LOOK_LABEL};
use crate::ranking::ProcessOrder;

#[cfg(test)]
mod tests;

/// A shortcut with the main modifier: Command on macOS, Control elsewhere.
#[cfg(target_os = "macos")]
macro_rules! with_main {
    ($key:literal) => {
        concat!("cmd-", $key)
    };
}
#[cfg(not(target_os = "macos"))]
macro_rules! with_main {
    ($key:literal) => {
        concat!("ctrl-", $key)
    };
}

pub const QUIT_KEYS: [&str; 2] = [with_main!("q"), with_main!("w")];

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Scroll {
    Up,
    Down,
    PageUp,
    PageDown,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Command {
    ShowRange(TimeRange),
    TogglePause,
    FollowLive,
    Pan(Step),
    MoveCursor(Step),
    SearchProcesses,
    OrderProcesses(ProcessOrder),
    ToggleArranging,
    ToggleMini,
    Save(Format),
    ChangeTheme,
    Scroll(Scroll),
    ToggleMenu,
    DismissNotice,
    /// Closes the menu, ends the search or leaves the page, whichever comes first.
    GoBack,
    Retry,
    LookForUpdate,
    ChangeUpdateChecks,
}

/// Lets menus and shortcuts run a command.
#[derive(Debug, Clone, PartialEq, Action)]
#[action(namespace = pulse_metrics, no_json)]
pub struct Run(pub Command);

/// A command as menus show it.
#[derive(Clone, Copy)]
pub struct MenuEntry {
    pub label: &'static str,
    /// In the notation of the library.
    shortcut: &'static str,
    pub command: Command,
}

pub fn save_entries() -> [MenuEntry; 2] {
    [
        entry("Save the visible time as CSV", with_main!("s"), Command::Save(Format::Csv)),
        entry("Save the visible time as JSON", with_main!("shift-s"), Command::Save(Format::Json)),
    ]
}

/// What is not needed often and has no button in the window.
pub fn window_entries() -> [MenuEntry; 3] {
    [
        entry("Arrange panels", with_main!("l"), Command::ToggleArranging),
        entry("Mini window", with_main!("shift-m"), Command::ToggleMini),
        entry("Change the appearance", with_main!("t"), Command::ChangeTheme),
    ]
}

/// These have no shortcut, because they are rarely needed.
pub fn update_entries() -> [MenuEntry; 2] {
    [entry(LOOK_LABEL, "", Command::LookForUpdate), entry(CHECKS_LABEL, "", Command::ChangeUpdateChecks)]
}

/// What has a button in the window too.
pub fn view_entries() -> [MenuEntry; 6] {
    [
        entry("Search processes", with_main!("f"), Command::SearchProcesses),
        entry("Pause or follow live", with_main!("p"), Command::TogglePause),
        entry("Show 1 minute", with_main!("1"), Command::ShowRange(TimeRange::OneMinute)),
        entry("Show 5 minutes", with_main!("2"), Command::ShowRange(TimeRange::FiveMinutes)),
        entry("Show 15 minutes", with_main!("3"), Command::ShowRange(TimeRange::FifteenMinutes)),
        entry("Show 1 hour", with_main!("4"), Command::ShowRange(TimeRange::OneHour)),
    ]
}

fn entry(label: &'static str, shortcut: &'static str, command: Command) -> MenuEntry {
    MenuEntry { label, shortcut, command }
}

/// Everything that works together with the main modifier, whatever has the focus.
pub fn shortcuts() -> impl Iterator<Item = (&'static str, Command)> {
    let entries = save_entries().into_iter().chain(window_entries()).chain(view_entries());
    entries.map(|entry| (entry.shortcut, entry.command))
}

/// How the shortcut of a command is written on this system. Empty without a shortcut.
pub fn shortcut_label(command: Command) -> String {
    let shortcut = shortcuts().find(|(_, other)| *other == command).map_or("", |(shortcut, _)| shortcut);
    if shortcut.is_empty() {
        return String::new();
    }
    let (is_shifted, key) = match shortcut.strip_prefix(with_main!("shift-")) {
        Some(key) => (true, key.to_uppercase()),
        None => (false, shortcut.trim_start_matches(with_main!("")).to_uppercase()),
    };
    match (cfg!(target_os = "macos"), is_shifted) {
        (true, true) => format!("⇧⌘{key}"),
        (true, false) => format!("⌘{key}"),
        (false, true) => format!("Ctrl+Shift+{key}"),
        (false, false) => format!("Ctrl+{key}"),
    }
}

/// Where typed letters go.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum InputMode {
    Browse,
    Search,
}

/// What a key adds to a text. On macOS Tab comes with a character too, although it moves the focus.
pub fn typed_text(key: &Keystroke) -> Option<&str> {
    key.key_char.as_deref().filter(|text| !text.contains(char::is_control))
}

/// Keys without the main modifier.
pub fn command_for(key: &Keystroke, mode: InputMode) -> Option<Command> {
    if key.modifiers.control || key.modifiers.platform || key.modifiers.alt {
        return None;
    }
    let command = match key.key.as_str() {
        "escape" => Command::GoBack,
        "up" => Command::Scroll(Scroll::Up),
        "down" => Command::Scroll(Scroll::Down),
        "pageup" => Command::Scroll(Scroll::PageUp),
        "pagedown" => Command::Scroll(Scroll::PageDown),
        _ if mode == InputMode::Search => return None,
        "left" if key.modifiers.shift => Command::MoveCursor(Step::Back),
        "right" if key.modifiers.shift => Command::MoveCursor(Step::Forward),
        "left" => Command::Pan(Step::Back),
        "right" => Command::Pan(Step::Forward),
        "1" => Command::ShowRange(TimeRange::OneMinute),
        "2" => Command::ShowRange(TimeRange::FiveMinutes),
        "3" => Command::ShowRange(TimeRange::FifteenMinutes),
        "4" => Command::ShowRange(TimeRange::OneHour),
        "space" => Command::TogglePause,
        "end" => Command::FollowLive,
        "/" => Command::SearchProcesses,
        "l" => Command::ToggleArranging,
        "n" => Command::ToggleMini,
        "s" => Command::Save(Format::Csv),
        "j" => Command::Save(Format::Json),
        "c" => Command::OrderProcesses(ProcessOrder::Cpu),
        "m" => Command::OrderProcesses(ProcessOrder::Memory),
        "t" => Command::ChangeTheme,
        "r" => Command::Retry,
        _ => return None,
    };
    Some(command)
}
