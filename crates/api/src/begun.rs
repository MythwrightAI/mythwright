//! What a start of the daemon has begun, held in one place from the moment
//! each part is made, and put away from there: as a node stops, as a node is
//! let go of, and as a start that never came up ends.
//!
//! A start begins a great deal before it is up: databases, each a thread
//! with a file, the runner and what it takes up, the agents, what answers at
//! the address. Any step after that may fail, and a start may be dropped
//! while it waits. With what stops a factory in the node alone, which there
//! is none of until the start is over, a start that failed late gave its
//! error and went on working: the next one in the same process had the
//! folder while the first still wrote in it, and both ran the same timers.
//!
//! So [`Begun`] is there before the start is, and is handed each part as it
//! is made. A new step of a start that begins something hands it here the
//! moment it is begun. A start that comes up hands all of it to its node.

use std::net::SocketAddr;
use std::time::Duration;

use agents::Agents;
use folders::folder;
use gateway::Gateway;
use hosting::Hosting;
use journal::{Db, Journal, Logs};
use kernel::{Error, Source};
use runner::Engine;
use serde_json::json;
use served::listening::let_go_of;
use served::started::Phases;
use studio::Studio;
use tokio::task::{AbortHandle, JoinHandle};

use crate::App;
use crate::boxed::boxed;

/// How long a node that stops waits for its databases' files to be free.
/// Each thread ends what it was in the middle of, and then the database
/// brings its log back and holds the file to the disk as it is closed:
/// on a machine with much else to write that alone was seen to take more
/// than two seconds, which is what was waited before, for each in turn
/// and saying nothing, and a node started next on the same data was told
/// the database was locked. A daemon is a process that ends, and loses
/// nothing by going on once this has run out; a node inside a process
/// that goes on (a test's) is told which were not free, and what the
/// thread of each was at.
pub(crate) const PUT_AWAY: Duration = Duration::from_secs(60);
/// How long a daemon that was asked to stop waits for what git is in the
/// middle of for a card's place: making a worktree, committing, merging.
const GIT_PATIENCE: Duration = Duration::from_secs(10);

/// What a start has begun so far, and then what its node holds.
#[derive(Default)]
pub(crate) struct Begun {
    /// Whether the start came up, and said so: only then is it said, and
    /// kept, that the daemon stopped.
    pub up: bool,
    pub tasks: Vec<AbortHandle>,
    /// What answers at the address. Waited for when it is put away, so that
    /// the address is free by then: a factory with a profile is started
    /// again where it was.
    pub serving: Option<JoinHandle<()>>,
    /// The databases opened beside the journals', each a thread and a file.
    pub opened: Vec<Db>,
    pub journal: Option<Journal>,
    pub logs: Option<Logs>,
    pub studio: Option<Studio>,
    pub hosting: Option<Hosting>,
    pub agents: Option<Agents>,
    pub gateway: Option<Gateway>,
    pub engine: Option<Engine>,
    pub app: Option<App>,
    /// Where it listens, once it has the folder.
    pub addr: Option<SocketAddr>,
    /// The data folder, had for as long as this is kept, so a second node
    /// cannot start on the same data and is told where this one is. The last
    /// field, since the fields are let go of in their order: whoever comes
    /// to the folder has it once nothing else of this is held.
    pub had: Option<folder::Had>,
}

