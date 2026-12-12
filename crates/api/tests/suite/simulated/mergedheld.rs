//! Cards merged each as they pass, with tests after each merge and a merge
//! whose tests fail taken back (`std/merge-each` with `after` and
//! `after_fail = "revert"`, card 766), as the simulation plays them: two
//! made ready together, the first's work failing the tests. Each merge,
//! its tests and its being taken back are done holding the project's one
//! place to merge (`std/pool`, `shop:merging`). Wherever the daemon is
//! stopped (as a place is asked for, given and given back, and as a merge,
//! its tests and its taking back are done holding it), the first goes back
//! and the second is merged, each once, and the place is given back: the
//! pool holds nobody and nobody waits. Main holds each card's merge, and
//! the first's being taken back just after it, in the order the cards
//! asked for the place ([`merged_as_asked`]).

use kernel::Event;
use serde_json::{Value, json};

use super::{WENT_ON, ready, shop_came_to};
use crate::simulation::{Came, Place, Play, Scenario};

const TITLES: [&str; 2] = ["Add a cart", "Add a till"];
const KEYS: [&str; 2] = ["one", "two"];

/// Merged each with tests after, the first card's work failing them.
#[derive(Clone)]
pub(super) struct Held;

impl Scenario for Held {
    const ACTS: usize = 1;

    async fn stage(&self) -> Play {
        // The one who works writes a file named for the card.
        let writes = ["pick", "Card ", ":", "write", "%:picked%.md", "changed", "say", "I changed a file."];
        let (rig, at) = crate::observed::node_whose_writer("api-simulated", &writes).await;
        let dir = super::shop_with_a_board(&rig, &[]).await;
        let cells = json!({
            "title": "review", "column": "review", "does": "review", "role": "reviewer", "pass": "done",
            "fail": "draft", "rounds": 1, "merge": true, "merges": "std/merge-each",
            "after": "test ! -e shop-1.md", "after_fail": "revert",
        });
        let stages = json!([
            { "title": "work", "column": "ready", "does": "work", "asks_first": "channel", "role": "worker", "pass": "review" },
            cells,
        ]);
        crate::fleets::fleet(&rig, json!({ "workers": 1, "reviewers": 1, "stages": stages })).await;
        let mut play = Play::on(rig, &at).await;
        play.notes.insert("dir", dir.display().to_string());
        play
    }

    async fn act(&self, _: usize, play: &mut Play) {
        for nth in 0..2 {
            let id = ready(play, TITLES[nth]).await;
            play.notes.insert(KEYS[nth], id);
        }
    }

    fn heard(&self, _: usize, play: &Play, _: &Event) -> bool {
        super::tidied(play) == 1 && sent_back(play) == 1
    }

    async fn came_to(&self, play: &Play) -> Came {
        let leaving = [WENT_ON, &["card.waiting", "card.taken"]].concat();
        let came = shop_came_to(play, &["shop-worker-1", "shop-reviewer-1"]).await;
        let repository = came.same.get("repository").cloned().unwrap_or(Value::Null);
        let asked = asked_to_merge(play).await;
        came.with("histories", crate::observed::histories(&play.rig, "shop", &leaving).await)
            .with("the project's place to merge", place_to_merge(play).await)
            .with("repository", merged_as_asked(repository, &asked))
    }
}

/// The cards in the order they first asked for the project's place to
/// merge, as the journal says it.
async fn asked_to_merge(play: &Play) -> Vec<String> {
    let said = play.rig.read("/api/events/recent?topics=pool.asked&limit=1000").await;
    let mut cards: Vec<String> = Vec::new();
    // The newest first: read from the oldest.
    for event in said["events"].as_array().into_iter().flatten().rev() {
        let card = event["data"]["about"].as_str().unwrap_or_default().to_string();
        if event["data"]["pool"] == "shop:merging" && !cards.contains(&card) {
            cards.push(card);
        }
    }
    cards
}

/// The repository, with what its main branch holds said as each card's
/// merge with what followed it for that card (its being taken back), and
/// whether the cards went in in the order they asked for the place to
/// merge (`asked`), and not in the order of the play with nothing in its
/// way.
///
/// Two cards that both come to the place before either has asked are
/// merged in the order they then ask, which is chance, stopped or not.
/// Card 1305: stopped as the second card's merge had started the pool
/// (`step.finished` of `merging`, the second time), the second went in
/// first, once in a whole suite's play under the gathered way, where the
/// first card's ask came late. A card that holds the place keeps it across
/// a start (`pool.turn` finds it while its conductor takes it up), and one
/// that has asked is heard first (a handler hears from its place on, its
/// own run taken up first), so the first had not asked: each merge-each
/// was taken up beside the other and the second asked first. What holds
/// wherever the daemon is stopped is that the cards go in in the order
/// they asked, and that nothing comes between a card's merge and its
/// being taken back: the hold.
fn merged_as_asked(mut repository: Value, asked: &[String]) -> Value {
    let main: Vec<String> = repository["branches"]["main"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect();
    // The oldest first: a commit taking back the one just before it is one
    // piece with it; one taking back anything else is a piece of its own.
    let mut pieces: Vec<Vec<String>> = Vec::new();
    for subject in main.iter().rev() {
        let undoes = |piece: &Vec<String>| subject == &format!("Revert \"{}\"", piece[0]) && piece.len() == 1;
        match pieces.last_mut() {
            Some(piece) if undoes(piece) => piece.push(subject.clone()),
            _ => pieces.push(vec![subject.clone()]),
        }
    }
    let card = |piece: &Vec<String>| piece[0].split(':').next().unwrap_or_default().to_string();
    let went_in: Vec<String> = pieces.iter().map(card).filter(|card| card.starts_with("shop-")).collect();
    let in_order = went_in == asked;
    pieces.sort();
    repository["branches"]["main"] = json!({ "pieces": pieces, "in the order asked": in_order });
    repository
}

/// How many times the play has heard a card's merge taken back.
fn sent_back(play: &Play) -> usize {
    play.tally(|place| {
        place.topic == "step.finished" && place.within("std/merge-each") && place.step == "undone"
    })
}

/// Who holds the project's place to merge and who waits for it, as its
/// pool keeps them: nobody, once the play is at rest.
async fn place_to_merge(play: &Play) -> Value {
    let instances = play.rig.read("/api/processes?limit=500").await;
    let pool = instances["instances"].as_array().into_iter().flatten().find(|one| one["key"] == "merging");
    let id = pool.and_then(|one| one["id"].as_str()).unwrap_or_default().to_string();
    assert!(!id.is_empty(), "the project's place to merge stands: {instances}");
    let state = &play.rig.read(&format!("/api/processes/{id}")).await["instance"]["state"];
    json!({ "held": state["held"], "waiting": state["waiting"] })
}

/// Stopped as a card's merge, its tests, its being taken back and the
/// place's being given back are done holding the project's place to
/// merge, and while the second card waits for it. Stopping inside the
/// pool's own runs is `std/pool`'s, played with the stages' pools.
fn holding(place: &Place) -> bool {
    let steps = ["merging", "held", "merged", "after", "undone", "given-back"];
    let merging = place.behaviour == "std/merge-each@2" && steps.contains(&place.step.as_str());
    merging && ["step.finished", "step.waiting"].contains(&place.topic.as_str())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn merges_with_tests_after_them_send_back_only_the_card_that_breaks_them_and_give_the_place_back_wherever_stopped()
 {
    let grain = crate::found::Grain::asked_or(crate::found::Grain::Where(holding));
    crate::simulation::simulate("merges held for their tests", Held, grain).await.holds();
}
