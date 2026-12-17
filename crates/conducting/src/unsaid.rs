//! A conductor's word kept as owed: where it says a failure, and the
//! failures whose word it could not say there.
//!
//! A project's conductor says what failed in the channel named after its
//! project, and only as a member of it: it never joins a channel by its
//! own decision. Where that channel is there and the conductor is no
//! member, the word cannot be said, and the failure is decided `unsaid`
//! (`process.unsaid`), never `told`: kept as owed, listed by
//! `process.owed` once the conductor may speak there, said then, and
//! told over it (`process.told`) in a write of its own. A project with no
//! such channel has nowhere to say it, and its failures are told in the
//! inbox alone, as before.

use behaviours::conducts::policy::UNSAID;
use kernel::Result;
use runner::{Engine, ProcessInfo};
use serde_json::{Value, json};

use crate::Conducting;
use crate::told::a_conductor;

/// Where a conductor says what failed.
pub enum Speaks {
    /// In this channel, by its id.
    In(String),
    /// Nowhere: its place has no channel to say it in.
    Nowhere,
    /// Not now: its place has a channel, and the conductor is no member; why, as a sentence.
    NoMember(String),
}

impl Conducting {
    /// Where the conductor of `project` (None: the factory's) says what failed.
    pub(crate) async fn speaks_in(&self, project: Option<&str>) -> Result<Speaks> {
        let Some(project) = project else {
            return Ok(self.own_channel().map_or(Speaks::Nowhere, Speaks::In));
        };
        let own = talk::Channels::daemon("a conductor finds the channel it says what failed in");
        let (actor, _) = self.channels.speaking_in(Some(project));
        let found = self
            .channels
            .list(&own)
            .await?
            .into_iter()
            .find(|channel| channel.project.as_deref() == Some(project) && channel.name == project);
        Ok(match found {
            Some(channel) if channel.members.iter().any(|one| one.actor == actor) => Speaks::In(channel.id),
            Some(channel) => Speaks::NoMember(format!(
                "the conductor of `{project}` is no member of #{}, where its project's failures are said: \
                 add it there, and what is owed is said",
                channel.name
            )),
            None => Speaks::Nowhere,
        })
    }

    /// The failures of `me`'s place whose word it kept as owed, the oldest
    /// first, each with its `instance`, `name` and the `run` that failed;
    /// none while it may not speak where they are said, since nothing
    /// would be said of them yet. Those a conductor no longer live kept are
    /// its own too, as what that one left undecided is. At most `page` where
    /// one is said, and whether more are owed than that.
    pub(crate) async fn unsaid(
        &self,
        engine: &Engine,
        me: &ProcessInfo,
        page: Option<usize>,
    ) -> Result<(Vec<Value>, bool)> {
        let project = me.project.as_deref();
        let mut rows = engine.decided_in(project, UNSAID).await?;
        if project.is_none() {
            for one in self.projects.list().await? {
                rows.extend(engine.decided_in(Some(&one.id), UNSAID).await?.into_iter().filter(a_conductor));
            }
        }
        rows.sort_by_key(|row| row.created);
        let mut owed = Vec::new();
        for row in rows {
            let place = row.project.as_deref().filter(|_| !a_conductor(&row));
            if !matches!(self.speaks_in(place).await?, Speaks::In(_))
                || self.found(engine, me, &row).await.is_err()
            {
                continue;
            }
            if page.is_some_and(|page| owed.len() >= page) {
                return Ok((owed, true));
            }
            let run = engine.runs(&row.id, 1).await?.first().map(|run| run.id.clone());
            owed.push(json!({ "instance": row.id, "name": row.key, "run": run }));
        }
        Ok((owed, false))
    }
}

/// What a conductor asks once it has done a page of what it owes and more is
/// owed ([`conductor.more`]): `process.owing`, which it hears as its own, so
/// that the next page is a run of its own, never past a run's ceiling.
pub fn register(registry: &mut runner::Registry, conducting: &Conducting) {
    use behaviour::ActionSpec;
    let it = conducting.clone();
    registry.add_fn(
        ActionSpec::new(
            "conductor.more",
            "Say that the conductor asking has done a page of what it owes and more is owed (`process.owing`), which \
             it hears as its own and takes the next page up in a run of its own. Only the installed conductor.",
        )
        .output("said", "that it was said"),
        move |cx, _| -> kernel::BoxFut<'static, runner::ActionResult> {
            let it = it.clone();
            Box::pin(async move {
                let me = it.installed(&cx).await?;
                let said = json!({ "conductor": me.id, "project": me.project });
                // Said in the journal that keeps its place's events, where it hears its own.
                let journal = cx.engine().journal().of(cx.project());
                journal.emit(crate::events::OWING, cx.source(), said).await.map_err(crate::actions::failed)?;
                Ok(json!({ "said": true }))
            })
        },
    );
}
