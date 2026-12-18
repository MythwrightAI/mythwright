//! Whether a table whose rows a process declares it writes itself (`by_hand: false`) may be removed, by what was read
//! of that process (`trash::writer_holds`, card 1637): only where it is gone, over, or paused with nothing of it at
//! work. A read that failed holds the table, as one at work does.

use kernel::Error;

/// What was read of the writer: what it runs and whether it is alive, nothing where it is gone, or why not.
type Read<'a> = Result<Option<(&'a str, bool)>, Error>;

fn holds(read: Read<'_>, paused: bool) -> Option<String> {
    let read = read.map(|found| found.map(|(behaviour, live)| (behaviour.to_string(), live)));
    trash::writer_holds("builds", "in_1", &read, paused)
}

#[test]
fn a_writer_at_work_holds_its_table_and_one_gone_over_or_paused_at_rest_lets_it_go() {
    let cases: [(&str, Read<'_>, bool, bool); 6] = [
        ("gone", Ok(None), false, false),
        ("over", Ok(Some(("std/fill@6", false))), false, false),
        ("paused, nothing at work", Ok(Some(("std/fill@6", true))), true, false),
        ("running", Ok(Some(("std/fill@6", true))), false, true),
        ("unreadable", Err(Error::internal("the database is busy")), false, true),
        ("unreadable, and said paused", Err(Error::internal("the database is busy")), true, true),
    ];
    for (case, read, paused, held) in cases {
        assert_eq!(holds(read, paused).is_some(), held, "{case}");
    }
}

#[test]
fn a_writer_that_cannot_be_read_holds_its_table_saying_why_and_what_to_do() {
    let why = holds(Err(Error::internal("the database is busy")), false).unwrap();
    assert!(why.contains("could not be read (the database is busy)"), "{why}");
    assert!(why.contains("stop it first"), "{why}");
}
