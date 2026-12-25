use super::*;
use crate::snapshot::fixture::sample_snapshot;

fn names(list: &ProcessList) -> Vec<String> {
    let processes = sample_snapshot().processes.unwrap();
    list.select(&processes).into_iter().map(|process| process.name).collect()
}

#[test]
fn choosing_a_column_twice_turns_the_order_around() {
    let mut list = ProcessList::default();
    assert_eq!(names(&list), ["busy", "large", "small"]);
    list.order_by(Column::Memory);
    assert_eq!(names(&list), ["large", "busy", "small"]);
    list.order_by(Column::Memory);
    assert_eq!(names(&list), ["small", "busy", "large"]);
    list.order_by(Column::Name);
    assert_eq!(names(&list), ["busy", "large", "small"]);
    assert_eq!(list.direction_of(Column::Name), Some(Direction::Ascending));
    assert_eq!(list.direction_of(Column::Cpu), None);
}

#[test]
fn equal_rows_stay_in_pid_order() {
    let mut list = ProcessList::default();
    list.order_by(Column::Running);
    assert_eq!(names(&list), ["small", "busy", "large"]);
    list.order_by(Column::Running);
    assert_eq!(names(&list), ["small", "busy", "large"]);
}

#[test]
fn a_search_matches_names_and_whole_pids() {
    let mut list = ProcessList::default();
    list.type_text("LAR\n");
    assert_eq!(list.query(), "LAR");
    assert_eq!(names(&list), ["large"]);
    list.clear_query();
    list.type_text("200");
    assert!(names(&list).is_empty());
    list.erase_last();
    assert_eq!(names(&list), ["busy"]);
}

#[test]
fn a_search_has_a_limited_length() {
    let mut list = ProcessList::default();
    list.type_text(&"ü".repeat(MAX_QUERY_CHARACTERS * 2));
    assert_eq!(list.query().chars().count(), MAX_QUERY_CHARACTERS);
}
