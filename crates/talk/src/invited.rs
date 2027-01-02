//! Somebody added or invited to a channel, told in their inbox (card 278).
//!
//! **How a channel's invitations go** is its own (`channels.asks_first`),
//! set by whoever manages it ([`Channels::ask_first`], `channel.invitations`):
//! added straight away, as every channel was before and is unless said, or
//! asked first. Added, a person is in the channel in the write that says
//! so, with a line in their inbox (kind `invited`, why `added`) that opens
//! it. Asked, nothing of the channel is theirs yet: an invitation is kept
//! (`channel_invites`, `channel.invited`) with a line of their inbox (why
//! `invited`) about it, from which they accept or decline it; they join
//! only on accepting it, in the write that says so.
//!
//! **An agent** is brought in straight away whatever the channel says: an
//! agent the factory starts has no inbox to accept anything from, and
//! nothing an agent does anywhere is its accepting something; the route
//! that adds people brings agents in by the agents' own door. A bot is
//! added as it always was, told nothing.
//!
//! **An invitation** waits until it is accepted, declined, withdrawn
//! (by whoever made it, or whoever manages the channel) or runs out, a
//! week after it was made ([`INVITED_FOR`]), as an invitation to register
//! does unless said: when it runs out is read from the clock as it is
//! answered, so nothing looks for the ones that have. Inviting somebody
//! who is waiting on one already answers that one. Each is told once in
//! the invitee's box, and read there once decided. Who may read one: its
//! invitee, whoever made it, and whoever reads the channel; to anybody else
//! it is not there. What is said of one takes the channel's members and
//! the invitee by name (`member:<channel>;<invitee>`), so the invitee hears
//! of an invitation to a channel kept from them.
//!
//! **A person invited to register** from a channel's dialog (`brings` of
//! the invitation, [`brings`]) is added, or asked, as the channel says
//! then, in the write that makes their account ([`Channels::arrive_in`]).
//! A channel gone since is passed over.
//!
//! An invitation goes into the Trash with its channel, and back with it
//! (`crate::trashed`), and is gone where the channel goes for good.

use journal::Writing;
use kernel::{Error, Principal, Result, Source};
use rusqlite::params;
use serde::Serialize;
use serde_json::{Value, json};

use crate::channels::{Channel, Channels, joined_of, kind_of, read_channels};
use crate::door::called;
use crate::inbox::{Kind, Tell};
use crate::kept::{READ, Reader, WRITE};

/// How long an invitation waits, as an invitation to register works unless said: a week.
pub const INVITED_FOR: i64 = 7 * 24 * 3600 * 1000;

/// The table step that lays them, at the end of the channels' list.
pub(crate) const STEP: &str = "
    ALTER TABLE channels ADD COLUMN asks_first INTEGER NOT NULL DEFAULT 0;
    CREATE TABLE channel_invites (
        id TEXT PRIMARY KEY,
        channel TEXT NOT NULL,
        invitee TEXT NOT NULL,
        name TEXT NOT NULL,
        by TEXT NOT NULL,
        by_name TEXT NOT NULL,
        made INTEGER NOT NULL,
        expires INTEGER NOT NULL,
        status TEXT NOT NULL,
        decided INTEGER,
        decided_by TEXT
    );
    CREATE INDEX channel_invites_channel ON channel_invites (channel, status);
    CREATE INDEX channel_invites_invitee ON channel_invites (invitee, status);
";

/// Why an invitee's line was told: an invitation, or that they were added.
const INVITED: &str = "invited";
const ADDED: &str = "added";

/// One invitation, as whoever may read it reads it.
#[derive(Clone, Debug, Serialize)]
pub struct Invitation {
    pub id: String,
    pub channel: String,
    /// What the channel is called: its name, or the title of one kept to its members.
    pub channel_name: String,
    pub kept: bool,
    /// Who is invited, as an actor, and by name.
    pub invitee: String,
    pub name: String,
    /// Who invited them, as an actor, and by name.
    pub by: String,
    pub by_name: String,
    pub made: i64,
    pub expires: i64,
    /// `waiting`, `accepted`, `declined`, `withdrawn`, or `expired` where one waiting has run out.
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decided: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decided_by: Option<String>,
}

/// What adding a person to a channel came to.
#[derive(Debug)]
pub enum Invited {
    /// They are in it.
    Added(Box<Channel>),
    /// It asks first: they are invited.
    Asked(Box<Invitation>),
}

