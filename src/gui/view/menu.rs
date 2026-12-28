//! The menu behind the last button of the toolbar, with everything that is not needed often.

use gpui::{
    Context, Div, InteractiveElement, ParentElement, Role, Stateful, StatefulInteractiveElement, Styled, div,
    px,
};

use super::widgets::{BAR_HEIGHT, ROW_HEIGHT, interactive, key_label, popover};
use super::{Menu, View, on_click};
use crate::gui::keys::{Command, MenuEntry, save_entries, shortcut_label, update_entries, window_entries};
use crate::gui::theme::Colors;

impl View {
    pub fn menu(&self, colors: Colors, cx: &mut Context<Self>) -> Option<Div> {
        if self.menu == Menu::Closed {
            return None;
        }
        let close = cx.listener(|view, _, _, cx| {
            view.menu = Menu::Closed;
            cx.notify();
        });
        let row = |entry: MenuEntry| self.menu_row(entry, colors, cx);
        let line = || div().h(px(1.0)).my_1().bg(colors.border);
        let list = popover(colors)
            .occlude()
            .w(px(300.0))
            .p_1()
            .children(save_entries().map(row))
            .child(line())
            .children(window_entries().map(row))
            .child(line())
            .children(update_entries().map(row))
            .on_mouse_down_out(close);
        Some(div().absolute().top(BAR_HEIGHT).right_2().child(list))
    }

    fn menu_row(&self, entry: MenuEntry, colors: Colors, cx: &Context<Self>) -> Stateful<Div> {
        let MenuEntry { label, command, .. } = entry;
        let text = match command {
            Command::ChangeTheme => format!("{label} (now: {})", self.theme.key()),
            _ => label.to_owned(),
        };
        interactive(label, label, colors)
            .role(Role::MenuItem)
            .h(ROW_HEIGHT)
            .px_2()
            .justify_between()
            .hover(|style| style.bg(colors.hover))
            .child(text)
            .child(key_label(shortcut_label(command), colors))
            .on_click(on_click(command, cx))
    }
}
