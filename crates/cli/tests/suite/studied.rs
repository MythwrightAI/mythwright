//! `study`: a table's rows that are due, asked in the terminal one at a
//! time, each graded by a number typed after its answer is shown, held to
//! what `--filter` says; and the schedule applied to the table giving a
//! row graded its next day.

use std::process::Stdio;

use tokio::io::AsyncWriteExt;

use crate::fleets::{event_after, now};
use crate::{Ran, Rig, command_in, soon};

/// `study` with `typed` as what is typed into it, a line a key.
async fn studied(rig: &Rig, typed: &str, more: &[&str]) -> Ran {
    let args = [&["study", "maths", "flashcards"], more].concat();
    let mut child = command_in(&rig.dir, &rig.url, &args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    // It may end before it has read everything; that is not a failure.
    let _ = child.stdin.take().unwrap().write_all(typed.as_bytes()).await;
    let output = soon("study to end", child.wait_with_output()).await.unwrap();
    Ran {
        code: output.status.code().unwrap_or(-1),
        out: String::from_utf8_lossy(&output.stdout).into_owned(),
        err: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

async fn added(rig: &Rig, fields: &[&str]) -> String {
    let said = rig.run(&[&["record", "add", "maths", "flashcards"], fields].concat()).await.ok();
    said.split_whitespace()
        .find(|word| word.starts_with("maths-flashcards-"))
        .unwrap_or_else(|| panic!("{said}"))
        .to_string()
}

#[tokio::test]
async fn the_due_cards_are_asked_one_at_a_time_and_graded_by_what_is_typed() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Maths"]).await.ok();
    let made = rig
        .run(&[
            "apply",
            "std/table",
            "--project",
            "maths",
            "--key",
            "table-flashcards",
            "--param",
            "name=flashcards",
        ])
        .await
        .ok();
    assert!(made.contains(" ok in "), "{made}");
    for (label, kind) in
        [("Answer", "text"), ("Page", "text"), ("Due", "date"), ("Interval", "number"), ("Ease", "number")]
    {
        let body = format!(r#"{{ "label": "{label}", "kind": "{kind}" }}"#);
        rig.run(&["api", "POST", "/api/collections/maths/flashcards/fields", "--body", &body]).await.ok();
    }
    let grade = r#"{ "label": "Grade", "kind": "choice", "of": ["again", "hard", "good", "easy"] }"#;
    rig.run(&["api", "POST", "/api/collections/maths/flashcards/fields", "--body", grade]).await.ok();

    let new = added(
        &rig,
        &[
            "title=What is a p-value?",
            "answer=The chance of data as extreme, if nothing is there",
            "page=tests",
        ],
    )
    .await;
    let late = added(
        &rig,
        &["title=What is a type I error?", "answer=A false alarm", "page=tests", "due=2001-01-01"],
    )
    .await;
    added(&rig, &["title=What is a warp?", "answer=32 threads", "page=gpus"]).await;
    added(&rig, &["title=What is power?", "answer=One minus beta", "page=tests", "due=2999-01-01"]).await;

    // With no schedule, it says so; the card that was due on a day comes first, then the new one; a grade is written.
    let ran = studied(&rig, "\n3\n\n1\n", &["--filter", "page=tests"]).await.ok();
    assert!(ran.contains("No schedule is applied to flashcards"), "{ran}");
    assert!(ran.contains("2 due in flashcards."), "{ran}");
    let first = ran.find("1 of 2  What is a type I error?").unwrap_or_else(|| panic!("{ran}"));
    let second = ran.find("2 of 2  What is a p-value?").unwrap_or_else(|| panic!("{ran}"));
    assert!(first < second, "{ran}");
    assert!(
        ran.contains("A false alarm") && ran.contains("Graded good.") && ran.contains("Graded again."),
        "{ran}"
    );
    assert!(ran.contains("2 of 2 graded."), "{ran}");
    assert!(!ran.contains("warp") && !ran.contains("power"), "held to its page: {ran}");
    assert!(rig.run(&["record", "show", &late]).await.ok().contains("grade: good"));
    assert!(rig.run(&["record", "show", &new]).await.ok().contains("grade: again"));

    // Stopped with q, nothing more is graded; with nothing typed at all, it ends.
    let ran = studied(&rig, "q\n", &["--filter", "page=gpus"]).await.ok();
    assert!(ran.contains("0 of 1 graded."), "{ran}");
    assert!(studied(&rig, "", &[]).await.ok().contains("0 of 3 graded."));

    // With the schedule applied, a card graded is given its next day, and leaves the cards due.
    let scheduled = rig
        .run(&[
            "apply",
            "std/spaced",
            "--project",
            "maths",
            "--key",
            "spaced-flashcards",
            "--param",
            "project=maths",
            "--param",
            "table=flashcards",
        ])
        .await
        .ok();
    assert!(scheduled.contains(" ok in "), "{scheduled}");
    let before = now(&rig);
    let ran = studied(&rig, "\n4\n", &["--filter", "page=gpus"]).await.ok();
    assert!(!ran.contains("No schedule"), "{ran}");
    assert!(ran.contains("Graded easy."), "{ran}");
    event_after(&rig, before, "record.updated", |event| !event.data["worded"].is_null()).await;
    let ran = studied(&rig, "", &["--filter", "page=gpus"]).await.ok();
    assert!(ran.contains("Nothing due in flashcards. Next on "), "{ran}");
}
