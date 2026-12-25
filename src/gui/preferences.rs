//! What the window remembers between runs, apart from measurements.

use std::io;
use std::path::Path;

use super::board::{Board, Tile};
use super::files;
use super::state::TimeRange;
use super::theme::ThemeChoice;

#[cfg(test)]
mod tests;

const MAX_FILE_BYTES: u64 = 16 * 1024;

#[derive(Debug, Clone, PartialEq)]
pub struct Preferences {
    pub board: Board,
    pub theme: ThemeChoice,
    pub range: TimeRange,
}

impl Default for Preferences {
    fn default() -> Self {
        Self { board: Board::default(), theme: ThemeChoice::System, range: TimeRange::OneMinute }
    }
}

impl Preferences {
    /// A missing or damaged file is not worth more than the default look.
    pub fn load(path: &Path) -> Self {
        files::read_bounded(path, MAX_FILE_BYTES).map_or_else(|_| Self::default(), |text| Self::parse(&text))
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        files::create_parent(path)?;
        files::replace(path, self.format().as_bytes())
    }

    fn format(&self) -> String {
        format!(
            "tiles = {}\nhidden = {}\ntheme = {}\nrange = {}\n",
            join(self.board.order()),
            join(self.board.hidden()),
            self.theme.key(),
            self.range.label(),
        )
    }

    fn parse(text: &str) -> Self {
        let value = |name: &str| {
            let assignments = text.lines().filter_map(|line| line.split_once('='));
            assignments.into_iter().find(|(key, _)| key.trim() == name).map_or("", |(_, value)| value.trim())
        };
        let default = Self::default();
        let theme = ThemeChoice::ALL.into_iter().find(|theme| theme.key() == value("theme"));
        let range = TimeRange::ALL.into_iter().find(|range| range.label() == value("range"));
        Self {
            board: Board::new(split(value("tiles")), split(value("hidden"))),
            theme: theme.unwrap_or(default.theme),
            range: range.unwrap_or(default.range),
        }
    }
}

fn join(tiles: &[Tile]) -> String {
    tiles.iter().map(|tile| tile.key()).collect::<Vec<_>>().join(" ")
}

fn split(keys: &str) -> Vec<Tile> {
    keys.split_whitespace().filter_map(Tile::from_key).collect()
}
