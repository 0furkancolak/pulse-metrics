mod arranging;
mod chrome;
mod collection;
mod detail;
mod menu;
mod mini;
mod placeholder;
mod plot;
mod process_table;
mod tables;
mod tiles;
mod widgets;

use std::path::PathBuf;
use std::time::Duration;

use gpui::{
    AnyElement, App, AppContext, ClickEvent, Context, Entity, FocusHandle, InteractiveElement, IntoElement,
    KeyDownEvent, ParentElement, Pixels, Render, ScrollHandle, SharedString, Size,
    StatefulInteractiveElement, Styled, Task, UniformListScrollHandle, Window, div, point, px,
};

use super::board::{Board, Columns, Tile};
use super::export::{self, Format};
use super::fonts::{interface_font, tabular_digits};
use super::history::Sample;
use super::keys::{self, Command, InputMode, Run, Scroll};
use super::preferences::Preferences;
use super::state::{Dashboard, Traffic};
use super::theme::{Colors, ThemeChoice};
use super::update_bar::{self, ChangeUpdateChecks, LookForUpdate, UpdateBar};
use super::{MIN_WINDOW_SIZE, WINDOW_SIZE};
use crate::paths;
use collection::start_collecting;
use mini::is_too_small_for_board;
use placeholder::loading;
use widgets::BODY_TEXT;

