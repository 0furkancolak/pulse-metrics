use std::collections::HashSet;

use super::*;

fn command(keys: &'static str, mode: InputMode) -> Option<Command> {
    command_for(&Keystroke::parse(keys).unwrap(), mode)
}

#[test]
fn letters_are_text_while_searching() {
    for letter in ["c", "1", "space", "/", "left"] {
        assert!(command(letter, InputMode::Browse).is_some(), "{letter}");
        assert_eq!(command(letter, InputMode::Search), None, "{letter}");
    }
    assert_eq!(command("escape", InputMode::Search), Some(Command::GoBack));
}

#[test]
fn keys_with_the_main_modifier_are_left_to_the_shortcuts() {
    assert_eq!(command("cmd-c", InputMode::Browse), None);
    assert_eq!(command("ctrl-c", InputMode::Browse), None);
    assert_eq!(command("shift-left", InputMode::Browse), Some(Command::MoveCursor(Step::Back)));
}

#[test]
fn every_shortcut_stands_for_one_command() {
    let keys: Vec<&str> = shortcuts().map(|(keys, _)| keys).chain(QUIT_KEYS).collect();
    assert_eq!(keys.iter().collect::<HashSet<_>>().len(), keys.len());
}

#[test]
fn shortcuts_are_written_as_the_system_does() {
    let (plain, shifted) =
        if cfg!(target_os = "macos") { ("⌘S", "⇧⌘S") } else { ("Ctrl+S", "Ctrl+Shift+S") };
    assert_eq!(shortcut_label(Command::Save(Format::Csv)), plain);
    assert_eq!(shortcut_label(Command::Save(Format::Json)), shifted);
}

#[test]
fn keys_that_do_something_are_not_text() {
    let key = |character: &str| Keystroke { key_char: Some(character.into()), ..Keystroke::default() };
    assert_eq!(typed_text(&key("ü")), Some("ü"));
    assert_eq!(typed_text(&key("\t")), None);
    assert_eq!(typed_text(&Keystroke::default()), None);
}

#[test]
fn commands_without_a_shortcut_show_none() {
    assert_eq!(shortcut_label(Command::LookForUpdate), "");
}