const COLUMNS: &str = "i.id, i.channel, COALESCE(CASE WHEN c.kept THEN c.title END, c.name), c.kept, i.invitee, \
                       i.name, i.by, i.by_name, i.made, i.expires, i.status, i.decided, i.decided_by";

fn read(row: &rusqlite::Row<'_>, now: i64) -> rusqlite::Result<Invitation> {
    let (status, expires): (String, i64) = (row.get(10)?, row.get(9)?);
    Ok(Invitation {
        id: row.get(0)?,
        channel: row.get(1)?,
        channel_name: row.get(2)?,
        kept: row.get(3)?,
        invitee: row.get(4)?,
        name: row.get(5)?,
        by: row.get(6)?,
        by_name: row.get(7)?,
        made: row.get(8)?,
        expires,
        status: if status == "waiting" && expires <= now { "expired".to_string() } else { status },
        decided: row.get(11)?,
        decided_by: row.get(12)?,
    })
}

/// The invitation `id`, as its row is in the write or read under way.
fn invitation_of(
    connection: &rusqlite::Connection,
    id: &str,
    now: i64,
) -> rusqlite::Result<Option<Invitation>> {
    journal::optional(connection.query_row(
        &format!(
            "SELECT {COLUMNS} FROM channel_invites i JOIN channels c ON c.id = i.channel WHERE i.id = ?1"
        ),
        [id],
        |row| read(row, now),
    ))
}

/// What one that is not there, or is kept from whoever asks, answers.
fn missing(id: &str) -> Error {
    Error::not_found(format!("there is no invitation `{id}`"))
}

/// What an invitation that has been decided answers whoever would decide it again.
fn decided_already(invitation: &Invitation) -> Error {
    let what = match invitation.status.as_str() {
        "expired" => format!(
            "it ran out a week after it was made: {} invites them again where they are still wanted",
            invitation.by_name
        ),
        status => format!("it was {status}, and is decided once"),
    };
    Error::conflict(format!("the invitation to {} is no longer waiting: {what}", hashed(invitation)))
}

fn hashed(invitation: &Invitation) -> String {
    if invitation.kept {
        format!("`{}`", invitation.channel_name)
    } else {
        format!("#{}", invitation.channel_name)
    }
}

/// What is said of an invitation beside what each event of it says.
fn said(invitation: &Invitation, channel: &Channel, mut data: Value) -> Value {
    data["channel"] = json!(invitation.channel);
    data["name"] = json!(channel.name);
    data["invitation"] = json!(invitation.id);
    data["invitee"] = json!(invitation.invitee);
    data["invitee_name"] = json!(invitation.name);
    if let Some(project) = &channel.project {
        data["project"] = json!(project);
    }
    data
}

/// What an invitation to register keeps of the channels it brings whoever
/// it lets in, made by `by`: nothing for none (`people::arriving`).
pub fn brings(by: &Principal, channels: &[String]) -> Option<String> {
    (!channels.is_empty())
        .then(|| json!({ "by": by.actor(), "by_name": by.name, "channels": channels }).to_string())
}

/// In the write under way: `actor` (called `name`) added to `channel` by
/// `by` (called `by_name`), with the line of their box that says so.
/// Whether they were not in it already.
fn add_in(
    writing: &mut Writing<'_>,
    inbox: &crate::Inbox,
    channel: &Channel,
    (actor, name): (&str, &str),
    (by, by_name): (&str, &str),
    now: i64,
    listens: bool,
) -> rusqlite::Result<bool> {
    let added = writing.transaction().execute(
        "INSERT OR IGNORE INTO channel_members (channel, member, name, joined, listens) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![channel.id, actor, name, now, listens],
    )?;
    if added == 0 {
        return Ok(false);
    }
    let member = crate::channels::Member { actor: actor.into(), name: name.into(), listens, manages: false };
    let source = Source::actor(by).taking(channel.takes(&[actor]).as_deref());
    writing.say_here("channel.joined", source, joined_of(channel, &member))?;
    crate::inboxed::tell_joined(writing, inbox, channel, actor, now)?;
    // Whoever comes into a conversation has the conversation itself in their box (`tell_joined`), and nothing more.
    if kind_of(actor) == "user" && actor != by && !channel.conversation {
        let says = format!("{by_name} added you to {}", called(channel));
        let tell = told(actor, &channel.id, &channel.id, by, ADDED, says, Some(format!("added {now}")));
        inbox.tell_in(writing, &tell, now)?;
    }
    Ok(true)
}

