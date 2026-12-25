mod cards;
mod placeholder;
mod plot;
mod processes;
mod toolbar;
mod widgets;

use gpui::{
    AnyElement, AppContext, Context, FocusHandle, InteractiveElement, IntoElement, ParentElement, Pixels,
    Render, ScrollHandle, SharedString, StatefulInteractiveElement, Styled, Task, WeakEntity, Window, div,
    point, px,
};

use super::fonts::{interface_font, tabular_digits};
use super::layout::Columns;
use super::state::{COLLECTION_INTERVAL, Dashboard, TimeRange};
use super::theme::{Colors, ThemeChoice};
use super::{
    CloseWindow, FocusNext, FocusPrevious, OrderByCpu, OrderByMemory, Retry, ScrollDown, ScrollPageDown,
    ScrollPageUp, ScrollUp, ShowFifteenMinutes, ShowFiveMinutes, ShowOneMinute, SwitchTheme,
};
use crate::collector::{Collector, ProcessScope};
use crate::ranking::ProcessOrder;
use placeholder::loading;
use widgets::BODY_TEXT;

const SCROLL_STEP: Pixels = px(48.0);

pub struct View {
    dashboard: Dashboard,
    theme: ThemeChoice,
    problem: Option<String>,
    font: SharedString,
    focus: FocusHandle,
    scroll: ScrollHandle,
    /// Dropping the task stops the collection.
    _collection: Task<()>,
}

impl View {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        cx.observe_window_appearance(window, |_, _, cx| cx.notify()).detach();
        Self {
            dashboard: Dashboard::new(),
            theme: ThemeChoice::System,
            problem: None,
            font: interface_font(cx),
            focus,
            scroll: ScrollHandle::new(),
            _collection: start_collecting(cx),
        }
    }

    fn show_range(&mut self, range: TimeRange, cx: &mut Context<Self>) {
        self.dashboard.range = range;
        cx.notify();
    }

    fn order_processes(&mut self, order: ProcessOrder, cx: &mut Context<Self>) {
        self.dashboard.process_order = order;
        cx.notify();
    }

    fn switch_theme(&mut self, cx: &mut Context<Self>) {
        self.theme = self.theme.next();
        cx.notify();
    }

    fn move_pointer(&mut self, position: Option<f64>, cx: &mut Context<Self>) {
        if self.dashboard.move_pointer(position) {
            cx.notify();
        }
    }

    fn scroll_by(&mut self, distance: Pixels, cx: &mut Context<Self>) {
        let lowest = -self.scroll.max_offset().y;
        let target = (self.scroll.offset().y - distance).clamp(lowest, px(0.0));
        self.scroll.set_offset(point(px(0.0), target));
        cx.notify();
    }

    fn page_height(&self) -> Pixels {
        self.scroll.bounds().size.height
    }

    /// Starts over after a failure, there is nothing to repeat while measuring works.
    fn retry(&mut self, cx: &mut Context<Self>) {
        if self.problem.take().is_some() {
            self._collection = start_collecting(cx);
            cx.notify();
        }
    }

    fn content(&self, columns: Columns, colors: Colors, cx: &mut Context<Self>) -> AnyElement {
        if let Some(problem) = &self.problem {
            return self.failure(problem, colors, cx).into_any_element();
        }
        let Some(snapshot) = self.dashboard.latest() else {
            return loading(colors).into_any_element();
        };
        div()
            .id("content")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(self.cards(snapshot, columns, colors, cx))
            .into_any_element()
    }
}

impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.theme.colors(window.appearance());
        let columns = Columns::for_width(window.viewport_size().width.into());
        div()
            .track_focus(&self.focus)
            .on_action(|_: &CloseWindow, window, _| window.remove_window())
            .on_action(|_: &FocusNext, window, cx| window.focus_next(cx))
            .on_action(|_: &FocusPrevious, window, cx| window.focus_prev(cx))
            .on_action(
                cx.listener(|view, _: &ShowOneMinute, _, cx| view.show_range(TimeRange::OneMinute, cx)),
            )
            .on_action(
                cx.listener(|view, _: &ShowFiveMinutes, _, cx| view.show_range(TimeRange::FiveMinutes, cx)),
            )
            .on_action(cx.listener(|view, _: &ShowFifteenMinutes, _, cx| {
                view.show_range(TimeRange::FifteenMinutes, cx)
            }))
            .on_action(cx.listener(|view, _: &OrderByCpu, _, cx| view.order_processes(ProcessOrder::Cpu, cx)))
            .on_action(
                cx.listener(|view, _: &OrderByMemory, _, cx| view.order_processes(ProcessOrder::Memory, cx)),
            )
            .on_action(cx.listener(|view, _: &SwitchTheme, _, cx| view.switch_theme(cx)))
            .on_action(cx.listener(|view, _: &Retry, _, cx| view.retry(cx)))
            .on_action(cx.listener(|view, _: &ScrollUp, _, cx| view.scroll_by(-SCROLL_STEP, cx)))
            .on_action(cx.listener(|view, _: &ScrollDown, _, cx| view.scroll_by(SCROLL_STEP, cx)))
            .on_action(cx.listener(|view, _: &ScrollPageUp, _, cx| view.scroll_by(-view.page_height(), cx)))
            .on_action(cx.listener(|view, _: &ScrollPageDown, _, cx| view.scroll_by(view.page_height(), cx)))
            .size_full()
            .flex()
            .flex_col()
            .bg(colors.page)
            .text_color(colors.ink)
            .font_family(self.font.clone())
            .font_features(tabular_digits())
            .text_size(BODY_TEXT)
            .line_height(px(20.0))
            .child(self.toolbar(columns, colors, cx))
            .child(div().flex_1().min_h_0().child(self.content(columns, colors, cx)))
    }
}

/// Collects in the background and hands every finished snapshot to the view.
fn start_collecting(cx: &mut Context<View>) -> Task<()> {
    cx.spawn(async move |view: WeakEntity<View>, cx| {
        let created = cx.background_spawn(async { Collector::new(ProcessScope::All) }).await;
        let mut collector = match created {
            Ok(collector) => collector,
            Err(error) => {
                let problem = error.to_string();
                let _ = view.update(cx, |view, cx| {
                    view.problem = Some(problem);
                    cx.notify();
                });
                return;
            }
        };
        loop {
            // CPU usage is a difference between two readings, so even the first one waits.
            cx.background_executor().timer(COLLECTION_INTERVAL).await;
            let (returned, snapshot) = cx
                .background_spawn(async move {
                    let snapshot = collector.collect();
                    (collector, snapshot)
                })
                .await;
            collector = returned;
            let updated = view.update(cx, |view, cx| {
                view.dashboard.record(snapshot);
                cx.notify();
            });
            if updated.is_err() {
                return;
            }
        }
    })
}
