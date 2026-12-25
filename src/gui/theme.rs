use gpui::{Hsla, WindowAppearance, rgb};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ThemeChoice {
    System,
    Light,
    Dark,
}

impl ThemeChoice {
    pub const ALL: [Self; 3] = [Self::System, Self::Light, Self::Dark];

    pub fn next(self) -> Self {
        match self {
            Self::System => Self::Light,
            Self::Light => Self::Dark,
            Self::Dark => Self::System,
        }
    }

    /// The name in menus and in the preferences file.
    pub fn key(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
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

/// Neutral grays and one accent. Only problems have a color of their own.
#[derive(Clone, Copy)]
pub struct Colors {
    /// Bars around the content.
    pub window: Hsla,
    /// Charts, tables and menus.
    pub panel: Hsla,
    /// Below the pointer, and the chosen one of several.
    pub hover: Hsla,
    pub border: Hsla,
    pub text: Hsla,
    /// Also the second line of a chart.
    pub muted: Hsla,
    pub accent: Hsla,
    pub on_accent: Hsla,
    pub error: Hsla,
    pub warning: Hsla,
}

impl Colors {
    fn light() -> Self {
        Self {
            window: rgb(0xf6f6f6).into(),
            panel: rgb(0xffffff).into(),
            hover: rgb(0xececec).into(),
            border: rgb(0xdcdcdc).into(),
            text: rgb(0x171717).into(),
            muted: rgb(0x525252).into(),
            accent: rgb(0x1d4fd7).into(),
            on_accent: rgb(0xffffff).into(),
            error: rgb(0xb42318).into(),
            warning: rgb(0x8a5300).into(),
        }
    }

    fn dark() -> Self {
        Self {
            window: rgb(0x121212).into(),
            panel: rgb(0x181818).into(),
            hover: rgb(0x242424).into(),
            border: rgb(0x2c2c2c).into(),
            text: rgb(0xededed).into(),
            muted: rgb(0xa3a3a3).into(),
            accent: rgb(0x8ab0ff).into(),
            on_accent: rgb(0x121212).into(),
            error: rgb(0xff8a80).into(),
            warning: rgb(0xe8b45a).into(),
        }
    }
}