/// In the write under way: `actor` (called `name`) invited to `channel` by
/// `by` (called `by_name`), with the line of their box that asks them.
fn invite_in(
    writing: &mut Writing<'_>,
    inbox: &crate::Inbox,
    channel: &Channel,
    (actor, name): (&str, &str),
    (by, by_name): (&str, &str),
    now: i64,
) -> rusqlite::Result<Invitation> {
    let id = kernel::id::new("cinv", now);
    writing.transaction().execute(
        "INSERT INTO channel_invites (id, channel, invitee, name, by, by_name, made, expires, status)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 'waiting')",
        params![id, channel.id, actor, name, by, by_name, now, now + INVITED_FOR],
    )?;
    let invitation =
        invitation_of(writing.transaction(), &id, now)?.ok_or(rusqlite::Error::QueryReturnedNoRows)?;
    let source = Source::actor(by).taking(channel.takes(&[actor]).as_deref());
    let data =
        said(&invitation, channel, json!({ "by": by, "by_name": by_name, "expires": invitation.expires }));
    writing.say_here("channel.invited", source, data)?;
    let says = format!("{by_name} invited you to {}: you join it once you accept", called(channel));
    inbox.tell_in(writing, &told(actor, &id, &channel.id, by, INVITED, says, None), now)?;
    Ok(invitation)
}

fn told(
    owner: &str,
    about: &str,
    place: &str,
    from: &str,
    why: &str,
    says: String,
    said_by: Option<String>,
) -> Tell {
    Tell {
        owner: owner.into(),
        kind: Kind::Invited,
        about: about.into(),
        place: place.into(),
        from: from.into(),
        why: why.into(),
        says: Some(says),
        said_by,
        parts: None,
        agent: None,
        noticed: None,
        project: None,
    }
}

/// In the write that decides `invitation`: whoever made it told in their box where it was declined, or withdrawn by
/// somebody else (card 1349). Only that is said, to them alone: it asks nothing of them and is said nowhere in the
/// channel. Told once; read while they read the channel, and passed over while they do not (`inbox::passed_over`), as
/// the invitation is the channel's once made.
fn tell_maker(
    writing: &mut Writing<'_>,
    inbox: &crate::Inbox,
    invitation: &Invitation,
    channel: &Channel,
    by: &Principal,
    now: i64,
) -> rusqlite::Result<()> {
    let (maker, decider) = (invitation.by.as_str(), by.actor());
    if maker == decider || !crate::inbox::owns(maker) {
        return Ok(());
    }
    let says = match invitation.status.as_str() {
        "declined" => format!("{} declined your invitation to {}", invitation.name, called(channel)),
        "withdrawn" => {
            format!("{} withdrew your invitation of {} to {}", by.name, invitation.name, called(channel))
        }
        _ => return Ok(()),
    };
    let why = invitation.status.as_str();
    let once = Some(format!("{why} {}", invitation.id));
    inbox.tell_in(writing, &told(maker, &invitation.id, &channel.id, &decider, why, says, once), now)?;
    Ok(())
}

/// The invitee's line of `invitation`, read in the write that decides it: it waits on nothing any more.
fn line_read(
    writing: &mut Writing<'_>,
    inbox: &crate::Inbox,
    invitation: &Invitation,
    now: i64,
) -> rusqlite::Result<()> {
    let line: Option<String> = journal::optional(writing.transaction().query_row(
        "SELECT id FROM inbox WHERE owner = ?1 AND kind = 'invited' AND about = ?2 AND read IS NULL",
        [&invitation.invitee, &invitation.id],
        |row| row.get(0),
    ))?;
    if let Some(line) = line {
        writing.transaction().execute("UPDATE inbox SET read = ?2 WHERE id = ?1", params![line, now])?;
        let channel = Some(invitation.channel.as_str());
        inbox.said_in(writing, "inbox.read", &invitation.invitee, &[line], channel, channel)?;
    }
    Ok(())
}

