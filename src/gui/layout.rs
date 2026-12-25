//! How the cards share the width of the window.

#[cfg(test)]
mod tests;

const TWO_COLUMNS_FROM: f32 = 600.0;
const THREE_COLUMNS_FROM: f32 = 1000.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Columns {
    One,
    Two,
    Three,
}

impl Columns {
    pub fn for_width(width: f32) -> Self {
        if width >= THREE_COLUMNS_FROM {
            Self::Three
        } else if width >= TWO_COLUMNS_FROM {
            Self::Two
        } else {
            Self::One
        }
    }

    pub fn count(self) -> u16 {
        match self {
            Self::One => 1,
            Self::Two => 2,
            Self::Three => 3,
        }
    }

    /// Columns taken by the process list. With three, the cores fit next to it.
    pub fn process_span(self) -> u16 {
        self.count().min(2)
    }

    pub fn core_span(self) -> u16 {
        match self {
            Self::One | Self::Three => 1,
            Self::Two => 2,
        }
    }
}
