//! The behaviours that ship, in Rust.
//!
//! Each is a [`behaviour::Behaviour`]: what it says of itself and its
//! `next`, a pure function of what it is shown, tested as a table of
//! cases (this crate's suite). The runner asks it and does what it
//! decides (`runner::asked`); nothing here does anything.
//!
//! Beside them are the behaviours that ship written as JavaScript
//! ([`SCRIPTS`], the texts of `behaviours/std/`): what a team is likely
//! to copy and change (hosting, flags, pipelines, A/B tests and their
//! judges, told lines and chains, plans, proposals and features), run by
//! the WebAssembly host (`modules::Scripts`), which is above this crate.
//!
//! A behaviour that ships stands in for a shipped blueprint of the same
//! name, under the version after the text's last, and is named with that
//! version (`std/review@12`) until it has been raced against the text
//! and taken its place (`docs/working/behaviours.md`, section 5).
//!
//! What a project is and who works it are the rest: its board
//! (`std/board`, `std/cards`), its fleet (`std/fleet`, `std/arrangement`,
//! `std/pool`), its agents (`std/role`, `std/agent`) and what it is set up
//! with (`std/project`), each deciding little beside settings declared
//! as plain values ([`tables`], [`project::rows`]).
//!
//! The card's round is six of them (`round`, `work`, `turn`, `keep`,
//! `send`, `run`), each deciding its text's steps one after another under
//! the steps' names ([`stepped`]).

// The tables the fleet declares are long plain values.
#![recursion_limit = "256"]

pub mod agent;
pub mod arrangement;
pub mod asks;
pub mod board;
pub mod builders;
pub mod cards;
pub mod conducts;
pub mod councils;
pub mod events;
pub mod fleet;
pub mod gating;
pub mod going;
pub mod keep;
pub mod later;
pub mod merge_each;
pub mod merge_train;
mod merging;
mod passing;
mod plan;
pub mod planning;
pub mod pool;
pub mod project;
pub mod reroute;
pub mod retired;
pub mod review;
pub mod reviewing;
pub mod role;
pub mod round;
pub mod routes;
mod ruling;
pub mod run;
pub mod seat;
pub mod send;
pub mod stage;
pub mod stepped;
pub mod tables;
pub mod turn;
pub mod words;
pub mod work;
pub mod working;

use std::sync::{Arc, LazyLock};

use behaviour::Shipped;

/// The agent templates that ship, each its name and its text (the files
/// of `behaviours/std/agents/`): where a new agent starts, read by
/// `shaped::templates` and held as parts of the application project.
pub const TEMPLATES: &[(&str, &str)] = &[
    ("channel-assistant", include_str!("../../../behaviours/std/agents/channel-assistant.toml")),
    ("helper", include_str!("../../../behaviours/std/agents/helper.toml")),
    ("reviewer", include_str!("../../../behaviours/std/agents/reviewer.toml")),
    ("visual-maker", include_str!("../../../behaviours/std/agents/visual-maker.toml")),
    ("worker", include_str!("../../../behaviours/std/agents/worker.toml")),
];