impl Channels {
    /// Has the channel `reader` is leave to write in ask first (`asks`) or
    /// add whoever is added straight away, as `by`, who manages it. One that
    /// says so already is as it was, and nothing is said.
    pub async fn ask_first(
        &self,
        reader: &Reader,
        channel: &str,
        asks: bool,
        by: &Principal,
    ) -> Result<Channel> {
        reader.writing()?;
        let _turn = self.memory.changing().await;
        let found = self.get(reader, channel).await?;
        crate::managed::may_manage(&found, by)?;
        if found.asks_first == asks {
            return Ok(found);
        }
        let (row, by_now) = (found.clone(), by.clone());
        let wrote = self.journal.write(move |writing| {
            writing
                .transaction()
                .execute("UPDATE channels SET asks_first = ?2 WHERE id = ?1", params![row.id, asks])?;
            let source = Source::actor(by_now.actor()).taking(row.takes(&[]).as_deref());
            let mut data = json!({
                "channel": row.id, "name": row.name, "asks_first": asks, "by": by_now.actor(), "by_name": by_now.name,
            });
            if let Some(project) = &row.project {
                data["project"] = json!(project);
            }
            writing.say_here("channel.invitations", source, data)?;
            Ok(())
        });
        wrote.await?;
        self.get(reader, &found.id).await
    }

    /// Adds the person `actor` (called `name`) to the channel `reader` is
    /// leave to write in, as `by`: straight away, told in their box, or,
    /// where the channel asks first, invited, which they accept or decline
    /// from their box. Somebody waiting on an invitation there already is
    /// answered that one. A bot, and whoever adds themselves, is added as
    /// ever, told nothing.
    pub async fn invite(
        &self,
        reader: &Reader,
        channel: &str,
        actor: &str,
        name: &str,
        by: &Principal,
    ) -> Result<Invited> {
        reader.writing()?;
        let by_actor = by.actor();
        if kind_of(actor) != "user" || actor == by_actor {
            self.join(reader, channel, actor, name).await?;
            return Ok(Invited::Added(Box::new(self.get(reader, channel).await?)));
        }
        let _turn = self.memory.changing().await;
        let found = self.get(reader, channel).await?;
        if found.has(actor) {
            return Err(Error::conflict(format!("{name} is in {} already", called(&found))));
        }
        let (row, inbox, now) = (found.clone(), self.inbox.clone(), self.journal.now_ms());
        let (who, by_name) = ((actor.to_string(), name.to_string()), by.name.clone());
        let wrote = self.journal.write(move |writing| {
            let them = (who.0.as_str(), who.1.as_str());
            if !row.asks_first {
                add_in(writing, &inbox, &row, them, (&by_actor, &by_name), now, true)?;
                return Ok(None);
            }
            let waiting = journal::optional(writing.transaction().query_row(
                "SELECT id FROM channel_invites WHERE channel = ?1 AND invitee = ?2 AND status = 'waiting' AND expires > ?3",
                params![row.id, them.0, now],
                |found| found.get::<_, String>(0),
            ))?;
            match waiting {
                Some(id) => invitation_of(writing.transaction(), &id, now),
                None => invite_in(writing, &inbox, &row, them, (&by_actor, &by_name), now).map(Some),
            }
        });
        match wrote.await?.0 {
            Some(invitation) => Ok(Invited::Asked(Box::new(invitation))),
            None => {
                self.memory.joined(&found.id, actor);
                Ok(Invited::Added(Box::new(self.get(reader, &found.id).await?)))
            }
        }
    }

    /// What whoever adds `name` to `channel` is told where `name` does not open it now: in it or invited, they are
    /// shown nothing of it until they open its project or its workspace, and whoever added them would wait on an
    /// answer that cannot come. Nothing where they open it, or where the factory keeps no account of who opens what.
    pub fn unopened_by(&self, channel: &Channel, actor: &str, name: &str) -> Option<String> {
        let opens = self.journal.opens_now(actor)?;
        if self.journal.opens_channel(&opens, &channel.id).unwrap_or_default() {
            return None;
        }
        let of = match &channel.project {
            Some(project) => format!("the project `{project}`, which they do not open"),
            None => "a workspace they are not a member of".to_string(),
        };
        let called = called(channel);
        Some(format!(
            "{name} cannot open {called} yet: it is of {of}. They are told of this once they are let in"
        ))
    }

