# Architecture: the decisions, and what is not built

How the program is put together now, and why. Each section says what is
true and links to the topic file under [working/](working/) that has the
detail. The last section lists what does not exist yet.

The reasons for single choices are in the decisions ledger,
[decisions/](decisions/README.md). The record this overview replaced, with
its dates, its measurements and how the crates came apart, is kept whole in
[archive/architecture-history.md](archive/architecture-history.md).

## The shape

One daemon per device, one binary. The daemon holds the journal, runs
behaviours, supervises what they start, and serves the HTTP API and the
client. More than one daemon on a device is more than one factory
(*Factories and profiles*).

The command line is a client of that API, and so are agents and the web
client. There is no second way in. The desktop app is a window onto the
web client.

The code is about sixty small crates, with dependencies pointing one way.
The order is in [AGENTS.md](../AGENTS.md), and the `layers` gate holds it.
Small crates keep a one-line change from rebuilding everything; the old
codebase had one crate whose test build needed 6.4 GB in one compiler.

What each crate is for, and where new code goes, is in
[working/crates.md](working/crates.md). A crate that reaches the size
ceiling is split. What comes out keeps the names it was known by, so
nothing above it notices the split.

The parts that matter most to how work runs:

| Part | What it is |
|---|---|
| `behaviour` | What a behaviour is: its interface, its meta, how its answer is read. Nothing of WebAssembly. |
| `behaviours` | The behaviours that ship in Rust, and the texts of those that ship as JavaScript. |
| `modules` | The WebAssembly host that runs a JavaScript behaviour in a sandbox. |
| `runs` | What the runner keeps on disk: instances, runs, steps, handlers' places. No engine. |
| `runner` | The running: instances in hand, runs decided, steps done, restarts. |
| `blocks`, `deciding` | Built-in actions, and the blocks a fleet's behaviours ask so they work nothing out themselves. |
| `comparisons` | One behaviour started several ways side by side, and counted. The runner only asks it. |

## Factories and profiles

A **factory** is one daemon and its data folder: its database, accounts,
credentials and address. A second factory on a device is a second daemon
on a second folder. The two share nothing.

A factory may have a **profile**, a name such as `prod` or `dev1` (`mw up
--profile dev1`). [profiles.md](profiles.md) is the whole of it. The
decisions are these:

- **A profile is a name a factory has, not a thing of its own.** Nothing
  holds factories. What must never be shared between production and
  development is what a factory already keeps to itself.
- **The name is the data folder's, for good.** It is stamped into
  `factory.json` beside the database, with the address the factory listens
  at and an id its session cookie is named after.
- **Factories know of each other by name and address only.** Each writes
  itself into a list in the user's configuration folder
  (`crates/folders/src/registry.rs`). No credential is in it.
- **A behaviour reads it** as `profile.name`, and a program it runs as
  `FACTORY_PROFILE`. The owner's plain variables are `profile.vars.<name>`,
  set only by `profile.set` (`admin`).
- **One guardrail reaches outside a factory.** A directory adopted as a
  project by one profile is refused to another (`studio::Holdings`).
- **A copy is a snapshot, and arrives where there is no factory.** A
  factory writes a copy of itself (`std/snapshot`, owner only), and a new
  factory starts from it (`mw up --profile dev2 --from <folder>`).

**What this is not** is a wall. Two factories under one user are one
user's processes, and an agent in one can read the other's files. The
hard line is another user or another device.

The program is the other half of keeping factories apart:

- **The checkout is read only by a program run from where it was built**
  (`crates/folders/src/place.rs`), told by cargo's `.fingerprint` folder.
- **A copy uses what is built into it and what is beside it**: behaviours
  compiled in, and the `ui` and `extensions` folders beside the program.
- **Installing makes a copy** (`cargo xtask install`). A program is
  written beside the one it replaces and renamed over it, so a running
  daemon is not broken.
- **Which one it is, is said** by the daemon as it starts, in
  `/api/meta` (`runs_from`) and by `mw status`.

Working on the product beside a factory in use is a second factory run
from the checkout under a profile of its own (`target/debug/factory up
--profile dev1`).

## Projects and workspaces

A project is one folder: its files, and what behaviours keep for it (a
board, a fleet's tables, a library). Its id is a slug of its name and is
in every card's id and every address.

A **workspace** groups projects and channels that belong together
(`studio::workspaces`). A factory always has one, and a project is in
exactly one. The first is made with the owner and named after them.

A workspace is grouping and nothing else:

- It lets nobody in and keeps nobody out. What somebody may read is said
  by area for the whole factory (*Identity*).
- What belongs where is kept in three tables beside the projects and
  channels, not on them. A row that names something gone is passed over.
- A channel is a project's or a workspace's own, never both and never
  neither. The write that says one takes the other away.
- The last workspace is never taken away. One that holds something is
  taken away only with where its contents go, in one write.
- `Workspaces::settle` brings the rules about as the owner registers and
  as a daemon starts. It writes nothing where nothing needs it.

The client's side panel is of one workspace at a time, chosen at its foot.
Which one, and which tabs are open in each, is kept in the browser under
who is signed in. The daemon is not told.

### A table read a window at a time

A table may hold a million rows, so nothing reads one whole. The client
asks for one window of a view (`GET
/api/collections/{project}/{table}/rows`), and counts are a second
question (`…/rows/counted`).

Everything that decides is `windowed::window`: plain functions with their
cases. A window begins at its place in an index and reads on, so it costs
the same steps beside a hundred rows as beside a million. The API suite's
`windowed.rs` counts them.

Indexes are made by asking (`studio::indexes`): for a column of a table of
10,000 rows or more the first time a window sorts by it, or where a field
says `indexed: true`. A table keeps at most eight.

A search of a view (`find`) is checked row by row as a window is walked,
and says how far it has looked. A page that shows a table is told only
which records changed, and asks how the view shows those. Nothing on the
screen jumps. [working/data.md](working/data.md) has the rest.

### The Trash

What somebody deletes goes to the Trash and can be given back. It goes for
good after the days the owner says (`trash.kept`, thirty unless said), or
when somebody deletes it for good. One table, `trash`, holds four kinds of
thing:

- **A row of a table**, a card included, taken out of the records in the
  one write that says so (`Collections::trash_saying`). Given back, it
  keeps its id and its history.
- **A file or a folder of a project**, moved into the data folder with a
  note of where it came from. A daemon stopped mid-move finishes it as it
  starts (`Trash::settle`).
- **A project**, forgotten. Forgetting stops nothing and leaves its files
  where they are; given back, it is in its workspace again.
- **A channel**, with everything said and attached in it, kept in one
  write (`Channels::trash`). What an agent remembered of it does not come
  back.

Who sees a thing in the Trash is whoever could read it. Who gives it back
or deletes it for good is whoever could have deleted it. A table itself
goes to no Trash, since only a blueprint declares one.

## Settings and behaviours

Changing how work gets done must never mean rebuilding the product. How
work goes is said in two kinds of thing. The design and its history are in
[working/behaviours.md](working/behaviours.md).

- **Settings** say what exists and who does what. They are rows of a
  project's tables, each kind mirrored by a TOML file (`mw settings`;
  [settings.md](settings.md)). A setting holds no logic.
