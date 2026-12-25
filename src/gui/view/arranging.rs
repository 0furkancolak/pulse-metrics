//! Choosing which tiles there are, and where.

use gpui::{
    AppContext, Context, Div, FontWeight, InteractiveElement, IntoElement, ParentElement, Render,
    SharedString, Stateful, StatefulInteractiveElement, Styled, Window, div,
};

use super::widgets::{Tip, icon_button, popover, primary_button, secondary};
use super::{View, on_click};
use crate::gui::assets::Icon;
use crate::gui::board::Tile;
use crate::gui::fonts::interface_font;
use crate::gui::keys::Command;
use crate::gui::theme::Colors;

/// What follows the pointer while a tile is dragged.
struct DraggedTile {
    tile: Tile,
    /// It is drawn outside of the view, so it does not inherit the font.
    font: SharedString,
    colors: Colors,
}

impl Render for DraggedTile {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        popover(self.colors)
            .px_3()
            .py_2()
            .text_color(self.colors.text)
            .font_family(self.font.clone())
            .child(self.tile.title())
    }
}

impl View {
    pub fn hidden_tiles(&self, colors: Colors, cx: &mut Context<Self>) -> Div {
        let show = |tile: Tile| {
            let tip = Tip::new(format!("Show {}", tile.title()));
            let id = ("show", tile as usize);
            icon_button(id, Icon::Show, Some(tile.title()), tip, colors).on_click(cx.listener(
                move |view, _, _, cx| {
                    view.board.show(tile);
                    view.save_preferences(cx);
                },
            ))
        };
        let hidden: Vec<_> = self.board.hidden().iter().map(|tile| show(*tile)).collect();
        let explanation = if hidden.is_empty() {
            "Drag a panel to its place or use its arrows. A hidden panel waits here."
        } else {
            "Drag a panel to its place or use its arrows. Hidden:"
        };
        let done = primary_button("Done", Tip::new("Finish arranging").with_shortcut("L"), colors);
        let done = done.on_click(on_click(Command::ToggleArranging, cx));
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap_2()
            .px_3()
            .py_1()
            .border_b_1()
            .border_color(colors.border)
            .child(secondary(explanation, colors))
            .child(div().flex().flex_1().flex_wrap().children(hidden))
            .child(done)
    }

    pub fn movable(
        &self,
        frame: Stateful<Div>,
        tile: Tile,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let button = |id, icon, label, change: fn(&mut View, Tile)| {
            let tip = Tip::new(label);
            icon_button((id, tile as usize), icon, None, tip, colors).on_click(cx.listener(
                move |view, _, _, cx| {
                    change(view, tile);
                    view.save_preferences(cx);
                },
            ))
        };
        let controls = div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .child(div().font_weight(FontWeight::SEMIBOLD).child(tile.title()))
            .child(
                div()
                    .flex()
                    .child(button("earlier", Icon::Earlier, "Move earlier", |view, tile| {
                        view.board.move_earlier(tile)
                    }))
                    .child(button("hide", Icon::Hide, "Hide", |view, tile| view.board.hide(tile)))
                    .child(button("later", Icon::Later, "Move later", |view, tile| {
                        view.board.move_later(tile)
                    })),
            );
        frame
            .cursor_grab()
            .on_drag(tile, move |tile, _, _, cx| {
                let (tile, font) = (*tile, interface_font(cx));
                cx.new(|_| DraggedTile { tile, font, colors })
            })
            .drag_over::<Tile>(move |style, _, _, _| style.border_color(colors.accent))
            .on_drop(cx.listener(move |view, dragged: &Tile, _, cx| {
                view.board.move_to(*dragged, tile);
                view.save_preferences(cx);
            }))
            .child(controls)
    }
}
