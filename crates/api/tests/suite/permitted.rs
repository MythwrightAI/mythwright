//! How freely a fleet's agent's program is started: what the row of the
//! fleet's `agents` says in `permission`, put to its program by its
//! package (`turn.permission`), each turn. Played with a package whose
//! program is the stand-in, which writes down the words its package
//! started it with where a real program would take them, as the package
//! that ships for one maps `read`, `edit` and `full` to its own.
//!
//! A slot something else wrote over (an instance of an earlier build's
//! tree, applied once more beside the fleet's) is set again by what
//! brings it up as the daemon starts; and a turn whose program said it
//! was refused something says so on its card and where the fleet
//! reports, with how freely it was started and what would let it.

use std::path::Path;

use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add, change, shop};
use crate::lanes::{history, move_card, moved, said};

/// What a program of the package that ships is started with for each.
const STARTED: [(&str, &str); 3] = [
    ("read", "--permission-mode plan"),
    ("edit", "--permission-mode acceptEdits"),
    ("full", "--permission-mode bypassPermissions"),
];

/// A package for a product there is not, whose program is the stand-in,
/// started with what its package makes of `turn.permission` as the one
/// that ships does: each turn adds those words to `started` in `at`. It
/// changes a file and says it did; where `refuse` is in `at` it says, as
/// such a program does, that it was refused a command twice.
fn package(at: &Path) -> String {
    let file = |name: &str| json!(at.join(name).to_string_lossy());
    let words = |words: &[Value]| words.iter().map(Value::to_string).collect::<Vec<_>>().join(", ");
    let mapped: Vec<String> = STARTED
        .iter()
        .map(|(permission, args)| {
            format!(
                "    - when: ${{ turn.permission == \"{permission}\" }}\n      args: [{}]\n",
                words(&[json!("append"), file("started"), json!(args)])
            )
        })
        .collect();
    let refused = json!({ "text": "I could not run the tests.", "refused": ["Bash", "Bash"] }).to_string();
    let done = json!({ "text": "I changed a file." }).to_string();
    let rest = [
        json!("append"),
        json!("CHANGES.md"),
        json!("changed"),
        json!("there"),
        file("refuse"),
        json!("("),
        json!("say"),
        json!(refused),
        json!(")"),
        json!("say"),
        json!(done),
    ];
    format!(
        "extension: minded\ntitle: Minded\ndescription: Not a real agent.\nagent:\n  models:\n    list:\n      - {{ id: quick, default: true }}\n  program: {program}\n  \
         args:\n    - [\"swallow\"]\n{mapped}    - [{rest}]\n  input: ${{ turn.prompt }}\n  output:\n    \
         - when: ${{ event.text != null }}\n      reply: ${{ event.text }}\n    \
         - when: ${{ event.refused != null }}\n      each: ${{ event.refused }}\n      refused: ${{ item }}\n",
        program = json!(crate::STANDIN),
        mapped = mapped.concat(),
        rest = words(&rest),
    )
}

/// A reviewer's package: it approves whatever it is shown.
fn approves() -> String {
    let approves = json!({ "text": "It does what the card asks.\nDECISION: approve" }).to_string();
    format!(
        "extension: looker\ntitle: Looker\ndescription: Not a real agent.\nagent:\n  models:\n    list:\n      - {{ id: quick, default: true }}\n  program: {program}\n  \
         args:\n    - [\"swallow\", \"say\", {approves}]\n  input: ${{ turn.prompt }}\n  output:\n    \
         - when: ${{ event.text != null }}\n      reply: ${{ event.text }}\n",
        program = json!(crate::STANDIN),
        approves = json!(approves),
    )
}

/// A factory with the fleet that ships in `shop`, whose worker's row
/// says `permission`, on the two packages: the rig and where its
/// stand-ins write.
pub(crate) async fn factory(permission: &str) -> Rig {
    let rig = Rig::owned(Rig::with("api-permitted", |_, _| {}).await).await;
    for source in [package(&rig.dir), approves()] {
        rig.send("/api/packages", json!({ "source": source })).await;
    }
    let rows = json!([
        { "title": "worker", "role": "worker", "count": 1, "adapter": "minded", "permission": permission },
        { "title": "reviewer", "role": "reviewer", "count": 1, "adapter": "looker", "permission": "read" },
    ]);
    shop(&rig, json!({ "agents": rows })).await;
    rig
}

/// The worker's slot as the factory lists it.
async fn worker(rig: &Rig) -> Value {
    let all = rig.read("/api/agents").await;
    let found =
        all["agents"].as_array().unwrap().iter().find(|agent| agent["name"] == "shop-worker-1").cloned();
    found.unwrap_or_else(|| panic!("there is no shop-worker-1: {all}"))
}

/// A card made ready and worked, come to review: its id, and the words
/// its worker's program was started with.
pub(crate) async fn worked(rig: &Rig, title: &str) -> (String, String) {
    let id = add(rig, title, &[]).await;
    let before = rig.mark();
    move_card(rig, &id, "ready", None).await;
    moved(rig, &id, "review", before).await;
    let started = std::fs::read_to_string(rig.dir.join("started")).unwrap_or_default();
    (id, started.lines().last().unwrap_or_default().to_string())
}

