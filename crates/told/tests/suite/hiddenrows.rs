//! An ask of a card names no card of a board whoever reads it may not read (card 1850): a card may wait on one of
//! another project's board, and is handed without it, with how many were taken out, as it is by every other door.

use std::collections::BTreeSet;

use kernel::{Opens, Principal};
use serde_json::{Map, Value, json};
use studio::collections::Spec;
use told::{Asks, Came};

use crate::{Rig, agent};

fn cells(value: Value) -> Map<String, Value> {
    value.as_object().cloned().unwrap()
}

/// The rig with two projects, each with a board whose cards may wait on the other's.
async fn boards() -> Rig {
    let rig = Rig::new().await;
    for project in ["Shop", "Yard"] {
        rig.studio.projects.create(project, None, &rig.ada).await.unwrap();
        let fields = json!({
            "title": { "type": "text", "required": true }, "body": { "type": "text" },
            "status": { "type": "choice", "of": ["backlog", "done"], "required": true },
            "after": { "type": "records", "of": "board", "reverse": "blocking", "depends": true },
            "blocking": { "type": "records", "of": "board", "reverse": "after" },
        });
        let mut spec = Spec::read(&fields, &Value::Null, None).unwrap();
        spec.model = Some("card".into());
        let project = kernel::text::slug(project);
        rig.studio.collections.ensure(&project, "board", spec, None, &rig.ada).await.unwrap();
    }
    rig
}

async fn card(rig: &Rig, project: &str) -> String {
    rig.studio.board.add(project, "Plans", "", None, vec![], &rig.ada).await.unwrap().id
}

/// Grace, who opens `shop` and not `yard`, holding `scopes`.
fn grace(rig: &Rig, scopes: &[&str]) -> Principal {
    let opens = Opens::Only { projects: BTreeSet::from(["shop".into()]), workspaces: BTreeSet::new() };
    Principal { scopes: scopes.iter().map(|scope| scope.to_string()).collect(), opens, ..rig.grace.clone() }
}

#[tokio::test]
async fn an_ask_of_a_card_names_no_card_of_a_board_whoever_reads_it_may_not_read_and_says_how_many() {
    let rig = boards().await;
    let (waits, near) = (card(&rig, "shop").await, card(&rig, "shop").await);
    let (far, farther) = (card(&rig, "yard").await, card(&rig, "yard").await);
    let set = |after: Value| cells(json!({ "after": after }));
    let changes = studio::Changes::of(set(json!([far])));
    rig.studio.board.update(&waits, changes, &rig.ada).await.unwrap();

    let asks = Asks::new(&rig.journal, &rig.studio);
    let helper = agent("helper", &["board:read", "records"]);
    let to = set(json!([far, farther, near]));
    let ask = match asks.ask(&helper, &waits, to, "", None, json!({})).await.unwrap() {
        Came::Asked(ask) => ask,
        other => panic!("expected it to be asked, got {other:?}"),
    };

    let grace = grace(&rig, &["board", "records"]);
    let shown = asks.shown(&grace, &ask.id).await.unwrap();
    let cell = &shown["cells"][0];
    assert_eq!((&cell["before"], &cell["now"], &cell["after"]), (&json!([]), &json!([]), &json!([near])));
    assert_eq!(cell["withheld"], json!({ "before": 1, "now": 1, "after": 2 }));
    assert!(!shown.to_string().contains("yard"), "{shown}");
    // Nor does why she may not approve it, or what approving it answers.
    let refused = asks.decide(&grace, &ask.id, true, "").await.unwrap_err();
    assert_eq!(shown["why_not"], refused.message.as_str());
    assert!(refused.message.contains("a card of a board you may not read"), "{}", refused.message);
    assert!(asks.listed(&grace).await.unwrap().is_empty(), "she could not make it, and is not asked");

    // Who opens both is shown them all, and that nothing was taken out is not said.
    let whole = asks.shown(&rig.ada, &ask.id).await.unwrap();
    let cell = &whole["cells"][0];
    assert_eq!((&cell["before"], &cell["after"]), (&json!([far]), &json!([far, farther, near])));
    assert_eq!(cell.get("withheld"), None);
}

#[tokio::test]
async fn a_card_asked_to_be_changed_and_changed_at_once_or_as_it_was_is_answered_without_the_cards_of_others()
{
    let rig = boards().await;
    let (waits, far) = (card(&rig, "shop").await, card(&rig, "yard").await);
    let changes = studio::Changes::of(cells(json!({ "after": [far] })));
    rig.studio.board.update(&waits, changes, &rig.ada).await.unwrap();

    let asks = Asks::new(&rig.journal, &rig.studio);
    let grace = grace(&rig, &["board", "records"]);
    for (title, made) in [("Plans", false), ("Ours", true)] {
        let mut answered = Vec::new();
        for by in [&grace, &rig.ada] {
            let set = cells(json!({ "title": title }));
            answered.push(match asks.ask(by, &waits, set, "", None, json!({})).await.unwrap() {
                Came::Nothing(record) => (false, record),
                Came::Made(record) => (true, record),
                Came::Asked(ask) => panic!("she may change it herself: {ask:?}"),
            });
        }
        let (hers, adas) = (&answered[0], &answered[1]);
        assert_eq!(
            (hers.0, &hers.1.data["after"], hers.1.withheld.get("after")),
            (made, &json!([]), Some(&1))
        );
        assert_eq!((&adas.1.data["after"], adas.1.withheld.len()), (&json!([far]), 0));
    }
}
