//! A card moved: to another column or within its own, asked first
//! where somebody wants to know whether it may be (`may_move`), with
//! what it was sent back with, how it came to be there, why it was
//! closed where it is moved to the last column (`typed::closing`), and
//! where it was approved for it, its approval written in the same write.

use kernel::looked::{Looked, SEEN};
use kernel::{Error, Principal, Result, Source};
use serde_json::{Value, json};
use typed::closing::{self, Closing};

use super::{Approval, Board, Item, Through, check_status, columns_of, item, lowest, told, told_as};
use crate::collections::{Collection, Record, Say};
use crate::models::{Card, MOVED, Moved};

/// How a card is moved beyond where to: the card it is to go above, what
/// is said as it is moved, how many more rounds than its stage allows it
/// is given, what the move was where it was more than a move (`kernel::worded::DID`), and why it is closed where it is moved to the board's last
/// column (nothing said is completed, or as it was).
#[derive(Clone, Copy, Debug, Default)]
pub struct Moving<'a> {
    pub before: Option<&'a str>,
    pub note: Option<&'a str>,
    pub give: u64,
    pub did: Option<&'static str>,
    pub closing: Option<&'a Closing>,
    /// Release the assignment only if the card is as it was seen, its visit and assignee with it, under the same write.
    pub release: Option<&'a Item>,
    /// The commit of its branch that whoever moves it looked at, where they named one, and where the branch is: it is
    /// moved only where they are the same, and the move says it.
    pub looked: Option<&'a Looked>,
}

// Check before a combined edit and move, and again at the write all doors use (card 1696).
fn may_give(by: &Principal, give: u64, through: Option<&Through>) -> Result<()> {
    if give > 0
        && (by.kind != kernel::PrincipalKind::User || through.is_some_and(|step| step.decided.is_some()))
    {
        return Err(Error::denied("Only a person may give a card more rounds. Move it without `give`."));
    }
    Ok(())
}

impl Board {
    /// Moves a card to a column, to the bottom unless `before` names the
    /// card it should sit above.
    pub async fn move_to(
        &self,
        id: &str,
        status: &str,
        before: Option<&str>,
        by: &Principal,
    ) -> Result<Item> {
        self.move_through(id, status, before, None, by, None).await
    }

    /// The same, for a move somebody asked for with a key they were given:
    /// the event says that key did it (`said`, `key:<id>`), and not the
    /// account the key is of, which may hold more than the key does.
    /// Whatever then asks what the mover holds is answered for the key.
    /// `give` is how many more rounds than its stage allows the move
    /// gives the card ([`crate::cards::sending`]).
    pub async fn move_said(
        &self,
        id: &str,
        status: &str,
        moving: Moving<'_>,
        by: &Principal,
        said: &str,
    ) -> Result<Item> {
        self.moved(id, status, moving, by, None, (Some(said), None)).await
    }

    /// The same, for a card approved by whoever moves it (a card passed
    /// from a told line, whose part says where it goes then): the
    /// approval is said in the write of the move, once everything the
    /// move asks has been asked, and the card is moved only where it is
    /// as `approval` saw it.
    pub async fn move_approved(
        &self,
        id: &str,
        status: &str,
        by: &Principal,
        said: &str,
        approval: &Approval<'_>,
    ) -> Result<Item> {
        let passed =
            Moving { did: Some(kernel::worded::PASSED), looked: approval.looked, ..Moving::default() };
        self.moved(id, status, passed, by, None, (Some(said), Some(approval))).await
    }

    /// The same, with what was said as it was moved (`note`: why a card in
    /// review was sent back, say), and saying which behaviour's step it was
    /// when it was one. The note goes with the event and into the card's
    /// history; it is not kept on the card.
    pub async fn move_through(
        &self,
        id: &str,
        status: &str,
        before: Option<&str>,
        note: Option<&str>,
        by: &Principal,
        through: Option<&Through>,
    ) -> Result<Item> {
        self.moved(id, status, Moving { before, note, ..Moving::default() }, by, through, (None, None)).await
    }