/// The behaviours that ship as JavaScript, each its name and its text.
pub const SCRIPTS: &[(&str, &str)] = &[
    ("std/snapshot", include_str!("../../../behaviours/std/snapshot.js")),
    ("std/pause", include_str!("../../../behaviours/std/pause.js")),
    ("std/profile", include_str!("../../../behaviours/std/profile.js")),
    ("std/environments", include_str!("../../../behaviours/std/environments.js")),
    ("std/rolling", include_str!("../../../behaviours/std/rolling.js")),
    ("std/slot", include_str!("../../../behaviours/std/slot.js")),
    ("std/store", include_str!("../../../behaviours/std/store.js")),
    ("std/site", include_str!("../../../behaviours/std/site.js")),
    ("std/log-feed", include_str!("../../../behaviours/std/log-feed.js")),
    ("std/flags", include_str!("../../../behaviours/std/flags.js")),
    ("std/pipeline", include_str!("../../../behaviours/std/pipeline.js")),
    ("std/pipeline-at", include_str!("../../../behaviours/std/pipeline-at.js")),
    ("std/runs-kept", include_str!("../../../behaviours/std/runs-kept.js")),
    ("std/ready", include_str!("../../../behaviours/std/ready.js")),
    ("std/tests", include_str!("../../../behaviours/std/tests.js")),
    ("std/discuss", include_str!("../../../behaviours/std/discuss.js")),
    ("std/visualise", include_str!("../../../behaviours/std/visualise.js")),
    ("std/design", include_str!("../../../behaviours/std/design.js")),
    ("std/discussion", include_str!("../../../behaviours/std/discussion.js")),
    ("std/bot", include_str!("../../../behaviours/std/bot.js")),
    // Its cases and its text, each a file of its own and one text as it ships: the cases first, read by its meta.
    (
        "std/council",
        concat!(
            include_str!("../../../behaviours/std/cases/council.js"),
            "\n",
            include_str!("../../../behaviours/std/council.js")
        ),
    ),
    // Its cases, its text and how it talks it over, each a file of its own and one text as it ships: the cases first,
    // read by its meta.
    (
        "std/council-session",
        concat!(
            include_str!("../../../behaviours/std/cases/council-session.js"),
            "\n",
            include_str!("../../../behaviours/std/council-session.js"),
            "\n",
            include_str!("../../../behaviours/std/parts/council-session-talk.js"),
            "\n",
            include_str!("../../../behaviours/std/parts/council-session-captain.js")
        ),
    ),
    ("std/watch", include_str!("../../../behaviours/std/watch.js")),
    ("std/table", include_str!("../../../behaviours/std/table.js")),
    ("std/spaced", include_str!("../../../behaviours/std/spaced.js")),
    ("std/docs", include_str!("../../../behaviours/std/docs.js")),
    ("std/mockups", include_str!("../../../behaviours/std/mockups.js")),
    ("std/design-library", include_str!("../../../behaviours/std/design-library.js")),
    ("std/insights", include_str!("../../../behaviours/std/insights.js")),
    ("std/topics", include_str!("../../../behaviours/std/topics.js")),
    ("std/automations", include_str!("../../../behaviours/std/automations.js")),
    ("std/fills", include_str!("../../../behaviours/std/fills.js")),
    ("std/fill", include_str!("../../../behaviours/std/fill.js")),
    ("std/connect", include_str!("../../../behaviours/std/connect.js")),
    ("std/synced", include_str!("../../../behaviours/std/synced.js")),
    ("std/retain", include_str!("../../../behaviours/std/retain.js")),
    ("std/requests", include_str!("../../../behaviours/std/requests.js")),
    ("std/ab", include_str!("../../../behaviours/std/ab.js")),
    ("std/contest", include_str!("../../../behaviours/std/contest.js")),
    ("std/contended", include_str!("../../../behaviours/std/contended.js")),
    ("std/entry", include_str!("../../../behaviours/std/entry.js")),
    ("std/judge", include_str!("../../../behaviours/std/judge.js")),
    ("std/judge-scores", include_str!("../../../behaviours/std/judge-scores.js")),
    ("std/told", include_str!("../../../behaviours/std/told.js")),
    ("std/chain", include_str!("../../../behaviours/std/chain.js")),
    ("std/chain-wait", include_str!("../../../behaviours/std/chain-wait.js")),
    ("std/plan", include_str!("../../../behaviours/std/plan.js")),
    ("std/proposal", include_str!("../../../behaviours/std/proposal.js")),
    ("std/proposal-round", include_str!("../../../behaviours/std/proposal-round.js")),
    ("std/tutorial", include_str!("../../../behaviours/std/tutorial.js")),
    ("std/starter", include_str!("../../../behaviours/std/starter.js")),
    ("std/agent-reactions", include_str!("../../../behaviours/std/agent-reactions.js")),
    ("std/guided", include_str!("../../../behaviours/std/guided.js")),
    ("std/guided-step", include_str!("../../../behaviours/std/guided-step.js")),
    ("std/simulate", include_str!("../../../behaviours/std/simulate.js")),
    ("std/milestone", include_str!("../../../behaviours/std/milestone.js")),
    ("std/watch-workers", include_str!("../../../behaviours/std/watch-workers.js")),
    ("std/handbacks", include_str!("../../../behaviours/std/handbacks.js")),
    ("std/keep-moving", include_str!("../../../behaviours/std/keep-moving.js")),
];

