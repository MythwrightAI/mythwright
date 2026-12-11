//! Cards merged each as they pass, with tests after each merge and a merge
//! whose tests fail taken back (`std/merge-each` with `after` and
//! `after_fail = "revert"`, card 766), as the simulation plays them: two
//! made ready together, the first's work failing the tests. Each merge,
//! its tests and its being taken back are done holding the project's one
//! place to merge (`std/pool`, `shop:merging`). Wherever the daemon is
//! stopped (as a place is asked for, given and given back, and as a merge,
//! its tests and its taking back are done holding it), the first goes back
//! and the second is merged, each once, and the place is given back: the
//! pool holds nobody and nobody waits.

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
        shop_came_to(play, &["shop-worker-1", "shop-reviewer-1"])
            .await
            .with("histories", crate::observed::histories(&play.rig, "shop", &leaving).await)
            .with("the project's place to merge", place_to_merge(play).await)
    }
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
