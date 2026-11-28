//! A fleet applied again in the moment a changed row of its tables is
//! being taken, with a card in hand and another in review.
//!
//! A changed row is taken by a handler of the fleet's, which calls the
//! arrangement and waits for it; the arrangement has every role, pool
//! and stage of the fleet under it. An apply over the fleet with
//! something else said has the fleet's steps run again, which cancels
//! that handler's run in its call. The arrangement was there before
//! that call and is not the call's to stop (`child::start` in the
//! runner), so nothing of the fleet is stopped: its steps, run again,
//! call the arrangement themselves, and the agents that were at work go
//! on with what they had.
//!
//! It was not always so. A call that was cut short stopped what it had
//! called, whoever had made it, and the arrangement went with every
//! role, pool and stage under it and each agent at its work. What came
//! of that was the machine's to say, and this play, crowded, came to
//! each: the fleet started anew with its cards given again; the apply
//! refused as cancelled, its own call having come to an arrangement
//! that was being stopped, and the fleet left with nothing under it;
//! the card in hand left in `doing` for good, its round having heard
//! that its agent was stopped before the stage that asked for the round
//! was; and the channel told that something in the fleet failed. So the
//! play is held against the same play with no apply in it, whole.
//!
//! The order is made by holding, not by load. The node reads a role
//! that is the one that ships with one step more, which waits where its
//! row says the rank 7 and says so once it is listening: a row given
//! that rank is being taken, by a handler in its call, for as long as
//! the play says nothing.

use std::path::{Path, PathBuf};

use crate::observed::cards;
use crate::{Listening, Rig};

pub(crate) const WORKER: &str = "shop-worker-1";
pub(crate) const REVIEWER: &str = "shop-reviewer-1";

/// A node whose stand-ins say where the play listens (`began`) that
/// their program is there, by the name of their agent, and then wait at
/// the hold called after it; reading `role` in place of the role it
/// ships, where one is given; every behaviour run as its text where
/// `texts_only` (`Config::texts_only`).
pub(crate) async fn stand_ins(label: &str) -> (Rig, PathBuf) {
    let mut at = None;
    let rig = Rig::with(label, |config, dir| {
        let file = |name: &str| dir.join(name).to_string_lossy().into_owned();
        let name = format!("%{}%", brand::env_var("SLOT"));
        let (began, hold) = (file("began"), file(&format!("hold-{name}")));
        let stands_in = |does: &[&str]| {
            let waits = ["swallow", "tell", &began, &name, "held", &hold, &name];
            crate::standin::argv(&[&waits[..], does].concat())
        };
        let writes = stands_in(&["append", "CHANGES.md", "changed", "say", "I changed a file."]);
        let looks = stands_in(&["say", "It does what the card asks.", "say", "DECISION: approve"]);
        config.adapters.push(("writer".into(), writes));
        config.adapters.push(("critic".into(), looks));
        at = Some(dir.to_path_buf());
    })
    .await;
    (Rig::owned(rig).await, at.unwrap())
}

/// Lets the stand-in of `who` go on, which is waiting at its hold or on
/// its way there.
pub(crate) async fn let_go(at: &Path, who: &str) {
    crate::let_go("a stand-in to be waiting at its hold", &at.join(format!("hold-{who}"))).await;
}

/// Waits until the program of `who` has said it is there.
pub(crate) async fn began(there: &mut Listening, who: &str) {
    crate::soon(&format!("the program of {who} to be there"), async {
        while there.next_line().await.unwrap().as_deref() != Some(who) {}
    })
    .await;
}

/// Lets each stand-in go as its program says it is there, until so many
/// cards have been done since `from` and their places tidied away. A
/// play that never comes to that says where its cards are and what was
/// said last.
pub(crate) async fn played_out(rig: &Rig, there: &mut Listening, at: &Path, from: u64, done: usize) {
    let mut ended = rig.follow_after(from, "run.finished");
    let tidied = async {
        let mut times = 0;
        while times < done {
            if ended.next().await.unwrap().data["flow"] == "on.tidied" {
                times += 1;
            }
        }
    };
    tokio::pin!(tidied);
    let out = async {
        loop {
            tokio::select! {
                () = &mut tidied => break,
                line = there.next_line() => let_go(at, &line.unwrap().unwrap()).await,
            }
        }
    };
    if tokio::time::timeout(crate::PATIENCE, out).await.is_err() {
        let board = cards(rig, "shop").await;
        panic!(
            "the cards were not all done: {board}\nwhat happened last, the latest first:\n{}",
            rig.lately().await
        );
    }
}
