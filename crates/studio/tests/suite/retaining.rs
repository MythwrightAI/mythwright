//! A retention pipeline's contract (`typed::contract::retained`, card 887): a table kept to the rows of its last
//! days, read with what it leaves out said by default, written back in one order, and refused in sentences where it
//! is wrong or says what a pipeline that fills says. Plain values, with no database.

use typed::contract::{Retain, read, render};
use typed::when::{When, of_retain};

const SAMPLES: &str = r#"
name = "Build samples, last 30 days"

[retain]
table = "build-samples"
days = 30
field = "date"
when = "at 03:00 Europe/Zagreb"
"#;

#[test]
fn a_retention_is_read_as_the_table_it_keeps_with_its_rows_going_to_the_trash_unless_it_says() {
    let contract = read(SAMPLES).unwrap();
    let retain = contract.retain.clone().unwrap();
    assert_eq!(
        retain,
        Retain {
            table: "build-samples".into(),
            days: 30,
            field: "date".into(),
            when: "at 03:00 Europe/Zagreb".into(),
            deletes: "trash".into(),
        }
    );
    assert_eq!(contract.fills, "build-samples", "the table it is of, as a filling contract's is");
    assert!(!retain.forever());
    assert_eq!(read(&render(&contract)).unwrap(), contract, "written back, it reads the same");
    assert!(render(&contract).contains("deletes = \"trash\""), "{}", render(&contract));
}

#[test]
fn a_row_is_past_its_days_by_its_date_before_the_day_so_many_days_ago_or_by_when_it_was_made() {
    let retain = read(SAMPLES).unwrap().retain.unwrap();
    // 2026-01-31T12:00Z: thirty days before is the first of the month, whose rows stay.
    let now = 1_769_860_800_000;
    assert_eq!(retain.dated_before(now), "2026-01-01");
    assert_eq!(retain.made_before(now), now - 30 * 86_400_000);
    let forever = read(&SAMPLES.replace("days = 30", "days = 30\ndeletes = \"forever\"")).unwrap();
    assert!(forever.retain.unwrap().forever(), "let go for good, as it says");
    let made = read(&SAMPLES.replace("field = \"date\"\n", "")).unwrap();
    assert_eq!(made.retain.unwrap().field, "", "aged by when each row was made where it names no field");
}

#[test]
fn a_retention_keeps_its_table_on_a_timer_or_at_a_time_of_day_and_at_nothing_else() {
    assert_eq!(of_retain("every 6h"), Ok(When::Every(6 * 3_600_000)));
    assert_eq!(of_retain("at 03:00 UTC"), Ok(When::At("03:00 UTC".into())));
    for (said, why) in [
        ("", "`[retain] when` says when a round keeps the table"),
        ("every 30s", "more often than once a minute"),
        ("watch", "neither `every 6h`"),
        ("at 25:00 UTC", "`[retain] when = \"at 25:00 UTC\"`"),
    ] {
        let wrong = of_retain(said).unwrap_err();
        assert!(wrong.contains(why), "{said}: {wrong}");
    }
}

#[test]
fn a_retention_that_is_wrong_or_says_what_a_filling_pipeline_says_is_refused_a_sentence_each() {
    for (text, why) in [
        (
            SAMPLES.replace("days = 30", "days = 0"),
            "`[retain] days` is how many days of rows the table keeps, from 1 to 3650",
        ),
        (SAMPLES.replace("days = 30\n", ""), "`[retain]` says `days`"),
        (
            SAMPLES.replace("table = \"build-samples\"", "table = \"\""),
            "`[retain] table` is the table it keeps",
        ),
        (
            SAMPLES.replace("field = \"date\"", "field = \"Date of it\""),
            "`[retain] field` is `Date of it`, which is no name of a field",
        ),
        (SAMPLES.replace("at 03:00 Europe/Zagreb", "each"), "`[retain] when` is `each`"),
        (format!("{SAMPLES}deletes = \"keep\"\n"), "`[retain] deletes` is `trash`"),
        (format!("{SAMPLES}how = \"long\"\n"), "`[retain] how` is no part of a retention"),
        (format!("fills = \"build-samples\"\n{SAMPLES}"), "`fills` is the table a pipeline fills"),
        (
            format!("{SAMPLES}\n[source]\nkind = \"event\"\ntopic = \"build.ran\"\n"),
            "says `name` and `[retain]` alone, and this one says [source]: take it out",
        ),
        (
            format!("{SAMPLES}\n[[fields]]\nfrom = \"a\"\nto = \"a\"\nkind = \"text\"\n\n[keep]\ndays = 3\n"),
            "this one says [[fields]], [keep]: take them out",
        ),
    ] {
        let wrong = read(&text).unwrap_err().join("; ");
        assert!(wrong.contains(why), "{why}: {wrong}");
    }
}
