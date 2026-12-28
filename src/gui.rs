//! The window. Everything that can be decided without one lives in `state` and below it.

mod archive;
mod assets;
mod board;
mod chart;
#[cfg(windows)]
mod console;
mod display;
mod export;
mod files;
mod fonts;
mod forecast;
mod history;
mod keys;
mod level;
mod preferences;
mod processes;
mod scale;
mod state;
mod theme;
mod update_bar;
mod view;

use std::fmt::Display;
use std::io;
use std::process;

use gpui::{
    App, AppContext, Bounds, KeyBinding, Menu, MenuItem, Pixels, Size, TitlebarOptions, WindowBounds,
    WindowOptions, actions, point, px, size,
};

use crate::agent;
use keys::{MenuEntry, QUIT_KEYS, Run};
use view::View;

actions!(pulse_metrics, [Quit]);

const APP_NAME: &str = "Pulse Metrics";
const FAILURE: i32 = 1;
const WINDOW_SIZE: Size<Pixels> = size(px(1200.0), px(760.0));
/// Exactly the mini window.
const MIN_WINDOW_SIZE: Size<Pixels> = size(px(260.0), px(120.0));

/// Returns when the window is closed.
pub fn run() -> io::Result<()> {
    if !display::is_available() {
        return Err(io::Error::other("cannot open a window: neither WAYLAND_DISPLAY nor DISPLAY is set"));
    }
    #[cfg(windows)]
    console::close_if_unshared();
    display::application().with_assets(assets::Assets).run(|cx: &mut App| {
        quit_with_the_window(cx);
        bind_shortcuts(cx);
        set_menus(cx);
        open_window(cx);
    });
    Ok(())
}

fn quit_with_the_window(cx: &mut App) {
    cx.on_action(|_: &Quit, cx| cx.quit());
    cx.on_window_closed(|cx, _| {
        if cx.windows().is_empty() {
            cx.quit();
        }
    })
    .detach();
}

fn bind_shortcuts(cx: &mut App) {
    cx.bind_keys(QUIT_KEYS.map(|keys| KeyBinding::new(keys, Quit, None)));
    cx.bind_keys(keys::shortcuts().map(|(keys, command)| KeyBinding::new(keys, Run(command), None)));
}

/// The menu bar of macOS.
fn set_menus(cx: &mut App) {
    let item = |entry: MenuEntry| MenuItem::action(entry.label, Run(entry.command));
    let view = keys::view_entries().into_iter().chain(keys::window_entries());
    cx.set_menus([
        Menu::new(APP_NAME).items(
            keys::update_entries()
                .into_iter()
                .map(item)
                .chain([MenuItem::action("Quit Pulse Metrics", Quit)]),
        ),
        Menu::new("File").items(keys::save_entries().map(item)),
        Menu::new("View").items(view.map(item)),
    ]);
}

fn open_window(cx: &App) {
    let connected = display::connect(cx);
    cx.spawn(async move |cx| {
        if let Err(error) = connected.await {
            fail(&error);
        }
        let options = cx.update(|cx| window_options(cx));
        let window = cx.open_window(options, |window, cx| cx.new(|cx| View::new(window, cx)));
        if let Err(error) = window.await {
            fail(&error);
        }
        cx.update(|cx| cx.activate(true));
    })
    .detach();
}

/// On macOS the event loop never returns to `run`, so it cannot report this.
fn fail(error: &impl Display) -> ! {
    agent::log(&format!("error: cannot open a window: {error:#}"));
    process::exit(FAILURE)
}

fn window_options(cx: &App) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, WINDOW_SIZE, cx))),
        window_min_size: Some(MIN_WINDOW_SIZE),
        // On macOS the toolbar takes the place of the title bar.
        titlebar: Some(TitlebarOptions {
            title: Some(APP_NAME.into()),
            appears_transparent: cfg!(target_os = "macos"),
            traffic_light_position: Some(point(px(13.0), px(13.0))),
        }),
        app_id: Some(env!("CARGO_PKG_NAME").to_owned()),
        ..Default::default()
    }
}
