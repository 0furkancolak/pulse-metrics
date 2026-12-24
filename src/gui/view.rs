mod panels;
mod widgets;

use gpui::{
    AppContext, Context, FocusHandle, InteractiveElement, IntoElement, ParentElement, Pixels, Render,
    ScrollHandle, StatefulInteractiveElement, Styled, Task, WeakEntity, Window, div, point,
    prelude::FluentBuilder, px,
};

use super::state::{COLLECTION_INTERVAL, Dashboard, TimeRange};
use super::theme::{Colors, ThemeChoice};
use super::{
    CloseWindow, FocusNext, FocusPrevious, OrderByCpu, OrderByMemory, ScrollDown, ScrollPageDown,
    ScrollPageUp, ScrollUp, ShowFifteenMinutes, ShowFiveMinutes, ShowOneMinute, SwitchTheme,
};
use crate::collector::{Collector, ProcessScope};
use crate::ranking::ProcessOrder;
use crate::units::{format_bytes, format_duration};
use widgets::option_button;

const SCROLL_STEP: Pixels = px(48.0);

pub struct View {
    dashboard: Dashboard,
    theme: ThemeChoice,
    problem: Option<String>,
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

    fn toolbar(&self, colors: Colors, cx: &mut Context<Self>) -> impl IntoElement {
        let ranges = TimeRange::ALL.map(|range| {
            option_button(range.label(), self.dashboard.range == range, colors)
                .on_click(cx.listener(move |view, _, _, cx| view.show_range(range, cx)))
        });
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x_3()
            .gap_y_2()
            .p_3()
            .border_b_1()
            .border_color(colors.border)
            .children(ranges)
            .child(
                option_button(self.theme.label(), false, colors)
                    .on_click(cx.listener(|view, _, _, cx| view.switch_theme(cx))),
            )
            .children(self.status().into_iter().map(|text| div().text_color(colors.muted).child(text)))
    }

    fn status(&self) -> Vec<String> {
        let Some(snapshot) = self.dashboard.latest() else { return vec!["Measuring…".to_owned()] };
        let load = snapshot.load.map(|load| {
            format!("Load {:.2} {:.2} {:.2}", load.one_minute, load.five_minutes, load.fifteen_minutes)
        });
        let uptime = snapshot.uptime_seconds.map(|seconds| format!("Up {}", format_duration(seconds)));
        let own = self.dashboard.process(std::process::id()).map(|process| {
            let memory = format_bytes(process.resident_bytes);
            format!("This window {:.1}% CPU, {memory}", process.cpu_ratio * 100.0)
        });
        [load, uptime, own].into_iter().flatten().collect()
    }
}

impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.theme.colors(window.appearance());
        let content = div()
            .id("content")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(self.panels(colors, cx));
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
            .on_action(cx.listener(|view, _: &ScrollUp, _, cx| view.scroll_by(-SCROLL_STEP, cx)))
            .on_action(cx.listener(|view, _: &ScrollDown, _, cx| view.scroll_by(SCROLL_STEP, cx)))
            .on_action(cx.listener(|view, _: &ScrollPageUp, _, cx| view.scroll_by(-view.page_height(), cx)))
            .on_action(cx.listener(|view, _: &ScrollPageDown, _, cx| view.scroll_by(view.page_height(), cx)))
            .size_full()
            .flex()
            .flex_col()
            .bg(colors.page)
            .text_color(colors.ink)
            .text_sm()
            .child(self.toolbar(colors, cx))
            .when_some(self.problem.clone(), |root, problem| root.child(div().p_3().child(problem)))
            .child(content)
    }
}

/// Collects in the background and hands every finished snapshot to the view.
fn start_collecting(cx: &mut Context<View>) -> Task<()> {
    cx.spawn(async move |view: WeakEntity<View>, cx| {
        let created = cx.background_spawn(async { Collector::new(ProcessScope::All) }).await;
        let mut collector = match created {
            Ok(collector) => collector,
            Err(error) => {
                let problem = format!("Measuring is not possible: {error}");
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
