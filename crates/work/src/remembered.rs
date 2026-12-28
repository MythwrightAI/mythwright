//! What an agent's program remembered of a conversation, as the factory
//! keeps it to carry the conversation on (`agent.session`): its handle on
//! it, the sign-in and the kind of home it was held under, and the folder
//! it was held in.
//!
//! A program keeps what was said by the folder it was said in, so one
//! asked to carry a conversation on in another folder does not find it
//! there. That is why a turn in a card's worktree is remembered apart
//! from one in the project's own folder (by the key, `<agent>/<thread>@
//! <cwd>`), and why where it was held is kept with it: a project's folder
//! that was moved (`projects::moving`) is somewhere else, and a
//! conversation held where it was is begun again where it now is, rather
//! than asked of a program that would not find it. One a program from
//! before kept says no folder, and is carried on as it was. So is the
//! program that held it kept: another program put in its place finds
//! nothing by its handle, and begins afresh.
//!
//! What turns are taken with (`agents::turns`) reads it; it was `agents::remembered` until card 1025 made room
//! in that crate.

use std::path::Path;

use serde_json::{Value, json};

/// The home a conversation was held in, as what its program remembered of
/// it says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Home {
    /// One of the agent's own.
    Own,
    /// The one that is shown it from the home of whoever runs the daemon.
    Theirs,
    /// One of the agent's own, under a sign-in that is a folder: shown in
    /// that folder's place. A program from before was shown the folder
    /// itself and kept `own` for it, so what it held is told from what is
    /// held here, and is begun again.
    InPlace,
}

impl Home {
    fn word(self) -> &'static str {
        match self {
            Home::Own => "own",
            Home::Theirs => "theirs",
            Home::InPlace => "in place",
        }
    }
}

/// What is kept of a conversation `program` remembered, held in `at`.
pub fn keeping(session: &str, program: &str, signin: Option<&str>, home: Home, at: &Path) -> Value {
    let mut kept =
        json!({ "session": session, "program": program, "home": home.word(), "at": at.to_string_lossy() });
    if let Some(signin) = signin {
        kept["signin"] = json!(signin);
    }
    kept
}

/// What its program remembered of a conversation, as it was kept: its
/// handle on it, the sign-in it was held under, and the home it was held
/// in. What a program from before kept says
/// nothing of the home: one held under a sign-in the factory handed, or
/// of a kept channel (`of_kept`), was in a home of the agent's own, and
/// any other in the one shown it from the home of whoever runs the
/// daemon, which no turn has once it has a home of its own. So such a
/// conversation is begun again there once, and is the same done twice:
/// nothing is forgotten until a new one is kept in its place. One held in
/// another folder than `at`, where the turn is taken now, or by another
/// program than `program`, has no handle.
pub fn remembered(
    kept: Option<&Value>,
    of_kept: bool,
    at: &Path,
    program: &str,
) -> (Option<String>, Option<String>, Option<Home>) {
    let either = |own: bool| if own { Home::Own } else { Home::Theirs };
    match kept {
        None => (None, None, None),
        Some(Value::String(session)) => (Some(session.clone()), None, Some(either(of_kept))),
        Some(kept) => {
            let signin = kept["signin"].as_str().map(str::to_string);
            let held_in = match kept["home"].as_str() {
                Some(home) if home == Home::InPlace.word() => Home::InPlace,
                Some(home) => either(home == Home::Own.word()),
                None => either(signin.is_some() || of_kept),
            };
            let elsewhere = kept["at"].as_str().is_some_and(|held| Path::new(held) != at)
                || kept["program"].as_str().is_some_and(|held| held != program);
            let session = kept["session"].as_str().filter(|_| !elsewhere).map(str::to_string);
            (session, signin, Some(held_in))
        }
    }
}

/// Charge only the increase since the last report in the session actually
/// handed to the program. A lower total starts a new count.
pub fn turn_cost(turn: &str, total: Option<f64>, resumed: Option<&Value>, next: &mut Value) -> Option<f64> {
    let last = resumed.and_then(|kept| kept.get("cost"));
    let Some(total) = total else {
        if let Some(last) = last {
            next["cost"] = last.clone();
        }
        return None;
    };
    // A stop after writing the session but before saving the answer can
    // leave this very turn's total here when its output is read again.
    let before = last.and_then(|cost| {
        let field = if cost["turn"] == turn { "before" } else { "total" };
        cost[field].as_f64()
    });
    let total = total.max(0.0);
    next["cost"] = json!({"turn":turn, "total":total, "before":before});
    Some(total - before.filter(|was| *was <= total).unwrap_or_default())
}