const SCROLL_STEP: Pixels = px(48.0);
const NOTICE_DURATION: Duration = Duration::from_secs(12);

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Page {
    Board,
    Arranging,
    Detail(Tile),
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Menu {
    Open,
    Closed,
}

pub struct View {
    dashboard: Dashboard,
    board: Board,
    theme: ThemeChoice,
    page: Page,
    menu: Menu,
    /// The size to return to from the mini window.
    size_before_mini: Option<Size<Pixels>>,
    problem: Option<String>,
    notice: Option<String>,
    font: SharedString,
    focus: FocusHandle,
    search_focus: FocusHandle,
    scroll: ScrollHandle,
    table_scroll: UniformListScrollHandle,
    preferences_path: Option<PathBuf>,
    updates: Entity<UpdateBar>,
    /// Dropping the task stops the collection.
    _collection: Task<()>,
    _notice_timer: Task<()>,
}

impl View {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        // Some buttons are gone once they were clicked, and the keyboard would be dead without them.
        cx.on_focus_lost(window, |view, window, cx| view.focus.focus(window, cx)).detach();
        cx.observe_window_appearance(window, |_, _, cx| cx.notify()).detach();
        let preferences_path = paths::state_directory().map(|folder| folder.join("window.conf"));
        let preferences = preferences_path.as_deref().map(Preferences::load).unwrap_or_default();
        let look = update_look(preferences.theme.colors(window.appearance()));
        let updates = cx.new(|cx| UpdateBar::new(look, focus.clone(), cx));
        let mut dashboard = Dashboard::new();
        dashboard.range = preferences.range;
        Self {
            dashboard,
            board: preferences.board,
            theme: preferences.theme,
            page: Page::Board,
            menu: Menu::Closed,
            size_before_mini: None,
            problem: None,
            notice: None,
            font: interface_font(cx),
            focus,
            search_focus: cx.focus_handle().tab_stop(true),
            scroll: ScrollHandle::new(),
            table_scroll: UniformListScrollHandle::new(),
            preferences_path,
            updates,
            _collection: start_collecting(cx),
            _notice_timer: Task::ready(()),
        }
    }

    /// Redraws, and remembers the choices for the next start.
    fn save_preferences(&mut self, cx: &mut Context<Self>) {
        cx.notify();
        let Some(path) = self.preferences_path.clone() else { return };
        let preferences =
            Preferences { board: self.board.clone(), theme: self.theme, range: self.dashboard.range };
        let saving = cx.background_spawn(async move { preferences.save(&path) });
        cx.spawn(async move |view, cx| {
            if let Err(error) = saving.await {
                let notice = format!("The layout cannot be remembered: {error}");
                let _ = view.update(cx, |view, cx| view.notify_user(notice, cx));
            }
        })
        .detach();
    }

    fn notify_user(&mut self, notice: String, cx: &mut Context<Self>) {
        self.notice = Some(notice);
        self._notice_timer = cx.spawn(async move |view, cx| {
            cx.background_executor().timer(NOTICE_DURATION).await;
            let _ = view.update(cx, |view, cx| view.dismiss_notice(cx));
        });
        cx.notify();
    }

    fn dismiss_notice(&mut self, cx: &mut Context<Self>) {
        self.notice = None;
        cx.notify();
    }

    fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = &event.keystroke;
        if key.key == "tab" {
            if key.modifiers.shift {
                window.focus_prev(cx)
            } else {
                window.focus_next(cx)
            }
            return cx.stop_propagation();
        }
        let is_searching = self.search_focus.is_focused(window);
        if matches!(key.key.as_str(), "enter" | "space") && !self.focus.is_focused(window) {
            // Presses the button that has the focus.
            return;
        }
        let mode = if is_searching { InputMode::Search } else { InputMode::Browse };
        if let Some(command) = keys::command_for(key, mode) {
            self.run(command, window, cx);
            cx.stop_propagation();
        }
    }

    fn run(&mut self, command: Command, window: &mut Window, cx: &mut Context<Self>) {
        let menu = std::mem::replace(&mut self.menu, Menu::Closed);
        match command {
            Command::ToggleMenu if menu == Menu::Closed => self.menu = Menu::Open,
            Command::ToggleMenu => {}
            Command::GoBack if menu == Menu::Open => {}
            Command::GoBack => self.go_back(window, cx),
            Command::ShowRange(range) => {
                self.dashboard.range = range;
                self.save_preferences(cx);
            }
            Command::TogglePause => self.dashboard.toggle_hold(),
            Command::FollowLive => {
                self.dashboard.follow();
                self.dashboard.move_cursor(None);
            }
            Command::Pan(step) => self.dashboard.pan(step),
            Command::MoveCursor(step) => self.dashboard.step_cursor(step),
            Command::SearchProcesses => self.search_processes(window, cx),
            Command::OrderProcesses(order) => self.dashboard.process_order = order,
            Command::ToggleArranging => self.toggle_arranging(),
            Command::ToggleMini => self.toggle_mini(window),
            Command::Save(format) => self.export(format, cx),
            Command::ChangeTheme => {
                self.theme = self.theme.next();
                self.save_preferences(cx);
            }
            Command::Scroll(scroll) => self.scroll(scroll),
            Command::DismissNotice => self.notice = None,
            Command::Retry => self.retry(cx),
            Command::LookForUpdate => window.dispatch_action(Box::new(LookForUpdate), cx),
            Command::ChangeUpdateChecks => window.dispatch_action(Box::new(ChangeUpdateChecks), cx),
        }
        cx.notify();
    }

    fn switch_device(&mut self, traffic: Traffic, cx: &mut Context<Self>) {
        self.dashboard.choose_next_device(traffic);
        cx.notify();
    }

    fn look_at(&mut self, position: f64, cx: &mut Context<Self>) {
        self.dashboard.look_at(position);
        cx.notify();
    }

    fn move_cursor(&mut self, position: Option<f64>, cx: &mut Context<Self>) {
        if self.dashboard.move_cursor(position) {
            cx.notify();
        }
    }

    fn open(&mut self, tile: Tile, window: &mut Window, cx: &mut Context<Self>) {
        self.page = Page::Detail(tile);
        self.focus.focus(window, cx);
        self.scroll.set_offset(point(px(0.0), px(0.0)));
        self.dashboard.move_cursor(None);
        cx.notify();
    }

    fn search_processes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open(Tile::Processes, window, cx);
        self.search_focus.focus(window, cx);
    }

    /// One step at a time: the search, then the page.
    fn go_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let is_searching = self.search_focus.is_focused(window);
        let has_query = !self.dashboard.process_list.query().is_empty();
        self.dashboard.process_list.clear_query();
        self.focus.focus(window, cx);
        if !is_searching && !has_query {
            self.page = Page::Board;
        }
    }

    fn toggle_arranging(&mut self) {
        self.page = if self.page == Page::Arranging { Page::Board } else { Page::Arranging };
    }

    fn toggle_mini(&mut self, window: &mut Window) {
        let current = window.viewport_size();
        let target = match self.size_before_mini.take() {
            Some(earlier) => earlier,
            None if is_too_small_for_board(current) => WINDOW_SIZE,
            None => {
                self.size_before_mini = Some(current);
                MIN_WINDOW_SIZE
            }
        };
        window.resize(target);
    }

    fn export(&mut self, format: Format, cx: &mut Context<Self>) {
        let Some(folder) = paths::downloads() else {
            return self.notify_user("There is no home folder to save to.".into(), cx);
        };
        let samples: Vec<Sample> = self.dashboard.history.within(self.dashboard.visible()).cloned().collect();
        let saving = cx.background_spawn(async move { export::save(&samples, format, &folder) });
        cx.spawn(async move |view, cx| {
            let notice = match saving.await {
                Ok(path) => format!("Saved to {}", path.display()),
                Err(error) => format!("Cannot save: {error}"),
            };
            let _ = view.update(cx, |view, cx| view.notify_user(notice, cx));
        })
        .detach();
    }

    fn active_scroll(&self) -> ScrollHandle {
        match self.page {
            Page::Detail(Tile::Processes) => self.table_scroll.0.borrow().base_handle.clone(),
            _ => self.scroll.clone(),
        }
    }

    fn scroll(&self, scroll: Scroll) {
        let handle = self.active_scroll();
        let page = handle.bounds().size.height;
        let distance = match scroll {
            Scroll::Up => -SCROLL_STEP,
            Scroll::Down => SCROLL_STEP,
            Scroll::PageUp => -page,
            Scroll::PageDown => page,
        };
        let lowest = -handle.max_offset().y;
        let target = (handle.offset().y - distance).clamp(lowest, px(0.0));
        handle.set_offset(point(px(0.0), target));
    }

    /// Starts over after a failure, there is nothing to repeat while measuring works.
    fn retry(&mut self, cx: &mut Context<Self>) {
        if self.problem.take().is_some() {
            self._collection = start_collecting(cx);
        }
    }

    fn content(&self, window: &Window, colors: Colors, cx: &mut Context<Self>) -> AnyElement {
        let columns = Columns::for_width(window.viewport_size().width.into());
        let frame = div().size_full().flex().flex_col();
        if let Some(problem) = &self.problem {
            let toolbar = self.bare_toolbar(window, colors);
            return frame.child(toolbar).child(self.failure(problem, colors, cx)).into_any_element();
        }
        let Some(snapshot) = self.dashboard.latest() else {
            return frame.child(self.bare_toolbar(window, colors)).child(loading(colors)).into_any_element();
        };
        if is_too_small_for_board(window.viewport_size()) {
            return self.mini(snapshot, window, colors, cx).into_any_element();
        }
        // Known since the last frame, which is soon enough for a window that is redrawn every second.
        let height = self.scroll.bounds().size.height;
        let page = match self.page {
            Page::Detail(tile) => self.detail(tile, snapshot, columns, height, colors, cx),
            Page::Board | Page::Arranging => self.board(snapshot, columns, height, colors, cx),
        };
        let scrolling_page =
            div().id("page").flex_1().min_h_0().overflow_y_scroll().track_scroll(&self.scroll).child(page);
        frame
            .child(self.toolbar(columns, window, colors, cx))
            .child(self.time_bar(columns, colors, cx))
            .children(self.alerts(colors))
            .child(scrolling_page)
            .child(self.status_bar(snapshot, columns, colors, cx))
            .children(self.menu(colors, cx))
            .into_any_element()
    }
}