/// What the last turn of the worker said it began with.
async fn began(rig: &Rig) -> Value {
    let query =
        journal::EventQuery { topics: "agent.turn.started".into(), newest_first: true, ..Default::default() };
    let began = rig.said(query).await;
    let began = began.iter().find(|event| event.data["slot"] == "shop-worker-1");
    began.expect("the worker began a turn").data.clone()
}

#[tokio::test]
async fn each_turn_of_a_fleets_agent_is_started_as_freely_as_its_row_says_and_says_so() {
    let rig = factory("full").await;
    assert_eq!(worker(&rig).await["permission_mode"], "full");
    let (_, started) = worked(&rig, "Write the README").await;
    assert_eq!(started, "--permission-mode bypassPermissions", "full is the program's own word for it");
    assert_eq!(began(&rig).await["permission"], "full", "and its turn says so as it begins");

    // Changed in its row while the fleet runs, each from its next turn.
    for (permission, args) in [("edit", STARTED[1].1), ("read", STARTED[0].1)] {
        change(&rig, "agents", "worker", json!({ "permission": permission })).await;
        assert_eq!(worker(&rig).await["permission_mode"], permission);
        let (_, started) = worked(&rig, &format!("Work it as {permission}")).await;
        assert_eq!(started, args, "{permission}");
        assert_eq!(began(&rig).await["permission"], permission);
    }
}

#[tokio::test]
async fn a_slot_something_else_set_over_is_set_again_by_its_row_as_the_daemon_starts() {
    let mut rig = factory("full").await;
    assert_eq!(worker(&rig).await["permission_mode"], "full");

    // A role applied beside the fleet's under the names of its agents, as
    // an earlier build's tree was once more as that build started, with
    // what its row said long before: it sets the worker's slot over.
    let stale = json!({
        "blueprint": "std/role", "project": "shop", "key": "stale", "wait": true,
        "params": { "role": "worker", "name": "shop-worker", "count": 1, "adapter": "minded", "permission": "edit" },
    });
    let applied = rig.send("/api/apply", stale).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let instance = applied["instance"].as_str().unwrap().to_string();
    rig.send(&format!("/api/processes/{instance}/stop"), json!({})).await;
    assert_eq!(worker(&rig).await["active"], true, "the fleet's own still brings it up");

    // Its row, its role and its own instance all say `full`; the slot says
    // `edit`, and a change of another row looks at none of that again.
    let row = rig.read(&format!("/api/records/{}", crate::fleets::row(&rig, "agents", "worker").await)).await;
    assert_eq!(row["data"]["permission"], "full");
    change(&rig, "agents", "reviewer", json!({ "told": "Look closely." })).await;
    assert_eq!(worker(&rig).await["permission_mode"], "edit");
    let (_, started) = worked(&rig, "Worked as the slot says").await;
    assert_eq!(started, STARTED[1].1, "so its turns were started as `edit`");

    // Started again, the slot is what brings it up says, and that is said.
    let before = rig.mark();
    rig.restart().await;
    assert_eq!(worker(&rig).await["permission_mode"], "full");
    let query =
        journal::EventQuery { topics: "agent.slot.set_again".into(), after: before, ..Default::default() };
    let set = rig.said(query).await;
    assert_eq!(set.len(), 1, "{set:?}");
    assert_eq!(set[0].data["slot"], "shop-worker-1");
    assert_eq!(set[0].data["differed"], json!(["permission"]));
    assert_eq!(set[0].data["run"], "ok");
    let (_, started) = worked(&rig, "Worked as the row says").await;
    assert_eq!(started, STARTED[2].1);

    // And a start after that finds nothing to set again.
    let before = rig.mark();
    rig.restart().await;
    let query =
        journal::EventQuery { topics: "agent.slot.set_again".into(), after: before, ..Default::default() };
    assert!(rig.said(query).await.is_empty());
}

#[tokio::test]
async fn a_turn_whose_program_was_refused_says_so_on_its_card_with_how_freely_it_was_started() {
    let rig = factory("edit").await;
    std::fs::write(rig.dir.join("refuse"), "").unwrap();
    let (id, started) = worked(&rig, "Run the tests").await;
    assert_eq!(started, STARTED[1].1);
    let line = "shop-worker-1 worked on it, and its program was refused Bash 2 times, started as `edit`. What its \
                program may do unasked is its row of the fleet's `agents`, whose `permission` is `edit`: its \
                `commands` name those it may run unasked on `edit` (`npm test`), `full` has it run any with nobody \
                asked (setting either takes `shell`), and `refused_means: blocked` on the stage's row leaves such a \
                card for a person";
    history(&rig, &id, line).await;
    let told = said(&rig).await;
    assert!(
        told.contains(&format!(
            "{id}: shop-worker-1's program was refused Bash 2 times as it worked on it, started as `edit`. What its \
             program may do unasked is its row of the fleet's `agents`"
        )),
        "and where the fleet reports, as it ends: {told}"
    );
    assert_eq!(began(&rig).await["permission"], "edit");
}
