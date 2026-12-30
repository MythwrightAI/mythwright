//! Turns: the queue, the worker that runs them, and the dispatcher that
//! turns channel messages into them.

use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use journal::{Prepared, optional};
use kernel::{Cancel, Error, Result, Source, whole};
use serde_json::json;
use tokio::sync::{mpsc, oneshot};

use hosting::kept;

use crate::adapter::Turn;
use crate::filed::NTH;
use crate::kept::Asked;
use crate::running::Kept;
use crate::together::{Answer, Unbegun};
use crate::{Agents, Slot};
use deciding::chosen::{decision, without_decision};
use kernel::remembered::{Home, keeping, remembered, turn_cost};

/// Where a turn waiting comes among the others in `order`, as SQL orders
/// rows of `turns` before which of all each is: `kernel::queues::Order::rank`,
/// the smaller first, and nothing for the oldest first.
fn ranked(order: kernel::queues::Order) -> &'static str {
    use kernel::queues::Order;
    match order {
        Order::Oldest => "",
        Order::PeopleFirst => "NOT (kind = 'message' AND coalesce(asking, '') = ''), ",
        Order::CardsFirst => "(kind = 'message' AND coalesce(asking, '') = ''), ",
    }
}

pub(crate) use slotted::turns::{MOST_RESTARTS, TURN, read_turn};
pub use slotted::turns::{TurnInfo, TurnRequest};

/// Whether a program that went on without the daemon has yet to end.
fn still_at_work(files: &kept::Files, hosting: &hosting::Hosting) -> bool {
    kept::KeptProgram::found(files, hosting.watch()).is_some_and(|process| !process.has_ended())
}

impl Agents {
    /// Where a slot's program is run: its project's directory, or `cwd`
    /// within it when a turn is to be taken somewhere of its own there.
    /// The sentence says why not, for whoever asked for the turn.
    ///
    /// One that works in no project works in the folder that is its
    /// own, and for a turn of the kept channel `kept` in the one that is
    /// its own for that channel (`crate::kept`).
    pub(crate) fn workdir(
        &self,
        slot: &Slot,
        cwd: Option<&str>,
        kept: Option<&str>,
    ) -> std::result::Result<PathBuf, String> {
        let base = match (&slot.project, kept) {
            (Some(project), _) => self
                .inner
                .studio
                .projects
                .dir_of(project)
                .ok_or_else(|| format!("its project `{project}` is gone"))?,
            (None, None) => self.inner.config.home.join(&slot.name),
            (None, Some(kept)) => {
                self.place_made(&slot.name, kept, "")?;
                self.place_for(&slot.name, kept)
            }
        };
        let Some(cwd) = cwd else { return Ok(base) };
        let Some(project) = &slot.project else {
            return Err(format!(
                "`cwd` is a directory of the agent's project, and `{}` works in none",
                slot.name
            ));
        };
        let within = Path::new(cwd).components().all(|part| matches!(part, Component::Normal(_)));
        if !within {
            return Err(format!(
                "`cwd` is a directory within the project `{project}`, written from its top, such as                  `.lanes/{project}-1`; `{cwd}` would leave it"
            ));
        }
        let dir = base.join(cwd);
        // What is there may lead out of the project all the same.
        let inside = whole::whole(&dir).ok().zip(whole::whole(&base).ok());
        match inside {
            Some((dir, base)) if dir.is_dir() && whole::within(&dir, &base) => Ok(dir),
            Some((dir, _)) if dir.is_dir() => {
                Err(format!("`cwd` is a directory within the project `{project}`; `{cwd}` leads out of it"))
            }
            _ => Err(format!("the project `{project}` has no directory `{cwd}` to work in")),
        }
    }

    /// Queues a turn and returns its id. The slot's worker is woken, or
    /// started if it has none.
    pub async fn enqueue(&self, request: TurnRequest) -> Result<String> {
        let _held = self.inner.choosing.lock().await;
        self.enqueue_chosen(request).await
    }

    /// The same, for whoever holds `choosing` already: having chosen who
    /// the work goes to, and not let go since.
    pub(crate) async fn enqueue_chosen(&self, request: TurnRequest) -> Result<String> {
        self.enqueue_saying(request, None).await
    }

    /// The same, saying in the write that queues it that a name said asked it, where one did (`crate::named`).
    pub(crate) async fn enqueue_saying(
        &self,
        request: TurnRequest,
        named: Option<crate::named::Named>,
    ) -> Result<String> {
        self.enqueue_as(request, named, false).await
    }

    /// The same for a seat of a review or a council (`crate::seated`), which may be an external agent's: its turn
    /// waits in its box, nothing started, until it answers it, its time runs out or it is called off.
    pub(crate) async fn enqueue_seat(&self, request: TurnRequest) -> Result<String> {
        self.enqueue_as(request, None, true).await
    }