impl Begun {
    /// Puts away everything there is, in the order a daemon stops in, and
    /// waits for it: `patience` at most for the databases. It gives each
    /// database whose file was not free by then, with what its thread was
    /// at. The folder is had until this is let go of.
    pub async fn put_away(
        &mut self,
        patience: Duration,
        told: impl Fn(&str),
        phases: &Phases,
    ) -> Vec<String> {
        for task in &self.tasks {
            task.abort();
        }
        // A count walking the disk ends where it is and keeps nothing.
        if let Some(app) = &self.app {
            app.storage.cut();
        }
        // Stopped is when nothing listens here any more, not a moment before.
        // The folder says so first: it is this node's until its files are
        // put away, and whoever comes to it meanwhile waits for that and
        // is not told that it is being served.
        if let Some(had) = &self.had {
            had.serves_no_more();
        }
        if let Some(serving) = self.serving.take() {
            serving.abort();
            let _ = serving.await;
        }
        phases.mark("serving ended");
        if let Some(app) = &self.app {
            app.terminals.stop().await;
        }
        // Every external agent still connected is said away, once, before
        // anything else of the stop: what serving dropped as it stopped is
        // written first, and a stream that ends after writes nothing. Not
        // for ever: a start may have failed for a journal that no longer
        // answers, and its error is given all the same.
        if let Some(agents) = &self.agents {
            let _ = tokio::time::timeout(PUT_AWAY, agents.away_as_it_stops()).await;
        }
        phases.mark("agents said away");
        // What git is in the middle of is let come to its end first, and
        // nothing more is asked of it: stopped half way it leaves a
        // worktree half made or a lock that the next daemon meets.
        if let Some(agents) = &self.agents {
            agents.settle(GIT_PATIENCE).await;
        }
        phases.mark("git settled");
        self.halt();
        phases.mark("halted");
        // A journal that shut at a place it was told keeps one thing more,
        // that the daemon stopped, and nothing else: not what was measured
        // since, which a daemon that went at that place would not have
        // written, and nothing of what may still be about of this one.
        // Nor where it shuts while that is being written: a journal that
        // has shut answers nothing, and a stop that looked a moment before
        // it shut, and then asked, waited for ever.
        //
        // A start that never came up says nothing of having stopped.
        if let Some(journal) = self.journal.as_ref().filter(|_| self.up) {
            let _ = journal.unless_shut(journal.flush_metrics()).await;
            let _ = journal.emit_last("system.stopped", Source::actor("system"), json!({})).await;
        }
        phases.mark("last written");
        // Nothing of this node asks its databases anything again. Their
        // threads and files are given back now, and not when the last thing
        // that still holds the node lets go of it, which may be never.
        let opened = self.close();
        // And stopped is when their files are free: a daemon started on
        // this data the moment this one has stopped opens them at once.
        // Every one of them is waited for, under one bound for them all,
        // each having been asked first: a project's whose thread waits on
        // the factory's for a run of numbers is answered by the factory's
        // ending. One that is not free when the bound runs out is said,
        // with what its thread was at.
        let closed = async {
            for db in &opened {
                db.closed().await;
            }
        };
        let left = match tokio::time::timeout(patience, closed).await {
            Ok(()) => Vec::new(),
            Err(_) => opened.iter().filter(|db| !db.is_closed()).map(Db::standing).collect(),
        };
        phases.mark("databases put away");
        // And stopped is when its address is free, with the folder still
        // its own meanwhile (`had` goes with this): whoever comes to it
        // then waits, as a starting node waits for the lock.
        if let Some(addr) = self.addr {
            let_go_of(addr, &told).await;
        }
        phases.mark("address let go of");
        left
    }

    /// Puts away what a start that failed for `why` had begun, gives the
    /// folder back last, and gives the error the start ends with: `why`, as
    /// its step gave it. Once this is over nothing of the start works or
    /// holds a file, but a database that was not free in time: the folder
    /// is given back all the same, so nobody who starts next waits for it,
    /// and the error says so after what the step said.
    pub async fn failed(mut self, mut why: Error) -> Error {
        let phases = Phases::begin();
        let left = boxed(|| self.put_away(PUT_AWAY, |said| eprintln!("{said}"), &phases)).await;
        if !left.is_empty() {
            why.message = format!(
                "{}\nThis start is over, and something it opened is still open: until that is closed, a \
                 start on the same data may find its database locked. If that happens, start again a \
                 little later. Still open: {}",
                why.message,
                left.join("; ")
            );
        }
        why
    }

    /// Ends what is run, watched and linked, without recording anything.
    fn halt(&self) {
        if let Some(engine) = &self.engine {
            engine.halt();
        }
        if let Some(gateway) = &self.gateway {
            gateway.halt();
        }
        if let Some(agents) = &self.agents {
            agents.halt();
        }
        if let Some(hosting) = &self.hosting {
            hosting.halt();
        }
    }

    /// Lets go of what is kept: the histories, the logs and every database,
    /// each asked to close and none waited for. It gives the databases it
    /// asked, for whoever waits.
    fn close(&self) -> Vec<Db> {
        if let Some(studio) = &self.studio {
            studio.halt();
        }
        if let Some(logs) = &self.logs {
            logs.close();
        }
        let opened = self.databases();
        for db in &opened {
            db.close();
        }
        opened
    }

    /// Every database that is open, in the order they are closed in: each
    /// project's journal, the factory's own, which keeps the giver the
    /// others draw from, and then what else was opened.
    fn databases(&self) -> Vec<Db> {
        let mut all = self.journal.as_ref().map(Journal::dbs).unwrap_or_default();
        all.extend(self.opened.iter().cloned());
        all
    }
}

/// A node that is let go of gives back what it held, stopped or not, and so
/// does a start that is dropped half way: what it started is ended, and its
/// logs, its databases and what it followed are closed. A daemon that ends
/// is a process that ends, and the system takes all of it back. A node
/// inside a process that goes on (a test's) is held for ever by what it
/// started, which holds it in turn, and with it a file for each of its
/// databases and logs and what its tasks were run by. Nothing is said,
/// written or waited for here: stopping in order is [`Begun::put_away`],
/// which comes here last.
impl Drop for Begun {
    fn drop(&mut self) {
        if let Some(app) = &self.app {
            app.terminals.halt();
        }
        for task in &self.tasks {
            task.abort();
        }
        if let Some(serving) = &self.serving {
            serving.abort();
        }
        // A node let go of without being stopped leaves where it was served,
        // as a daemon that was killed does. A start that never came up says
        // nothing more of it.
        if let Some(had) = self.had.as_ref().filter(|_| !self.up) {
            had.serves_no_more();
        }
        self.halt();
        self.close();
    }
}