    /// Whether `by` may move a card to `status`, asked as a move asks it, with nothing written: said as `said`
    /// where a key moves it, and closed as `closing` says where it goes to the last column. A column a row guards
    /// is asked here too, so that a move refused leaves the card as it was; of the card with what is written on it
    /// first (`changes`), where it is changed and moved in one request.
    pub async fn may_move(
        &self,
        id: &str,
        status: &str,
        by: &Principal,
        said: Option<&str>,
        (closing, changes, give): (Option<&Closing>, &super::Changes, u64),
    ) -> Result<()> {
        by.require("board:write")?;
        may_give(by, give, None)?;
        let (board, record) = self.card(id).await?;
        check_status(&columns_of(&board), status)?;
        self.collections.steered(&board, by).await?;
        let card = Card::read(record.data);
        if card.status == status {
            return Ok(());
        }
        self.went(&board, (id, &card, status), (by, None), give == 0).await?;
        let (closed_as, _) = self.closed(&board, id, (&card, status), closing).await?;
        let closed = closed_as.as_deref();
        let mut holds = card.data();
        holds.extend(changes.cells());
        let moving = super::guarded::Move {
            card: id,
            from: Some(&card.status),
            to: status,
            closed_as: closed,
            holds: &holds,
        };
        self.guarded(&board, moving, by, (None, said)).await.map(|_| ())
    }

