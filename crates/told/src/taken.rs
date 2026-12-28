//! A take (`mw blueprint take`, `mw apply --process <id> --take`): what
//! stands of a blueprint in a project moved onto what its name finds
//! there now, each instance applied again. Somebody who is no agent takes
//! as they always have, as themselves. An agent takes at once only what
//! it applied itself; what somebody else applied it asks for
//! (`behaviour::taking`, `docs/approvals.md`): an ask of its own kind, one
//! for each whom what it moves runs as, kept where the project's records
//! are and told to whoever may approve it, as a change's is, and decided
//! at the same door.
//!
//! Approved, each instance is applied again with the version asked for and
//! no other, as whoever applied it, holding what they hold now: never as
//! the agent, and never as whoever approved. The take is the agent's,
//! credited to it with the approver named (`blueprint.take.decided`,
//! `blueprint.taken`); the instance keeps its owner. Approving is one
//! write that says it owes the take, and the take is made after it and
//! written as made in another, so that a stop between the two is made up
//! as the daemon starts ([`Asks::settle_taken`]): applying again what
//! runs the version already changes nothing.

use behaviour::taking::{self, Deciding, Moved, Taking};
use kernel::approvals::{self, Status};
use kernel::{Error, Principal, PrincipalKind, Result, Source};
use rusqlite::params;
use serde_json::{Value, json};
use talk::inbox::{Kind, Tell};

use crate::asks::{Ask, Asks, COLUMNS, actor};

/// What every event of a take ask carries.
fn about(ask: &Ask, taking: &Taking) -> Value {
    let ids: Vec<&str> = taking.instances.iter().map(|one| one.id.as_str()).collect();
    json!({
        "ask": ask.id, "project": ask.project, "blueprint": taking.behaviour, "version": taking.version,
        "instances": ids, "applier": taking.applier, "asker": ask.asker().actor(),
    })
}

/// Whoever `applier` is now, holding what they hold now: a person or a
/// key of theirs, an agent, the factory or a conductor; nobody where they
/// can no longer act (stopped, taken away, a key withdrawn).
async fn now_of(asks: &Asks, applier: &Principal) -> Result<Option<Principal>> {
    let identity = &asks.studio.identity;
    Ok(match applier.kind {
        PrincipalKind::User | PrincipalKind::Agent => identity.holder(&actor(applier)).await?,
        PrincipalKind::System => Some(Principal::system()),
        PrincipalKind::Bot => Some(applier.for_later()),
        PrincipalKind::Device | PrincipalKind::Hub => None,
    })
}