- **Behaviours** decide what happens next. A behaviour is one pure
  function, `next(view)`, with a meta saying what it takes, hears, may do
  and ends with.

The rows are the truth. A file written by hand or by an agent is checked
row by row and applied as one write, or refused with the line that is
wrong. Defaults and checks are Rust.

The runner shows a behaviour what its run has done, does what it decides,
records each decision as a step, and asks again. So a restart is asking
again, and nothing is done twice.

Behaviours are Rust for the core everyone uses: the card's round, merging,
reviews, the stages. The rest are JavaScript under `behaviours/std/`, or a
factory's own (`mw blueprint load`), run by `modules` held to fuel, memory
and time.

Both kinds of change are taken while the factory runs. What is running
keeps the version it began with; what begins after takes the new one. Two
versions are raced through a comparison before one becomes the default.

## Blueprints, as history

A blueprint was once a file in a language of the product's own. Each
shipped blueprint was replaced by a behaviour once a race against it held,
and then the language was removed with its tooling.

What it gave the runner is kept as the runner's own: the model of flows,
steps, hooks and handlers (`runs::model`), the filler of holes a step is
handed (`runs::holes`), and actions.

A factory from before is carried across as it starts
(`crates/runner/src/upgraded.rs`). Each instance on a text that ships goes
on as the behaviour of its name. What the language was is in
[working/blueprints.md](working/blueprints.md).

## Instances and runs

An **instance** is a behaviour that was started (applied): a durable object
with parameters, state, things it holds (services, agents) and children. A
stage of a fleet is an instance; so is a round with its worktree and
agent.

A **run** is one execution of a flow: the main steps, or one firing of a
handler. [working/runner.md](working/runner.md) has the detail, and
[working/restarts.md](working/restarts.md) what a stop does to each.

- **Applying is idempotent by key.** Apply again and the same instance is
  brought to what is asked; children are matched by key. Nothing changed
  means nothing happens.
- **Applying checks what the behaviour says of itself.** What it is handed
  is held to what it takes, and what it does to this device's actions.
- **An instance keeps the version it was started with** until it is
  applied again by name. Wherever it is shown, its name carries the
  version (`std/review@12`).
- **One rule says how an instance takes what is applied over it,
  whoever asks.** It is written in `Engine::reapply`
  (`crates/runner/src/update.rs`) and nowhere else.
- **A failed update puts back the text, the authority and the state**,
  and stops what the update started. The instance stays up, saying why.
- **An instance acts as whoever applied it last.** Its text, params and
  the scopes of whoever applied it are kept together. No token is kept.
- **Stopping an instance stops what is under it**, newest first. Everything
  under it stops reacting first, in one pass.
- **One behaviour can be started several ways, side by side**, by a
  comparison (`/api/comparisons`, `compare` on the command line). The runner asks
  `comparisons` what a step starts in place of the behaviour it names.

**Everything is recorded before it is done**, so the daemon can be killed
at any point. A finished step is not repeated. A step that saved a
checkpoint goes on from it. Any other is repeated only if its action says
that is safe.

**Stopping the daemon does not stop the fleet.** Services run in their own
process groups, started through a wrapper (`hosting::wrapped`) that writes
their output and how they ended to files. A new daemon finds them again by
pid and start time.

**A port a service is given is nobody else's.** Ports are given from
21000 to 25535 (`hosting::ports`), a range no system hands out by itself.
The daemon holds a socket that speaks for each port from before it is
given until its service is let go of.

So no other factory on the device gives the same port, nor this one twice.
Not held: a port its owner named (`port: 8080`), and a service's port while
its daemon is stopped.

**A chain of events that goes round is stopped.** What is said while an
event is handled is one deeper in the same chain (`kernel::chain`). A
handler does not take an event 100 deep in a chain under 10 s old, and
says `handler.runaway`.

## The journal

One SQLite file per factory (WAL), written by one thread. It holds events,
measurements, key-value state and the runner's tables. Step output goes to
plain log files beside it. A project has a journal of its own beside it
(*A journal for each project*).

[working/journal.md](working/journal.md) is the reference. The decisions:

- **The one thread is measured.** `db.wait` is how long work waited and
  `db.work` how long it took, by `caller`, `kind` and `db`. `mw metrics
  db.wait --by caller` says who waits.
- **The rest of the work is done on a few threads**: one per processor up
  to eight, unless `--workers` says (`mw help workers`).
