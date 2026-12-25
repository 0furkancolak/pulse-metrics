use std::sync::{Arc, PoisonError, RwLock};

/// The most recent rendered metrics. Readers copy a pointer and release the lock at once, so a
/// client that reads slowly never holds up the collector.
pub struct LatestPage(RwLock<Arc<str>>);

impl LatestPage {
    pub fn new(text: String) -> Self {
        Self(RwLock::new(text.into()))
    }

    pub fn replace(&self, text: String) {
        *self.0.write().unwrap_or_else(PoisonError::into_inner) = text.into();
    }

    pub fn current(&self) -> Arc<str> {
        Arc::clone(&self.0.read().unwrap_or_else(PoisonError::into_inner))
    }
}
