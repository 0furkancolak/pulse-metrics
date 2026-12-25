mod arranging;
mod chrome;
mod collection;
mod detail;
mod mini;
mod placeholder;
mod plot;
mod process_table;
mod tiles;
mod widgets;

use std::path::PathBuf;
use std::time::Duration;

use gpui::{
    AnyElement, AppContext, Context, Div, FocusHandle, InteractiveElement, IntoElement, ParentElement,
    Pixels, Render, ScrollHandle, SharedString, Size, StatefulInteractiveElement, Styled, Task,
    UniformListScrollHandle, Window, div, point, px,
};

use super::board::{Board, Columns, Tile};
use super::export::{self, Format};
use super::fonts::{interface_font, tabular_digits};
use super::history::Sample;
use super::preferences::Preferences;
use super::state::{Dashboard, Step, TimeRange, Traffic};
use super::theme::{Colors, ThemeChoice};
use super::{
    ArrangeTiles, CloseWindow, CursorBack, CursorForward, FocusNext, FocusPrevious, FollowLive, GoBack,
    MIN_WINDOW_SIZE, OrderByCpu, OrderByMemory, PanBack, PanForward, Retry, SaveCsv, SaveJson, ScrollDown,
    ScrollPageDown, ScrollPageUp, ScrollUp, SearchProcesses, ShowFifteenMinutes, ShowFiveMinutes,
    ShowOneHour, ShowOneMinute, SwitchTheme, ToggleMini, TogglePause, WINDOW_SIZE,
};
use crate::paths;
use crate::ranking::ProcessOrder;
use collection::start_collecting;
use mini::is_too_small_for_board;
use placeholder::loading;
use widgets::BODY_TEXT;

const SCROLL_STEP: Pixels = px(48.0);
const NOTICE_DURATION: Duration = Duration::from_secs(12);
/// Key bindings without a modifier only work outside of a text field.
pub const BROWSING: &str = "Browsing";
const TYPING: &str = "Typing";

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Page {
    Board,
    Arranging,
    Detail(Tile),
}

pub struct View {
    dashboard: Dashboard,
    board: Board,
    theme: ThemeChoice,
    page: Page,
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
        let mut dashboard = Dashboard::new();
        dashboard.range = preferences.range;
        Self {
            dashboard,
            board: preferences.board,
            theme: preferences.theme,
            page: Page::Board,
            size_before_mini: None,
            problem: None,
            notice: None,
            font: interface_font(cx),
            focus,
            search_focus: cx.focus_handle().tab_stop(true),
            scroll: ScrollHandle::new(),
            table_scroll: UniformListScrollHandle::new(),
            preferences_path,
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

    fn show_range(&mut self, range: TimeRange, cx: &mut Context<Self>) {
        self.dashboard.range = range;
        self.save_preferences(cx);
    }

    fn order_processes(&mut self, order: ProcessOrder, cx: &mut Context<Self>) {
        self.dashboard.process_order = order;
        cx.notify();
    }

    fn switch_theme(&mut self, cx: &mut Context<Self>) {
        self.theme = self.theme.next();
        self.save_preferences(cx);
    }

    fn switch_device(&mut self, traffic: Traffic, cx: &mut Context<Self>) {
        self.dashboard.choose_next_device(traffic);
        cx.notify();
    }

    fn toggle_hold(&mut self, cx: &mut Context<Self>) {
        self.dashboard.toggle_hold();
        cx.notify();
    }

    fn follow_live(&mut self, cx: &mut Context<Self>) {
        self.dashboard.follow();
        self.dashboard.move_cursor(None);
        cx.notify();
    }

    fn pan(&mut self, step: Step, cx: &mut Context<Self>) {
        self.dashboard.pan(step);
        cx.notify();
    }

    fn look_at(&mut self, position: f64, cx: &mut Context<Self>) {
        self.dashboard.look_at(position);
        cx.notify();
    }

    fn step_cursor(&mut self, step: Step, cx: &mut Context<Self>) {
        self.dashboard.step_cursor(step);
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
        cx.notify();
    }

    fn toggle_arranging(&mut self, cx: &mut Context<Self>) {
        self.page = if self.page == Page::Arranging { Page::Board } else { Page::Arranging };
        cx.notify();
    }

    fn toggle_mini(&mut self, window: &mut Window, cx: &mut Context<Self>) {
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
        cx.notify();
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

    fn scroll_by(&mut self, distance: Pixels, cx: &mut Context<Self>) {
        let scroll = self.active_scroll();
        let lowest = -scroll.max_offset().y;
        let target = (scroll.offset().y - distance).clamp(lowest, px(0.0));
        scroll.set_offset(point(px(0.0), target));
        cx.notify();
    }

    fn page_height(&self) -> Pixels {
        self.active_scroll().bounds().size.height
    }

    /// Starts over after a failure, there is nothing to repeat while measuring works.
    fn retry(&mut self, cx: &mut Context<Self>) {
        if self.problem.take().is_some() {
            self._collection = start_collecting(cx);
            cx.notify();
        }
    }

    fn content(&self, window: &Window, colors: Colors, cx: &mut Context<Self>) -> AnyElement {
        if let Some(problem) = &self.problem {
            return self.failure(problem, colors, cx).into_any_element();
        }
        let Some(snapshot) = self.dashboard.latest() else {
            return loading(colors).into_any_element();
        };
        if is_too_small_for_board(window.viewport_size()) {
            return self.mini(snapshot, colors, cx).into_any_element();
        }
        let columns = Columns::for_width(window.viewport_size().width.into());
        // Known since the last frame, which is soon enough for a window that is redrawn every second.
        let height = self.scroll.bounds().size.height;
        let page = match self.page {
            Page::Detail(tile) => self.detail(tile, snapshot, columns, height, colors, cx),
            Page::Board | Page::Arranging => self.board(snapshot, columns, height, colors, cx),
        };
        let scrolling_page =
            div().id("page").flex_1().min_h_0().overflow_y_scroll().track_scroll(&self.scroll).child(page);
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(self.header(columns, colors, cx))
            .child(self.banners(colors, cx))
            .child(scrolling_page)
            .child(self.footer(columns, colors, cx))
            .into_any_element()
    }
}

impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.theme.colors(window.appearance());
        let colors = if self.dashboard.alerts.is_empty() { colors } else { colors.alarmed() };
        let context = if self.search_focus.is_focused(window) { TYPING } else { BROWSING };
        let root = div().track_focus(&self.focus).key_context(context);
        self.with_actions(root, cx)
            .size_full()
            .bg(colors.page)
            .text_color(colors.ink)
            .font_family(self.font.clone())
            .font_features(tabular_digits())
            .text_size(BODY_TEXT)
            .line_height(px(20.0))
            .child(self.content(window, colors, cx))
    }
}