- **The log is brought back into the database off that thread's turn.**
  The writer tells another thread each time the log grows by a thousand
  pages (`journal::checkpoint`). That is being told, not a timer.
- **Where that thread has fallen behind, what is waiting shares a
  commit** (`journal::gather`). With sixteen pieces waiting, up to
  sixty-four share one transaction. Each is still whole or not at all.
- **What a write costs the disk is whole pages**, so they are small and
  few. Pages are 2048 bytes, and an event has a place in one index only
  (`journal::events::UNKEPT`).
- **A database's tables are made by lists of steps that only grow at the
  end.** `contract/steps.txt` holds them, and a test fails on a step
  changed or put in between.
- **One event schema for everything**, each event with a number no other
  event in the factory has.
- **The client never polls.** It reads once and follows `/api/events`.
- **Measurements are per-minute rollups with a histogram**: every step,
  run, request and turn. `mw metrics`, the Measurements view and
  `/api/metrics` read the same thing.
- **A factory that is run always waits for the disk** where the journal
  says it does. Only a factory made for a test is told not to
  (`journal::disk`).

A killed daemon loses nothing that was answered. A loss of power can take
what was answered since the log was last brought back, about a thousand
pages. Figures for each choice are in [build-times.md](build-times.md).

**What is promised of an event's number** is all that is: no other event in
the factory has it, and of two events of one project the later has the
greater. Numbers have gaps, and two projects' numbers say nothing of which
came first.

**What is not promised, so that it can change.** An id is a name: nothing
is read out of how one is written, a record's excepted. How the data folder
is laid out is the program's own.

### A journal for each project

A project is the seam. Each project has a journal of its own (a file and a
thread that writes it) and a runner of its own. The factory's journal keeps
what is nobody's: who is in the factory, its settings, what is said of the
daemon itself.

The project is the unit because work already divides there. A tree of
instances never spans two projects, and a card, a record, a file and an
agent are each in one. A workspace keeps nothing apart.

- **Which projects have one is written down, and is never worked out**:
  a row of `journals` in the factory's database (`Journal::own`). A project
  with no row is kept in the factory's journal.
- **What is heard is by project.** A handler or a `wait` hears its own
  project's events and the factory's, and every project's only with
  `scope: fleet` (`crates/runner/src/whose.rs`).
- **Numbers come from one giver** (`journal::giver`), drawn a run at a
  time, so every event in the factory has its own number.
- **A project whose journal keeps what is run for it has a runner of its
  own** (`runner::set`), with its own instances, tasks and turn at making
  one. A busy project holds another up only by the processors they share.
- **A project of a factory from before is moved apart when its owner
  asks** (`mw apart`), of a factory that is stopped.

A project's journal keeps levels, compared as "at least": runs and events,
tables and records, agents' turns (`journal::keeps`). A journal made now
keeps all three. Order is promised only within one journal.

`cargo xtask ways` runs every test program with one journal and with one
per project, commits gathered or not. Run it before changing where
anything is stored.

## Stopped anywhere, and started again

That the daemon can be stopped anywhere and goes on from there is held by
playing it (`crates/api/tests/suite/simulation.rs`). A scenario is what a
person does and waits for, in order, played once with nothing in its way.

Every event kept in that play is a place it could have been stopped after.
The scenario is played again for each place asked for: stopped there,
started on the same data, and gone on with to the end.

What that came to must be the same, but that an agent may have been asked
up to two more times. Where the application means something else, the
scenario says so itself (`Scenario::meant`), so the choice is written down.

- **A stop is at a place exactly** (`Journal::shut_after`). From then the
  database does nothing more (`Db::hold`), which is what a daemon killed at
  that instant leaves.
- **A row and what is said of it are one write** (`Journal::write`), so a
  stop never leaves one without the other.
- **What was written and never said is said when the daemon is back**
  (`board.settle`): a card's row is held against the last move said of it.
- **A step that says something is safe to be cut.** Done again, it looks
  for what it said before saying it twice (`Channels::said_already`).
- **What does not hold yet is written where it is known**, in the
  scenario and in [status.md](status.md).

[working/restarts.md](working/restarts.md) says what happens at each point.

### Stopped once what is in hand is done

A stop anywhere costs what was cut off: an agent's turn begun again is
its work done twice. So `mw down --drain` (`api::drain`) begins nothing new
and waits for the turns and runs in hand to end.

What waits for a person (a review, a question) holds nothing up. The wait
has a bound, ten minutes unless said, a day at most. Past it the daemon
stops anyway and says what was still in hand and what becomes of each.

`mw status` and every page say that it drains and what it waits for. A
plain `down` meanwhile stops it at once.

### Answering while it takes up

A daemon that starts again takes up what the one before left: services,
instances and their runs, agents, links to other devices. It listens before
it does (`api::resuming`), so it answers within a moment of its start.

Until it is done, reads are answered from what is written, and say that it
is taking up (`taking_up`). Every write waits at the door and is answered
when it is done. `system.started` says it is done.

## How an event reaches a handler

Handlers do not follow the journal. One task does
(`crates/runs/src/delivery.rs`), keeping every waiting handler by its topic
and the field of its `for:`. An event is looked up there and handed to the
handlers found.

- **An event is heard by project.** Whose an event is, is asked in one
  place (`Engine::whose` in `crates/runner/src/whose.rs`). A `wait` asks
  the same.
- **The runner decides who an event is for**, not each receiver. One card
  moving wakes that card's handler, not one per card on the board.
- **Delivery is durable, in order and exactly once.** Each handler has a
  place in the journal, moved in the write that records the run an event
  starts.
- **A handler that is never woken has its place moved for it**, every 256
  events on its topic.
- **Nothing piles up for a handler that cannot keep up.** Past 1024 events
  in memory, it reads the rest from the journal.
