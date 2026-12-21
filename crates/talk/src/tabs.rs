//! Personal placement of inbox lines. A page's one line can alternate
//! between a reply and a revision, even while the box is open.

use kernel::{Error, Principal, Result, Source};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::BTreeMap;

use crate::inbox::{Inbox, Kind, READ, WRITE, passed_over, takes, unread_of};
use crate::inboxed::Shown;

pub(crate) const STEP: &str = "
    CREATE TABLE IF NOT EXISTS inbox_tabs (
        owner TEXT NOT NULL,
        kind TEXT NOT NULL,
        tab TEXT NOT NULL,
        PRIMARY KEY (owner, kind)
    ) WITHOUT ROWID;
";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tab {
    Messages,
    Notifications,
}

impl Tab {
    fn name(self) -> &'static str {
        match self {
            Self::Messages => "messages",
            Self::Notifications => "notifications",
        }
    }
}

#[derive(Default, Serialize)]
pub struct Counts {
    pub messages: usize,
    pub notifications: usize,
}

fn defaults() -> BTreeMap<String, Tab> {
    use Tab::{Messages, Notifications};
    [
        Kind::Named,
        Kind::Message,
        Kind::Told,
        Kind::Commented,
        Kind::Followed,
        Kind::Following,
        Kind::Notice,
        Kind::Given,
        Kind::Decided,
        Kind::Invited,
    ]
    .into_iter()
    .map(|kind| {
        let tab = match kind {
            Kind::Notice | Kind::Following | Kind::Followed => Notifications,
            _ => Messages,
        };
        (kind.as_str().to_owned(), tab)
    })
    .chain([("followed_reply".to_owned(), Messages)])
    .collect()
}

#[derive(Serialize)]
pub struct Tabs {
    pub tabs: BTreeMap<String, Tab>,
    // A reply's sequence identifies the exact raising we checked. The
    // page may have changed again before a mark-all write takes place.
    #[serde(skip)]
    pages: BTreeMap<String, (String, bool)>,
}

impl Tabs {
    fn at(&self, kind: &str, reply: bool) -> Tab {
        self.tabs[if reply { "followed_reply" } else { kind }]
    }

    pub fn shown(&self, shown: &Shown) -> Tab {
        self.at(
            shown.line.kind.as_str(),
            shown.line.kind == Kind::Followed
                && shown.on_record.as_ref().is_some_and(|record| record.topic == "record.commented"),
        )
    }

    pub(crate) fn of(&self, row: &rusqlite::Row<'_>) -> rusqlite::Result<Option<Tab>> {
        let kind: String = row.get("kind")?;
        if kind != "followed" {
            return Ok(Some(self.at(&kind, false)));
        }
        let id: String = row.get("id")?;
        let seq: String = row.get("said_by")?;
        Ok(self
            .pages
            .get(&id)
            .filter(|(expected, _)| *expected == seq)
            .map(|(_, reply)| self.at(&kind, *reply)))
    }
}

impl Inbox {
    pub async fn tabs(&self, by: &Principal) -> Result<Tabs> {
        by.require(READ)?;
        self.choices(by).await
    }

    async fn choices(&self, by: &Principal) -> Result<Tabs> {
        let owner = by.actor();
        self.journal
            .db()
            .call(move |c| {
                let mut tabs = defaults();
                let mut query = c.prepare("SELECT kind, tab FROM inbox_tabs WHERE owner=?1")?;
                let mut rows = query.query([owner])?;
                while let Some(row) = rows.next()? {
                    let name: String = row.get(1)?;
                    tabs.insert(
                        row.get(0)?,
                        if name == "messages" { Tab::Messages } else { Tab::Notifications },
                    );
                }
                Ok(Tabs { tabs, pages: BTreeMap::new() })
            })
            .await
    }

    pub async fn set_tab(&self, by: &Principal, kind: String, tab: Tab) -> Result<()> {
        by.require(WRITE)?;
        if !defaults().contains_key(&kind) {
            return Err(Error::invalid("Choose a line kind listed by inbox tabs."));
        }
        let owner = by.actor();
        self.journal
            .write(move |writing| {
                writing.transaction().execute(
                    "INSERT OR REPLACE INTO inbox_tabs(owner,kind,tab) VALUES (?1,?2,?3)",
                    params![owner, kind, tab.name()],
                )?;
                writing.say_here(
                    "inbox.tab",
                    Source::actor(&owner).taking(Some(&takes(&owner))),
                    json!({"owner":owner,"kind":kind,"tab":tab}),
                )?;
                Ok(())
            })
            .await?;
        Ok(())
    }

