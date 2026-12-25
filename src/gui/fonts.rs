use std::sync::Arc;

use gpui::{App, FontFeatures, SharedString};

/// GPUI resolves this name to the interface font of the operating system.
const SYSTEM_FONT: &str = ".SystemUIFont";
/// Linux has no fixed interface font, so the first installed one of these is used there.
const PREFERRED_ON_LINUX: [&str; 3] = ["Inter", "Noto Sans", "DejaVu Sans"];

pub fn interface_font(cx: &App) -> SharedString {
    if !cfg!(target_os = "linux") {
        return SYSTEM_FONT.into();
    }
    let installed = cx.text_system().all_font_names();
    let is_installed = |name: &&str| installed.iter().any(|installed| installed == name);
    PREFERRED_ON_LINUX.into_iter().find(is_installed).unwrap_or(SYSTEM_FONT).into()
}

/// Digits of equal width, so that changing values do not shift the text around them.
pub fn tabular_digits() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".to_owned(), 1)]))
}
