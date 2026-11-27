//! A card argued out by a council written as JavaScript (`argue`, the
//! council test's C1, from `examples/councils/`), loaded while the
//! factory runs and laid into the review stage as a row of `segments` at
//! 10, standing in for the usual review: three reviewers asked side by
//! side, all three approving in the first round, the card merged. Stopped
//! anywhere, the runner asks the script again with what its rows say, and
//! the card comes to the same.

use serde_json::json;

use kernel::Event;

use super::{ready, shop, shop_came_to, tidied};
use crate::fleets::add_row;
use crate::simulation::{Came, Play, Scenario};

pub(crate) const ARGUE: &str = include_str!("../../../../../examples/councils/argue.js");

pub(crate) const AGENTS: [&str; 4] =
    ["shop-worker-1", "shop-reviewer-1", "shop-reviewer-2", "shop-reviewer-3"];

#[derive(Clone)]
pub(crate) struct Argued;

impl Scenario for Argued {
    const ACTS: usize = 1;

    async fn stage(&self) -> Play {
        let play = shop(1, 3, &[], &[]).await;
        // mw behaviour load argue.js
        play.rig.send("/api/behaviours", json!({ "source": ARGUE, "file": "argue.js" })).await;
        let row = json!({ "title": "Argue", "stage": "review", "order": 10, "does": "argue" });
        add_row(&play.rig, "segments", row).await;
        play
    }

    async fn act(&self, _: usize, play: &mut Play) {
        let id = ready(play, "Add a cart").await;
        play.notes.insert("card", id);
    }

    fn heard(&self, _: usize, play: &Play, _: &Event) -> bool {
        tidied(play) == 1
    }

    async fn came_to(&self, play: &Play) -> Came {
        shop_came_to(play, &AGENTS).await
    }
}