/// Runs a command when a button is clicked.
fn on_click(command: Command, cx: &Context<View>) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    cx.listener(move |view, event: &ClickEvent, window, cx| {
        // Some buttons lie on a panel that opens when it is clicked.
        cx.stop_propagation();
        // After a click with the mouse the keys are shortcuts again.
        if !event.is_keyboard() {
            view.focus.focus(window, cx);
        }
        view.run(command, window, cx);
    })
}

/// The colours for the bar about updates.
fn update_look(colors: Colors) -> update_bar::Look {
    update_bar::Look {
        background: colors.window,
        border: colors.border,
        text: colors.text,
        accent: colors.accent,
        accent_text: colors.on_accent,
        hover: colors.hover,
    }
}

impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.theme.colors(window.appearance());
        self.updates.update(cx, |bar, _| bar.set_look(update_look(colors)));
        let has_room = !is_too_small_for_board(window.viewport_size());
        div()
            .track_focus(&self.focus)
            .on_action(cx.listener(|view, Run(command): &Run, window, cx| view.run(*command, window, cx)))
            .on_key_down(cx.listener(Self::on_key))
            .size_full()
            .relative()
            .bg(colors.panel)
            .text_color(colors.text)
            .font_family(self.font.clone())
            .font_features(tabular_digits())
            .text_size(BODY_TEXT)
            .line_height(px(20.0))
            .flex()
            .flex_col()
            .child(div().flex_1().min_h_0().w_full().child(self.content(window, colors, cx)))
            .children(has_room.then(|| self.updates.clone()))
    }
}
