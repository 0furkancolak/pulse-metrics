//! Which tiles there are and how they fill the window without holes.

#[cfg(test)]
mod tests;

const MEDIUM_FROM: f32 = 620.0;
const WIDE_FROM: f32 = 1000.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Columns {
    Narrow,
    Medium,
    Wide,
}

impl Columns {
    pub fn for_width(width: f32) -> Self {
        if width >= WIDE_FROM {
            Self::Wide
        } else if width >= MEDIUM_FROM {
            Self::Medium
        } else {
            Self::Narrow
        }
    }

    pub fn count(self) -> usize {
        match self {
            Self::Narrow => 2,
            Self::Medium => 4,
            Self::Wide => 6,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tile {
    Cpu,
    Memory,
    Load,
    Swap,
    Cores,
    Network,
    Interfaces,
    DiskSpace,
    DiskActivity,
    Processes,
    Temperature,
    Battery,
}

impl Tile {
    pub const ALL: [Self; 12] = [
        Self::Cpu,
        Self::Memory,
        Self::Load,
        Self::Swap,
        Self::Network,
        Self::DiskActivity,
        Self::Temperature,
        Self::Battery,
        Self::Processes,
        Self::Cores,
        Self::DiskSpace,
        Self::Interfaces,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Cpu => "CPU",
            Self::Memory => "Memory",
            Self::Load => "Load",
            Self::Swap => "Swap",
            Self::Cores => "Cores",
            Self::Network => "Network",
            Self::Interfaces => "Interfaces",
            Self::DiskSpace => "Disk space",
            Self::DiskActivity => "Disk activity",
            Self::Processes => "Processes",
            Self::Temperature => "Temperature",
            Self::Battery => "Battery",
        }
    }

    /// The name in the preferences file, which must never change.
    pub fn key(self) -> &'static str {
        match self {
            Self::Cpu => "cpu",
            Self::Memory => "memory",
            Self::Load => "load",
            Self::Swap => "swap",
            Self::Cores => "cores",
            Self::Network => "network",
            Self::Interfaces => "interfaces",
            Self::DiskSpace => "disk_space",
            Self::DiskActivity => "disk_activity",
            Self::Processes => "processes",
            Self::Temperature => "temperature",
            Self::Battery => "battery",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|tile| tile.key() == key)
    }

    /// The smallest useful size, in columns and rows.
    fn size(self, columns: Columns) -> (usize, usize) {
        match (self, columns) {
            (Self::Load | Self::Swap | Self::Temperature | Self::Battery, _) => (1, 1),
            (Self::Cpu | Self::Network, Columns::Wide) => (3, 2),
            (Self::Processes | Self::Cores, _) => (2, 4),
            _ => (2, 2),
        }
    }
}

/// Position and size on the grid, counted from zero.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placement {
    pub tile: Tile,
    pub column: usize,
    pub row: usize,
    pub width: usize,
    pub height: usize,
}

impl Placement {
    fn overlaps(&self, other: &Self) -> bool {
        self.column < other.column + other.width
            && other.column < self.column + self.width
            && self.row < other.row + other.height
            && other.row < self.row + self.height
    }
}

/// Puts each tile into the first gap it fits into, then lets tiles grow into what is left over.
pub fn arrange(tiles: &[Tile], columns: Columns) -> Vec<Placement> {
    let mut placed: Vec<Placement> = Vec::new();
    for tile in tiles {
        let (width, height) = tile.size(columns);
        placed.push(first_gap(&placed, *tile, width, height, columns.count()));
    }
    let rows = row_count(&placed);
    for index in 0..placed.len() {
        grow(&mut placed, index, columns.count(), rows);
    }
    placed
}

pub fn row_count(placed: &[Placement]) -> usize {
    placed.iter().map(|placement| placement.row + placement.height).max().unwrap_or(0)
}

