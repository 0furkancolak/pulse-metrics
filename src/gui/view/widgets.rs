use gpui::{
    AnyView, App, AppContext, Context, Div, FontWeight, Hsla, InteractiveElement, IntoElement, ParentElement,
    Pixels, Render, Role, SharedString, Stateful, StatefulInteractiveElement, Styled, Svg, Window, div,
    prelude::FluentBuilder, px, relative, svg,
};

use crate::gui::assets::Icon;
use crate::gui::fonts::interface_font;
use crate::gui::level::Level;
use crate::gui::theme::Colors;

pub const APP_TITLE_TEXT: Pixels = px(20.0);
pub const SECTION_TEXT: Pixels = px(14.0);
pub const BODY_TEXT: Pixels = px(13.0);
pub const SECONDARY_TEXT: Pixels = px(12.0);
const VALUE_TEXT: Pixels = px(24.0);
const CONTROL_HEIGHT: Pixels = px(32.0);
const METER_HEIGHT: Pixels = px(6.0);
const HOVER_OPACITY: f32 = 0.08;
const PRESS_OPACITY: f32 = 0.16;
const TRACK_OPACITY: f32 = 0.18;

pub fn icon(icon: Icon, color: Hsla) -> Svg {
    svg().path(icon.path()).size(px(16.0)).flex_none().text_color(color)
}

/// A titled box. `note` is written at the right end of the title.
pub fn card(title_icon: Icon, title: &'static str, note: impl IntoElement, colors: Colors) -> Div {
    div()
        .flex()
        .flex_col()
        .min_w_0()
        .gap_2()
        .p_4()
        .rounded(px(10.0))
        .border_1()
        .border_color(colors.border)
        .bg(colors.surface)
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .min_h(px(20.0))
                .child(icon(title_icon, colors.muted))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_size(SECTION_TEXT)
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(title),
                )
                .child(note),
        )
}

pub fn secondary(text: impl Into<SharedString>, colors: Colors) -> Div {
    div()
        .min_w_0()
        .truncate()
        .text_size(SECONDARY_TEXT)
        .line_height(px(16.0))
        .text_color(colors.muted)
        .child(text.into())
}

pub fn large_value(text: impl Into<SharedString>) -> Div {
    div()
        .min_w_0()
        .truncate()
        .text_size(VALUE_TEXT)
        .line_height(px(32.0))
        .font_weight(FontWeight::SEMIBOLD)
        .child(text.into())
}

/// Buttons of which exactly one is chosen.
pub fn button_group(buttons: impl IntoIterator<Item = Stateful<Div>>, colors: Colors) -> Div {
    div()
        .flex()
        .flex_none()
        .gap(px(2.0))
        .p(px(2.0))
        .h(CONTROL_HEIGHT)
        .rounded(px(6.0))
        .border_1()
        .border_color(colors.border)
        .bg(colors.page)
        .children(buttons)
}

pub fn group_button(
    label: &'static str,
    shortcut: &'static str,
    chosen: bool,
    colors: Colors,
) -> Stateful<Div> {
    interactive(label, colors)
        .aria_selected(chosen)
        .px_3()
        .rounded(px(4.0))
        .map(|button| {
            if chosen {
                button.bg(colors.accent).text_color(colors.on_accent).font_weight(FontWeight::MEDIUM)
            } else {
                button
                    .text_color(colors.muted)
                    .hover(|style| style.bg(colors.ink.opacity(HOVER_OPACITY)).text_color(colors.ink))
                    .active(|style| style.bg(colors.ink.opacity(PRESS_OPACITY)))
            }
        })
        .child(label)
        .tooltip(tooltip(label, Some(shortcut), colors))
}

