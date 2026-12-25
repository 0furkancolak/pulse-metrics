#[cfg(test)]
mod tests;

const WARNING_FROM: f64 = 0.85;
const CRITICAL_FROM: f64 = 0.95;

/// How close something with a fixed size is to running out.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Level {
    Normal,
    Warning,
    Critical,
}

impl Level {
    pub fn of_used_ratio(ratio: f64) -> Self {
        if ratio >= CRITICAL_FROM {
            Self::Critical
        } else if ratio >= WARNING_FROM {
            Self::Warning
        } else {
            Self::Normal
        }
    }
}