fn first_gap(placed: &[Placement], tile: Tile, width: usize, height: usize, columns: usize) -> Placement {
    let last_row = row_count(placed);
    let positions = (0..last_row).flat_map(|row| (0..=columns - width).map(move |column| (column, row)));
    let candidates = positions.map(|(column, row)| Placement { tile, column, row, width, height });
    let is_free = |candidate: &Placement| placed.iter().all(|other| !other.overlaps(candidate));
    let below_everything = Placement { tile, column: 0, row: last_row, width, height };
    candidates.into_iter().find(is_free).unwrap_or(below_everything)
}

fn grow(placed: &mut [Placement], index: usize, columns: usize, rows: usize) {
    loop {
        let current = placed[index];
        let wider = Placement { width: current.width + 1, ..current };
        let taller = Placement { height: current.height + 1, ..current };
        let to_the_left = current.column.checked_sub(1);
        let to_the_left = to_the_left.map(|column| Placement { column, width: current.width + 1, ..current });
        let fits = |candidate: &Placement| {
            candidate.column + candidate.width <= columns
                && candidate.row + candidate.height <= rows
                && placed
                    .iter()
                    .enumerate()
                    .all(|(other, taken)| other == index || !taken.overlaps(candidate))
        };
        match [Some(wider), Some(taller), to_the_left].into_iter().flatten().find(fits) {
            Some(larger) => placed[index] = larger,
            None => return,
        }
    }
}

/// The user's choice of tiles and their order.
#[derive(Debug, Clone, PartialEq)]
pub struct Board {
    order: Vec<Tile>,
    hidden: Vec<Tile>,
}

impl Default for Board {
    fn default() -> Self {
        Self { order: Tile::ALL.to_vec(), hidden: Vec::new() }
    }
}

impl Board {
    /// Tiles that are not mentioned, for example because they are new, go to the end.
    pub fn new(order: impl IntoIterator<Item = Tile>, hidden: impl IntoIterator<Item = Tile>) -> Self {
        let mut board = Self { order: Vec::new(), hidden: hidden.into_iter().collect() };
        for tile in order.into_iter().chain(Tile::ALL) {
            if !board.order.contains(&tile) {
                board.order.push(tile);
            }
        }
        board
    }

    pub fn order(&self) -> &[Tile] {
        &self.order
    }

    pub fn hidden(&self) -> &[Tile] {
        &self.hidden
    }

    pub fn shown(&self) -> Vec<Tile> {
        self.order.iter().copied().filter(|tile| !self.hidden.contains(tile)).collect()
    }

    pub fn hide(&mut self, tile: Tile) {
        if !self.hidden.contains(&tile) {
            self.hidden.push(tile);
        }
    }

    pub fn show(&mut self, tile: Tile) {
        self.hidden.retain(|hidden| *hidden != tile);
    }

    /// Moves a tile to where another one is.
    pub fn move_to(&mut self, tile: Tile, target: Tile) {
        let position = |wanted: Tile| self.order.iter().position(|tile| *tile == wanted);
        if let (Some(from), Some(to)) = (position(tile), position(target)) {
            let tile = self.order.remove(from);
            self.order.insert(to, tile);
        }
    }

    pub fn move_earlier(&mut self, tile: Tile) {
        self.swap_with_neighbor(tile, |index| index.checked_sub(1));
    }

    pub fn move_later(&mut self, tile: Tile) {
        self.swap_with_neighbor(tile, |index| Some(index + 1));
    }

    /// Hidden tiles are skipped, otherwise a step could seem to do nothing.
    fn swap_with_neighbor(&mut self, tile: Tile, neighbor: impl Fn(usize) -> Option<usize>) {
        let shown = self.shown();
        let index = shown.iter().position(|candidate| *candidate == tile);
        let target = index.and_then(neighbor).and_then(|index| shown.get(index));
        if let Some(target) = target {
            self.move_to(tile, *target);
        }
    }
}
