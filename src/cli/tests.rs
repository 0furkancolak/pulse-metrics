use super::*;

fn parse_words(line: &str) -> Result<Command, UsageError> {
    parse(line.split_whitespace().map(String::from))
}

#[test]
fn serve_defaults_to_loopback() {
    let Ok(Command::Serve(options)) = parse_words("serve") else { panic!("serve was not parsed") };
    assert!(options.listen.ip().is_loopback());
    assert_eq!(options.interval, DEFAULT_INTERVAL);
}

#[test]
fn serve_accepts_options() {
    let expected = ServeOptions {
        listen: "[::1]:0".parse().unwrap(),
        interval: Duration::from_secs(MAX_INTERVAL_SECONDS),
    };
    assert_eq!(parse_words("serve --interval 3600 --listen [::1]:0"), Ok(Command::Serve(expected)));
}

#[test]
fn simple_commands_are_recognised() {
    assert_eq!(parse_words("once"), Ok(Command::Once(OnceOptions::default())));
    assert_eq!(parse_words("gui"), Ok(Command::Gui));
    assert_eq!(parse_words("--help"), Ok(Command::Help));
    for command in ["serve", "once", "gui"] {
        assert_eq!(parse_words(&format!("{command} -h")), Ok(Command::Help));
    }
    assert_eq!(parse_words("-V"), Ok(Command::Version));
}

#[test]
fn intervals_outside_the_range_are_rejected() {
    for value in ["0", "3601", "-1", "1.5", "5s", "99999999999999999999999"] {
        assert_eq!(
            parse_words(&format!("serve --interval {value}")),
            Err(UsageError::InvalidInterval(value.into()))
        );
    }
}

#[test]
fn listen_addresses_must_have_ip_and_port() {
    for value in ["9185", "127.0.0.1", "127.0.0.1:70000", "localhost:9185"] {
        assert_eq!(
            parse_words(&format!("serve --listen {value}")),
            Err(UsageError::InvalidListen(value.into()))
        );
    }
}

#[test]
fn incomplete_or_unknown_arguments_are_rejected() {
    assert_eq!(parse_words(""), Err(UsageError::MissingCommand));
    assert_eq!(parse_words("serve --listen"), Err(UsageError::MissingValue("--listen")));
    assert_eq!(parse_words("serve --interval"), Err(UsageError::MissingValue("--interval")));
    for (line, unknown) in
        [("watch", "watch"), ("once twice", "twice"), ("gui now", "now"), ("serve --port", "--port")]
    {
        assert_eq!(parse_words(line), Err(UsageError::UnknownArgument(unknown.into())));
    }
}

#[test]
fn once_accepts_options() {
    let expected = OnceOptions { format: OutputFormat::Json, top_processes: Some(5), repeat: Repeat::Never };
    assert_eq!(parse_words("once --json --top 5"), Ok(Command::Once(expected)));
}

#[test]
fn process_counts_outside_the_range_are_rejected() {
    assert_eq!(parse_words("once --top"), Err(UsageError::MissingValue("--top")));
    for value in ["0", "101", "-1", "many"] {
        assert_eq!(parse_words(&format!("once --top {value}")), Err(UsageError::InvalidTop(value.into())));
    }
}

#[test]
fn watching_repeats_at_an_interval() {
    let repeat = |line| match parse_words(line) {
        Ok(Command::Once(options)) => options.repeat,
        other => panic!("{other:?}"),
    };
    assert_eq!(repeat("once --watch"), Repeat::Every(DEFAULT_WATCH_INTERVAL));
    assert_eq!(repeat("once --interval 7 --watch"), Repeat::Every(Duration::from_secs(7)));
    assert_eq!(parse_words("once --interval 7"), Err(UsageError::IntervalWithoutWatch));
    assert_eq!(parse_words("once --watch --interval 0"), Err(UsageError::InvalidInterval("0".into())));
}
