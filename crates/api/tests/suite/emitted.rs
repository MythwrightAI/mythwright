//! What the behaviours that ship emit is described where they are
//! emitted (`behaviours::events`), or listed here as not described yet.
//!
//! A node built to be tested holds every event it emits to what is said
//! of it (`behaviour::EventList::fault`), but an event of a family anybody
//! may say (`card.*`, `stage.*`, `pool.*`) only where it is described: a
//! behaviour's own topic that nobody described was passed by unseen, and
//! `card.asked` carried a field nothing said it could. So the source of
//! the behaviours that ship is read for every topic they emit.

use std::collections::BTreeSet;

use crate::Rig;

/// What the behaviours that ship emit and nothing describes yet: what
/// their texts said before any was described. Each is to be described
/// in `behaviours::events` as it is next changed, and taken off here.
const NOT_YET: &[&str] = &[
    "after.asked",
    "after.clear",
    "card.answered",
    "card.changed_again",
    "card.council",
    "card.finished",
    "card.fixed",
    "card.freed",
    "card.marked",
    "card.merged",
    "card.pushed",
    "card.reverted",
    "card.slow",
    "card.taken",
    "card.unkept",
    "card.unmerged",
    "card.waiting",
    "card.waits",
    "card.went_on",
    "card.worked",
    "fleet.arranged",
    "later.over",
    "pool.asked",
    "pool.fill",
    "pool.freed",
    "pool.granted",
    "pool.listening",
    "pool.open",
    "pool.paused",
    "pool.refused",
    "pool.released",
    "pool.waiting",
    "review.arranged",
    "review.came",
    "review.due",
    "review.ended",
    "review.policy",
    "review.undecided",
    "stage.again",
    "stage.came",
    "stage.due",
    "stage.resumed",
    "stage.taken",
    "stage.tidy",
    "train.back",
    "train.go",
    "train.joined",
    "train.left",
];

/// Every topic a behaviour that ships in Rust emits, as its source says it
/// (`"topic": "<topic>"`).
fn emitted() -> BTreeSet<String> {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../behaviours/src");
    let mut topics = BTreeSet::new();
    for entry in std::fs::read_dir(&folder).unwrap() {
        let text = std::fs::read_to_string(entry.unwrap().path()).unwrap_or_default();
        for (at, _) in text.match_indices("\"topic\": \"") {
            let rest = &text[at + "\"topic\": \"".len()..];
            let topic: String =
                rest.chars().take_while(|c| c.is_ascii_lowercase() || *c == '.' || *c == '_').collect();
            if rest[topic.len()..].starts_with('"') && topic.contains('.') {
                topics.insert(topic);
            }
        }
    }
    topics
}

#[tokio::test]
async fn every_topic_a_behaviour_that_ships_emits_is_described_but_those_listed_as_not_yet() {
    let rig = Rig::new().await;
    let registry = rig.node().app.engine.registry();
    let described: BTreeSet<String> = registry.own_events().iter().map(|spec| spec.topic.clone()).collect();
    let emitted = emitted();
    assert!(emitted.len() > 40 && emitted.contains("card.asked"), "the source was not read: {emitted:?}");
    let undescribed: Vec<&str> =
        emitted.iter().filter(|topic| !described.contains(*topic)).map(String::as_str).collect();
    assert_eq!(
        undescribed, NOT_YET,
        "what a behaviour that ships emits is described in `behaviours::events` (what it is, what it carries and \
         who may hear it); one described since is taken off `NOT_YET` here, and nothing new is put on it"
    );
    for topic in NOT_YET {
        assert!(
            emitted.contains(*topic),
            "`{topic}` is emitted by no behaviour that ships: take it off `NOT_YET`"
        );
    }
}