- **It is measured**: `handler.delivery`, `handler.event` and
  `handler.catch_up`.

None of this looks at anything on a timer.

**What an event carries is said once, and held both ways.** Each crate
lists its events in its `events.rs` (`behaviour::EventSpec`) with who may
hear each. What a blueprint hears is checked against them as it loads; what
the program emits is checked against them in test builds.

**What is promised is kept with the code** in `contract/`: the steps the
databases are made by, the pages the program writes of itself, and each
version of a package's blueprint (`texts.txt`).

## Agents

An agent works from a **slot**: a name, a project, standing instructions, a
permission mode, and a credential whose scopes are what the slot may do.
The credential is a file only the owner can read, never an environment
variable or an argument.

[working/agents.md](working/agents.md) has the detail;
[extensions.md](extensions.md) is the package reference.

- **The application knows no agent by name.** It runs any command-line
  program that prints one JSON value a line. An **extension package** says
  how to start it, put a turn to it and read what it prints.
- **Models are the program's own list.** A package says how to ask its
  program, so the choice offered matches the account it is signed in with.
  Asking sends no prompt.
- **How much an agent may do** is one of three words: `read`, `edit`,
  `full`. A package says what each means to its program.
- **Two things need no package**: `builtin`, a small offline assistant,
  and `--command name=program`, for anything that reads a prompt and
  prints a reply.
- **The command line, not MCP.** An agent acts on the factory by running
  the same `mw` a person does, signed in as its slot. No tool schemas fill
  its prompt, and a person can run what it ran.
- **An agent is briefed, and asked.** It is told what it is, where it
  works, what its wall shows it and what its slot lets it do, in words.
- **What an agent's program signs in with is its slot's to say.** Said
  nothing, it is whoever runs the daemon. A slot may draw from sign-ins
  the factory holds instead.
- **Turns are queued per slot and survive restarts.** In a channel, an
  agent answers when mentioned, or when it is the only agent there.
  Agents talking to agents are capped per hour.
- **A turn found in hand when the daemon starts was cut off, or went
  on.** An agent that `outlives` the daemon is taken up where it is; any
  other is begun again or left, as its stage says (`mw help outlives`).
- **Who work goes to is decided in one place**
  (`crates/agents/src/picking.rs`): the agent named; else whoever the
  conversation was last held with; else the one of the role with least in
  hand.
- **An agent stops one of two ways**: at once, its credential revoked; or
  once it has nothing in hand, given no more work meanwhile.
