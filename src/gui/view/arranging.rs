//! Choosing which tiles there are, and where.

use gpui::{
    AppContext, Context, Div, InteractiveElement, IntoElement, ParentElement, Render, SharedString, Stateful,
    StatefulInteractiveElement, Styled, Window, div, px,
};

use super::View;
use super::tiles::TILE_RADIUS;
use super::widgets::{SECTION_TEXT, chip, icon_button_with_id, secondary};
use crate::gui::assets::Icon;
use crate::gui::board::Tile;
use crate::gui::fonts::interface_font;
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
        div()
            .px_4()
            .py_2()
            .rounded(px(12.0))
            .bg(self.colors.accent)
            .text_color(self.colors.on_accent)
            .font_family(self.font.clone())
            .child(self.tile.title())
    }
}

impl View {
    pub fn hidden_tiles(&self, colors: Colors, cx: &mut Context<Self>) -> Div {
        let show = |tile: Tile| {
            chip(("show", tile as usize), format!("+ {}", tile.title()), true, colors).on_click(cx.listener(
                move |view, _, _, cx| {
                    view.board.show(tile);
                    view.save_preferences(cx);
                },
            ))
        };
        let hidden = self.board.hidden().iter().map(|tile| show(*tile));
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .child(secondary("Drag tiles or use their arrows. Hidden ones wait here.", colors))
            .children(hidden)
    }

    pub fn movable(
        &self,
        frame: Stateful<Div>,
        tile: Tile,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let button = |id, icon, label, change: fn(&mut View, Tile)| {
            icon_button_with_id((id, tile as usize), icon, label, None, colors).on_click(cx.listener(
                move |view, _, _, cx| {
                    change(view, tile);
                    view.save_preferences(cx);
                },
            ))
        };
        let controls = div()
            .absolute()
            .inset_0()
            .rounded(TILE_RADIUS)
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_1()
            .bg(colors.surface.opacity(0.94))
            .child(div().text_size(SECTION_TEXT).child(tile.title()))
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
            .border_color(colors.border)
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