    /// The invitations of the channel `reader` is leave to read that wait, oldest first.
    pub async fn invitations(&self, reader: &Reader, channel: &str) -> Result<Vec<Invitation>> {
        let found = self.get(reader, channel).await?;
        let now = self.journal.now_ms();
        self.journal
            .db()
            .call(move |connection| {
                let mut waiting = connection.prepare(&format!(
                    "SELECT {COLUMNS} FROM channel_invites i JOIN channels c ON c.id = i.channel
                     WHERE i.channel = ?1 AND i.status = 'waiting' AND i.expires > ?2 ORDER BY i.made, i.rowid"
                ))?;
                waiting.query_map(params![found.id, now], |row| read(row, now))?.collect()
            })
            .await
    }

    /// The invitation `id`, for its invitee, once they open the channel's
    /// place, and whoever reads its channel; to anybody else, not there. Whoever made it reads it as one of those:
    /// it is the channel's once made (card 1349).
    pub async fn invitation(&self, id: &str, by: &Principal) -> Result<Invitation> {
        by.require(READ)?;
        let (now, lookup) = (self.journal.now_ms(), id.to_string());
        let invitation =
            self.journal.db().call(move |connection| invitation_of(connection, &lookup, now)).await?;
        let Some(invitation) = invitation else { return Err(missing(id)) };
        let theirs = invitation.invitee == by.actor()
            && self.journal.opens_channel(&by.opens, &invitation.channel).unwrap_or_default();
        if theirs || self.may_read(&invitation.channel, by).await.is_ok() {
            return Ok(invitation);
        }
        Err(missing(id))
    }

    /// Whether `by` may withdraw an invitation `maker` made to `channel`: whoever manages the channel, or its maker
    /// while they may still write there, as they could when they made it (card 1349). It is the channel's once made:
    /// one whose maker has left a channel kept to its members stands, and is its managers' to withdraw.
    pub async fn may_withdraw(&self, channel: &Channel, maker: &str, by: &Principal) -> bool {
        crate::managed::manages(channel, by)
            || (maker == by.actor() && self.may_write(&channel.id, by).await.is_ok())
    }

    /// `by` accepts their invitation `id`, and is in its channel from that write.
    pub async fn accept(&self, id: &str, by: &Principal) -> Result<Invitation> {
        self.decide(id, by, "accepted").await
    }

    /// `by` declines their invitation `id`: they are not in its channel.
    pub async fn decline(&self, id: &str, by: &Principal) -> Result<Invitation> {
        self.decide(id, by, "declined").await
    }

    /// `by`, who manages the channel of the invitation `id`, or made it and may still write there, withdraws it.
    pub async fn withdraw_invitation(&self, id: &str, by: &Principal) -> Result<Invitation> {
        self.decide(id, by, "withdrawn").await
    }

    async fn decide(&self, id: &str, by: &Principal, to: &'static str) -> Result<Invitation> {
        by.require(WRITE)?;
        let _turn = self.memory.changing().await;
        let invitation = self.invitation(id, by).await?;
        let actor = by.actor();
        let channel = self.row(&invitation.channel).await?;
        match to {
            "withdrawn" if !self.may_withdraw(&channel, &invitation.by, by).await => {
                return Err(Error::denied(format!(
                    "an invitation is withdrawn by whoever manages {}, or by whoever made it, {}, while they may \
                     still write there",
                    called(&channel),
                    invitation.by_name
                )));
            }
            "accepted" | "declined" if invitation.invitee != actor => {
                return Err(Error::denied(format!(
                    "the invitation to {} is {}'s to accept or decline, and nobody else's",
                    called(&channel),
                    invitation.name
                )));
            }
            _ => {}
        }
        if invitation.status != "waiting" && !(to == "declined" && invitation.status == "expired") {
            return Err(decided_already(&invitation));
        }
        let (row, inbox, now, by_now) =
            (channel.clone(), self.inbox.clone(), self.journal.now_ms(), by.clone());
        let wrote = self.journal.write(move |writing| {
            let decided = writing.transaction().execute(
                "UPDATE channel_invites SET status = ?2, decided = ?3, decided_by = ?4
                 WHERE id = ?1 AND status = 'waiting' AND (?2 = 'declined' OR expires > ?3)",
                params![invitation.id, to, now, by_now.actor()],
            )?;
            let Some(now_is) = invitation_of(writing.transaction(), &invitation.id, now)? else {
                return Ok(None);
            };
            if decided == 0 {
                return Ok(Some(now_is));
            }
            if to == "accepted" {
                let them = (invitation.invitee.as_str(), invitation.name.as_str());
                add_in(writing, &inbox, &row, them, (&invitation.invitee, &invitation.name), now, true)?;
            }
            let source = Source::actor(by_now.actor()).taking(row.takes(&[&invitation.invitee]).as_deref());
            let data =
                said(&now_is, &row, json!({ "status": to, "by": by_now.actor(), "by_name": by_now.name }));
            writing.say_here("channel.invitation", source, data)?;
            line_read(writing, &inbox, &now_is, now)?;
            tell_maker(writing, &inbox, &now_is, &row, &by_now, now)?;
            Ok(Some(now_is))
        });
        let Some(now_is) = wrote.await?.0 else { return Err(missing(id)) };
        if now_is.status != to {
            return Err(decided_already(&now_is));
        }
        if to == "accepted" {
            self.memory.joined(&channel.id, &now_is.invitee);
        }
        Ok(now_is)
    }

