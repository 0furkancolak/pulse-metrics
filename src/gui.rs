//! The window. Everything that can be decided without one lives in `state` and below it.

mod archive;
mod assets;
mod board;
mod chart;
mod curve;
mod display;
mod export;
mod files;
mod fonts;
mod forecast;
mod gauge;
mod heat;
mod history;
mod level;
mod preferences;
mod processes;
mod scale;
mod state;
mod theme;
mod view;

use std::io;
use std::process;

use gpui::{
    App, AppContext, Bounds, KeyBinding, Menu, MenuItem, Pixels, QuitMode, Size, TitlebarOptions,
    WindowBounds, WindowOptions, actions, px, size,
};

use crate::agent;
use view::{BROWSING, View};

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
        ShowOneHour,
        TogglePause,
        FollowLive,
        PanBack,
        PanForward,
        CursorBack,
        CursorForward,
        GoBack,
        SearchProcesses,
        ArrangeTiles,
        ToggleMini,
        SaveCsv,
        SaveJson,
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
const WINDOW_SIZE: Size<Pixels> = size(px(1280.0), px(880.0));
/// Exactly the mini window.
const MIN_WINDOW_SIZE: Size<Pixels> = size(px(260.0), px(120.0));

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
    let browsing = Some(BROWSING);
    cx.bind_keys([
        KeyBinding::new("cmd-q", Quit, None),
        KeyBinding::new("ctrl-q", Quit, None),
        KeyBinding::new("cmd-w", CloseWindow, None),
        KeyBinding::new("ctrl-w", CloseWindow, None),
        KeyBinding::new("cmd-f", SearchProcesses, None),
        KeyBinding::new("ctrl-f", SearchProcesses, None),
        KeyBinding::new("tab", FocusNext, None),
        KeyBinding::new("shift-tab", FocusPrevious, None),
        KeyBinding::new("escape", GoBack, None),
        KeyBinding::new("up", ScrollUp, None),
        KeyBinding::new("down", ScrollDown, None),
        KeyBinding::new("pageup", ScrollPageUp, None),
        KeyBinding::new("pagedown", ScrollPageDown, None),
        KeyBinding::new("1", ShowOneMinute, browsing),
        KeyBinding::new("2", ShowFiveMinutes, browsing),
        KeyBinding::new("3", ShowFifteenMinutes, browsing),
        KeyBinding::new("4", ShowOneHour, browsing),
        KeyBinding::new("space", TogglePause, browsing),
        KeyBinding::new("end", FollowLive, browsing),
        KeyBinding::new("left", PanBack, browsing),
        KeyBinding::new("right", PanForward, browsing),
        KeyBinding::new("shift-left", CursorBack, browsing),
        KeyBinding::new("shift-right", CursorForward, browsing),
        KeyBinding::new("/", SearchProcesses, browsing),
        KeyBinding::new("l", ArrangeTiles, browsing),
        KeyBinding::new("n", ToggleMini, browsing),
        KeyBinding::new("s", SaveCsv, browsing),
        KeyBinding::new("j", SaveJson, browsing),
        KeyBinding::new("c", OrderByCpu, browsing),
        KeyBinding::new("m", OrderByMemory, browsing),
        KeyBinding::new("t", SwitchTheme, browsing),
        KeyBinding::new("r", Retry, browsing),
    ]);
}

fn open_window(cx: &mut App) {
    let bounds = Bounds::centered(None, WINDOW_SIZE, cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(MIN_WINDOW_SIZE),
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
