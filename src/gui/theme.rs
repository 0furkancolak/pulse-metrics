use gpui::{Hsla, WindowAppearance, rgb};

use super::assets::Icon;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ThemeChoice {
    System,
    Light,
    Dark,
}

impl ThemeChoice {
    pub fn next(self) -> Self {
        match self {
            Self::System => Self::Light,
            Self::Light => Self::Dark,
            Self::Dark => Self::System,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::System => "Theme: system",
            Self::Light => "Theme: light",
            Self::Dark => "Theme: dark",
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            Self::System => Icon::SystemTheme,
            Self::Light => Icon::LightTheme,
            Self::Dark => Icon::DarkTheme,
        }
    }

    pub fn colors(self, system: WindowAppearance) -> Colors {
        let system_is_dark = matches!(system, WindowAppearance::Dark | WindowAppearance::VibrantDark);
        match self {
            Self::Light => Colors::light(),
            Self::System if !system_is_dark => Colors::light(),
            Self::System | Self::Dark => Colors::dark(),
        }
    }
}

/// The accent and the second series stay distinguishable with color blindness, in both themes.
#[derive(Clone, Copy)]
pub struct Colors {
    pub page: Hsla,
    pub surface: Hsla,
    pub border: Hsla,
    pub ink: Hsla,
    pub muted: Hsla,
    pub accent: Hsla,
    pub on_accent: Hsla,
    pub second_series: Hsla,
    pub warning: Hsla,
    pub critical: Hsla,
}

impl Colors {
    fn light() -> Self {
        Self {
            page: rgb(0xf7f8fa).into(),
            surface: rgb(0xffffff).into(),
            border: rgb(0xe4e7ec).into(),
            ink: rgb(0x1a1d23).into(),
            muted: rgb(0x667085).into(),
            accent: rgb(0x3b6ff5).into(),
            on_accent: rgb(0xffffff).into(),
            second_series: rgb(0xe0569b).into(),
            warning: rgb(0xd97706).into(),
            critical: rgb(0xdc2626).into(),
        }
    }

    fn dark() -> Self {
        Self {
            page: rgb(0x15171c).into(),
            surface: rgb(0x1d2027).into(),
            border: rgb(0x2c313b).into(),
            ink: rgb(0xe8eaed).into(),
            muted: rgb(0x98a1b0).into(),
            accent: rgb(0x6c93ff).into(),
            on_accent: rgb(0x15171c).into(),
            second_series: rgb(0xd9619f).into(),
            warning: rgb(0xfbbf24).into(),
            critical: rgb(0xf87171).into(),
        }
    }
}