    // Resolve the last page change from its own journal, including lines
    // written before tabs existed. Only filtered lists need read pages too.
    async fn placement(&self, by: &Principal, include_read: bool, all: bool) -> Result<Tabs> {
        let mut tabs = self.choices(by).await?;
        let Some(records) = self.memory.records.get() else { return Ok(tabs) };
        let owner = by.actor();
        let pages = self
            .journal
            .db()
            .call(move |c| {
                let mut query = c.prepare(
                    "SELECT id,place,said_by FROM inbox WHERE owner=?1 AND kind='followed'
                AND (?2 OR read IS NULL) AND (?3 OR away IS NULL)",
                )?;
                query
                    .query_map(params![owner, include_read, all], |row| {
                        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, String>(2)?))
                    })?
                    .collect::<rusqlite::Result<Vec<_>>>()
            })
            .await?;
        for (id, page, seq) in pages {
            let reply = records
                .said(by.clone(), page, seq.parse().unwrap_or_default())
                .await
                .is_some_and(|record| record.topic == "record.commented");
            tabs.pages.insert(id, (seq, reply));
        }
        Ok(tabs)
    }
}

impl Inbox {
    /// Says that `by` read every line of their own box that opens
    /// `place`, or with no place every line there is: those they are
    /// shown. How many were unread until now; where none was, nothing
    /// is written or said.
    pub async fn read_in(&self, by: &Principal, place: Option<&str>) -> Result<usize> {
        self.read_tab(by, place, None).await
    }

    pub async fn read_tab(&self, by: &Principal, place: Option<&str>, tab: Option<Tab>) -> Result<usize> {
        by.require(WRITE)?;
        let filter = match tab {
            Some(which) => Some((self.placement(by, false, false).await?, which)),
            None => None,
        };
        let (inbox, owner, held) = (self.clone(), by.actor(), by.scopes.clone());
        let (place, now) = (place.map(str::to_string), self.journal.now_ms());
        let wrote = self.journal.write(move |writing| {
            let transaction = writing.transaction();
            let mut unread = transaction.prepare(
                "SELECT id, kind, said_by FROM inbox WHERE owner = ?1 AND read IS NULL AND (?2 IS NULL OR place = ?2)
                 ORDER BY rowid",
            )?;
            let mut rows = unread.query(params![owner, place])?;
            let mut lines = Vec::new();
            while let Some(row) = rows.next()? {
                if let Some((tabs, which)) = &filter && tabs.of(row)? != Some(*which) {
                    continue;
                }
                lines.push(row.get(0)?);
            }
            let over = passed_over(transaction, &inbox.memory, &owner, &held, &lines)?;
            let lines: Vec<String> = lines.into_iter().filter(|id| !over.contains(id)).collect();
            let mut mark = transaction.prepare("UPDATE inbox SET read = ?2, fresh=0 WHERE id = ?1")?;
            for id in &lines {
                mark.execute(params![id, now])?;
            }
            if !lines.is_empty() {
                inbox.said_of(writing, "inbox.read", &owner, &lines, place.as_deref())?;
            }
            Ok(lines.len())
        });
        Ok(wrote.await?.0)
    }
}

impl crate::channels::Channels {
    pub async fn inbox_tab(
        &self,
        by: &Principal,
        all: bool,
        tab: Option<Tab>,
    ) -> Result<(Tabs, Vec<Shown>, Counts)> {
        by.require(READ)?;
        let tabs = self.inbox.placement(by, tab.is_some(), all).await?;
        let (owner, held, memory) = (by.actor(), by.scopes.clone(), self.inbox.memory.clone());
        let (tabs, lines, counts) = self
            .inbox
            .journal
            .db()
            .call(move |c| {
                let mut counts = Counts::default();
                let mut query = c.prepare("SELECT id,kind,said_by FROM inbox WHERE id=?1")?;
                for id in unread_of(c, &memory, &owner, &held)? {
                    match query.query_row([id], |row| tabs.of(row))? {
                        Some(Tab::Messages) => counts.messages += 1,
                        Some(Tab::Notifications) => counts.notifications += 1,
                        None => (),
                    }
                }
                let lines =
                    crate::inbox::listed(c, &memory, &owner, &held, all, tab.map(|which| (&tabs, which)))?;
                Ok((tabs, lines, counts))
            })
            .await?;
        Ok((tabs, self.shown_to(by, lines).await?, counts))
    }
}