    async fn enqueue_as(
        &self,
        request: TurnRequest,
        named: Option<crate::named::Named>,
        seat: bool,
    ) -> Result<String> {
        let slot = self.slot(&request.slot).await?;
        // No turn is ever queued for one this factory does not start, but a seat: a turn is a program started, and
        // a seat's is the agent's own to answer.
        if slot.external() && !seat {
            return Err(Error::conflict(crate::external::not_given(&slot.name)));
        }
        if !slot.active {
            return Err(Error::conflict(format!("the agent `{}` has been stopped", slot.name)));
        }
        if slot.leaving {
            return Err(Error::conflict(format!(
                "the agent `{}` is leaving: it finishes what it has in hand and takes no more",
                slot.name
            )));
        }
        if let Some(asker) = request.asked_by.as_deref() {
            self.may_be_asked(&slot, asker).await?;
        }
        // No turn is queued that would answer in an archived channel: nothing is said there. Asked of memory, and of
        // nothing where no channel is archived.
        let archived = |named: &str| self.inner.studio.channels.archived_name(named);
        if let Some(channel) = request.channel.as_deref().and_then(archived) {
            return Err(Error::conflict(format!(
                "#{channel} is archived, and nobody is asked anything in an archived channel: whoever may write in it \
                 gives it back first (`{} channel unarchive {channel}`)",
                brand::CLI
            )));
        }
        // A turn of a channel kept to its members is its members' agent's to take, behind a wall: asked of nothing
        // where none is kept.
        let kept = self.kept_of(request.channel.as_deref(), &request.thread).await;
        if let Err(refused) = self.may_ask(&slot, kept.as_deref()) {
            // One that may be in no kept channel as things stand has left it before it is asked anything there.
            if kept.is_some() {
                self.out_of_kept(&slot).await;
            }
            return Err(refused);
        }
        // An agent that has had as much on a card as the card's Members allow is asked nothing more there, and the
        // card says so, once.
        if let Some((card, why)) = self.stops_on(&slot.name, &request.thread).await {
            if !request.thread.starts_with(crate::carded::THREAD) {
                let agents = self.clone();
                let said = why.clone();
                self.spawn(async move { agents.say_stopped(&card, &said).await });
            }
            return Err(Error::conflict(why));
        }
        let (id, thread) = (self.inner.journal.new_id("turn"), request.thread.clone());
        let slot = self.placed(slot, request.place.as_deref());
        let nth = self.queue(&id, request, &slot, (kept, named)).await?;
        self.was_given(&slot.name, nth);
        self.kept_promise(&thread, &slot.name);
        self.wake(&slot.name);
        Ok(id)
    }

    pub(crate) fn wake(&self, slot: &str) {
        // One this factory does not start has no worker: what waits for it is its own to answer, held to its time
        // (`crate::seated`).
        if self.inner.hand.outside(&format!("agent:{slot}")) {
            let (agents, slot) = (self.clone(), slot.to_string());
            self.spawn(async move { agents.waits_outside(&slot).await });
            return;
        }
        let mut workers = self.inner.workers.lock().expect("agents lock");
        if let Some(worker) = workers.get(slot)
            && worker.send(()).is_ok()
        {
            return;
        }
        let (wake, woken) = mpsc::unbounded_channel();
        let _ = wake.send(());
        workers.insert(slot.to_string(), wake);
        drop(workers);
        let (agents, slot) = (self.clone(), slot.to_string());
        self.spawn(async move { agents.work(slot, woken).await });
    }

    pub async fn turn(&self, id: &str) -> Result<TurnInfo> {
        let lookup = id.to_string();
        let asked = move |connection: &mut rusqlite::Connection| {
            optional(connection.query_row_kept(
                &format!("SELECT {TURN} FROM turns WHERE id = ?1"),
                [&lookup],
                read_turn,
            ))
        };
        let found = self.of_each(self.may_keep(id), asked).await?.into_iter().flatten().next();
        found.ok_or_else(|| Error::not_found(format!("there is no turn `{id}`")))
    }

    /// A slot's turns, newest first: from each file that holds any of
    /// them, put together by which turn of all each is.
    pub async fn turns(&self, slot: &str, limit: usize) -> Result<Vec<TurnInfo>> {
        // What an agent of the name that was taken away was asked is not this one's work (`crate::removed`).
        let since = self.since(slot).await;
        self.turns_where(slot, limit, since, |_| true).await
    }

