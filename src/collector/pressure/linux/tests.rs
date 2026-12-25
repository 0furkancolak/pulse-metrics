use super::*;

fn report(some: f64, full: f64) -> String {
    format!(
        "some avg10={some:.2} avg60=99.00 avg300=99.00 total=5\n\
         full avg10={full:.2} avg60=99.00 avg300=99.00 total=5\n"
    )
}

#[test]
fn waiting_programs_raise_the_pressure() {
    assert_eq!(parse(&report(0.0, 0.0)), Some(MemoryPressure::Normal));
    assert_eq!(parse(&report(10.0, 2.0)), Some(MemoryPressure::Warning));
    assert_eq!(parse(&report(60.0, 10.0)), Some(MemoryPressure::Critical));
}

#[test]
fn an_unreadable_report_says_nothing() {
    assert_eq!(parse(""), None);
    assert_eq!(parse("some avg10=x\nfull avg10=1.0"), None);
}