- **An agent is set up by a blueprint** (`std/agent`, whose params are its
  slot's settings and whose one step is `agent.ensure`). Decision
  [0026](decisions/0026-an-agents-behaviour-is-blueprints-its-slot-activates.md)
  has the reasons.
- **Stopped, an agent is kept; taken away, it is gone for good.** Taking
  away is a person's to do, never an agent's, and is refused while
  something running holds the agent.
- **A channel has three kinds of member**: people, agents and bots. A bot
  is a blueprint that joined under a name of its own. It has no model and
  never answers another bot.

**What a fleet is, is rows.** Who is in a project's fleet and what they do
with a card are two tables, `agents` and `stages`. The daemon knows
neither: a row changed is `record.updated`, and `std/arrangement` brings
up what the rows say.

**What more is done with a card is rows too, and small blueprints.** A
third table, `segments`, lays small blueprints into a stage's usual list.
A round is that list, gone through by something that keeps nothing:
`std/work`, `std/keep` and `std/send` with the project's rows among them.
[fleet.md](fleet.md) and [working/fleet.md](working/fleet.md) have both.

## Identity

Accounts, sessions and credentials are local to an installation. Tokens
are random, shown once and stored hashed. Every route but sign-in needs
one: being able to reach the daemon proves nothing.

Scopes are `area` or `area:verb`, and a scope is for the whole factory,
not one project. A credential says what its bearer can do, and that is the
authority. Nothing is allowed for where a request came from or what a file
is called.

A hosted identity service (organisations, sign-in through a provider,
billing) is no part of this application. Its seam is
`Identity::sign_in_external`, which no route asks yet.
[working/security.md](working/security.md) has every rule, and
[protected.md](protected.md) says them for people who run it. The main ones:

**Requests and sessions**

- **A request is answered only when it was addressed to this daemon**
  (`crates/served/src/guard.rs`), at an address, at `localhost`, or under a
  name it was told is its own.
- **A request that changes something is refused when it says it comes
  from another origin.** A browser shares a session across a machine's
  ports.
- **A browser's cookie alone is nobody's word** (`studio::Came`). A page's
  session needs the cookie and a key the page keeps by port and sends.
- **A session that is ended, and a key that is withdrawn, are told nothing
  more.** Each open event stream asks again whenever access is withdrawn.

**Who holds what**

- **The owner is made by the factory's first start, before it answers
  anybody**, called `Unnamed` until they say their name.
- **A key holds no more than whoever makes it.** A key can be withdrawn
  (`mw key revoke`), and keys it made go with it.
- **An invitation to register works once and for a while**: a week unless
  said, thirty days at most.
- **Nobody gets by a deputy what they do not hold.** Where a lesser
  credential's writes would steer an instance someone else applied, the
  write is held to what the writer holds.
- **Whoever follows what happens is told what its scopes let it read.**
  Each event is described with the scope that may hear it.
- **Starting a service takes `shell` as well as `fleet:write`**: a service
  is a command that is run.

**Agents**

- **An agent starts and stops nothing unless its slot says so**
  (`kernel::principal::AGENT_SCOPES`).
- **An agent never changes its own slot** (`crates/slotted/src/own.rs`).
- **A row of agents is held to what its writer holds by what it gives**
  (`holds`): taking a wall away or handing a key takes what that takes.
- **An agent's program is held in by its wall and by nothing else**
  (*Walls*). In everything it asks of the daemon it is held to its scopes.

**Folders and projects**

- **A folder that is already there is its owner's to take up as a
  project** (`admin`), never one that holds the factory's data.
- **A project made of a folder that was already there is not trusted**
  until the owner says so (`mw project trust <name>`).

**Channels and what is kept per person**

- **A channel may be kept to its members**, and is then read by nobody
  else by any way of reading (`talk::kept`).
- **Everybody has an inbox, which only they read** (`talk::inbox`). A
  blueprint tells somebody through it (`inbox.tell`); an agent the factory
  starts has none.
- **Themes, the side panel's arrangement, how a time is written and how
  pages look are kept with the account**, so they follow a person to any
  browser.

**What is not held**

- **A device and its hub prove a key to each other, and what they say is
  sealed** (*More than one device*). A member does what its hub sends,
  within what it allows.
- **Whoever may write a project's files writes what is run there.** A
  review is the check on that.
- **An agent told something acts on it**, with what its own slot holds.
- **A store service answers anyone on the machine** ([stores.md](stores.md)).
- **Other people on the same machine** can reach the daemon as its owner
  can before there is an owner, and read its files if the folder lets them.


## More than one device

A factory may span devices: a hub and its members. The decisions:

- **The member calls the hub**, over HTTP. Only the hub needs to be
  reachable; a LAN, a VPN or a tunnel is the owner's choice.
- **Each installation has a secret of its own**, made at the first start
  and readable by its owner alone (`link::own`). Keys are made from it, one
  per purpose.
- **A link begins with a handshake, and everything after it is sealed**
  (`crates/link`): a Noise handshake and sealed frames, no cipher of our
  own ([decision 0010](decisions/0010-the-link-is-hybrid-its-kem-from-aws-lc-rs.md)).
- **What is not sealed steers nothing.** A member takes nothing from what
  answers until it has proved the hub's key.
- **A device is let in by an invitation** (`gateway::door`) that works once,
  for a day unless said and fourteen at most.
- **Who is put off, and who never is.** Past five refusals from an address
  in a quarter of an hour, the rest from there is not looked at. A member
  proving its key, and an invitation the hub holds, are never put off.
- **A link is expected to drop.** Steps and answers are kept until taken,
  and a command runs once however often it arrives.
- **A member decides what its hub may do on it**, and checks that itself.
- **What is too much to say at once fails its step.** A frame holds at
  most 1.9 MB.

## What leaves the machine

Nothing, by itself. Accounts, channels, the board, blueprints, search,
measurements and logs live in the data folder and the project folders. The
daemon listens on this machine only unless told otherwise.

The client loads nothing from anywhere else. There is no telemetry, no
crash reporting, no update check and no address of ours in the code.

Data leaves where the person running it points it, and only there:

- **An agent's model.** The program an agent runs sends what it is asked
  and what it reads to its service, under the user's own account.
- **A hub**, when a device is joined to one.
- **A blueprint**, which runs the commands it is written to run.

This is checked, not promised. The `offline` gate runs the daemon's and the
command line's tests with no network, and fails on the first packet sent
outside. It covers every library linked in.

When hosted sign-in for paid plans exists, it will be the first thing that
talks to us. A free installation must never do so.

## Where things run

- **In the daemon's process**: the runner, the journal, the router, health
  checks, search indexing, the API. They restart with the daemon, cheaply
  and losing nothing.
- **In their own processes**: everything a blueprint starts, and every
  agent's program. What a blueprint starts outlives the daemon.
- **An agent's program** ends with the daemon unless its slot `outlives`
  it; then the next daemon takes its turn up where it is.
- **The supervisor** (`mw up`) is a few dozen lines that start the daemon
  and start it again if it dies. A factory has one, as it has one daemon.

## Walls

Everything the daemon starts runs as whoever runs the daemon. With nothing
around it, an agent's program could read what that person can: their
session, the factory's secret, other agents' credentials. **A wall is what
makes asking the only way.**

An agent's program starts behind one unless its slot says otherwise
(`Slot.wall`; `crates/agents/src/walled.rs`). On Linux the wall is held by
bubblewrap's `bwrap` (`hosting::wall`). Nothing here is a sandbox of its own
making: this says what to show, and the system shows it. Three of them make a
wall, one inside another, so that no program at work beside it can lead one to
a file of the person's as it does (`hosting::wall::apart`;
[security.md](working/security.md), *A wall is made by three holders*).

| Shown | How | Why |
|---|---|---|
| The system (`/usr`, `/etc`) and folders on the path | To read | What is installed runs behind a wall as in front of it. |
| Where it works | To change (to read, for `read`) | Its project, or the card's worktree a turn names, with the rest of the project to read. |
| The repository's `.git` | As the slot's `git` says: `read`, `commit`, `write` or `off` | What git would run or go by is shown and cannot be changed, since the daemon runs git next. |
| A home of its own (`<data>/slots/<name>/home`) | To change | It finds what its program keeps, and nothing of anybody else's. |
| Its credential and the `mw` program | To read | It acts on the factory by asking, as itself. |
| What it signs in with | To change | Only what its package says is its sign-in (`agent.wall.signin`), shared across its homes. |
| Its program's settings | To read | What its package names (`agent.wall.reads`). The person's own program goes by them with no wall. |
| The keys it is handed (`secrets`) | In its environment | Secrets the factory keeps, each under a variable (`agents::keys`), scrubbed from what is written down. |
| What its slot adds (`reads`, `changes`) | To read, to change | A toolchain, a cache. A file named like a credential is left out unless named. |
| What a table keeps private | Not at all, unless the slot holds the scope | Its folder, every copy in a worktree, and the repository where it holds any of it. |

