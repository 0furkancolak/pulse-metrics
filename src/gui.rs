//! The window. Everything that can be decided without one lives in `state` and below it.

mod assets;
mod chart;
mod curve;
mod display;
mod fonts;
mod history;
mod layout;
mod level;
mod rates;
mod scale;
mod state;
mod theme;
mod view;

use std::io;
use std::process;

use gpui::{
    App, AppContext, Bounds, KeyBinding, Menu, MenuItem, QuitMode, TitlebarOptions, WindowBounds,
    WindowOptions, actions, px, size,
};

use crate::agent;
use view::View;

actions!(
    pulse_metrics,
    [
        Quit,
        CloseWindow,
        FocusNext,
        FocusPrevious,
        ShowOneMinute,
        ShowFiveMinutes,
        ShowFifteenMinutes,
        OrderByCpu,
        OrderByMemory,
        SwitchTheme,
        ScrollUp,
        ScrollDown,
        ScrollPageUp,
        ScrollPageDown,
        Retry,
    ]
);

const APP_NAME: &str = "Pulse Metrics";
const FAILURE: i32 = 1;

pub fn run() -> io::Result<()> {
    display::ensure_available()?;
    let application = gpui_platform::application().with_assets(assets::Assets);
    application.with_quit_mode(QuitMode::LastWindowClosed).run(|cx: &mut App| {
        bind_keys(cx);
        cx.on_action(|_: &Quit, cx| cx.quit());
        cx.set_menus([Menu::new(APP_NAME).items([MenuItem::action("Quit Pulse Metrics", Quit)])]);
        open_window(cx);
        cx.activate(true);
    });
    Ok(())
}

fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("cmd-q", Quit, None),
        KeyBinding::new("ctrl-q", Quit, None),
        KeyBinding::new("cmd-w", CloseWindow, None),
        KeyBinding::new("ctrl-w", CloseWindow, None),
        KeyBinding::new("tab", FocusNext, None),
        KeyBinding::new("shift-tab", FocusPrevious, None),
        KeyBinding::new("1", ShowOneMinute, None),
        KeyBinding::new("2", ShowFiveMinutes, None),
        KeyBinding::new("3", ShowFifteenMinutes, None),
        KeyBinding::new("c", OrderByCpu, None),
        KeyBinding::new("m", OrderByMemory, None),
        KeyBinding::new("t", SwitchTheme, None),
        KeyBinding::new("r", Retry, None),
        KeyBinding::new("up", ScrollUp, None),
        KeyBinding::new("down", ScrollDown, None),
        KeyBinding::new("pageup", ScrollPageUp, None),
        KeyBinding::new("pagedown", ScrollPageDown, None),
    ]);
}

fn open_window(cx: &mut App) {
    let bounds = Bounds::centered(None, size(px(1200.0), px(760.0)), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(340.0), px(320.0))),
        titlebar: Some(TitlebarOptions { title: Some(APP_NAME.into()), ..Default::default() }),
        app_id: Some(env!("CARGO_PKG_NAME").to_owned()),
        ..Default::default()
    };
    let opening = cx.open_window(options, |window, cx| cx.new(|cx| View::new(window, cx)));
    cx.spawn(async move |_| {
        if let Err(error) = opening.await {
            agent::log(&format!("error: cannot open a window: {error:#}"));
            // On macOS the event loop never returns to `run`, so it cannot report this.
            process::exit(FAILURE);
        }
    })
    .detach();
}