impl View {
    fn with_actions(&self, root: Div, cx: &mut Context<Self>) -> Div {
        let root = root
            .on_action(|_: &CloseWindow, window, _| window.remove_window())
            .on_action(|_: &FocusNext, window, cx| window.focus_next(cx))
            .on_action(|_: &FocusPrevious, window, cx| window.focus_prev(cx))
            .on_action(cx.listener(|view, _: &GoBack, window, cx| view.go_back(window, cx)))
            .on_action(cx.listener(|view, _: &SearchProcesses, window, cx| view.search_processes(window, cx)))
            .on_action(cx.listener(|view, _: &ToggleMini, window, cx| view.toggle_mini(window, cx)))
            .on_action(cx.listener(|view, _: &ArrangeTiles, _, cx| view.toggle_arranging(cx)))
            .on_action(cx.listener(|view, _: &OrderByCpu, _, cx| view.order_processes(ProcessOrder::Cpu, cx)))
            .on_action(
                cx.listener(|view, _: &OrderByMemory, _, cx| view.order_processes(ProcessOrder::Memory, cx)),
            )
            .on_action(cx.listener(|view, _: &SwitchTheme, _, cx| view.switch_theme(cx)))
            .on_action(cx.listener(|view, _: &Retry, _, cx| view.retry(cx)))
            .on_action(cx.listener(|view, _: &SaveCsv, _, cx| view.export(Format::Csv, cx)))
            .on_action(cx.listener(|view, _: &SaveJson, _, cx| view.export(Format::Json, cx)))
            .on_action(cx.listener(|view, _: &ScrollUp, _, cx| view.scroll_by(-SCROLL_STEP, cx)))
            .on_action(cx.listener(|view, _: &ScrollDown, _, cx| view.scroll_by(SCROLL_STEP, cx)))
            .on_action(cx.listener(|view, _: &ScrollPageUp, _, cx| view.scroll_by(-view.page_height(), cx)))
            .on_action(cx.listener(|view, _: &ScrollPageDown, _, cx| view.scroll_by(view.page_height(), cx)));
        with_time_actions(root, cx)
    }
}

fn with_time_actions(root: Div, cx: &mut Context<View>) -> Div {
    root.on_action(cx.listener(|view, _: &TogglePause, _, cx| view.toggle_hold(cx)))
        .on_action(cx.listener(|view, _: &FollowLive, _, cx| view.follow_live(cx)))
        .on_action(cx.listener(|view, _: &PanBack, _, cx| view.pan(Step::Back, cx)))
        .on_action(cx.listener(|view, _: &PanForward, _, cx| view.pan(Step::Forward, cx)))
        .on_action(cx.listener(|view, _: &CursorBack, _, cx| view.step_cursor(Step::Back, cx)))
        .on_action(cx.listener(|view, _: &CursorForward, _, cx| view.step_cursor(Step::Forward, cx)))
        .on_action(cx.listener(|view, _: &ShowOneMinute, _, cx| view.show_range(TimeRange::OneMinute, cx)))
        .on_action(
            cx.listener(|view, _: &ShowFiveMinutes, _, cx| view.show_range(TimeRange::FiveMinutes, cx)),
        )
        .on_action(
            cx.listener(|view, _: &ShowFifteenMinutes, _, cx| view.show_range(TimeRange::FifteenMinutes, cx)),
        )
        .on_action(cx.listener(|view, _: &ShowOneHour, _, cx| view.show_range(TimeRange::OneHour, cx)))
}