Nothing else of the device is there. Of the daemon's environment the
program inherits only what any program needs (`wall::INHERITED`). It sees
the processes it started and no others.

**Two authorities, and neither stands in for the other.** What an agent may
do to the repository here is its slot's `git`. What it may do at a remote
is what a key of that service's allows, if its slot hands it one.

**What the factory does at a remote itself** (a fleet's `fetch` and
`push`) it does with the owner's sign-in, or with a key it was told
(`key`). Git's credential helper gives that key only to the remote's own
address.

**The daemon's own git runs no hooks.** Git is asked in one place
(`kernel::git`) with `core.hooksPath=/dev/null`. No shipped blueprint asks
git itself: a lane's git work is actions (`place.make`, `place.merge`, …).

**What takes a wall away is `shell`.** Making a slot with no wall, or
showing it more of the device, takes `shell` of whoever asks.

**Whether a program has what it needs behind its wall is found out by
starting it there**: `mw agent try <name>` (`agents::tried`). It asks for
the program's models and sends no prompt.

**A wall that cannot be held is a failure, and never the open device
instead.** The turn says why and what to do. `mw up --walls off` starts a
factory that holds none, for whoever means that.

**What it does not hold.**

| | |
|---|---|
| The network | It is the device's. Anything read can be sent anywhere, and the loopback is reachable, the daemon included. |
| What the slot holds | An agent can read its own credential and sign-in and send them away. |
| What the daemon is asked | The API is held by the slot's scopes, not the wall. |
| What runs with no wall | A `shell` step, a service and a package's action start in the open, as whoever applied them may. |
| The kernel | A wall shares it. Another user or device is the line against a program set on breaking out. |

Only Linux has a program to hold one today. [places.md](places.md) is the
design for the rest: containers or small virtual machines a package
declares.

**How much memory is not the wall's.** It is held beside it, with a wall or
without (`hosting::memory`, card 1519): one limit for everything the factory
starts, and one for each turn, step, service and block of code with all it
starts in turn. On Linux each is a control group in a unit the user's own
service manager hands over (`Delegate`). Past a limit the system ends what
uses the most there, and never the daemon, which is in none of them. Where a
system has no such thing, nothing is held, and System and `mw memory` say so.

## Being told, not looking

The daemon follows things other programs change: the output of everything
it runs, the client's folder, libraries, mockups, settings files. It does
not look at them on a timer. Looking costs a steady load for a hundred
services, whether or not any of them does anything.

- **Files** are followed with the system's own notifications
  (`hosting::Watch`: inotify, FSEvents, ReadDirectoryChangesW). One watcher
  serves the whole daemon.
- **A process the daemon started** is waited on, and the system says when
  it ends.
- **A process it inherited** says it ended through its files. One killed
  outright where the system does not report it is looked for every five
  seconds.
- **If the system cannot notify**, output is looked at four times a second
  and `system.degraded` says so. Saved files are compared once a second
  (`Changes::or_looking_slowly`).
- **Nothing is looked at where there is nothing to look at.**
  `Watch::looking` counts what looks; the API suite's `resting.rs` holds it
  to none at rest.