    /// What brings whoever an invitation to register names a channel for into it as their account is made
    /// (`people::Arriving`): held apart from the channels, which hold what holds the accounts.
    pub fn arrivals(&self) -> Arrivals {
        Arrivals { inbox: self.inbox.clone() }
    }
}

/// What brings a person invited to register from a channel into it ([`Channels::arrivals`]).
pub struct Arrivals {
    inbox: crate::Inbox,
}

impl Arrivals {
    /// Join an open channel under the membership turn held by the caller.
    /// A local place hears addressed messages without becoming a listener.
    pub fn place_in(
        &self,
        writing: &mut Writing<'_>,
        id: &str,
        project: &str,
        name: &str,
        by: &str,
    ) -> rusqlite::Result<bool> {
        let Some(channel) =
            read_channels(writing.transaction(), "WHERE id=?1 AND project=?2 AND kept=0", &[id, project])?
                .into_iter()
                .next()
        else {
            return Ok(false);
        };
        let actor = format!("agent:{name}");
        if add_in(writing, &self.inbox, &channel, (&actor, name), (by, by), writing.ts(), false)? {
            let arrivals = Self { inbox: self.inbox.clone() };
            writing.once_kept(move || arrivals.arrived(&actor, &[channel.id]));
        }
        Ok(true)
    }

    /// The turn at changing who is in anything, for what changes it in
    /// another's write (`people::Arriving`): taken before that write, and
    /// kept until [`Arrivals::arrived`] is told.
    pub fn membership_turn(&self) -> std::sync::Arc<tokio::sync::Mutex<()>> {
        self.inbox.memory.changing.clone()
    }

    /// In the write that makes the account of `member` (called `name`):
    /// each channel `brings` names ([`brings`]) that is there, added to or
    /// asked to join as it says now. The channels kept to their members
    /// they were added to, for [`Arrivals::arrived`].
    pub fn arrive_in(
        &self,
        writing: &mut Writing<'_>,
        brings: &str,
        member: &str,
        name: &str,
        now: i64,
    ) -> rusqlite::Result<Vec<String>> {
        let brings: Value = serde_json::from_str(brings).unwrap_or_default();
        let by = (brings["by"].as_str().unwrap_or_default(), brings["by_name"].as_str().unwrap_or_default());
        let mut kept = Vec::new();
        for id in brings["channels"].as_array().into_iter().flatten().filter_map(Value::as_str) {
            let Some(channel) =
                read_channels(writing.transaction(), "WHERE id = ?1", &[id])?.into_iter().next()
            else {
                continue;
            };
            if channel.asks_first {
                invite_in(writing, &self.inbox, &channel, (member, name), by, now)?;
            } else if add_in(writing, &self.inbox, &channel, (member, name), by, now, true)? && channel.kept {
                kept.push(channel.id);
            }
        }
        Ok(kept)
    }

    /// In the write that makes an invitation to register, known by `id`, that brings `brings`: each channel it names
    /// told so (`crate::registering`, card 1349).
    pub fn invited_in(&self, writing: &mut Writing<'_>, brings: &str, id: &str) -> rusqlite::Result<()> {
        crate::registering::made_in(writing, brings, id)
    }

    /// After that write: whoever arrived is remembered in the kept channels they were added to.
    pub fn arrived(&self, member: &str, kept: &[String]) {
        for channel in kept {
            self.inbox.memory.joined(channel, member);
        }
    }
}
