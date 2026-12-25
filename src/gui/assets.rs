//! Lucide icons built into the program. Their license is in `assets/icons/LICENSE`.

use std::borrow::Cow;

use gpui::{AssetSource, SharedString};

macro_rules! icons {
    ($($name:ident => $file:literal,)*) => {
        #[derive(Debug, Clone, Copy, PartialEq)]
        pub enum Icon {
            $($name,)*
        }

        impl Icon {
            const ALL: &[Self] = &[$(Self::$name,)*];

            pub fn path(self) -> &'static str {
                match self {
                    $(Self::$name => $file,)*
                }
            }

            fn bytes(self) -> &'static [u8] {
                match self {
                    $(Self::$name => include_bytes!(concat!("../../assets/icons/", $file)),)*
                }
            }
        }
    };
}

icons! {
    App => "activity.svg",
    Incoming => "arrow-down.svg",
    Outgoing => "arrow-up.svg",
    Back => "arrow-left.svg",
    Earlier => "chevron-left.svg",
    Later => "chevron-right.svg",
    Pause => "pause.svg",
    Resume => "play.svg",
    Search => "search.svg",
    Mini => "picture-in-picture-2.svg",
    FullSize => "maximize-2.svg",
    Arrange => "layout-dashboard.svg",
    Done => "check.svg",
    Hide => "eye-off.svg",
    Show => "plus.svg",
    Close => "x.svg",
    SystemTheme => "monitor.svg",
    LightTheme => "sun.svg",
    DarkTheme => "moon.svg",
    Warning => "triangle-alert.svg",
    Critical => "octagon-alert.svg",
    Retry => "rotate-cw.svg",
}

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        Ok(Icon::ALL.iter().find(|icon| icon.path() == path).map(|icon| Cow::Borrowed(icon.bytes())))
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        let paths = Icon::ALL.iter().map(|icon| icon.path());
        Ok(paths.filter(|icon| icon.starts_with(path)).map(SharedString::from).collect())
    }
}