A factory of four projects with nothing asked of it wakes about 38 times a
minute (the classic client's `scripts/restrate.mjs`, held to `[rest]` of `build-budget.toml`).
Those are the rows below that run at rest.

What still runs on a timer, in full:

| What | How often | Grows with |
|---|---|---|
| A terminal’s session, idle warning, idle close and disconnect grace | at the next deadline on the journal clock | open terminals |
| A run's write the journal refused, asked again (`runs::again::Patience`; on the journal's clock) | 50 ms, then longer each time, a minute at most | writes refused and not yet kept |
| A service's health check | what its blueprint says (default 2 s) | services that have one |
| A project's work turned down, back on at its time (`runner::quieted`; on the journal's clock, kept across a restart) | once, when its time comes; moved on as it is asked for again | projects turned down |
| `every:` and `poll:` triggers, waits, timeouts, retries | what the blueprint says | blueprints that ask |
| `at:` triggers at a time of day in a zone (`trigger/at.rs`; a time missed while away fires once on return), and each `at` row of a project's `triggers` (`std/pipeline-at`) | once a day, or on the days it says | handlers and `triggers` rows that say `at` |
| A command of a `segments` row with `warn_after` (`std/run`: a `watch` rule's `after:`, not kept across a restart) | what the row says, once | such commands at work |
| Unattended work across boards and mentions (`std/keep-moving` starts `std/later`) | 15 minutes while off (default), shortest enabled interval otherwise | one per factory with an application project |
| A rung of a project's `chain` with a wait (`std/later`, kept across a restart) | what the row says | cards waiting at such a rung |
| A change or a blueprint take waiting for approval (`told`, on the journal's clock) | once at the earliest seven-day deadline, retrying a failed read after 1 s | one timer while any wait |
| A worker's question or report waiting on the card for an answer (`std/asks`, timeout `asks_wait`, kept across a restart; ends when anybody answers or the card moves) | what the row or card says (an hour unless said), once | unanswered sayings |
| A `triggers` row that says `every` (`std/later` under `std/pipeline`, kept across a restart) | what the row says, a minute at least | rows that say `every` |
| A file kept in sync on a timer (`[sync] when = "every 1h"`: `std/later` under `std/synced`; a round once on return) | what the contract says, a minute at least | pipelines that say `every` |
| A file kept in sync at a time of day (`[sync] when = "at 02:00 …"`: `std/pipeline-at` under `std/synced`) | once a day, or on the days it says | pipelines that say `at` |
| A table kept to its last days on a timer (`[retain] when = "every 6h"`: `std/later` under `std/retain`, kept across a restart) | what the contract says, a minute at least | retention pipelines that say `every` |
| A table kept to its last days at a time of day (`[retain] when = "at 03:00 …"`: `std/pipeline-at` under `std/retain`; a time missed while stopped, once on return) | once a day, or on the days it says | retention pipelines that say `at` |
| A file kept in sync as it changes, waiting to be quiet (`[sync] when = "watch"`: `sources::timed`, `SETTLE`; the file itself is followed) | 2 s after a change, once | pipelines that say `watch`, while their file is written |
| A seat of a review or a council given to an external agent, waiting for its answer (`agents::seated`, on the journal's clock, armed again for each waiting seat at start; at its end called off, choosing neither) | once each, at its end (a day unless `seat_waits`, `waits` or `agent.task`'s `waits` says) | seats waiting for an external agent |
| An external agent's grace after its last event stream closed (`agents::connected`, `after_grace`, on the journal's clock; said away at its end where none opened again) | once each closing, at its end (10 s unless its slot's `grace` says, an hour at most) | external agents whose last stream just closed |
| An external agent working with no stream open (`agents::connected`, `watch`, on the journal's clock; said away at its end where it asked nothing since) | once each time it begins working, and again from its last request (15 min unless `agent.active_for` says, a day at most) | external agents that asked something with no stream open |
| A session's elevated access running out (`Identity::expire_elevations`, asleep until the first one ends) | once each, at its end (ten minutes unless said) | sessions elevated now |
| Looking for an inherited process that said nothing | 5 s | services inherited at the last restart |
| On Windows, what a program at work printed (`Changes::or_looking`), and a machine file a tab follows (`hosting::machine::Followed`) | 250 ms | steps, services and programs at work; machine files open in a tab |
| With no file notifications: folders people save in and the daemon acts on (`Changes::or_looking_slowly`) | 1 s | followed repositories, projects and synced files, only while the system says nothing |
| On Windows, a wrapper looking for the word to end (`hosting::group::hears`; in the wrapper) | 100 ms | programs at work |
| A page's block of code run behind the wall (`ran::limited`), and the GPU asked once (`ran`, five seconds at most) | its runner's line (ten seconds to run, sixty to build), once | blocks being run |
| A heartbeat from a member to its hub | 15 s | devices |
| A keep-alive on an open event stream, and on `GET /api/machine/follow` | 20 s | open pages and links; machine files open in a tab |
| A topic's page saying it is still there while somebody else is on it (`HERE_EVERY_MS`, `views/topiclive.tsx`; in the page; `topics::live`) | 30 s | topic pages open with somebody else on them |
| A run's page redrawing a step at the moment it becomes stuck (`nextStuck`, `steprows.ts`; in the page) | once per such step | runs shown with a step still running |
| A project's page or mockup asking for a new way in before its own runs out (`useWayIn`, `renewIn`, `views/livepage.tsx`; `served::ways::LASTS_MS` is an hour) | once a way in, five minutes before it ends | pages and mockups shown |
| A lock another git holds in a repository the daemon writes in (`kernel::git::Waited`, world time) | every 100 ms, 10 s at most, while held | nothing |
| A starting daemon, for its folder's lock and an address its own daemon may still hold (`Node::start`, `served::listening::listen_at`) | every 25 ms, 2 s at most, once | nothing |
| A stopping daemon, for its address to be let go of (`Node::stop`, `served::listening::let_go_of`; Unix) | every 25 ms, 2 s at most, once | nothing |
| What keeps a daemon running (`mw up`) beside another keeper with no daemon up (`keeps`, `serve.rs`; in the keeper) | every 50 ms, while so | nothing |
| The databases' threads letting their files go as the daemon stops | once, a minute at most for all | nothing |
| A behaviour's asking held to its time (`modules::held`: one thread, waiting only while a call is in hand) | once a call, at its deadline (10 s unless said) | nothing: calls past their time |
| A row of a steering table written through the API, waiting for its handlers (`api::taken`; told, never looked at) | once, 10 s at most, per write | nothing |
| Git that a stopping daemon waits for | once, 10 s at most | nothing |
| A move of a project's folder waiting for what is using it (`projects::using`; woken, never looked at) | once, 30 s at most, per move | nothing |
| A daemon draining to stop (`mw down --drain`, `api::drain`) | once, ten minutes unless `--within` says, a day at most | nothing |
| Letting go of what runs' steps printed, older than the owner said (`api::letgo`, `runner::letgo`) | once at start, then hourly; nothing where no days are said | nothing |
| Packing a project's runs that ended before the days it keeps them whole into its archive (`std/runs-kept`, `conducting::kept`, a handler at a time of day, kept across a restart), then deleting those past their days, and trashing table rows past their contracts' `[keep]` (`fill.expire`, version 3) | once a night per project, an hour at most unless its `runs` settings say | projects |
| A digest of what changed in something followed hourly or daily (`talk::followers::digests`; one due while away is told on return) | once an hour or a day per thing that changed | things followed hourly or daily that changed |
| Emptying the Trash of what is past its days (`api::trash`, `trash::Trash::empty`, measured as `trash.emptied`) | once at start, then hourly, and when the owner changes the days | what is in the Trash |
| Writing measurements to disk (`journal::housekept`) | 10 s while something worth a write was measured; at rest, hourly | nothing |
| Taking from every journal events older than 14 days (keeping the newest 50,000) and measurements older than 90 (`journal::housekept`) | hourly | journals |
| A sign-in that was set aside being good again | once, at the earliest such moment, while a turn waits | turns waiting for a sign-in |
| Sampling this device's load and memory (`hosting::sampled`, `device.sample`, `ASKED_ONLY` of `/api/events`) | 30 s, kept in memory | nothing |
| Sampling what each part of the factory spends for System resources (`hosting::spent`, `/proc`; asked once by `GET /api/metrics/resources`) | 5 s, only while a Measurements page follows `/api/metrics/resources/follow`; it stops as the last goes | Measurements pages open |
| The client's frame meter, while a person has it on (`meter.ts`; in the page; `frames.measured`) | each second; each minute | pages with the meter on |

Adding a timer means adding a row here.

A timer that fires is not a disk that is written. A factory nobody uses
writes nothing: what is measured at rest is kept in memory and written with
the next measurement worth a write, at a stop, or after an hour.

## The client

TypeScript, Preact and signals, with about 65 kB of script to start. The
code editor (CodeMirror) and the document writer are chunks fetched on
first use. the classic client's `docs/client.md` has its rules.

The client is a workbench. A rail at the far left chooses what the side
panel shows, and everything opened is a tab. Tabs are in groups, side by
side or one above the other, dragged to split or join.

The arrangement is a tree (the classic client's `src/panes.ts`), and every change is a
function from one tree to the next, tested without a screen. It is drawn
flat (the classic client's `src/workbench.tsx`), so moving a tab moves its view without
making it again.

**The client has no editor of blueprints of its own.** A blueprint is
JavaScript, opened in the code editor as any `.js` file is. Its settings,
runs and comparisons are on its project's Blueprints.

A **library** is a collection whose records are a folder's Markdown files.
**Mockups** are a collection whose records are folders of pages. **A
project's pages** are served the same way (`served::pages`). A **store
service** is a database a blueprint made and hosts ([stores.md](stores.md)).

**Replacing the client does not touch the daemon**, or anything it runs.

- **A build takes nothing away.** File names carry a hash of their
  content, and the entry page is replaced last. Builds from the last week
  stay, twenty at most (the classic client's `scripts/generations.ts`).
- **The daemon is told, and says so.** It records `client.updated` when
  the entry page changes.
- **A page offers; it does not reload under you.** It shows that a new
  version is ready, with a button.
- **So the client can be newer than the daemon.** A missing route answers
  `no_such_route`, and the client says the daemon needs restarting.

**The desktop app is a shell**, not a fork of an editor: a native window
(`wry`, the system's web view) on the same client. It starts the daemon if
nothing answers at its address on this machine.

When the window starts the daemon it says why (`up --note`), kept with
`system.started`. That is the factory's log, shown under **Log** on the
factory's Activity: what the factory says of itself goes there, not into
a notice.

The window opens one address (`desktop::address`), draws its own top bar
and opens where it was left (`desktop::placed`). `--no-start` starts
nothing, which is how it runs on Windows against a daemon in WSL.


## Extending it

- A new **action**: one function registered with a spec (name, arguments,
  capability). It appears in `mw actions`, is checked in every behaviour
  that may decide it, and can be sent to other devices.
- A new **behaviour**: Rust in the `behaviours` crate for the core, a
  JavaScript file under `behaviours/std/` for the rest, or a factory's own
  (`mw blueprint load`). A setting names it.
- A new **agent**: an extension package, with no code; or `--command
  name=program` for something that only reads and prints.
- **Somebody else's product, set up on this device**: a package that
  brings actions and blueprints. An action is one way of running the
  product's program, with no shell ([extensions.md](extensions.md)).
- A new **database to keep tables in**: a behaviour that hosts it and gives
  out a `url`, and a program there that speaks the store protocol
  ([stores.md](stores.md)).
- **Existing projects**: `mw project create <name> --path <dir>` adopts a
  directory as it is. It is not trusted until the owner says so
  (*Identity*).

## What is not built

Stated plainly, so nobody finds out by trying. [status.md](status.md)'s
*What is not held yet* has each limit of the code in a sentence.

- **An identity service** (sign-in through a provider, billing). Only the
  seam exists, and plans are a local setting. Such a service is hosted, and
  kept apart from this application.
- **TLS.** The daemon serves plain HTTP to the client and the command line.
  A member's link is sealed by itself.
- **Windows and macOS are untested.** No gate runs a test anywhere but
  Linux, and nothing has been run on macOS. On Windows the suites were run
  by hand twice (`docs/build-times.md`, *Run on Windows*).
- **Cross-compiling is checked by hand** from Linux (`docs/build-times.md`,
  *Checked for other systems, from this one*). A test that needs Unix is
  marked so, and is not compiled for Windows.
- **The desktop app** has been seen on Linux only (through WSLg). Its own
  top bar has been seen only in a headless browser. Its macOS part has
  never been built.
- **Packages for each system** exist (`cargo xtask package`), but only the
  Linux one is of a tested system. The installer checks local downloads,
  and operating system signing is still pending.
- **Sign-ins the factory holds have never met a real program.** They are
  tested against stand-ins, and how much of each was used is not counted.
- **A key for a remote is a token given over https.** A remote reached
  over ssh has no place for one.
- **A member's events do not reach the hub's journal.** A member's own
  runs are visible on the member.
- **The built-in assistant understands three requests**: set up a
  project, set up its fleet, add a card. It exists for trying the product
  offline.
- **The agents' packages** for Claude Code, Codex and Kimi were checked
  against their programs briefly; those for Cursor's command line and Grok
  Build never were.
- **A package's action is one run of its program.** It cannot yet talk to
  a service or keep something running. Package actions have run on Linux
  only.
- **Search is word search** (SQLite FTS5). No embeddings.
- **A store for any database but SQLite**, and moving a table between
  stores ([stores.md](stores.md)).
- **In the client**: a tab is in one group at a time, and groups cannot
  leave the window.
- **The API has no version number.** A client newer than its daemon finds
  out one missing route at a time.
- **Between profiles**, nothing promotes a blueprint from one factory to
  another. A copy goes one way, once, into a new factory, and is no backup.
- **MCP only as a thin door**, for an app that cannot run commands: one
  tool over standard input and output that runs the command line. See
  *Agents*.

The full record, with dates and measurements, is
[archive/architecture-history.md](archive/architecture-history.md).