impl Asks {
    /// Takes what stands of `name` in `project` (or the instance `only`)
    /// and runs another version than its name finds there now: as `by`
    /// where that is not an agent, and otherwise as this module says.
    /// `place` is where an agent asked from, for telling it what came of
    /// what it asked.
    pub async fn take(
        &self,
        by: &Principal,
        (project, name): (&str, &str),
        only: Option<&str>,
        place: Value,
    ) -> Result<Value> {
        // Before anything is looked for: one not opened is one that is not there.
        if !by.opens(project) {
            return Err(Error::not_found(format!("there is no project `{project}`")));
        }
        let engine = self.engine()?;
        let found = engine.behaviour_found(Some(project), name, None).map_err(Error::not_found)?;
        let (version, source) =
            (found.meta().version.clone(), format!("{}{}", behaviour::SOURCE, found.meta().named()));
        let filter = runner::ProcessFilter {
            project: Some(project.to_string()),
            live_only: true,
            limit: 500,
            ..runner::ProcessFilter::default()
        };
        let mut behind = Vec::new();
        for one in engine.processes(filter).await? {
            let Some((of, was)) = behaviour::of_source(&one.source) else { continue };
            if of != name || one.source == source || only.is_some_and(|only| only != one.id) {
                continue;
            }
            // What is started for one piece of work, and so ends with it, keeps what it began with.
            let stands = engine.behaviour_meta(&one.source).is_some_and(|meta| !meta.hears.is_empty());
            if stands || only.is_some() {
                behind.push((one.clone(), was.to_string()));
            }
        }
        let mut took = Vec::new();
        let mut asked = Vec::new();
        let mut left = Vec::new();
        if by.kind != PrincipalKind::Agent {
            by.require("blueprints:run")?;
        } else {
            by.require("blueprints:read")?;
        }
        let mut theirs: Vec<(Principal, Vec<Moved>)> = Vec::new();
        for (one, was) in behind {
            // A person, a key or a conductor takes as itself, as it always has; an agent what it applied itself.
            if by.kind != PrincipalKind::Agent || one.principal.actor() == by.actor() {
                match engine.apply_again(&one.id, by.clone(), false, true).await {
                    Ok(applied) => took.push(
                        json!({ "id": one.id, "key": one.key, "was": was, "took": applied.took, "changed": applied.changed }),
                    ),
                    Err(refused) if by.kind == PrincipalKind::Agent => {
                        left.push(json!({ "key": one.key, "why": refused.message }))
                    }
                    Err(refused) => return Err(refused),
                }
                continue;
            }
            let moved = Moved { id: one.id.clone(), key: one.key.clone(), was };
            match theirs.iter_mut().find(|(whose, _)| whose.actor() == one.principal.actor()) {
                Some((_, all)) => all.push(moved),
                None => theirs.push((one.principal.clone(), vec![moved])),
            }
        }
        let needs = engine.needs_of(found.meta()).unwrap_or_default();
        for (applier, mut instances) in theirs {
            // In one order however they were listed, so that the same take asked again is the same ask.
            instances.sort_by(|one, other| one.key.cmp(&other.key));
            let taking = Taking {
                behaviour: name.to_string(),
                version: version.clone(),
                source: source.clone(),
                applier: applier.actor(),
                applier_name: applier.name.clone(),
                person: applier.kind == PrincipalKind::User,
                instances,
                needs: needs.clone(),
            };
            match self.ask_take(by, project, taking.clone(), place.clone()).await {
                Ok(ask) => asked.push(json!({ "ask": ask.id, "to": ask.named, "instances": taking.keys() })),
                Err(refused) => {
                    left.extend(taking.keys().iter().map(|key| json!({ "key": key, "why": refused.message })))
                }
            }
        }
        let mut answer = json!({ "project": project, "name": name, "version": version, "instances": took });
        if by.kind == PrincipalKind::Agent {
            answer["asked"] = json!(asked);
            answer["left"] = json!(left);
        }
        Ok(answer)
    }

    /// Who may decide `taking` of `project` asked by `asker`, as things
    /// stand: why not.
    async fn may_take(
        &self,
        who: &Principal,
        (project, asker): (&str, &str),
        taking: &Taking,
    ) -> std::result::Result<(), String> {
        crate::opened::there(who, project)?;
        let covers = match taking.person {
            true => false,
            false => {
                let applier = self.applier_of(&taking.applier).await.map_err(|refused| refused.message)?;
                applier.is_some_and(|applier| applier.scopes.iter().all(|scope| who.can(scope)))
            }
        };
        let by = who.actor();
        taking::may(&Deciding {
            by: &by,
            person: who.kind == PrincipalKind::User,
            holds: who.can(taking::TAKES),
            covers,
            asker,
            applier: &taking.applier,
            applier_person: taking.person,
            applier_name: &taking.applier_name,
        })
    }

    /// Whoever an actor that applied something is now, by the actor alone.
    async fn applier_of(&self, applier: &str) -> Result<Option<Principal>> {
        if applier == "system" {
            return Ok(Some(Principal::system()));
        }
        if let Some(place) = applier.strip_prefix("conductor:") {
            let project = (place != kernel::place::FACTORY).then_some(place);
            return Ok(Some(Principal::conductor(project)));
        }
        self.studio.identity.holder(applier).await
    }

