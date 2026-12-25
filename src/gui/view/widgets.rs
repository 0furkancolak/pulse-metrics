use gpui::{
    AnyView, App, AppContext, Context, Div, ElementId, FontWeight, Hsla, InteractiveElement, IntoElement,
    ParentElement, Pixels, Render, Role, SharedString, Stateful, StatefulInteractiveElement, Styled, Svg,
    Window, div, prelude::FluentBuilder, px, relative, svg,
};

use crate::gui::assets::Icon;
use crate::gui::fonts::interface_font;
use crate::gui::gauge::Gauge;
use crate::gui::level::Level;
use crate::gui::theme::Colors;

pub const SECTION_TEXT: Pixels = px(16.0);
pub const BODY_TEXT: Pixels = px(13.0);
pub const SECONDARY_TEXT: Pixels = px(12.0);
pub const CONTROL_HEIGHT: Pixels = px(32.0);
const CONTROL_RADIUS: Pixels = px(10.0);
const UNIT_LIFT: f32 = 0.09;
const HOVER_OPACITY: f32 = 0.08;
const PRESS_OPACITY: f32 = 0.16;
const TRACK_OPACITY: f32 = 0.16;

pub fn icon(icon: Icon, color: Hsla) -> Svg {
    svg().path(icon.path()).size(px(16.0)).flex_none().text_color(color)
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

/// How large the most important number of a tile is.
#[derive(Clone, Copy)]
pub enum ValueSize {
    Hero,
    Large,
    Medium,
}

impl ValueSize {
    fn pixels(self) -> (Pixels, Pixels) {
        match self {
            Self::Hero => (px(64.0), px(64.0)),
            Self::Large => (px(48.0), px(48.0)),
            Self::Medium => (px(28.0), px(32.0)),
        }
    }
}

/// A number with a small unit. The text is split at its only space, or before a percent sign.
pub fn value(text: &str, value_size: ValueSize, colors: Colors) -> Div {
    let (number, unit) = match text.strip_suffix('%') {
        Some(number) => (number, "%"),
        None => text.split_once(' ').unwrap_or((text, "")),
    };
    let (text_size, line_height) = value_size.pixels();
    div()
        .flex()
        .flex_none()
        .items_end()
        .gap_1()
        .child(
            div()
                .text_size(text_size)
                .line_height(line_height)
                .font_weight(FontWeight::SEMIBOLD)
                .child(number.to_owned()),
        )
        // Lifts the unit onto the baseline of the number.
        .child(
            div()
                .mb(text_size * UNIT_LIFT)
                .text_size(px(14.0))
                .text_color(colors.muted)
                .child(unit.to_owned()),
        )
}

/// A ring with whatever belongs into its middle.
pub fn ring(ratio: f64, colors: Colors, middle: impl IntoElement) -> Div {
    let level = Level::of_used_ratio(ratio);
    let gauge = Gauge { ratio, lit: level_color(level, colors), unlit: colors.ink.opacity(0.10) };
    div()
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .child(div().absolute().inset_0().child(gauge.into_element()))
        .child(middle)
}

/// Buttons of which exactly one is chosen.
pub fn button_group(buttons: impl IntoIterator<Item = Stateful<Div>>, colors: Colors) -> Div {
    div()
        .flex()
        .flex_none()
        .p(px(2.0))
        .h(CONTROL_HEIGHT)
        .rounded(CONTROL_RADIUS)
        .bg(colors.raised)
        .children(buttons)
}

pub fn group_button(
    label: &'static str,
    shortcut: &'static str,
    chosen: bool,
    colors: Colors,
) -> Stateful<Div> {
    interactive(label, label, colors)
        .aria_selected(chosen)
        .px_3()
        .rounded(px(8.0))
        .map(|button| {
            if chosen {
                button.bg(colors.accent).text_color(colors.on_accent).font_weight(FontWeight::SEMIBOLD)
            } else {
                button
                    .text_color(colors.muted)
                    .hover(|style| style.text_color(colors.ink))
                    .active(|style| style.bg(colors.ink.opacity(PRESS_OPACITY)))
            }
        })
        .child(label)
        .tooltip(tooltip(label, Some(shortcut), colors))
}

pub fn icon_button(
    button_icon: Icon,
    label: &'static str,
    shortcut: Option<&'static str>,
    colors: Colors,
) -> Stateful<Div> {
    icon_button_with_id(label, button_icon, label, shortcut, colors)
}

/// For buttons that appear more than once.
pub fn icon_button_with_id(
    id: impl Into<ElementId>,
    button_icon: Icon,
    label: &'static str,
    shortcut: Option<&'static str>,
    colors: Colors,
) -> Stateful<Div> {
    interactive(id, label, colors)
        .size(CONTROL_HEIGHT)
        .flex_none()
        .rounded(CONTROL_RADIUS)
        .hover(|style| style.bg(colors.ink.opacity(HOVER_OPACITY)))
        .active(|style| style.bg(colors.ink.opacity(PRESS_OPACITY)))
        .child(icon(button_icon, colors.ink))
        .tooltip(tooltip(label, shortcut, colors))
}

pub fn text_button(
    label: &'static str,
    explanation: &'static str,
    shortcut: Option<&'static str>,
    colors: Colors,
) -> Stateful<Div> {
    interactive(label, explanation, colors)
        .h(px(28.0))
        .flex_none()
        .px_3()
        .rounded(px(8.0))
        .bg(colors.raised)
        .hover(|style| style.bg(colors.ink.opacity(HOVER_OPACITY)))
        .active(|style| style.bg(colors.ink.opacity(PRESS_OPACITY)))
        .child(label)
        .tooltip(tooltip(explanation, shortcut, colors))
}

pub fn primary_button(
    button_icon: Icon,
    label: &'static str,
    shortcut: &'static str,
    colors: Colors,
) -> Stateful<Div> {
    interactive(label, label, colors)
        .h(CONTROL_HEIGHT)
        .flex_none()
        .gap_2()
        .px_4()
        .rounded(CONTROL_RADIUS)
        .bg(colors.accent)
        .text_color(colors.on_accent)
        .font_weight(FontWeight::SEMIBOLD)
        .hover(|style| style.opacity(0.9))
        .active(|style| style.opacity(0.8))
        .child(icon(button_icon, colors.on_accent))
        .child(label)
        .tooltip(tooltip(label, Some(shortcut), colors))
}

/// A small pill, for example one device out of several.
pub fn chip(
    id: impl Into<ElementId>,
    text: impl Into<SharedString>,
    chosen: bool,
    colors: Colors,
) -> Stateful<Div> {
    let text = text.into();
    let (ground, ink) =
        if chosen { (colors.accent, colors.on_accent) } else { (colors.raised, colors.muted) };
    interactive(id, text.clone(), colors)
        .aria_selected(chosen)
        .min_w_0()
        .max_w(px(160.0))
        .h(px(24.0))
        .px_2()
        .rounded_full()
        .bg(ground)
        .text_size(SECONDARY_TEXT)
        .text_color(ink)
        .hover(|style| style.opacity(0.85))
        .child(div().min_w_0().truncate().child(text))
}

/// What all buttons share. The border is always there, so that focus does not move anything.
pub fn interactive(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    colors: Colors,
) -> Stateful<Div> {
    div()
        .id(id)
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
            .rounded(px(8.0))
            .border_1()
            .border_color(self.colors.border)
            .bg(self.colors.raised)
            .font_family(self.font.clone())
            .text_size(SECONDARY_TEXT)
            .text_color(self.colors.ink)
            .child(self.text.clone())
            .children(self.shortcut.map(|key| {
                div().px_1().rounded(px(4.0)).bg(self.colors.page).text_color(self.colors.muted).child(key)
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

pub fn meter(ratio: f64, height: Pixels, colors: Colors) -> Div {
    let color = level_color(Level::of_used_ratio(ratio), colors);
    let track = div().w_full().flex_none().rounded_full().bg(color.opacity(TRACK_OPACITY));
    track.child(bar(ratio, color, height / 2.0).h(height))
}

/// As wide as its share of the element around it.
pub fn bar(ratio: f64, color: Hsla, radius: Pixels) -> Div {
    div().w(relative(ratio.clamp(0.0, 1.0) as f32)).rounded(radius).bg(color)
}

pub fn level_color(level: Level, colors: Colors) -> Hsla {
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
