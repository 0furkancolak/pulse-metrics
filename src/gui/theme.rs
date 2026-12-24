use gpui::{Hsla, WindowAppearance, rgb};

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

    pub fn colors(self, system: WindowAppearance) -> Colors {
        let system_is_dark = matches!(system, WindowAppearance::Dark | WindowAppearance::VibrantDark);
        match self {
            Self::Light => Colors::light(),
            Self::System if !system_is_dark => Colors::light(),
            Self::System | Self::Dark => Colors::dark(),
        }
    }
}

/// The two series colors stay distinguishable with color blindness, in both themes.
#[derive(Clone, Copy)]
pub struct Colors {
    pub page: Hsla,
    pub surface: Hsla,
    pub border: Hsla,
    pub ink: Hsla,
    pub muted: Hsla,
    pub grid: Hsla,
    pub selected: Hsla,
    pub first_series: Hsla,
    pub second_series: Hsla,
    pub meter_track: Hsla,
}

impl Colors {
    fn light() -> Self {
        Self {
            page: rgb(0xf9f9f9).into(),
            surface: rgb(0xffffff).into(),
            border: rgb(0xe7e7e7).into(),
            ink: rgb(0x191919).into(),
            muted: rgb(0x666666).into(),
            grid: rgb(0xe7e7e7).into(),
            selected: rgb(0xe7e7e7).into(),
            first_series: rgb(0x257de0).into(),
            second_series: rgb(0xf47230).into(),
            meter_track: rgb(0xcce3fd).into(),
        }
    }

    fn dark() -> Self {
        Self {
            page: rgb(0x0b0b0b).into(),
            surface: rgb(0x191919).into(),
            border: rgb(0x303030).into(),
            ink: rgb(0xefefef).into(),
            muted: rgb(0x9c9c9c).into(),
            grid: rgb(0x303030).into(),
            selected: rgb(0x383838).into(),
            first_series: rgb(0x338ced).into(),
            second_series: rgb(0xe76624).into(),
            meter_track: rgb(0x0e3d7e).into(),
        }
    }
}