    /// Keeps `taking` as an ask of `by`'s, told to each who may decide it:
    /// the ask that waits for the same already, where there is one.
    /// Refused where nobody here may decide it.
    async fn ask_take(&self, by: &Principal, project: &str, taking: Taking, place: Value) -> Result<Ask> {
        let kept = taking.kept();
        // Kept by the first instance it moves, which is what its lines are about and open.
        let record = taking.instances.first().map(|one| one.id.clone()).unwrap_or_default();
        let waiting =
            self.found("record = ?1 AND status = 'waiting' AND kind = 'take'", record.clone()).await?;
        let asker = by.actor();
        if let Some(same) = waiting.into_iter().find(|one| {
            one.project == project
                && one.asker().actor() == asker
                && one.cells == kept
                && self.journal.now_ms() - one.at < approvals::LASTS_MS
        }) {
            return Ok(same);
        }
        let mut named = Vec::new();
        for account in self.studio.identity.accounts().await? {
            let them = self.studio.identity.principal_of(&account);
            if self.may_take(&them, (project, &asker), &taking).await.is_ok() {
                named.push(them.actor());
            }
        }
        if named.is_empty() {
            // Naming nobody: who applied it may not open the project any more, which is not the asker's to know.
            let whose = match taking.person {
                true => format!("whoever applied it may not approve it now (it takes `{}`)", taking::TAKES),
                false => {
                    "nobody here holds everything whoever applied it holds, which approving it takes".into()
                }
            };
            return Err(Error::denied(format!(
                "taking {} onto version {} is not asked: {whose}",
                taking.keys().join(", "),
                taking.version
            )));
        }
        let ask = Ask {
            id: self.journal.new_id("ask"),
            project: project.to_string(),
            record,
            collection: String::new(),
            kind: approvals::Kind::Take.as_str().to_string(),
            cells: kept,
            updated: 0,
            asker: json!({
                "kind": "agent", "id": by.id, "name": by.name, "key": by.key,
            }),
            why: String::new(),
            named,
            place,
            status: Status::Waiting.as_str().to_string(),
            decided: None,
            at: self.journal.now_ms(),
        };
        let row = ask.clone();
        let mut data = about(&ask, &taking);
        data["to"] = json!(ask.named);
        let source = Source::actor(actor(by));
        self.journal
            .records_of(Some(&ask.project))
            .write(move |writing| {
                writing.transaction().execute(
                    &format!("INSERT INTO asked ({COLUMNS}, owes) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, NULL, ?13, 'told')"),
                    params![
                        row.id,
                        row.project,
                        row.record,
                        row.collection,
                        row.kind,
                        row.cells.to_string(),
                        row.updated,
                        row.asker.to_string(),
                        row.why,
                        json!(row.named).to_string(),
                        row.place.to_string(),
                        row.status,
                        row.at
                    ],
                )?;
                writing.say("blueprint.take.asked", source, data)?;
                Ok(())
            })
            .await?;
        self.tell_take(&ask).await?;
        Ok(ask)
    }

    /// Tells each of those `ask` names, and then takes off that it owed
    /// them: told twice, a line is told once (`said_by`).
    pub(crate) async fn tell_take(&self, ask: &Ask) -> Result<()> {
        let taking = Taking::read(&ask.cells);
        let says = taking::line(&ask.asker().name, &ask.project, &taking);
        for owner in &ask.named {
            let tell = Tell {
                owner: owner.clone(),
                kind: Kind::Told,
                about: ask.record.clone(),
                place: ask.record.clone(),
                from: ask.asker().actor(),
                why: format!("asked {}", ask.id),
                says: Some(says.clone()),
                said_by: Some(ask.id.clone()),
                parts: Some(json!([{ "kind": "take", "project": ask.project, "ask": ask.id }])),
                agent: None,
                noticed: None,
                project: ask.of_project(),
            };
            self.studio.channels.inbox.tell(tell).await?;
        }
        self.delivered(ask).await
    }

    /// The version the blueprint `ask` takes finds in its project now: nothing, where none.
    pub(crate) fn finds(&self, ask: &Ask) -> String {
        let name = Taking::read(&ask.cells).behaviour;
        let found =
            self.engine.as_ref().map(|engine| engine.behaviour_found(Some(&ask.project), &name, None));
        found.and_then(|found| found.ok()).map(|found| found.meta().version.clone()).unwrap_or_default()
    }