pub fn icon_button(
    button_icon: Icon,
    label: &'static str,
    shortcut: &'static str,
    colors: Colors,
) -> Stateful<Div> {
    interactive(label, colors)
        .size(CONTROL_HEIGHT)
        .flex_none()
        .rounded(px(6.0))
        .border_color(colors.border)
        .bg(colors.surface)
        .hover(|style| style.bg(colors.ink.opacity(HOVER_OPACITY)))
        .active(|style| style.bg(colors.ink.opacity(PRESS_OPACITY)))
        .child(icon(button_icon, colors.ink))
        .tooltip(tooltip(label, Some(shortcut), colors))
}

pub fn primary_button(
    button_icon: Icon,
    label: &'static str,
    shortcut: &'static str,
    colors: Colors,
) -> Stateful<Div> {
    interactive(label, colors)
        .h(CONTROL_HEIGHT)
        .gap_2()
        .px_4()
        .rounded(px(6.0))
        .bg(colors.accent)
        .text_color(colors.on_accent)
        .font_weight(FontWeight::MEDIUM)
        .hover(|style| style.opacity(0.9))
        .active(|style| style.opacity(0.8))
        .child(icon(button_icon, colors.on_accent))
        .child(label)
        .tooltip(tooltip(label, Some(shortcut), colors))
}

/// What all buttons share. The border is always there, so that focus does not move anything.
fn interactive(label: &'static str, colors: Colors) -> Stateful<Div> {
    div()
        .id(label)
        .role(Role::Button)
        .aria_label(label)
        .tab_index(0)
        .flex()
        .items_center()
        .justify_center()
        .border_1()
        .border_color(gpui::transparent_black())
        .cursor_pointer()
        .focus_visible(|style| style.border_color(colors.ink))
}

struct Tooltip {
    text: SharedString,
    shortcut: Option<&'static str>,
    font: SharedString,
    colors: Colors,
}

impl Render for Tooltip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap_2()
            .px_2()
            .py_1()
            .rounded(px(6.0))
            .border_1()
            .border_color(self.colors.border)
            .bg(self.colors.surface)
            .font_family(self.font.clone())
            .text_size(SECONDARY_TEXT)
            .text_color(self.colors.ink)
            .child(self.text.clone())
            .children(self.shortcut.map(|key| {
                div()
                    .px_1()
                    .rounded(px(4.0))
                    .border_1()
                    .border_color(self.colors.border)
                    .bg(self.colors.page)
                    .text_color(self.colors.muted)
                    .child(key)
            }))
    }
}

pub fn tooltip(
    text: impl Into<SharedString>,
    shortcut: Option<&'static str>,
    colors: Colors,
) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let text = text.into();
    move |_, cx| {
        // A tooltip is drawn outside of the view, so it does not inherit the font.
        let font = interface_font(cx);
        cx.new(|_| Tooltip { text: text.clone(), shortcut, font, colors }).into()
    }
}

pub fn meter(ratio: f64, colors: Colors) -> Div {
    let color = level_color(Level::of_used_ratio(ratio), colors);
    let filled = relative(ratio.clamp(0.0, 1.0) as f32);
    div()
        .w_full()
        .h(METER_HEIGHT)
        .rounded_full()
        .bg(color.opacity(TRACK_OPACITY))
        .child(div().h_full().w(filled).rounded_full().bg(color))
}

fn level_color(level: Level, colors: Colors) -> Hsla {
    match level {
        Level::Normal => colors.accent,
        Level::Warning => colors.warning,
        Level::Critical => colors.critical,
    }
}

/// Says in words and with an icon what the color of a meter means. Empty while all is well.
pub fn level_badge(level: Level, colors: Colors) -> Div {
    let (badge_icon, text) = match level {
        Level::Normal => return div(),
        Level::Warning => (Icon::Warning, "Filling up"),
        Level::Critical => (Icon::Critical, "Almost full"),
    };
    let color = level_color(level, colors);
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap_1()
        .px_2()
        .rounded_full()
        .bg(color.opacity(TRACK_OPACITY))
        .text_size(SECONDARY_TEXT)
        .child(icon(badge_icon, color).size(px(12.0)))
        .child(text)
}
