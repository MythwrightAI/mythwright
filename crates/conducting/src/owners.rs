//! What the factory says to its owner by itself, in one place, and the
//! lists an update leaves them, each told of once.
//!
//! **A list of what an update leaves.** Some of what worked before an
//! update stops with it, on purpose, and only the owner may be told what:
//! a line that named a project would tell somebody else that it exists. So
//! the list is read by a command, by the owner alone ([`Conducting::owners`]),
//! and their inbox is told once that there is one, and the command
//! ([`Conducting::told_once`]). The line names nothing of what is on the
//! list, and not how long it is, since its kind may be told somebody in the
//! owner's place.
//!
//! **Another list** is one more [`Left`], with a word of its own that it is
//! kept under, what finds whether it has anything for the owner, and what
//! the line says; `told_once` for it where the first has it (`api`'s
//! `stopped::left_by_update`, which a start begins once its door is open);
//! and its route beside the first's, which asks `owners` before it looks
//! at anything.
//!
//! **Once, and never "never".** The line is told first and kept as told
//! after, in the factory's own journal. A start cut off between the two
//! tells it again, and finds the line there (`said_by`). What could not be
//! looked through, or found nobody to tell, is kept as nothing, and the
//! next start looks again. A list with nothing on it is kept as looked for
//! with nothing said, by a factory started new before it has an owner at
//! all: so what is loaded there later is never said to be an update's.
//!
//! **What is measured** (`update.looked.<list>`) is read by whoever reads the
//! factory's measurements (`fleet:read`): that a look ran, how long it took
//! and whether it failed, and never what it found.

use std::future::Future;

use kernel::{Error, Principal, PrincipalKind, Result};
use serde_json::json;

use crate::Conducting;

/// A line of the factory's own, to its owner.
pub(crate) struct Line {
    pub says: String,
    /// The kind of notice that says whether it is told, and whom in the owner's place.
    pub kind: &'static str,
    pub why: &'static str,
    pub about: &'static str,
    /// Which telling it is (`talk::telling::Telling::said_by`): the same told again tells nothing twice.
    pub said_by: String,
}

/// A list an update leaves the owner.
pub struct Left<F> {
    /// The word it is kept under once it is told.
    pub list: &'static str,
    /// Whether it has anything for the owner to look at now; or that it could not be looked through whole.
    pub any: F,
    /// What the line says: it names no project and nothing of one, nor how much there is.
    pub says: fn() -> String,
}

impl Conducting {
    /// Tells `owner` a line of the factory's own.
    pub(crate) async fn tell_owner(&self, owner: String, line: Line) -> Result<()> {
        let telling = talk::telling::Telling {
            to: vec![owner],
            says: line.says,
            why: line.why.into(),
            about: line.about.into(),
            place: String::new(),
            said_by: line.said_by,
            parts: Vec::new(),
            agent: String::new(),
            notice: None,
            kind: line.kind.into(),
        };
        self.channels.tell(&Principal::system(), telling).await?;
        Ok(())
    }

    /// Refuses all but the factory's owner, in a session of their own: a key
    /// of theirs may be anywhere, and whoever else holds everything is not
    /// the owner. It says nothing of what there is.
    pub async fn owners(&self, who: &Principal) -> Result<()> {
        let theirs = who.kind == PrincipalKind::User && who.key.is_none();
        if theirs && self.identity.owner().await?.is_some_and(|owner| owner == who.actor()) {
            return Ok(());
        }
        Err(Error::denied("only the factory’s owner reads this, signed in as themselves and not by a key"))
    }

    /// Tells the owner once that an update left them the list `left`, where it has anything for them.
    pub async fn told_once<F>(&self, left: Left<F>) -> Result<()>
    where
        F: Future<Output = Result<bool>>,
    {
        let key = format!("left.{}", left.list);
        if self.journal.kv_get(crate::take_up::KEPT, &key).await?.is_some() {
            return Ok(());
        }
        let began = std::time::Instant::now();
        let looked = left.any.await;
        let took = began.elapsed().as_secs_f64() * 1000.0;
        // Under no label: those are for what a blueprint measures, and people list them.
        self.journal.measure(&format!("update.looked.{}", left.list), &[], took, looked.is_ok());
        let any = looked?;
        if any {
            let Some(owner) = self.identity.owner().await? else { return Ok(()) };
            let line = Line {
                says: (left.says)(),
                kind: "update.left",
                why: "update",
                about: "",
                said_by: format!("once left by an update: {}", left.list),
            };
            self.tell_owner(owner, line).await?;
        }
        self.journal.kv_set(crate::take_up::KEPT, &key, &json!({ "any": any })).await
    }
}