    /// Approves `found` as `by`, which makes the take as this module says,
    /// or declines it with `why`. Asked again once it is decided, it is
    /// answered as it was decided and nothing changes.
    pub(crate) async fn decide_take(
        &self,
        by: &Principal,
        found: Ask,
        approve: bool,
        why: &str,
    ) -> Result<Ask> {
        let keeper = self.journal.records_of(Some(&found.project));
        let read = found.id.clone();
        let ask = keeper.db().call(move |connection| Self::read_one(connection, &read)).await?;
        let Some(ask) = ask.filter(|ask| ask.status() == Status::Waiting) else {
            return self.one(&found.id).await;
        };
        let taking = Taking::read(&ask.cells);
        let now = self.journal.now_ms();
        let standing = taking::stands(Status::Waiting, ask.at, (&taking.version, &self.finds(&ask)), now);
        if standing != Status::Waiting {
            let decided = json!({ "by": "system", "name": "", "at": now, "why": "" });
            return self.close_take(&ask, standing, decided, Source::actor("system")).await;
        }
        self.may_take(by, (&ask.project, &ask.asker().actor()), &taking).await.map_err(Error::denied)?;
        let decided =
            json!({ "by": actor(by), "person": by.actor(), "name": by.name, "at": now, "why": why.trim() });
        let source = Source::actor(actor(by));
        if !approve {
            return self.close_take(&ask, Status::Declined, decided, source).await;
        }
        self.close_take(&ask, Status::Approved, decided, source).await
    }

    /// Writes `ask` as `status` where it waits still, with what is said of
    /// it: one write, so that two who decide at once have one decision.
    /// Approved, it owes the take, which is made next; anything else owes
    /// telling whoever asked.
    pub(crate) async fn close_take(
        &self,
        ask: &Ask,
        status: Status,
        decided: Value,
        source: Source,
    ) -> Result<Ask> {
        let taking = Taking::read(&ask.cells);
        let mut data = about(ask, &taking);
        data["status"] = json!(status.as_str());
        data["by"] = decided["by"].clone();
        if status == Status::Declined {
            data["why"] = decided["why"].clone();
        }
        let owes = if status == Status::Approved { "take" } else { "decided" };
        let id = ask.id.clone();
        let (changed, _) = self.journal
            .records_of(Some(&ask.project))
            .write(move |writing| {
                let changed = writing.transaction().execute(
                    "UPDATE asked SET status = ?2, decided = ?3, owes = ?4 WHERE id = ?1 AND status = 'waiting'",
                    params![id, status.as_str(), decided.to_string(), owes],
                )?;
                if changed > 0 {
                    writing.say("blueprint.take.decided", source, data)?;
                }
                Ok(changed)
            })
            .await?;
        let ask = self.one(&ask.id).await?;
        if changed == 0 {
            return Ok(ask);
        }
        if ask.status() == Status::Approved {
            return self.make_take(&ask).await;
        }
        self.told_back(&ask).await?;
        Ok(ask)
    }

