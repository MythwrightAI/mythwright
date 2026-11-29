//! A card argued out by a council written as JavaScript (`argue`, the
//! council test's C1, from `examples/councils/`), loaded while the
//! factory runs and laid into the review stage as a row of `segments` at
//! 10, standing in for the usual review: three reviewers asked side by
//! side, all three approving in the first round, the card merged. Stopped
//! anywhere, the runner asks the script again with what its rows say, and
//! the card comes to the same.

use serde_json::json;

use kernel::Event;

use super::{ready, shop_came_to, shop_with_a_board, tidied};
use crate::fleets::add_row;
use crate::observed::node_with_stand_ins;
use crate::simulation::{Came, Play, Scenario};

pub(crate) const ARGUE: &str = include_str!("../../../../../examples/councils/argue.js");

pub(crate) const AGENTS: [&str; 4] =
    ["shop-worker-1", "shop-reviewer-1", "shop-reviewer-2", "shop-reviewer-3"];

#[derive(Clone)]
pub(crate) struct Argued;

impl Scenario for Argued {
    const ACTS: usize = 1;

    /// The council is loaded and laid in before the play begins to count,
    /// so that taking it is no part of what is played.
    async fn stage(&self) -> Play {
        let (rig, at) = node_with_stand_ins("api-simulated").await;
        let dir = shop_with_a_board(&rig, &[]).await;
        crate::fleets::fleet(&rig, json!({ "workers": 1, "reviewers": 3 })).await;
        // mw behaviour load argue.js
        rig.send("/api/blueprints", json!({ "source": ARGUE, "file": "argue.js" })).await;
        let row = json!({ "title": "Argue", "stage": "review", "order": 10, "does": "argue" });
        add_row(&rig, "segments", row).await;
        let mut play = Play::on(rig, &at).await;
        play.notes.insert("dir", dir.display().to_string());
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
        let mut came = shop_came_to(play, &AGENTS).await;
        // Three look side by side, so their program is counted by the
        // seat: started three times is once for each of them, and begun
        // again after a stop once more for each that was at work. Stopped
        // as the first is there, the other two may be there too, and all
        // three are asked again.
        if let Some(started) = came.asked.get_mut("the program of the critic") {
            *started = started.div_ceil(3);
        }
        came
    }
}
