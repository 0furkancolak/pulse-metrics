use gpui::{Hsla, Rgba, WindowAppearance, rgb};

use super::assets::Icon;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ThemeChoice {
    Dark,
    Light,
    System,
}

impl ThemeChoice {
    pub const ALL: [Self; 3] = [Self::Dark, Self::Light, Self::System];

    pub fn next(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::System,
            Self::System => Self::Dark,
        }
    }

    /// The name in the preferences file.
    pub fn key(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
            Self::System => "system",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Dark => "Theme: dark",
            Self::Light => "Theme: light",
            Self::System => "Theme: system",
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            Self::Dark => Icon::DarkTheme,
            Self::Light => Icon::LightTheme,
            Self::System => Icon::SystemTheme,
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

/// One light on neutral ground. The second series is a neutral gray on purpose: it is always drawn
/// below the middle line and named, so its color does not have to identify it.
#[derive(Clone, Copy)]
pub struct Colors {
    pub page: Hsla,
    pub surface: Hsla,
    /// For things that lie on a surface, such as buttons.
    pub raised: Hsla,
    pub border: Hsla,
    pub ink: Hsla,
    pub muted: Hsla,
    pub accent: Hsla,
    pub on_accent: Hsla,
    pub second_series: Hsla,
    pub warning: Hsla,
    pub critical: Hsla,
}

/// How much of the warning color the ground takes on while an alert is active.
const ALARM_TINT: f32 = 0.10;
const ALARM_BORDER_TINT: f32 = 0.35;

impl Colors {
    fn light() -> Self {
        Self {
            page: rgb(0xe9ece7).into(),
            surface: rgb(0xfbfcfa).into(),
            raised: rgb(0xedf0ea).into(),
            border: rgb(0xd8ddd4).into(),
            ink: rgb(0x14170f).into(),
            muted: rgb(0x5d665c).into(),
            accent: rgb(0x4c7a00).into(),
            on_accent: rgb(0xffffff).into(),
            second_series: rgb(0x707c89).into(),
            warning: rgb(0xb45309).into(),
            critical: rgb(0xc81e1e).into(),
        }
    }

    fn dark() -> Self {
        Self {
            page: rgb(0x0d0f12).into(),
            surface: rgb(0x16191e).into(),
            raised: rgb(0x21262d).into(),
            border: rgb(0x2b3139).into(),
            ink: rgb(0xf1f4ef).into(),
            muted: rgb(0x929ba5).into(),
            accent: rgb(0xb8f135).into(),
            on_accent: rgb(0x11150a).into(),
            second_series: rgb(0x8e9aa8).into(),
            warning: rgb(0xffb224).into(),
            critical: rgb(0xff6b6b).into(),
        }
    }

    /// The same theme in the color of a warning.
    pub fn alarmed(self) -> Self {
        let tint = |color, amount| blend(color, self.warning, amount);
        Self {
            page: tint(self.page, ALARM_TINT),
            surface: tint(self.surface, ALARM_TINT),
            raised: tint(self.raised, ALARM_TINT),
            border: tint(self.border, ALARM_BORDER_TINT),
            accent: self.warning,
            ..self
        }
    }
}

fn blend(base: Hsla, other: Hsla, amount: f32) -> Hsla {
    let (base, other) = (Rgba::from(base), Rgba::from(other));
    let mix = |from: f32, to: f32| from + (to - from) * amount;
    Rgba { r: mix(base.r, other.r), g: mix(base.g, other.g), b: mix(base.b, other.b), a: base.a }.into()
}
