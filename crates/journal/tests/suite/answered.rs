//! The events that answer an operation, read with their rows: an event
//! there, or what its row kept of it once it was let go of for its age,
//! and never a row whose event is lost for having been let go of between
//! two reads.

use kernel::Source;
use serde_json::json;

#[tokio::test]
async fn an_answer_let_go_of_keeps_who_may_hear_it_and_is_read_with_its_row_in_one_statement() {
    let (journal, _) = crate::journal().await;
    let said =
        Source { instance: Some("in_1".into()), ..Source::actor("user:ada") }.taking(Some("records:read"));
    let data = json!({ "replies_to": "op_x", "project": "shop", "amount": 5 });
    let event = journal.emit("pay.done", said, data).await.unwrap();
    journal
        .emit("build.done", Source::default(), json!({ "replies_to": "op_x", "project": 7 }))
        .await
        .unwrap();
    let read = journal.answers("op_x", u64::MAX).await.unwrap();
    assert!(read.iter().all(|answer| answer.event.is_some() && answer.gone.is_none()), "{read:?}");
    assert_eq!(read[0].event.as_ref().unwrap().data["amount"], json!(5));
    // Up to a bound, and no further.
    assert_eq!(journal.answers("op_x", event.seq).await.unwrap().len(), 1);

    journal.prune_events(i64::MAX, 0).await.unwrap();
    let read = journal.answers("op_x", u64::MAX).await.unwrap();
    let kept: Vec<_> =
        read.iter().map(|answer| (answer.event.is_none(), answer.gone.clone().unwrap())).collect();
    let (first, second) = (&kept[0].1, &kept[1].1);
    assert!(kept.iter().all(|(lost, _)| *lost), "{read:?}");
    assert_eq!(
        (first.topic.as_deref(), first.project.as_deref(), first.instance.as_deref(), first.takes.as_deref()),
        (Some("pay.done"), Some("shop"), Some("in_1"), Some("records:read"))
    );
    // A project that is no text is no project.
    assert_eq!((second.topic.as_deref(), second.project.as_deref()), (Some("build.done"), None));
    // Told as an event, it says only what says who may hear it.
    let told = first.as_told(read[0].seq, read[0].ts).unwrap();
    assert_eq!((told.topic.as_str(), &told.data), ("pay.done", &json!({ "project": "shop" })));
    assert_eq!(told.source.takes.as_deref(), Some("records:read"));
}

#[tokio::test]
async fn what_is_let_go_of_while_answers_are_read_is_read_as_there_or_as_gone_and_never_as_lost() {
    let (journal, _) = crate::journal().await;
    for n in 0..200 {
        let data = json!({ "replies_to": "op_y", "n": n });
        journal.emit("pay.done", Source::default(), data).await.unwrap();
    }
    let reading = {
        let journal = journal.clone();
        tokio::spawn(async move {
            let mut read = 0;
            loop {
                let answers = journal.answers("op_y", u64::MAX).await.unwrap();
                assert!(
                    answers.iter().all(|answer| answer.event.is_some() != answer.gone.is_some()),
                    "{answers:?}"
                );
                read += 1;
                if answers.iter().all(|answer| answer.gone.is_some()) {
                    return read;
                }
            }
        })
    };
    // Let go of a few at a time, as the reads go on.
    for upto in (20..=200).step_by(20) {
        journal.prune_events(i64::MAX, 200 - upto).await.unwrap();
    }
    assert!(reading.await.unwrap() >= 1);
}
