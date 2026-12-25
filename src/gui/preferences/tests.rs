use super::*;
use crate::test_directory::TestDirectory;

#[test]
fn choices_survive_a_restart() {
    let directory = TestDirectory::new();
    let path = directory.path().join("new/window.conf");
    let mut preferences =
        Preferences { theme: ThemeChoice::Light, range: TimeRange::OneHour, ..Preferences::default() };
    preferences.board.hide(Tile::Battery);
    preferences.board.move_to(Tile::Processes, Tile::Cpu);
    preferences.save(&path).unwrap();
    assert_eq!(Preferences::load(&path), preferences);
}

#[test]
fn missing_or_damaged_files_give_the_default() {
    let directory = TestDirectory::new();
    assert_eq!(Preferences::load(&directory.path().join("missing")), Preferences::default());
    let damaged = directory.write("damaged", "tiles = moon cpu\ntheme = pink\nrange\n= =\n");
    assert_eq!(Preferences::load(&damaged), Preferences::default());
}
