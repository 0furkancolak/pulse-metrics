//! Buttons, tooltips and other parts that look the same everywhere in the window.

use gpui::{
    AnyView, App, AppContext, Context, Div, ElementId, FontWeight, Hsla, InteractiveElement, IntoElement,
    ParentElement, Pixels, Render, Role, SharedString, Stateful, StatefulInteractiveElement, Styled, Svg,
    Window, div, prelude::FluentBuilder, px, relative, svg,
};

use crate::gui::assets::Icon;
use crate::gui::fonts::interface_font;
use crate::gui::level::Level;
use crate::gui::theme::Colors;

pub const TITLE_TEXT: Pixels = px(15.0);
pub const BODY_TEXT: Pixels = px(13.0);
pub const SMALL_TEXT: Pixels = px(12.0);
/// Bars with buttons.
pub const BAR_HEIGHT: Pixels = px(40.0);
/// Buttons, rows of tables and menus, and bars with text only.
pub const ROW_HEIGHT: Pixels = px(28.0);
const RADIUS: Pixels = px(4.0);
const METER_HEIGHT: Pixels = px(4.0);

pub fn icon(icon: Icon, color: Hsla) -> Svg {
    svg().path(icon.path()).size(px(16.0)).flex_none().text_color(color)
}

pub fn small_icon(kind: Icon, color: Hsla) -> Svg {
    icon(kind, color).size(px(12.0))
}

pub fn secondary(text: impl Into<SharedString>, colors: Colors) -> Div {
    div()
        .min_w_0()
        .truncate()
        .text_size(SMALL_TEXT)
        .line_height(px(16.0))
        .text_color(colors.muted)
        .child(text.into())
}

/// The most important number or name of an area.
pub fn title(text: impl Into<SharedString>) -> Div {
    div().text_size(TITLE_TEXT).font_weight(FontWeight::SEMIBOLD).truncate().child(text.into())
}

/// Shows which line of a chart stands for something.
pub fn swatch(color: Hsla) -> Div {
    div().size(px(8.0)).flex_none().bg(color)
}

/// What a tooltip says, and the keys that do the same as a click.
#[derive(Clone)]
pub struct Tip {
    text: SharedString,
    shortcut: Option<SharedString>,
}

impl Tip {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self { text: text.into(), shortcut: None }
    }

    pub fn with_shortcut(self, shortcut: impl Into<SharedString>) -> Self {
        Self { shortcut: Some(shortcut.into()), ..self }
    }

    pub fn show(self, colors: Colors) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
        move |_, cx| {
            // A tooltip is drawn outside of the view, so it does not inherit the font.
            let font = interface_font(cx);
            cx.new(|_| TipView { tip: self.clone(), font, colors }).into()
        }
    }
}

struct TipView {
    tip: Tip,
    font: SharedString,
    colors: Colors,
}

impl Render for TipView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        popover(self.colors)
            .max_w(px(420.0))
            .flex()
            .items_center()
            .gap_2()
            .px_2()
            .py_1()
            .font_family(self.font.clone())
            .text_size(SMALL_TEXT)
            .text_color(self.colors.text)
            .child(div().min_w_0().child(self.tip.text.clone()))
            .children(self.tip.shortcut.clone().map(|keys| key_label(keys, self.colors)))
    }
}

/// The frame of tooltips and menus, the only parts that float.
pub fn popover(colors: Colors) -> Div {
    div().rounded(RADIUS).border_1().border_color(colors.border).bg(colors.panel).shadow_md()
}

/// The keys of a command.
pub fn key_label(keys: impl Into<SharedString>, colors: Colors) -> Div {
    div().flex_none().text_size(SMALL_TEXT).text_color(colors.muted).child(keys.into())
}

/// A quiet button with an icon. The label can be left out where space is short.
pub fn icon_button(
    id: impl Into<ElementId>,
    button_icon: Icon,
    label: Option<&'static str>,
    tip: Tip,
    colors: Colors,
) -> Stateful<Div> {
    let name = label.map_or_else(|| tip.text.clone(), SharedString::from);
    interactive(id, name, colors)
        .h(ROW_HEIGHT)
        .min_w(ROW_HEIGHT)
        .flex_none()
        .gap_2()
        .when(label.is_some(), |button| button.px_2())
        .hover(|style| style.bg(colors.hover))
        .child(icon(button_icon, colors.text))
        .children(label)
        .tooltip(tip.show(colors))
}

/// The main action of an empty view.
pub fn primary_button(label: &'static str, tip: Tip, colors: Colors) -> Stateful<Div> {
    interactive(label, label, colors)
        .h(ROW_HEIGHT)
        .flex_none()
        .px_3()
        .bg(colors.accent)
        .text_color(colors.on_accent)
        .font_weight(FontWeight::SEMIBOLD)
        .hover(|style| style.opacity(0.9))
        // A frame in the color of the button itself would not be visible.
        .focus_visible(|style| style.border_color(colors.text))
        .child(label)
        .tooltip(tip.show(colors))
}

#[derive(Clone, Copy, PartialEq)]
pub enum Choice {
    Chosen,
    Other,
}

impl Choice {
    pub fn when(is_chosen: bool) -> Self {
        if is_chosen { Self::Chosen } else { Self::Other }
    }
}

/// One of several choices beside each other.
pub fn choice(
    id: impl Into<ElementId>,
    text: impl Into<SharedString>,
    choice: Choice,
    colors: Colors,
) -> Stateful<Div> {
    let text = text.into();
    let button = interactive(id, text.clone(), colors)
        .aria_selected(choice == Choice::Chosen)
        .min_w_0()
        .max_w(px(200.0))
        .h(px(24.0))
        .px_2()
        .child(div().min_w_0().truncate().child(text));
    match choice {
        Choice::Chosen => button.bg(colors.hover).font_weight(FontWeight::SEMIBOLD),
        Choice::Other => button.text_color(colors.muted).hover(|style| style.bg(colors.hover)),
    }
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
        .rounded(RADIUS)
        .border_1()
        .border_color(gpui::transparent_black())
        .cursor_pointer()
        .focus_visible(|style| style.border_color(colors.accent))
}

/// A thin bar as long as a share of its track.
pub fn meter(ratio: f64, color: Hsla, colors: Colors) -> Div {
    let filled = div().h_full().w(relative(ratio.clamp(0.0, 1.0) as f32)).bg(color);
    div().h(METER_HEIGHT).flex_none().bg(colors.border).child(filled)
}

/// For meters of something that can run out.
pub fn level_color(level: Level, colors: Colors) -> Hsla {
    match level {
        Level::Normal => colors.accent,
        Level::Warning => colors.warning,
        Level::Critical => colors.error,
    }
}

/// Says in words what the color of a meter means. Nothing while all is well.
pub fn level_warning(level: Level, colors: Colors) -> Option<Stateful<Div>> {
    let text = match level {
        Level::Normal => return None,
        Level::Warning => "Filling up",
        Level::Critical => "Almost full",
    };
    let sign = div().id("level").flex_none().child(small_icon(Icon::Warning, level_color(level, colors)));
    Some(sign.aria_label(text).tooltip(Tip::new(text).show(colors)))
}
