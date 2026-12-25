use std::time::{Duration, Instant};

/// A value that is read again only when the last reading is old.
pub struct Occasional<T> {
    source: fn() -> T,
    interval: Duration,
    latest: Option<(Instant, T)>,
}

impl<T: Copy> Occasional<T> {
    pub fn new(source: fn() -> T, interval: Duration) -> Self {
        Self { source, interval, latest: None }
    }

    pub fn read(&mut self) -> T {
        match self.latest {
            Some((read_at, value)) if read_at.elapsed() < self.interval => value,
            _ => {
                let value = (self.source)();
                self.latest = Some((Instant::now(), value));
                value
            }
        }
    }
}