    /// The last `limit` turns of `slot` that come after `since` and `is` says are there, by where each row says it was
    /// asked ([`Asked`]), newest first. Asked as each file is read, so that those left out take no place among the `limit`:
    /// which rows they are first, by the little that says it, and then those whole.
    pub(crate) async fn turns_where(
        &self,
        slot: &str,
        limit: usize,
        since: i64,
        is: impl Fn(Asked<'_>) -> bool + Clone + Send + 'static,
    ) -> Result<Vec<TurnInfo>> {
        let lookup = slot.to_string();
        let asked = move |connection: &mut rusqlite::Connection| {
            let mut which = connection.prepare_cached(&format!(
                "SELECT rowid, {NTH}, project, channel, kept FROM turns WHERE slot = ?1 ORDER BY rowid DESC"
            ))?;
            let mut rows = which.query([&lookup])?;
            let mut chosen: Vec<i64> = Vec::new();
            while chosen.len() < limit
                && let Some(row) = rows.next()?
            {
                let says = |at: usize| row.get::<_, Option<String>>(at);
                let (project, channel, kept) = (says(2)?, says(3)?, says(4)?);
                let whose =
                    Asked { project: project.as_deref(), channel: channel.as_deref(), kept: kept.as_deref() };
                if row.get::<_, i64>(1)? > since && is(whose) {
                    chosen.push(row.get(0)?);
                }
            }
            let mut whole =
                connection.prepare_cached(&format!("SELECT {TURN} FROM turns WHERE rowid = ?1"))?;
            chosen.into_iter().map(|row| whole.query_row([row], read_turn)).collect()
        };
        let found: Vec<Vec<TurnInfo>> = self.of_each(self.may_hold(slot), asked).await?;
        let mut turns: Vec<TurnInfo> = found.into_iter().flatten().collect();
        turns.sort_by_key(|turn| std::cmp::Reverse(turn.nth));
        turns.truncate(limit);
        Ok(turns)
    }

    /// Waits for a turn to end and returns it.
    pub async fn wait(&self, id: &str) -> Result<TurnInfo> {
        loop {
            let (done, finished) = oneshot::channel();
            self.inner.waiters.lock().expect("agents lock").entry(id.to_string()).or_default().push(done);
            self.inner.journal.measure(crate::filed::TURN_WAITED, &[], 1.0, true);
            let turn = self.turn(id).await?;
            if turn.is_finished() {
                return Ok(turn);
            }
            let _ = finished.await;
        }
    }

    /// Stops a turn that is running; one still queued is failed where it is.
    pub async fn cancel(&self, id: &str) {
        if let Some(cancel) = self.inner.running.lock().expect("agents lock").get(id) {
            cancel.cancel();
            return;
        }
        self.call_off_unbegun(Unbegun::Turn(id.to_string()), "cancelled before it started").await;
        self.notify(id);
    }

    /// Stops what a slot is doing where it is.
    pub(crate) async fn stop_at_work(&self, slot: &str) {
        let lookup = slot.to_string();
        let asked = move |connection: &mut rusqlite::Connection| {
            let mut statement =
                connection.prepare_cached("SELECT id FROM turns WHERE slot = ?1 AND status = 'running'")?;
            let rows = statement.query_map([&lookup], |row| row.get(0))?;
            rows.collect::<rusqlite::Result<Vec<String>>>()
        };
        let at_work = self.of_each(self.may_hold(slot), asked).await.unwrap_or_default();
        let at_work: Vec<String> = at_work.into_iter().flatten().collect();
        for id in at_work {
            self.cancel(&id).await;
        }
    }

    pub(crate) fn notify(&self, id: &str) {
        if let Some(waiting) = self.inner.waiters.lock().expect("agents lock").remove(id) {
            for waiter in waiting {
                let _ = waiter.send(());
            }
        }
    }

    /// The next turn for a slot: one that was in hand when the conductor
    /// last stopped (running, or answered and not yet said to have
    /// ended), else the first queued in the order its slot says
    /// (`kernel::queues::Order`; the oldest, unless it says otherwise), of
    /// every file that holds a turn of its. One stopped takes nothing
    /// queued: what was kept for it waits until it is added back.
    async fn next(&self, slot: &str) -> Option<TurnInfo> {
        let (lookup, draining) = (slot.to_string(), self.draining());
        let (order, stopped) = (self.inner.queues.order(slot), self.inner.queues.stopped(slot));
        // Nor one that work asked for of a project whose work is held (`crate::projectheld`).
        let held_projects = self.held_projects();
        // Nor one queued of a project turned down that runs as many at once as it lets (`crate::projectheld`).
        let full = self.quiet_full().await;
        // While the daemon drains, one somebody said to it in a channel waits for the next daemon (`crate::drained`).
        let asked = move |connection: &mut rusqlite::Connection| {
            optional(connection.query_row_kept(
                &format!(
                    "SELECT {TURN} FROM turns WHERE slot = ?1 AND status IN ('answered', 'running', 'queued')
                     AND NOT (?2 AND status = 'queued' AND kind = 'message') AND NOT (?3 AND status = 'queued')
                     AND NOT (status <> 'answered' AND NOT person AND project IN (SELECT value FROM json_each(?4)))
                     AND NOT (status = 'queued' AND NOT person AND project IN (SELECT value FROM json_each(?5)))
                     ORDER BY status = 'queued', {}rowid LIMIT 1",
                    ranked(order)
                ),
                rusqlite::params![lookup, draining, stopped, held_projects, full],
                read_turn,
            ))
        };
        let held = self.may_hold(slot);
        let first = self.of_each(held.clone(), asked).await.ok()?;
        let (journal, next) =
            held.into_iter().zip(first).filter_map(|(journal, turn)| Some((journal, turn?))).min_by_key(
                |(_, turn)| {
                    (turn.status == "queued", order.rank(&turn.kind, turn.asking.as_deref()), turn.nth)
                },
            )?;
        // Where it was found is where it is written as begun and ended.
        self.found_in(&next.id, &journal);
        Some(next)
    }

    /// One slot's worker: runs its turns, one at a time, in order.
    async fn work(self, slot: String, mut woken: mpsc::UnboundedReceiver<()>) {
        loop {
            match self.next(&slot).await {
                Some(turn) => self.run(turn).await,
                None => {
                    // With nothing more to do, one that is leaving is gone.
                    self.gone_if_done(&slot).await;
                    if woken.recv().await.is_none() {
                        return;
                    }
                }
            }
        }
    }

    async fn run(&self, mut turn: TurnInfo) {
        // Its answer was kept by an earlier daemon, which stopped before the turn was said to have ended: its agent
        // is not asked again.
        if turn.status == "answered" {
            return self.end_answered(turn).await;
        }
        // Its project's folder is not moved while it is at work there; while one is being moved it waits.
        let what = format!("{}'s turn {}", turn.slot, turn.id);
        let _use = match turn.project.as_deref().filter(|project| !project.is_empty()) {
            Some(project) => Some(self.inner.studio.projects.using(project, what).await),
            None => None,
        };
        let journal = &self.inner.journal;
        let now = journal.now_ms();
        // One that is in hand already was begun by an earlier daemon, which stopped in the middle of it: counted,
        // each time.
        let cut_off = turn.status == "running";
        if cut_off {
            turn.restarts += 1;
        }
        let files = self.inner.hosting.kept(&format!("turn.{}", turn.id));
        // Its program went on without that daemon, and is there to be taken up: still at work, where its slot
        // outlives the daemon, or finished with its answer (`crate::running`).
        let outlives = self.inner.outliving.of(&turn.slot);
        let watch = self.inner.hosting.watch();
        let goes_on = cut_off && crate::running::there_to_take_up(&files, watch, outlives).await;
        // What becomes of it otherwise is what whoever asked for it said, and after so many such stops it is left
        // whatever they said: a turn that brings the daemon down does not go round for ever. Its row says why it
        // ended: it was called off as the daemon stopped (`crate::calledoff`).
        // The daemon may have stopped between removing the card and calling
        // off its work. Check the round that asked, as agent.let_go does.
        // Standalone councils also use card conversations and dispatch hints.
        let removed = if let Some(by) = turn.asked_by.as_deref()
            && let Some(card) = deciding::spent::card_in(&turn.thread)
            && by.split('/').any(|key| key.strip_prefix("round-") == Some(card))
            && let Err(error) = self.inner.studio.board.card(card).await
            && error.kind == kernel::ErrorKind::NotFound
        {
            Some(format!("card `{card}` was removed"))
        } else {
            None
        };
        if !cut_off && let Some(why) = &removed {
            self.call_off_unbegun(Unbegun::Turn(turn.id.clone()), why).await;
            self.notify(&turn.id);
            return;
        }
        let card_gone = removed.is_some();
        let said_off = cut_off && (turn.error.is_some() || card_gone);
        let mut left = match cut_off {
            true if said_off => turn.error.clone().or(removed),
            true if turn.restarts > turn.most => Some(format!(
                "the daemon was stopped while {} had this in hand, {} times now, and it is begun again after {} \
                 such stops at most. It is left as it was for a person: ask again to have it done",
                turn.slot, turn.restarts, turn.most
            )),
            // Its program went on by itself past the time it was given.
            true if goes_on
                && turn.until.is_some_and(|until| now > until)
                && still_at_work(&files, &self.inner.hosting) =>
            {
                Some(format!(
                    "the daemon was stopped while {} had this in hand, and by the time it came back the time \
                     this was given had passed with its program still at work by itself. It was stopped: ask \
                     again to have it done",
                    turn.slot
                ))
            }
            true if !goes_on && !turn.again => Some(format!(
                "the daemon was stopped while {} had this in hand, and it was asked for to be left as it was then \
                 and not begun again. Ask again to have it done",
                turn.slot
            )),
            _ => None,
        };
        // One taken up where it is began when it began.
        let started = if goes_on { turn.started.unwrap_or(now) } else { now };
        // With the conversation it is part of: for a card, that says which card the agent now has, to whatever draws
        // the fleet at work.
        let mut about = json!({
            "slot": turn.slot, "turn": turn.id, "kind": turn.kind, "channel": turn.channel, "thread": turn.thread, "reply_to": turn.reply_to,
        });
        // How freely its program is started: what its slot says now.
        if let Ok(Some(slot)) = self.find(&turn.slot).await {
            about["permission"] = json!(slot.permission_mode);
            if !goes_on || !turn.labels.contains_key("model") {
                let id = self
                    .model_on(&slot.name, &turn.thread)
                    .await
                    .or(slot.model)
                    .filter(|id| crate::models::named(id))
                    .unwrap_or_else(|| "needs a model".into());
                turn.labels.insert("model".into(), id);
            }
            about["model"] = json!(turn.labels.get("model"));
        }
        if cut_off {
            about["again"] = json!(turn.restarts);
            about["taken_up"] = json!(goes_on);
        }
        // Where it is called off from as soon as it is said to have begun: somebody who heard that may call it off
        // before its program is.
        let cancel = Cancel::new();
        if left.is_none() {
            self.inner.running.lock().expect("agents lock").insert(turn.id.clone(), cancel.clone());
        }
        // Let go of before it came to be begun here (`Agents::let_go_under`): what was to ask for it again is over,
        // and nobody waits for it. Looked at once it is where it is called off from, so that a letting go after this
        // finds it there.
        let let_go = left.is_none() && self.was_let_go(&turn.id);
        if let_go {
            self.inner.running.lock().expect("agents lock").remove(&turn.id);
            left = Some(
                "what asked for this before the daemon was last stopped came to an end without asking for it \
                 again, and nobody waits for it. It was called off"
                    .to_string(),
            );
        }
        // A removed card's running turn only needs its ending recorded.
        if !card_gone && !self.begin(&turn, started, about).await {
            self.inner.running.lock().expect("agents lock").remove(&turn.id);
            self.inner.put_back.notify_waiters();
            return;
        }

        // Whether somebody called it off: an agent that was stopped at its work did not fail at it, and whoever reads
        // how it ended is told which.
        let mut called_off = let_go || said_off;
        let mut usage = crate::again::Usage::default();
        let outcome = match &left {
            Some(why) => {
                // Left, its program is not left at work on it.
                if let Some(mut process) = kept::KeptProgram::found(&files, self.inner.hosting.watch()) {
                    process.stop().await;
                    process.forget();
                }
                Err(why.clone().into())
            }
            None => {
                // Every turn's program is started by its wrapper, where that can be: whether it goes on without the
                // daemon is asked of its slot as the daemon stops (`crate::running`).
                let outliving = self.inner.outliving.clone();
                let slot = turn.slot.clone();
                let kept = kept::can().then(|| Kept {
                    files,
                    taken_up: goes_on,
                    unsay: Vec::new(),
                    outlives: Arc::new(move || outliving.of(&slot)),
                });
                // Taken up where it was, it is somebody's again once they ask for it, and theirs to hold to a time.
                // Until then it is held to the time it was first given: a program that nobody is waiting for is not
                // left at work for ever.
                let nobodys = async {
                    let until = turn.until.filter(|until| goes_on && *until > now);
                    let Some(until) = until else { return std::future::pending().await };
                    let left = (until - journal.now_ms()).max(0) as u64;
                    journal.clock().sleep(std::time::Duration::from_millis(left)).await;
                    // Nobody may ask for it from here on, if nobody has.
                    if !self.claimed(&turn.id) {
                        std::future::pending::<()>().await;
                    }
                };
                let attempt = self.attempt(&turn, cancel.clone(), kept, &mut usage);
                tokio::pin!(attempt);
                let outcome = tokio::select! {
                    outcome = &mut attempt => {
                        called_off = cancel.is_cancelled();
                        outcome
                    }
                    () = nobodys => {
                        cancel.cancel();
                        let _ = attempt.await;
                        Err(format!(
                            "{} went on with this by itself after the daemon was stopped, nobody asked for it \
                             again, and the time it was given ran out. Its program was stopped",
                            turn.slot
                        ).into())
                    }
                };
                self.inner.running.lock().expect("agents lock").remove(&turn.id);
                self.inner.put_back.notify_waiters();
                outcome
            }
        };
        // Ended as its project's work was held, and by nobody calling it off: it waits, and is begun again as that goes
        // on (`crate::projectheld`).
        if outcome.is_err()
            && self.held_with_its_project(&turn)
            && self.turn(&turn.id).await.is_ok_and(|now| now.error.is_none())
        {
            return self.put_back(&turn).await;
        }
        let outcome = self.as_called_off(&turn.id, called_off, outcome).await;

        let finished = journal.now_ms();
        let (mut reply, error) = match outcome {
            Ok(reply) => (reply, None),
            Err(failure) => {
                let mut reply = crate::Reply::default();
                if !called_off {
                    reply.text = failure.answer;
                }
                (reply, Some(failure.message))
            }
        };
        usage.apply(&mut reply);
        // A consult is asked to choose and must; work may be given a choice to end on (done, or a question instead),
        // and what it said is then kept without the line the choice was made on.
        let chosen = if error.is_some() || turn.options.is_empty() {
            None
        } else {
            decision(&reply.text, &turn.options)
        };
        if (turn.kind == "task" || turn.kind == "message") && chosen.is_some() {
            reply.text = without_decision(&reply.text, &turn.options);
        }
        let answer = Answer { reply, error, chosen, finished };
        self.conclude(&turn, answer, started, called_off, false).await;
        // One of a project turned down has ended, and is written so: the next of its turns may begin.
        if self.of_a_quiet_project(&turn) {
            self.turns_wake(turn.project.as_deref().unwrap_or_default()).await;
        }
    }

    async fn attempt(
        &self,
        turn: &TurnInfo,
        cancel: Cancel,
        mut outliving: Option<Kept>,
        usage: &mut crate::again::Usage,
    ) -> std::result::Result<crate::Reply, crate::Failure> {
        let slot = self.slot(&turn.slot).await.map_err(|err| err.message)?;
        // Of no project, it works where its turn was placed (`crate::placed`).
        let slot = self.as_placed(slot, turn.project.as_deref())?;
        if !slot.active {
            return Err("the agent has been stopped".into());
        }
        self.check_extension(&slot.adapter, "agent", slot.project.as_deref()).map_err(|err| err.message)?;
        let adapter = self.inner.adapters.lock().expect("agents lock").get(&slot.adapter).cloned();
        let adapter =
            adapter.ok_or_else(|| format!("this device has no adapter called `{}`", slot.adapter))?;
        if adapter.starts_a_program() {
            self.inner.hosting.may_start(&format!("{}'s program", slot.name), crate::tried::ELSEWHERE)?;
        }
        // It acts on the factory as itself, with a credential of this factory's: one is made now if it has none that
        // works.
        self.credential(&slot).await.map_err(|err| err.message)?;
        let journal = self.inner.journal.clone();
        // A conversation is carried on where it was held: an agent's program keeps what was said by the directory it
        // was said in, so the same thread in another directory begins again.
        let session_key = match &turn.cwd {
            Some(cwd) => format!("{}/{}@{cwd}", slot.name, turn.thread),
            None => format!("{}/{}", slot.name, turn.thread),
        };
        let workdir = self.workdir(&slot, turn.cwd.as_deref(), turn.kept.as_deref())?;
        // Work asked in a thread of the channel it answers in is shown the thread as it is when it is begun: what is
        // asked is the same asked again, whatever has been said there since.
        let mut prompt = match (&turn.channel, turn.thread.strip_prefix("thread:")) {
            (Some(channel), Some(root)) if turn.kind == "task" => {
                self.thread_shown(channel, root, turn.prompt.clone()).await
            }
            _ => turn.prompt.clone(),
        };
        // A consult is asked to choose. Work that may end more than one way is asked which way it ended, in other
        // words: something that can choose but cannot do work (the built-in assistant) tells the two apart by them,
        // and does not answer work with a choice. The word the line begins with is the one it is read back by.
        if !turn.options.is_empty() {
            let asked = if turn.kind == "consult" { &crate::prompts::CHOOSE } else { &crate::prompts::CAME };
            let with = [("decision", deciding::chosen::DECISION), ("options", &turn.options.join(" | "))];
            prompt.push_str(&format!("\n\n{}", self.told(asked, slot.project.as_deref(), &with)));
        }
        // A limit is a sign-in's and not the work's: the turn begins again on another, from what it was asked. It
        // does so no more often than there are sign-ins it could be handed, so that a package which takes every
        // failure for a limit cannot keep it going.
        let most = self.could_draw(&slot);
        // What the channel it is asked in keeps to hand, as the agent may read it: titles and places, read once.
        let of = slot.project.as_deref();
        let mut docs = self.docs_told(turn.channel.as_deref(), &self.principal_of(&slot), of).await;
        docs.push_str(&self.discussing_told(turn.channel.as_deref(), &slot.name, of));
        // And what is attached to the card it is about, by name and size, with what reads each.
        docs.push_str(&self.attached_told(&turn.thread, &self.principal_of(&slot), of).await);
        // On a card whose Members say a model for it, its turns there run on that.
        let model = turn.labels.get("model").filter(|id| *id != "needs a model").cloned();
        if outliving.as_ref().is_none_or(|kept| !kept.taken_up)
            && let Some(id) = &model
            && self.extension(&slot.adapter).is_some_and(|package| package.models_kind() != "none")
            && matches!(self.offers_model(&slot.adapter, id).await, Ok(false))
        {
            return Err(format!(
                "{} no longer offers model `{id}`. Choose another model for {}.",
                slot.adapter, slot.name
            )
            .into());
        }
        let (mut again, mut retried, mut begun) = (0, false, 0);
        loop {
            // And under the sign-in it was held under: what a program keeps of a conversation is the account's it was
            // signed in with. And in a home of the same kind: what a program remembers of a conversation is in the
            // home it was held in.
            let kept = journal.kv_get(crate::removed::SESSIONS, &session_key).await.ok().flatten();
            let (session, under, held_in) =
                remembered(kept.as_ref(), turn.kept.is_some(), &workdir, &slot.adapter);
            let drawn = match slot.signins.is_empty() {
                true => None,
                false => Some(self.draw(&slot, &turn.id, under.as_deref(), &cancel).await?),
            };
            let held = drawn.as_ref().map(|drawn| drawn.name.clone());
            let mut env = self.environment(&slot);
            let handed = match drawn.as_ref().map(|drawn| self.hand(drawn, &slot, turn.kept.as_deref())) {
                Some(Ok(handed)) => Some(Arc::new(handed)),
                Some(Err(why)) => {
                    if let Some(drawn) = drawn {
                        self.give_back(drawn).await;
                    }
                    return Err(why.into());
                }
                None => None,
            };
            let holds = self.kept_is_held(&slot).await;
            let mut behind = self.behind(
                &slot,
                &workdir,
                handed.as_deref(),
                &env,
                (holds, turn.kept.as_deref(), &turn.hidden),
            );
            let client = match self.turn_client(&slot, &workdir, &mut env, behind.as_mut()) {
                Ok(client) => client,
                Err(err) => {
                    if let Some(drawn) = drawn {
                        self.give_back(drawn).await;
                    }
                    return Err(format!("Could not prepare the agent command: {err}").into());
                }
            };
            let taken_up = outliving.as_ref().is_some_and(|kept| kept.taken_up);
            let _there = self.enters(&slot, turn.kept.as_deref(), &turn.id, behind.as_mut(), taken_up);
            let marked = self.mark_of(&slot, behind.as_mut(), taken_up);
            let walled = behind.is_some();
            let without = handed.as_ref().map(|handed| handed.loses.clone()).unwrap_or_default();
            env.extend(handed.iter().flat_map(|handed| handed.gains.clone()));
            // And the keys its slot says it is handed, read now.
            let keys = match self.keys_for(&slot) {
                Ok(keys) => Arc::new(keys),
                Err(why) => {
                    if let Some(drawn) = drawn {
                        self.give_back(drawn).await;
                    }
                    return Err(why.into());
                }
            };
            env.extend(keys.env());
            let holds_keys = keys.variables();
            // What it is and how it stands, as its standing instructions where its home has the file its program
            // reads them from.
            // Where it works as git has it, for one shown its repository: what it would otherwise ask git.
            // Not where something leads git elsewhere, nor in a folder that is the agent's own, where it may have
            // git led anywhere: it is asked with no wall.
            let may = behind.as_ref().map(|behind| (behind.git, behind.unheld.as_ref()));
            let head = match may {
                Some((git, None)) if git != crate::repository::Git::Off && slot.project.is_some() => {
                    crate::told::head(&workdir).await
                }
                _ => None,
            };
            let brief =
                self.preamble(&slot, turn.cwd.as_deref(), may, head.as_ref(), &holds_keys, &docs).await;
            let instructions = behind.as_ref().and_then(|behind| behind.instructions.clone());
            let briefing = crate::told::Briefing {
                kept: turn.kept.as_deref(),
                named: self.extension(&slot.adapter).and_then(|package| package.wall.instructions.clone()),
                at: instructions.as_deref(),
            };
            let system = self.briefed(&slot, brief, briefing, |said| keys.unsaid(said));
            // Where its program keeps what it remembers of a conversation.
            let home = match &behind {
                Some(behind) => behind.held_in,
                None if handed.as_ref().is_some_and(|handed| handed.moves_its_folder()) => Home::Own,
                None => Home::Theirs,
            };
            // One taken up may have been started by a program from before, which showed it the folder it is pointed at
            // and not one of its own in its place: what it kept is then where no turn finds it, and is not carried on.
            let astray =
                taken_up && held_in != Some(home) && behind.as_ref().is_some_and(|behind| behind.in_place);
            // One that goes on without the daemon writes to files, and what it was handed is taken out on the way
            // there. Handed something that is in no variable, it cannot be: it is the daemon's to hold for this turn,
            // as one that does not outlive it.
            let mut unsay = keys.unsay();
            match handed.as_deref().map(crate::signins::Handed::unsay) {
                Some(Some(more)) => unsay.extend(more),
                Some(None) => outliving = outliving.filter(|kept| kept.taken_up),
                None => {}
            }
            // What its program says is written down without the value it was handed, should it repeat it.
            let unsaid = move |said: &str| match &handed {
                Some(handed) => keys.unsaid(&handed.unsaid(said)),
                None => keys.unsaid(said),
            };
            let (shown, print) = (unsaid.clone(), self.printing(&turn.id));
            let (progress_journal, progress_slot, progress_turn, progress_thread) =
                (journal.clone(), slot.name.clone(), turn.id.clone(), turn.thread.clone());
            // Whose the agent is goes with what it prints, as with everything said of it: nothing here names an
            // instance.
            let (progress_project, progress_takes) = (slot.project.clone(), turn.takes());
            // So does the channel it answers in: what it prints is that channel's to hear.
            let progress_channel = turn.channel.clone();
            // A lossy spelling could grant access to a different file.
            let paths = |places: &[PathBuf]| {
                places.iter().filter_map(|path| path.to_str().map(str::to_owned)).collect()
            };
            let request = Turn {
                reads: behind.as_ref().map(|wall| paths(&wall.reads)).unwrap_or_default(),
                changes: behind.as_ref().map(|wall| paths(&wall.changes)).unwrap_or_default(),
                id: turn.id.clone(),
                slot: slot.name.clone(),
                principal: self.principal_of(&slot),
                system,
                prompt: prompt.clone(),
                kind: turn.kind.clone(),
                options: turn.options.clone(),
                session: session.filter(|_| under == held && held_in == Some(home)),
                model: model.clone(),
                workdir: workdir.clone(),
                env,
                without,
                hosting: Some(self.inner.hosting.clone()),
                behind,
                permission_mode: slot.permission_mode.clone(),
                cli: Some(client),
                web: slot.web,
                steps: slot.steps,
                commands: slot.commands.clone(),
                planned: crate::plans::telling(&self.keeps(turn), &slot, turn, unsaid.clone()),
                cancel: cancel.clone(),
                // Only the first try takes up what an earlier daemon started: one begun again on another sign-in is
                // begun.
                kept: outliving.take().map(|kept| Kept { unsay: unsay.clone(), ..kept }).inspect(|was| {
                    outliving = Some(Kept { taken_up: false, ..was.clone() });
                }),
                progress: Arc::new(move |text: &str| {
                    let mut data =
                        json!({ "slot": progress_slot, "turn": progress_turn, "text": shown(text) });
                    // Kept as it is said, as the turn's log (`crate::doing`).
                    print(data["text"].as_str().unwrap_or_default());
                    if let Some(project) = &progress_project {
                        data["project"] = json!(project);
                    }
                    // Which conversation it is of, so that whoever follows one knows its words from the first.
                    if !progress_thread.is_empty() {
                        data["thread"] = json!(progress_thread);
                    }
                    if let Some(channel) = &progress_channel {
                        data["channel"] = json!(channel);
                    }
                    // Of a turn of a kept channel, to that channel's members.
                    let source =
                        Source::actor(format!("agent:{progress_slot}")).taking(progress_takes.as_deref());
                    progress_journal.emit_ephemeral("agent.output", source, data);
                }),
            };
            self.check_extension(&slot.adapter, "agent", slot.project.as_deref())
                .map_err(|err| err.message)?;
            // On pipes, it ends with the daemon: a drain says so of it.
            if request.kept.is_none() {
                self.inner.piped.lock().expect("agents lock").insert(turn.id.clone());
            }
            let began = journal.now_ms();
            // Only a handle that survived the sign-in and home checks carries a balance.
            let carried = request.session.clone();
            let resumed = carried.as_ref().and(kept.as_ref());
            let outcome = adapter.run(request).await;
            self.inner.piped.lock().expect("agents lock").remove(&turn.id);
            // Keep spending even if the answer is rejected, retried or called off.
            // Only a successful program may give us a new handle.
            let reply = match &outcome {
                Ok(reply) => reply,
                Err(failure) => &failure.reply,
            };
            let total = reply.cost_total_usd;
            let session =
                outcome.as_ref().ok().and_then(|r| r.session.as_ref()).or(total.and(carried.as_ref()));
            let cost = if let Some(session) = session {
                let mut next = keeping(session, &slot.adapter, held.as_deref(), home, &workdir);
                let cost = reply.cost_usd.or_else(|| turn_cost(&turn.id, total, resumed, &mut next));
                if !astray {
                    let _ = journal.kv_set(crate::removed::SESSIONS, &session_key, &next).await;
                }
                cost
            } else {
                reply.cost_usd.or_else(|| total.map(|amount| amount.max(0.0)))
            };
            usage.record(reply, cost, total.is_some() && resumed.is_some());
            // Its wall refused the start for something that went just then: nothing was run, and it is started again.
            if let Some(lost) = crate::again::lost(marked, &outcome) {
                if let Some(drawn) = drawn {
                    self.give_back(drawn).await;
                }
                self.start_again(turn, &lost, &mut begun, &cancel).await?;
                continue;
            }
            let mut failure = match outcome {
                Ok(mut reply) => {
                    reply.text = unsaid(&reply.text);
                    if let Some(drawn) = drawn {
                        self.give_back(drawn).await;
                    }
                    if turn.kind == "consult"
                        && !turn.options.is_empty()
                        && decision(&reply.text, &turn.options).is_none()
                    {
                        return Err(format!("it did not choose one of: {}", turn.options.join(", ")).into());
                    }
                    return Ok(reply);
                }
                Err(failure) => crate::Failure {
                    answer: unsaid(&failure.answer),
                    message: self.hinted(&slot.adapter, unsaid(&failure.message), walled, failure.code),
                    ..failure
                },
            };
            let met = self.retry_for(&slot, &failure, journal.now_ms() - began);
            if let Some(met) = met.filter(|_| !cancel.is_cancelled()) {
                if let Some(drawn) = drawn {
                    self.give_back(drawn).await;
                }
                if retried {
                    if matches!(met.0, extensions::retried::Cause::Renewal) {
                        failure.message = self.renewal_error(&slot, held.as_deref(), &failure.message);
                    }
                    return Err(failure);
                }
                retried = self.try_again(turn, met, &failure, &cancel).await;
                if retried { continue } else { return Err(failure) }
            }
            let Some(drawn) = drawn else { return Err(failure) };
            let limit = self.limited(&slot, &failure).filter(|_| !cancel.is_cancelled());
            if let Some(limit) = limit {
                self.set_aside(&drawn, limit, &failure.message).await;
            }
            self.give_back(drawn).await;
            if limit.is_none() {
                return Err(failure);
            }
            if again >= most {
                failure.message = format!(
                    "{}. It was begun again {again} times, once for each sign-in `{}` could be handed, and \
                     met a limit each time",
                    failure.message, slot.name
                );
                return Err(failure);
            }
            again += 1;
        }
    }

    /// Starts listening for channel messages, and picks up any turns left
    /// unfinished by the last conductor.
    pub fn start(&self) {
        let agents = self.clone();
        self.spawn(async move {
            let journal = agents.inner.journal.clone();
            // How this daemon was started may be what an agent's place in a kept channel rested on: its walls, its
            // environment.
            agents.settle_kept().await;
            let asked = |connection: &mut rusqlite::Connection| {
                let mut statement = connection.prepare_cached(
                    "SELECT DISTINCT slot FROM turns WHERE status IN ('queued', 'running', 'answered')",
                )?;
                let rows = statement.query_map([], |row| row.get(0))?;
                rows.collect::<rusqlite::Result<Vec<String>>>()
            };
            let slots = agents.of_each(agents.every_turns(), asked).await.unwrap_or_default();
            let slots: std::collections::BTreeSet<String> = slots.into_iter().flatten().collect();
            for slot in slots {
                agents.wake(&slot);
            }
            // One that was leaving and has nothing left in hand is gone now: a slot with no work has no worker to see
            // it out.
            let leaving: Vec<String> = journal
                .db()
                .call(|connection| {
                    let mut statement = connection
                        .prepare_cached("SELECT name FROM slots WHERE active = 1 AND leaving = 1")?;
                    let rows = statement.query_map([], |row| row.get(0))?;
                    rows.collect()
                })
                .await
                .unwrap_or_default();
            for slot in leaving {
                agents.gone_if_done(&slot).await;
            }
            // Where to listen from is written down before listening starts, so that messages posted while the
            // conductor is down are still answered however early the last one stopped. A place in each journal: what
            // is said in a project's channel is that project's, and kept where its events are. A number alone, which
            // a program from before kept, is a place in the factory's own.
            let cursor = match journal.kv_get("agents", "cursor").await {
                Ok(Some(cursor)) => journal::Places::from_kept(&cursor).unwrap_or_default(),
                _ => {
                    let now = journal.now();
                    let _ = journal.kv_set("agents", "cursor", &now.kept()).await;
                    now
                }
            };
            // And what is said in a topic, which asks an agent it names (`crate::topical`).
            // And that a project's root agent has gone, which its channel is told of (`crate::vacated`).
            let topics = "channel.message,record.commented,agent.root.ended";
            let mut follow = journal.follow_every(cursor, topics);
            while let Ok(event) = follow.next().await {
                if !event.is_durable() {
                    continue;
                }
                // And on a card, which asks an agent it names or that follows it (`crate::carded`).
                match event.topic.as_str() {
                    "channel.message" => agents.dispatch(&event).await,
                    "agent.root.ended" => agents.root_ended(&event).await,
                    _ => {
                        agents.topical(&event).await;
                        agents.carded(&event).await;
                        // And on a row of any other table, which asks nobody: that is said of each agent named.
                        agents.named_on_a_row(&event).await;
                    }
                }
                let _ = journal.kv_set("agents", "cursor", &follow.places().kept()).await;
            }
        });
    }
}