    /// Makes the take `ask` was approved for, where it owes it still: each
    /// instance applied again with the version asked for as whoever applied
    /// it, now; and writes what each came to, said as `blueprint.taken`
    /// naming who asked and who approved, and tells whoever asked.
    async fn make_take(&self, ask: &Ask) -> Result<Ask> {
        let engine = self.engine()?;
        let taking = Taking::read(&ask.cells);
        let mut came = Vec::new();
        for moved in &taking.instances {
            let said = |why: String| json!({ "id": moved.id, "key": moved.key, "failed": why });
            let one = match engine.process(&moved.id).await {
                Ok(one) if one.status.is_live() => one,
                Ok(_) | Err(_) => {
                    came.push(said("it no longer runs".into()));
                    continue;
                }
            };
            if one.source == taking.source {
                came.push(json!({ "id": moved.id, "key": moved.key, "changed": false }));
                continue;
            }
            if one.principal.actor() != taking.applier {
                came.push(said(format!("{} applied it again since", one.principal.name)));
                continue;
            }
            let Some(now) = now_of(self, &one.principal).await? else {
                came.push(said(format!("{} can no longer act", taking.applier_name)));
                continue;
            };
            came.push(match engine.apply_again_to(&moved.id, now, taking.source.clone()).await {
                Ok(applied) => json!({ "id": moved.id, "key": moved.key, "took": applied.took, "changed": applied.changed }),
                Err(refused) => said(refused.message),
            });
        }
        let mut decided = ask.decided.clone().unwrap_or_else(|| json!({}));
        decided["took"] = json!(came);
        let mut data = about(ask, &taking);
        data["approved_by"] = decided["by"].clone();
        data["took"] = json!(came);
        let (id, source) = (ask.id.clone(), Source::actor(decided["by"].as_str().unwrap_or("system")));
        self.journal
            .records_of(Some(&ask.project))
            .write(move |writing| {
                let changed = writing.transaction().execute(
                    "UPDATE asked SET decided = ?2, owes = 'decided' WHERE id = ?1 AND owes = 'take'",
                    params![id, decided.to_string()],
                )?;
                if changed > 0 {
                    writing.say("blueprint.taken", source, data)?;
                }
                Ok(())
            })
            .await?;
        let ask = self.one(&ask.id).await?;
        self.told_back(&ask).await?;
        Ok(ask)
    }

    /// The takes approved and not yet made as the daemon stopped, made:
    /// asked once what they are applied over is running again.
    pub async fn settle_taken(&self) -> Result<()> {
        for ask in self.found("owes = ?1", "take".into()).await? {
            self.make_take(&ask).await?;
        }
        Ok(())
    }

    /// Takes back a take its asker no longer wants.
    pub(crate) async fn withdraw_take(&self, by: &Principal, ask: &Ask) -> Result<Ask> {
        let decided = json!({ "by": actor(by), "name": by.name, "at": self.journal.now_ms(), "why": "" });
        self.close_take(ask, Status::Withdrawn, decided, Source::actor(actor(by))).await
    }

    /// What `who` is shown of a take asked for: what it moves onto which
    /// version, whom it runs as, what that version may use, how it stands,
    /// and whether they may decide it, with why not.
    pub(crate) async fn shown_take(&self, who: &Principal, ask: &Ask) -> Result<Value> {
        who.require("blueprints:read")?;
        let taking = Taking::read(&ask.cells);
        let finds = self.finds(ask);
        let standing = taking::stands(ask.status(), ask.at, (&taking.version, &finds), self.journal.now_ms());
        let decided = ask.decided.clone().unwrap_or(Value::Null);
        let may = match standing {
            Status::Waiting => self.may_take(who, (&ask.project, &ask.asker().actor()), &taking).await,
            other => Err(said_back(ask, other, decided["name"].as_str().unwrap_or_default())),
        };
        let instances: Vec<Value> = taking
            .instances
            .iter()
            .map(|one| json!({ "id": one.id, "key": one.key, "was": one.was }))
            .collect();
        Ok(json!({
            "ask": ask.id, "kind": "take", "project": ask.project, "blueprint": taking.behaviour,
            "version": taking.version, "finds": finds, "instances": instances, "needs": taking.needs,
            "applier": { "actor": taking.applier, "name": taking.applier_name },
            "asker": { "actor": ask.asker().actor(), "name": ask.asker().name },
            "status": standing.as_str(), "decided": ask.decided, "at": ask.at,
            "may": may.is_ok(), "why_not": may.err(),
        }))
    }
}

/// What whoever asked for `ask` is told it came to as `status`, decided by
/// `by`: with each instance that could not take it, and why, once taken.
pub(crate) fn said_back(ask: &Ask, status: Status, by: &str) -> String {
    let taking = Taking::read(&ask.cells);
    let decided = ask.decided.clone().unwrap_or(Value::Null);
    let said = taking::decided(status, &taking, by, decided["why"].as_str().unwrap_or_default());
    let failed: Vec<String> = decided["took"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|one| Some(format!("{} ({})", one["key"].as_str()?, one["failed"].as_str()?)))
        .collect();
    match failed.is_empty() {
        true => said,
        false => format!("{said} Not taken: {}.", failed.join(", ")),
    }
}