/// Versions a behaviour that ships as JavaScript shipped at before, each
/// its name and the version, found still and answered by what ships now:
/// an instance begun under one goes on, with what it keeps. Each began
/// what it said for each of a list as a decision of its own (`fire-1`, …),
/// which a run begun so goes on with.
pub const WAS: &[(&str, &str)] = &[
    ("std/chain", "3"),
    ("std/chain", "4"),
    ("std/chain-wait", "6"),
    ("std/pipeline", "5"),
    ("std/pipeline", "6"),
    ("std/pipeline", "7"),
    ("std/pipeline", "8"),
    ("std/pipeline", "9"),
    ("std/pipeline", "10"),
    ("std/tests", "1"),
    ("std/tests", "2"),
    ("std/ready", "1"),
    ("std/entry", "4"),
    ("std/pipeline-at", "3"),
    ("std/environments", "2"),
    ("std/plan", "5"),
    ("std/plan", "6"),
    ("std/told", "6"),
    ("std/told", "7"),
    ("std/keep-moving", "1"),
    ("std/keep-moving", "2"),
    ("std/keep-moving", "3"),
    ("std/docs", "2"),
    ("std/proposal", "6"),
    ("std/proposal-round", "8"),
    ("std/requests", "1"),
    ("std/visualise", "1"),
    ("std/visualise", "2"),
    ("std/visualise", "3"),
    ("std/visualise", "4"),
    ("std/visualise", "5"),
    ("std/visualise", "6"),
    ("std/design", "1"),
    ("std/council", "1"),
    ("std/council", "2"),
    ("std/council", "3"),
    ("std/council", "4"),
    ("std/council", "5"),
    ("std/council", "6"),
    ("std/council", "7"),
    ("std/council", "8"),
    ("std/council", "9"),
    ("std/council", "10"),
    ("std/council", "11"),
    ("std/council", "12"),
    ("std/council", "13"),
    ("std/council", "14"),
    ("std/council-session", "1"),
    ("std/council-session", "2"),
    ("std/council-session", "3"),
    ("std/council-session", "4"),
    ("std/council-session", "5"),
    ("std/council-session", "6"),
    ("std/council-session", "7"),
    ("std/council-session", "8"),
    ("std/council-session", "9"),
    ("std/council-session", "10"),
    ("std/council-session", "11"),
    ("std/fill", "1"),
    ("std/fill", "2"),
    ("std/fill", "3"),
    ("std/fill", "4"),
    ("std/fill", "5"),
    ("std/fills", "1"),
    ("std/fills", "2"),
    ("std/fills", "3"),
    ("std/fills", "4"),
    ("std/connect", "1"),
    ("std/connect", "2"),
    // 2 is the first a guided process's gates are opened only by a person's choice (decision 0047): whatever waits at
    // one of 1's goes on as 2 says.
    ("std/guided", "1"),
    ("std/guided-step", "1"),
    ("std/milestone", "1"),
    ("std/simulate", "1"),
    ("std/synced", "1"),
    ("std/synced", "2"),
    ("std/log-feed", "3"),
    ("std/runs-kept", "1"),
    ("std/runs-kept", "2"),
    ("std/agent-reactions", "1"),
    ("std/agent-reactions", "2"),
    ("std/profile", "2"),
    ("std/starter", "1"),
];