    pub async fn moved(
        &self,
        id: &str,
        status: &str,
        moving: Moving<'_>,
        by: &Principal,
        through: Option<&Through>,
        asked: (Option<&str>, Option<&Approval<'_>>),
    ) -> Result<Item> {
        let (moved, from) = self.moved_here(id, status, moving, by, through, asked).await?;
        // What waits on it is freed before the move is answered, once the move is kept and its turn let go of
        // (`freed`), so the board is read as it was at the move (card 1361): left to a task after the answer, a
        // `freed` chosen meanwhile decided it. Each card freed takes its own turn and is its own write with its
        // event; whoever moved it is answered whatever that comes to. Every caller waits, as none holds a turn
        // here; a journal shut at the move's own event holds this as it holds every request in flight there, and
        // a daemon stopped before it is done looks again as it starts (`Board::settle`).
        let _ = self.came_to(&moved, &from).await;
        Ok(moved)
    }

    /// The move itself, under the card's turn, with the column it was moved from.
    pub(crate) async fn moved_here(
        &self,
        id: &str,
        status: &str,
        Moving { before, note, give, did, closing, release, looked }: Moving<'_>,
        by: &Principal,
        through: Option<&Through>,
        (said, approved): (Option<&str>, Option<&Approval<'_>>),
    ) -> Result<(Item, String)> {
        by.require("board:write")?;
        may_give(by, give, through)?;
        let _turn = self.collections.changing(id).await;
        let (board, mut record) = self.card(id).await?;
        if let Some(approval) = approved {
            approval.still(&record)?;
        }
        if let Some(looked) = looked {
            looked.holds(id)?;
        }
        check_status(&columns_of(&board), status)?;
        // A move changes a record, and of a board that steers another
        // table it is asked what any change of one is.
        self.collections.steered(&board, by).await?;
        let mut card = Card::read(std::mem::take(&mut record.data));
        super::may_act(&card, by, through, id)?;
        let from = card.status.clone();
        if let Some(seen) = release
            && (seen.id != id
                || seen.status != from
                || seen.moved != card.moved
                || seen.assignee != card.assignee
                // Written since whoever releases it looked: handed back for a person, it keeps its visit and agent.
                || seen.updated != record.updated)
        {
            return Err(Error::conflict(format!("{id} changed while it was being returned.")));
        }
        // Said again of a card in the last column with nowhere else to go, why it was closed is a change of it.
        if let Some(closing) =
            closing.filter(|closing| from == status && before.is_none() && closing.is_said())
        {
            let changes = super::Changes { more: closing.fields(), ..super::Changes::default() };
            let doing = super::Doing { by, said_as: by, through, said, also: None, dry: false };
            return Ok((
                self.change(id, changes, doing).await?.expect("a change that is not dry is written"),
                from,
            ));
        }
        let (closed_as, duplicate_of) = self.closed(&board, id, (&card, status), closing).await?;
        let blockers = self.blocking(&board, (id, &card), (&from, status)).await?;
        let moves = Moved::read(&card.moved).map_or(0, |moved| moved.count);
        if through.and_then(|through| through.had).is_some_and(|had| had != moves) {
            record.data = card.data();
            return Ok((item(record), status.to_string()));
        }
        // An agent has a card worked again as often as its project says, and no more (`rounds`): what says so is on the
        // row, and goes there with the move, so that the next move is asked by it whoever has heard of this one by then.
        let counts = give == 0 && !through.is_some_and(|through| through.uncounted);
        let went = self.went(&board, (id, &card, status), (by, through), counts).await?;
        // Past a column a row guards only as the row lets it (`guarded`): asked of a move to another column alone.
        let lets = match from == status {
            true => Vec::new(),
            false => {
                let closed = closed_as.as_deref();
                let moving = super::guarded::Move {
                    card: id,
                    from: Some(&from),
                    to: status,
                    closed_as: closed,
                    holds: &card.data(),
                };
                self.guarded(&board, moving, by, (through, said)).await?
            }
        };
        // Where it goes is asked of its column alone: the card it is to
        // go above, by its id, and the one above that.
        let below = match before.filter(|before| *before != id) {
            Some(before) => self.collections.record_of(&board, before).await?.map(item),
            None => None,
        };
        let highest = |below: Option<f64>| self.collections.highest_in(&board, status, Some(id), below);
        record.position = match below.filter(|below| below.status == status) {
            // Halfway between the card it goes above and the one above that.
            Some(below) => {
                let above = highest(Some(below.position)).await?;
                (above.unwrap_or(below.position - 2.0) + below.position) / 2.0
            }
            None => lowest(highest(None).await?),
        };
        // What it was last sent back with, and what it was given, go on
        // the row in the same write; a move that gives says those words.
        let was = crate::cards::Sending { note: String::new(), sent: card.sent.clone(), given: card.given };
        let sending =
            crate::cards::sending(&columns_of(&board), (&from, status), note.unwrap_or_default(), give, was);
        (card.sent, card.given) = (sending.sent, sending.given);
        let note = Some(sending.note.as_str()).filter(|note| !note.is_empty());
        if let Some(put_back) = went.put_back {
            card.put_back = put_back;
        }
        card.status = status.to_string();
        let closed = (closed_as != closing::held(&card.more).0).then(|| closed_as.clone());
        closing::keep(&mut card.more, (closed_as, duplicate_of.clone()));
        let actor = said.map(str::to_string).unwrap_or_else(|| by.actor());
        // How it came to be there goes on the row in the write that puts
        // it there: whatever reads the row next knows it, whoever has
        // heard of the move by then. A board whose own behaviour keeps
        // something else under that name is left what it keeps.
        if release.is_some() {
            card.assignee = None;
        }
        let mut counted = None;
        if from != status && board.field(MOVED).is_some_and(|field| field.kind == "list") {
            let kind =
                if through.is_some() { "blueprint" } else { actor.split(':').next().unwrap_or_default() };
            let words = note.map(str::trim).unwrap_or_default().to_string();
            card.moved =
                Moved { from: from.clone(), by: kind.to_string(), said: words, count: moves + 1 }.kept();
            counted = Some(moves + 1);
        }
        let returned = if from != status
            && columns_of(&board).last() == Some(&from)
            && let Some(parent) = card.more.get(super::PART_OF).and_then(Value::as_str)
        {
            self.returned_part(&board, id, parent, &from).await?
        } else {
            None
        };
        record.data = card.data();
        // That it moved is kept in the write that puts it there: stopped
        // anywhere, a card is where it was said to be.
        let moved = |record: &Record| {
            let item = item(record.clone());
            // Approved, it is said first, in the same write.
            let mut says: Vec<Say> =
                approved.map(|approval| approval.says(record, by, said)).into_iter().collect();
            if from == item.status {
                let data = json!({ "id": item.id, "project": item.project, "status": item.status, "changed": ["position"], "reworded": false });
                says.push(Say::new("board.item.updated", told_as(by, through, said, data)));
                return says;
            }
            let mut data = json!({
                "id": item.id, "project": item.project, "title": item.title,
                "from": from, "to": item.status, "by": actor,
            });
            if let Some(note) = note.map(str::trim).filter(|note| !note.is_empty()) {
                data["note"] = json!(note);
            }
            // Closed as something, it says what, and the card it duplicates (`typed::closing`).
            if let Some(Some(closed_as)) = &closed {
                let of = duplicate_of.as_deref();
                data[closing::CLOSED_AS] = json!(closed_as);
                if let Some(of) = of {
                    data[closing::DUPLICATE_OF] = json!(of);
                }
                data["closed"] = json!(closing::worded(closed_as, of));
            }
            if went.uncounted || through.is_some_and(|through| through.uncounted) {
                data["uncounted"] = json!(true);
            }
            if give > 0 {
                data["given"] = json!(give);
            }
            if let Some(did) = did {
                data[kernel::worded::DID] = json!(did);
            }
            if let Some(looked) = looked {
                data[SEEN] = json!(looked.seen);
            }
            if let Some(moves) = counted {
                data["moves"] = json!(moves);
            }
            if let Some(past) = super::guarded::let_past(&lets) {
                data["let_past"] = past;
            }
            // Said only where the step's word that it went through its stage's list is taken (`guarded`).
            if let Some(commit) =
                through.filter(|through| self.goes_through(through)).and_then(|it| it.commit.clone())
            {
                data["commit"] = json!(commit);
            }
            let source = match (through, said) {
                (None, Some(said)) => (Source::actor(said), data),
                _ => told(by, through, data),
            };
            says.push(Say::new("board.item.moved", source));
            says.extend(returned.clone());
            // Begun while it waits on cards not done, as the board allows, it says so.
            if !blockers.is_empty() {
                let data = json!({
                    "id": item.id, "project": item.project, "title": item.title, "to": item.status,
                    "waits": typed::depends::waits_said(&blockers),
                    "blockers": blockers.iter().map(|(id, _)| id).collect::<Vec<_>>(),
                });
                let blocked = match (through, said) {
                    (None, Some(said)) => (Source::actor(said), data),
                    _ => told(by, through, data),
                };
                says.push(Say::new("board.item.blocked", blocked));
            }
            says
        };
        Ok((item(self.collections.put_saying(&board, record, moved).await?), from))
    }

    /// Why `card` is closed once it is moved to `to` (`typed::closing::moved`), where its board keeps it: what a move
    /// said of it is refused of a board that does not, of a move to any column but the last, and of a card it names
    /// that is not on the board.
    async fn closed(
        &self,
        board: &Collection,
        id: &str,
        (card, to): (&Card, &str),
        closing: Option<&Closing>,
    ) -> Result<closing::Held> {
        let said = closing.cloned().unwrap_or_default();
        if board.field(closing::CLOSED_AS).is_none() {
            if said.is_said() {
                return Err(Error::invalid(
                    "this board keeps no reason a card was closed: its board is applied again as the daemon starts",
                ));
            }
            return Ok(closing::held(&card.more));
        }
        let last = columns_of(board).last().cloned().unwrap_or_default();
        let was = closing::held(&card.more);
        let held = closing::moved(id, to, &last, was, &said).map_err(Error::invalid)?;
        if let Some(of) = held.1.as_deref().filter(|_| said.of.is_some())
            && self.collections.record_of(board, of).await?.is_none()
        {
            return Err(Error::invalid(format!(
                "`{of}` is no card of this board, so nothing is a duplicate of it"
            )));
        }
        Ok(held)
    }

    /// The cards `card` waits on that are not done, each with its title,
    /// where it is moved from `from` to where cards are begun on a board with
    /// dependencies; none otherwise. Refused, saying them, where the board
    /// begins no card that is blocked (`typed::depends::Start`).
    async fn blocking(
        &self,
        board: &Collection,
        (id, card): (&str, &Card),
        (from, to): (&str, &str),
    ) -> Result<Vec<(String, String)>> {
        let Some(pair) =
            typed::depends::pair(&board.fields).filter(|_| from != to && to == typed::depends::BEGUN)
        else {
            return Ok(Vec::new());
        };
        let done = columns_of(board).last().cloned().unwrap_or_default();
        let named = card.more.get(&pair.by).and_then(Value::as_array).cloned().unwrap_or_default();
        let mut blockers = Vec::new();
        for id in named.iter().filter_map(Value::as_str) {
            // One taken away blocks nothing, as the fleet reads it.
            let Some(other) = self.collections.record_of(board, id).await? else {
                // One of another board blocks it until it is in that board's last column; nothing of it is said, not
                // its id, project or title: whoever reads this card's history may not read it (cards 1079, 1119).
                if let Ok((theirs, other)) = self.card(id).await
                    && columns_of(&theirs).last() != Some(&item(other).status)
                {
                    blockers.push((String::new(), typed::depends::ELSEWHERE.to_string()));
                }
                continue;
            };
            let other = item(other);
            if other.status != done {
                blockers.push((other.id.clone(), other.title.clone()));
            }
        }
        let start = board.field(&pair.by).map(typed::depends::Start::of).unwrap_or_default();
        if !blockers.is_empty() && start == typed::depends::Start::Refuse {
            return Err(Error::conflict(typed::depends::refused(id, &blockers)));
        }
        Ok(blockers)
    }
}