/// Adds every behaviour that ships in Rust to `into`.
pub fn register(into: &mut Shipped) {
    into.add(Arc::new(review::Review::default()));
    for was in review::Review::was() {
        into.add(Arc::new(was));
    }
    into.add(Arc::new(round::behaviour()));
    for was in round::was() {
        into.add(Arc::new(was));
    }
    into.add(Arc::new(work::behaviour()));
    into.add(Arc::new(work::was()));
    into.add(Arc::new(turn::behaviour()));
    for was in turn::was() {
        into.add(Arc::new(was));
    }
    into.add(Arc::new(keep::behaviour()));
    into.add(Arc::new(send::behaviour()));
    into.add(Arc::new(run::behaviour()));
    into.add(Arc::new(working::behaviour()));
    for was in working::was() {
        into.add(Arc::new(was));
    }
    into.add(Arc::new(reviewing::behaviour()));
    for was in reviewing::was() {
        into.add(Arc::new(was));
    }
    into.add(Arc::new(seat::behaviour()));
    into.add(Arc::new(seat::was()));
    into.add(Arc::new(planning::behaviour()));
    for was in planning::was() {
        into.add(Arc::new(was));
    }
    into.add(Arc::new(merge_each::MergeEach::default()));
    into.add(Arc::new(merge_each::MergeEach::unheld()));
    into.add(Arc::new(merge_each::MergeEach::unseen()));
    for (name, version, kind) in merge_each::STANDS_IN {
        into.add(Arc::new(merge_each::MergeEach::standing_in(name, version, *kind)));
    }
    into.add(Arc::new(merge_train::MergeTrain::default()));
    into.add(Arc::new(merge_train::Keeper::default()));
    let (trains, keeper) = merge_train::was();
    for train in trains {
        into.add(Arc::new(train));
    }
    into.add(Arc::new(keeper));
    into.add(Arc::new(gating::Gates::default()));
    into.add(Arc::new(reroute::Reroute::default()));
    into.add(Arc::new(routes::NextColumn::default()));
    into.add(Arc::new(pool::behaviour()));
    for was in pool::was() {
        into.add(Arc::new(was));
    }
    into.add(Arc::new(cards::behaviour()));
    for was in cards::was() {
        into.add(Arc::new(was));
    }
    into.add(Arc::new(agent::behaviour()));
    into.add(Arc::new(role::behaviour()));
    into.add(Arc::new(arrangement::behaviour()));
    for was in arrangement::was() {
        into.add(Arc::new(was));
    }
    into.add(Arc::new(fleet::behaviour()));
    for was in fleet::was() {
        into.add(Arc::new(was));
    }
    into.add(Arc::new(board::behaviour()));
    for was in board::was() {
        into.add(Arc::new(was));
    }
    into.add(Arc::new(project::behaviour()));
    for was in project::was() {
        into.add(Arc::new(was));
    }
    into.add(Arc::new(later::behaviour()));
    into.add(Arc::new(asks::behaviour()));
    into.add(Arc::new(conducts::behaviour()));
    into.add(Arc::new(conducts::gated::behaviour()));
    into.add(Arc::new(conducts::again::behaviour()));
    into.add(Arc::new(conducts::paged::behaviour()));
    into.add(Arc::new(conducts::owing::behaviour()));
    into.add(Arc::new(conducts::grouped::behaviour()));
    into.add(Arc::new(conducts::fifth()));
    into.add(Arc::new(conducts::fourth()));
    into.add(Arc::new(conducts::third()));
    into.add(Arc::new(conducts::before()));
    into.add(Arc::new(conducts::was()));
}

/// Every behaviour that ships. They are made once a process, and whoever asks is handed the same ones: each is what it
/// says of itself and functions, and keeps nothing. Each node of a process made them anew, and as there came to be
/// more of them that was a twentieth of what a start takes of the processor (card 2004).
pub fn shipped() -> Shipped {
    static MADE: LazyLock<Shipped> = LazyLock::new(|| {
        let mut shipped = Shipped::new();
        register(&mut shipped);
        shipped
    });
    MADE.clone()
}
