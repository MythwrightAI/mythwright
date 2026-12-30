# Crates: what each holds and where new code goes

This file lists the crates of the workspace in dependency order, says what
each one holds, and says where something new belongs. Read it before you
add a module, move code between crates or propose new structure. The
workspace-wide rules that shape crates (one-way dependencies, size
ceilings, one test binary per crate) are at the end.

## Dependency order

- Dependencies point one way. A crate may use the crates before it and
  never those after it:
  `brand`, `link`, `work`, `received`, `paged` → `kernel`, `catalogue` → `journal`, `behaviour`, `sifted` → `runs`, `people`, `emojis`,
  `manual`, `windowed` → `environments` → `runner`, `projects` →
  `blocks`, `talk`, `pages`, `design` → `workspaces`, `search`, `typed` → `stored` →
  `comparisons`, `hosting`, `studio` → `acting`, `forms`, `deciding`, `trash`, `places`,
  `told`, `requested`, `outline`, `topics`, `extensions`, `settings`, `analytics`, `sources` →
  `slotted` → `agents`, `behaviours`, `ran` → `gateway` → `folders`, `precompiled`, `storage` →
  `setup`, `served`, `modules`, `requests`, `automations`, `conducting` → `shaped` →
  `resources` → `channelled`, `deployed` → `paging` → `api`, `mcp` → `commanded` → `cli`.
- The `layers` gate checks this, dev-dependencies included: a crate may
  not take a crate above it even for its tests.
- The desktop window is no member: it is Mythwright client's, in its own repository (decision 0050).
- When code moves down into a new crate, the crate it left usually keeps
  offering it under its old path (`studio::Projects` is
  `projects::Projects`, `agents::adapter` is in `extensions`). Old paths still compile; new code may use either, but
  new modules go in the lower crate.

## The crates, in order

- **`brand`**: the product's name and the values derived from it, read
  from `brand.toml` (`brand::DISPLAY`, `brand::CLI`, `brand::env_var`,
  `brand::SUPPORT`, the names a blueprint's file had). Only `brand.toml` and Markdown
  may spell the product's name.
- **`link`**: what a link between installations is made of (the
  installation's secret, its keys, the Noise handshake, sealed frames),
  and the check of an Ed25519 signature somebody outside made (`signed`).
  Stands on nothing else here. `gateway::own` and `gateway::sealed`
  re-export it. Its suite pins its formats as bytes (`tests/suite/pinned/`)
  and shakes hands against a second writing of them by hand with `snow`.
- **`work`**: how a factory's work is given out and taken up, as plain
  values and functions of them, each with a table of cases in its suite:
  what a card keeps (`cards`), what a column asks before a thing is taken
  up (`pressed`), a plan's tickets (`tickets`, `gathered`), who is given a
  place (`pool`), an agent's queue (`queues`), whose turn it is in a
  discussion (`discussed`), who a step's work is named for (`named`) and
  what an agent's program remembered of a conversation (`remembered`;
  both moved from `agents` by card 1025); and the agents' tables as text
  (`slots`), kept here as the runner's are in `runs`, to keep `agents` under
  its size (train 131). Stands on nothing else here; split out of
  `kernel` when it reached its size, which offers each module under the
  name it had (`kernel::cards`, …), so nothing that uses them changed. A
  new function of how work goes that needs nothing of `kernel` goes here.
- **`received`**: what the factory makes of OpenTelemetry it receives (card 951, O1;
  decision 0009): an OTLP request's spans, metric points and log records, in protobuf
  or JSON, decoded by hand against the pinned release kept whole under its `proto/`,
  made into items (JSON objects, ready to be said in events) with what was left out
  counted by why. It holds the rules for untrusted bytes (depth, lengths, varints,
  wire types, a malformed body refused whole) and bounds what a request makes
  (`Limits`). Stands on nothing else here; the routes that receive (O2) are `api`'s.
  Its cases encode every request by the numbers the pinned files give (`pinned.rs`).
  Also a project's telemetry setting as it is kept (`setting`, read the one way by the
  route, the captured routes and the night), and its captured exports (card 1120, O6):
  a request written again as OTLP's JSON once redacted (`captured`), and the day files
  of the data folder's `archive/otlp/` they are kept in (`archived`), its one place on
  disk; the routes and the night that ask them are `api`'s, `resources`' and `conducting`'s.
- **`paged`**: a page (the code's topic) as plain values: what it says of
  itself, its title, status and icon, what a change of it comes to, where a
  reply goes, its tree (`topics::tree`), its cover, settings and links,
  and its tables (`tabled`, `held`). Stands on nothing else here; split out
  of `kernel` when that was at its ceiling (card 1134), which offers it as
  `kernel::topics` and keeps a page's visuals beside it
  (`kernel::topics::visual`, said in `why`'s and `anchor`'s words). Its
  cases stay in the kernel's suite. A new function of a page that needs
  nothing of `kernel` goes here.
- **`kernel`**: plain values and functions of plain values, standing on
  nothing in the workspace but `work` and `paged`, each with a table of cases in its suite:
  `Clock`, `principal`, `why`, `git`, `rows`,
  `first`, `addressed`, `given`, `walked`,
  `outline`, `go`, `flags`, durations (`duration`), what a value
  is as text (`text`: `display`, `slug`, `truthy`, `revision`) and the
  words a block answers with (`kernel::came!`, `answered`).
- **`catalogue`**: the command line's commands defined once, for `mw` and the factory's bot alike (card 1636,
  decision 0051): each form's words, the request it makes of the daemon's routes, how its answer is read, and its
  mark for a channel (`Channel`: the most it reaches, its request held to the channel, what it says back for every
  reader). `mw` sends a request through its client (`Client::request`), the bot through the daemon's own routes
  (`talk::catalogued`); neither runs the other's code. A form is a terminal's until it is marked. Stands on `brand`
  alone; its cases are in the talk suite (`catalogued.rs`). `trash restore <id>` is the first form.
- **`journal`**: events and the databases: one thread per database,
  writes with the events they emit (`Journal::write`, `together`), the
  giver of event numbers, places across journals (`every`) and a place
  as the text it is handed out and back as (`cursor`), migrations
  (`steps`), commit gathering, checkpoints, copies and moves of journals.
- **`behaviour`**: what a behaviour is, as plain values: the interface
  every behaviour meets (`Behaviour`: `meta`, `next`), what it says of
  itself (`Meta`) and is shown (`View`), what an answer is read as
  (`read`, with a sentence for each it refuses), what finds and loads
  one (`Behaviours`, `Loads`, `Shipped`) and the bounds; and what every
  crate describes itself by: the catalog of actions (`catalog`:
  `ActionSpec`, `intrinsics`), events (`events`: `EventSpec`, `EventList`),
  labels, the kinds of a value (`types::ValueType`), times of day (`at`),
  the topics only the program says (`topics`), which an event said from
  outside may be and what it may carry (`outside`), and the check, in a
  build made to be tested, that an event of a project's slot or channel
  says its project (`whose`). Names no piece of
  work (`general`). See [behaviours.md](behaviours.md). Nothing of WebAssembly: that is `modules`, above every crate that would otherwise link it.
- **`sifted`**: search's engine, with nothing of the factory in it
  (card 1304): it depends on `kernel` (durations, how far two words are,
  where a heading is) and on `rusqlite`, and on no other crate here, so
  that it is driven alone with seeded entries in milliseconds (its suite's
  `sifting.rs`, the seed of the search's measuring) and another engine can
  be raced behind the same interface. `search` offers every part under
  the name it always had (`search::query`, `search::fts::passage`, ...).
  - *The index* (`index.rs`): the trait `Index` (put, take out, find with
    filters, a limit and an offset, its words from a letter, how it
    splits what it holds, clear) and what crosses it (`Entry`, `Asking`,
    `Found`, `Gone`). SQLite's FTS5 (`fts.rs`): its tables (`SCHEMA`: an
    `entries` table, an index of words and one of every three letters
    kept from it by triggers, `fts5vocab` over the words) and each thing
    asked of it as a function of a connection, each write one savepoint.
    The factory runs them on its database's thread (`search::fts::Fts`);
    `held::Held` runs them on a connection of its own, its tables made
    by the same steps.
  - *What is asked* (`query.rs`): `query::read`, a pure function with its
    table of cases: words (the last a beginning unless a space follows
    it), phrases, `-words`, and `kind:`, `project:`, `by:`, `label:`,
    `before:`, `after:` and any `field:value` (a `*` at its end for a
    beginning). The client's chips read the same pieces
    (the classic client's `src/queried.ts`).
  - *Finding* (`finding.rs`): `finding::find`, the index asked a page at a
    time, each page ranked (`ranked.rs`: the index's score times the
    kind's weight, the project looked at, how lately it changed) and held
    to the reader, asked back of whoever asks (`Reader`), until the limit
    is full or `most_read` is read, so somebody who may read little still
    gets as many as there are. Where nothing at all was found, each word
    that finds nothing alone is tried as the index's word nearest it
    (`near.rs`), and the answer says what was searched instead.
  - *Settings* (`tuning.rs`): every weight and choice with its default
    and checks; the defaults were chosen against the cases in its suite's
    `ranked.rs`. Where they are kept is the factory's (`search`).
  - *What is found by its name* (`named.rs`): projects, channels, people,
    agents and runs are not indexed, being few or (runs) said too often;
    whoever lists them (`served::named`, as its asker may read them: each
    kind at once beside the others, of the runner only what each is
    called, and runs only where what was typed may begin a run's id,
    card 1344) hands them to `named::found`, which ranks them against
    what was typed.
  Something new of how entries are kept, asked, ranked or corrected goes
  here, a pure function where it can be, with its cases in the suite.
- **`runs`**: what the runner keeps on disk (its tables, the shapes read
  from them, each write with its events) and the runner machinery that
  needs no engine once handed a way to start a task (`runs::Hands`,
  which `Engine` implements): the definition an instance runs, made from
  what a behaviour says of itself (`model`, `asked::shape_of`), what
  the runner fills in itself (`holes`: a value with holes, a condition of
  paths and words, a time of day), a handler's address (`address`), what
  a running instance comes to from its definition alone (`ran`), event delivery to handlers (`delivery`),
  turns taken by key (`turns`), work done whole once begun (`whole`),
  the pure half of a run a behaviour decides (`asked`),
  what a run holds back until its next write (`held`), a run as it is
  handed to whoever may or may not be told what set it off (`handed`),
  stops under way
  (`stops`), what a run left under way results in (`left`), and what is
  kept beside the rows (`beside`), and what a search reads of the rows to
  find instances and runs by what they are called and nothing more
  (`called`, card 1344). Since card 1134 also the runner's plain
  values it names in its own modules: why an action did not succeed and
  what it answers (`acted`), what an apply asks and answers (`applying`),
  what a behaviour decided each step as (`decided`), how a step came out
  (`stepped`), where words are found (`words`) and who looks after what is
  applied at the top (`supervisors`), each offered by `runner` where it
  was (`runner::ActionError`, `runner::Apply`, `runner::words`, …).
  `runner` re-exports it (`runner::ProcessInfo`, `runner::copy`). Something new of the
  runner's that needs nothing of the engine but a started task goes
  here first.
- **`emojis`**: the factory's own emoji (card 1253, decision 0030): a row each of
  `emoji` in the factory's own database with its picture in it, what a picture is
  told by its bytes (`kind_of`), the built-in names none may take (`shipped`, read
  from `crates/emojis/shipped/emoji.ts`), adding, removing into the Trash and giving back, each one
  write with its event, and what a reaction asks of one in the write that puts it
  (`refused_in`). Knows no channel, project or account but by their names as text.
- **`people`**: accounts and sessions, invitations to register,
  credentials of keys, agents and devices, groups, given scopes, callers
  that sign what they send (`people::callers`), issuers named by key and
  the statements they sign (`people::issuers`, `people::stated`), and what a person keeps
  with their account for the client (themes, side-panel arrangement,
  clock, what they changed of a view and keep to themselves until saved:
  `drafted`), and the private notes a person or an agent keeps on
  members, read by the writer alone (`noted`), stored as text and never acted on; and who did something,
  by name (`people::holders::who`, offered as `studio::history::who`).
  Knows no project, table or
  channel but by its name as text. Tables migrate under the name `identity` and are still
  listed with the studio's (`folders::studio_copy`, `studio::apart`). Offered as
  `studio::Identity`. New account, session or key logic goes here.
- **`manual`**: what the program says of itself: command-line help, the
  public guides of `docs/` built in (`manual::guides::GUIDES`, files whose
  first line is `<!-- public -->`), and all of it written out as pages by
  `manual::pages::pages`, which `docs export` and the action `docs.export`
  both call. `help --json` is read from the help itself
  (`manual::commands`): a new command is a line of `COMMANDS` and a new
  topic a line of `TOPICS`. The pages are listed in `contract/docs.txt`
  (`WRITE_DOCS=1`, `BREAK_DOCS="why"`); the CLI suite's `documented.rs`
  runs every `mw …` in a public guide's code blocks. Which commands the
  MCP door offers is here too (`manual::offered`), out of `cli` when that
  was at its ceiling.
- **`windowed`**: a table's rows read a window at a time as plain values:
  a row as a record (`Record`, `read_record`, `record_id`), records kept
  as files (`windowed::files`), what a window asks and returns (`Asked`,
  `Answer`, `Reading`), what decides a window as functions of plain
  values (`windowed::window`: the order, what a view shows, where a
  reading got to, how a window is read, `plan`, the figures and the
  statements; it came out of `kernel` when that was at its ceiling), the
  reads it plans, counts kept by a table's write mark (`Counts`) and
  indexed columns (`Indexes`). Whose each row of the studio's tables is
  (`windowed::apart`: `TABLES`, `KEPT_APART`, the steps a project's journal
  keeps them by) is here too, out of `studio` when that was at its ceiling
  (train 132), and offered there as `studio::apart`.
  Planning a window of a studio table, managing its indexes and asking
  who may read it stay in `studio::window` and `studio::indexes`.
  Something new a window reads over a connection goes here.
  How many rows a table has as the daemon keeps it in memory
  (`counted`) and the rows of what is attached to a record (`attached`)
  came here from the studio when it was at its ceiling (card 1134), and
  are offered there as `studio::counted` and `studio::attaching`.
- **`environments`**: the factory profile's variables
  (`environments::factory::Held`, the turn `Held::changing`) and a
  project's environments as plain values (`environments::project`),
  with rules, flags and what is held for every conductor (`held`), and
  what is asked of one over the API as plain values (`asked`). The
  runner offers it as `runner::profile`, `Engine::variables`,
  `Engine::set_variables`, and keeps each environment with its events
  in `runner::environs`.
- **`runner`** (`conductor` until card 859's C9): the runner engine for one journal (`Engine`): apply,
  update, carry over, stop, runs a behaviour decides (`asked`), steps,
  handlers, hooks, where words are found (`words`, installed by the node:
  `Engine::set_words`), and what a start does with what a program that
  ran texts left (`upgraded`). It re-exports `runs` under the names it
  always gave and keeps the thin wrappers that first find which conductor
  keeps a thing. It calls the
  comparisons through what is installed (`runner::Compared`,
  `Engine::set_compared`) and knows nothing else of them.
- **`projects`**: a project and its files: its row, its folder and the
  factory's place for its own files (`Roots`, `own`: a role's words, and
  what a project from before kept there), the last scan, what a table
  keeps private, what a new project starts with (`templates`), what is written with its row (`Placed`), the Trash's rows
  and files (`projects::trashed`), and where a copy's projects are put
  (`projects::copied`). It is handed what it needs of tables as plain
  values (`Projects::keep`, `trashed::KnownAt`). Offered as
  `studio::projects`, `studio::Projects`, `studio::trash`. Something new
  of a project's row or files that needs no table goes here.
- **`blocks`**: actions every registry adds (`pool.turn`, `text.put`,
  `profile.set`, `environment.ensure`, `flag.set`), registered by
  `blocks::register`, and what parts put together come to (`parts`).
- **`talk`**: channels, who is in each, messages and attachments, the
  factory's bot, inboxes, conversations, kept channels, the bot's
  commands (`talk::bidden`, `asking`, `commanded`), and telling whoever
  follows something what changed and each digest as it is due
  (`talk::followers`, asking the factory what things are called through
  `followers::Named`), and each person's notices, lines of their inbox:
  the kinds of notice and the choices of them (`talk::notices`), and what
  tells them from events (`talk::noticing`, asking the factory through
  `noticing::Factory`; the bell that listed them apart went in card 1307), and the messages each
  person saved (`talk::saved`, card 707). What both ask of the
  node is `served::told`. Knows no project
  table or file. Its actions are added from `acting::register`; its
  events are listed among the studio's (`put_before` in `studio`'s
  `events.rs`). Something new of a conversation, a bot block, or what
  somebody is told goes here.
- **`pages`**: a page made from a document (`pages::made`), a library
  written out as pages (`pages::site`), a document and a mockup as
  files (`pages::document`, `pages::mockup`), and the notes of each
  release that came with the program as a page (`pages::releases`,
  offered as `api::releases`). Offered as `studio::pages`,
  `studio::site`, `studio::documents`, `studio::mockups`. Something new
  of how a page is made, or of a document or mockup as a file, goes
  here; making a record of one is the studio's.
- **`design`**: a project's design library as files ([design.md](design.md)):
  its tokens (`tokens`, the W3C design-tokens form with light and dark),
  the tree of nodes a component and a screen are (`tree`, `screen`,
  `instance`), where screens are laid out (`canvas`), how a design is
  played (`prototype`), a website of the screens (`site`, `breakpoints`,
  `forms`, `bound`, drawn by `render` and written out by `publish`), a
  component (`component`), what a value of each type may be (`values`),
  each read and checked as plain values and refused in a sentence held
  to the client's by one table of cases (`crates/design/tests/cases/designcases.json`);
  whether a file written may be (`design::checked`, which the file routes
  ask), the library that ships (`starter`) and the action that writes it
  (`design.init`, `actions`). Something new of a design file's form goes
  here; drawing one is the client's (the classic client's `src/designrender.ts`). A topic as
  a page of a site (`topical`) is drawn by the client's renderer of a topic,
  kept beside the crate as one script (`drawn/topic.js`, written by the
  client's build) and run by `modules::drawn`.
- **`workspaces`**: workspaces and which projects and channels belong to
  each (`Workspaces`, `place_new`, `forget_project`, `place_channel`).
  Offered as `studio::workspaces`. Something new of a workspace's goes
  here.
- **`search`**: search as the factory does it, on this machine, in a
  database of its own (`Search`); what keeps entries and finds them is
  the engine below it (`sifted`), offered here under the names it always
  had. What is here is what needs the factory:
  - *The index's database and its thread*: `fts.rs` asks the engine's
    FTS5 functions on the search database's own thread (`journal::Db`),
    a few entries a write, its steps migrated as `search`. The index is
    chosen by the setting `index` among those offered
    (`Search::offer_index`, `index::Making`). The search's suite runs one
    set of cases against FTS5 and against an index kept in memory
    (`tests/suite/memory.rs`, which the studio's suite takes in too). A
    second index (Tantivy, or vectors for search by meaning) meets the
    engine's trait; one by meaning would be kept beside the words one
    and blended where the found are ranked (`sifted`'s `ranked.rs`).
  - *Sources* (`sources.rs`): each kind indexed is a `search::Source`,
    saying what events it hears, everything it holds for a full pass,
    what an event changes, and who may read what is found of it (by its
    reference's beginning). Files and documents (`files.rs`), messages
    (`said.rs`), cards (`cards.rs`) and rows and topics (`rows.rs`) read
    back through `search::Indexed` (which `studio`'s `indexed.rs`
    implements) and `search::Rows` (which `served`'s `indexed.rs` implements
    over the tables alone, holding the studio there would hold it from
    being let go). What a blueprint puts in with `search.put` (`own.rs`)
    is kept as a row of the small durable state of the journal that keeps
    its project's records, in the write that says `search.put`, so it is
    read into any index made again. Another source is
    `Search::add_source`. A full pass and the events heard are
    `indexing.rs`.
  - *Finding* (`finding.rs`): `Search::find` asks the engine's
    `finding::find` with the reader's permission answered by
    `Search::readable` (each hit asked of its source, and of the projects
    its asker opens); each search is said (`search.searched`, passed on,
    not kept) and measured (`search.searched`, by whether near words were
    tried).
  - *Settings*: kept as one row of the factory's journal (`search`,
    `settings`) written with `search.tuned` (`Search::tune`); what each
    is and its checks are the engine's. They live here, not in
    `settings`, which stands above the search and keeps a project's rows.
  Something new the index reads of the studio is a method of `Indexed`;
  of tables, of `Rows`; a new kind of thing found, a `Source`; something
  found by its name, a `Named`.
- **`typed`**: a table as plain values, asking nothing of a database, a
  journal or a project's files: what a collection is and where its
  records are kept (`Collection`, `Store`, `LAYOUTS`, `STAMPS`, `BOARD`),
  what its records are made of and whether what is written fits
  (`fields`: `Field`, `KINDS`, `check`, `may_set`), what giving a field
  a value takes (`takes`, `stood`), what is declared of a collection
  and what reading or changing one takes (`declared`: `Spec`,
  `may_change`, `may_read`), its views (`views`) and whose each is (`whose`), a pipeline's
  contract (`contract`: read, checked, written back and an event shaped by it), how it is shown
  (`shown`), the icon a field declares (`icons`), how a document or a
  mockup is known (`documents`, `mockups`; with the folder a library is
  and a document's file, `documents::place` and `file_of`), and the records this program
  itself reads, field by field (`models`). It came out of `studio` when
  that was 70 lines under its ceiling, and is offered there under the
  names it had (`studio::collections::Field`, `studio::models`,
  `studio::shown`). Its cases are in the studio's suite. What a table, a
  field or a view is, or whether a value fits one, goes here; what asks
  the rows or the other tables is the studio's. A project's parts as
  pages (`parts`, card 905), what a card is read as and how a board's
  records and their journey are said (`boarded`), what a column somebody
  adds or a change of one is said in and whose a column is (`chosen`),
  what is said of a record in the write that keeps it (`fieldsaid::Say`)
  and who is told of a record by what it holds (`models::notified`,
  `followers`) came here when the studio was over its ceiling, and are
  offered there under the names they had; so did a table as
  `collection.ensure` is asked to declare it (`declared::declared`) and
  what answers whether a row is an agent's own (`declared::OwnRow`), and
  a table read as what its rows come to (`rows`, offered as
  `studio::rows`), by card 1134.
- **`stored`** (card 1134): records kept by a store service: the
  application's half of the protocol a store speaks (`StoreService`) and
  a store's address as it is kept (`address`). Out of `studio` when that
  was at its ceiling, which offers each under the name it had
  (`studio::service`) and keeps where a table is kept (`service::place`).
- **`comparisons`**: one behaviour started several ways
  (`comparisons::Comparisons`). Stands on `runner` and answers the
  four questions the runner asks through `runner::Compared`. The
  shapes of a comparison and what is a function of them alone
  (`comparisons::shaped`, with the rule its shares grow by,
  `shaped::rolled`), and what a percentage flag started as one asks for
  (`comparisons::flagged`), came out of `kernel` when that was at its
  ceiling, with their cases.
- **`hosting`**: services, processes and the wrapper that starts them
  (`proc`, `kept`, `wrapped`, `group`), ports, walls, secrets on disk,
  file watching (`hosting::Watch`), routers and rollouts, this device
  measured as the daemon runs (`hosting::sampled`, `device.sample`), the
  limits on the memory of what is started (`hosting::memory`; what they
  come to is `kernel::memory`'s), and a command run and measured for `measure` (`hosting::measured`, with the
  test counts read from its output in `hosting::tested`, which came here
  because `kernel` and `cli` were at their ceilings).
- **`studio`**: a project's tables, records, histories, board, views,
  columns and documents (`Collections`, `Records`, `Board`). What is of
  a project's tables, records, board and files is the studio's.
  Whether whoever asks opens the place a channel, a page or a project is to
  go to is `whereto`'s, asked by every crate above that is told one.
  The board is a file for each thing it does (`board/adding.rs`,
  `changing.rs`, `moving.rs`, `legacy.rs`; pressing is `pressed.rs`). What a behaviour can do with
  them as actions is `acting`'s.
- **`acting`**: the studio's actions (`board.*`, `record.*`, `collection.*`,
  `rows.*`, `fs.*`, `project.*`, `library.export`, `actor.holds`), added by
  `acting::register` with the channels' and the search's, in the order the
  kept schema lists them, and the studio's events said with them. Each asks
  the studio as whoever applied the behaviour, and decides nothing the
  studio does not. It came out of `studio` when that was at its ceiling
  (card 998). A new action on what the studio keeps goes here; what it
  does goes in `studio`.
- **`forms`**: a form's send and who may send it (card 926, decisions 0001
  and 0002): `forms::send`, one row added through the add path past its gate
  (`studio::Records::added`) as a person in a session the form lets in,
  writing only what it asks, `form.sent` told to them alone; `forms::senders`,
  who may send it, through `Collections::change_views`; `forms::sent`, what
  a sender sent, read from their own `form.sent` (card 1028); every miss one
  sentence (`forms::not_here`). What a form is and its checks are
  `typed::forms`; its routes are `api`'s (`routes/forms.rs`). It came out
  beside `studio` when that was at its ceiling. Something new of sending a
  form goes here.
- **`deciding`**: the blocks the fleet's behaviours call (`work`, `reviews`, `decided`, `column`,
  `segments`, `turn`, `tally`, `tickets`, `gathered`, `sides`, `told`,
  `triggered`, `spent` and more): functions of plain values, each with a
  table of cases in the crate's suite and the action that calls it. Uses
  no agent. Actions are added by `deciding::register` and from
  `Agents::register`; the kept schema lists actions in the order they
  are added, so add new ones at the end. A new block that uses no agent
  goes here, in a file of its own.
- **`trash`**: reading the Trash, giving things back, deleting for good
  and emptying it (`trash::Trash`), and what keeps it as the daemon runs
  and how long the owner says what is deleted is kept (`trash::kept`).
- **`places`**: a piece of work's place in a project's repository (the
  actions `place.make`, `place.keep`, `place.send`, `place.merge`,
  `place.clear`, `place.changed`, `place.take`, `place.follows`,
  `place.gather`, `place.forward`), the turns they take among the
  daemon's own gits (an item's, the repository's, the list of worktrees
  and settings: `places::asking`, `places::turns`) and the git calls they
  share, the repository as the Git page reads and follows it
  (`places::seen`), one commit of it as its view shows it, and which words
  are commits (`places::commit`), and its branches as Run reads them and
  what its remotes have, fetched when a person asks (`places::fetched`).
  `agents` holds one (`Places`) and asks it to let git
  finish as the daemon stops (`Agents::settle`).
- **`told`**: what a line something told shows beside its words as the
  reader reads it now (`told::parts`) and presses on it (`told::press`);
  change requests a person may not make themselves (`told::asks`,
  `docs/approvals.md`); runs waiting for a person's go-ahead
  (`told::goes`, the action `approval.ask`). The routes
  (`routes/reviewed.rs`, `channelled/src/asked.rs`) and `mw ask`, `approve`,
  `decline` each call into it. Something new a told line's part results
  in, or does when pressed, goes here.
- **`requested`**: the factory's Agent requests (card 1245): its table at
  the factory's own place (`@/agent-requests`, declared as every node
  starts, `Requested::open`), kept from `agent.named` and the turns' events
  as they come (`Requested::follow`, each event's rows and where the
  following got to in one write), what each event comes to a pure reading
  (`rows`, its cases the crate's suite), and how long rows are kept
  (`keep_for`, trimmed into the Trash as rows are written). Uses `studio`
  and nothing of `agents`: what it needs of a turn its events say.
- **`outline`**: the keeper of every project's side-panel outline
  (`Outlines`, event `project.arranged`). The plain values are
  `kernel::outline`.
- **`analytics`**: a table's Analytics (`Analytics`): everything that
  happened to its records, read from `record_history` a window at a time
  by two indexes of the studio's tables (`feed`, `kinds`), who did what,
  counted (`counted`), and who looked, kept once a viewer a page a half
  hour in `page_views` (`viewed`), with the factory's setting and each
  person's own (events `collection.viewed`, `system.views`,
  `identity.views`), and what a blueprint reads of it (`actions`:
  `board.activity`). Something new read from what history keeps of a
  whole table goes here.
- **`settings`**: a project's settings as TOML files beside its rows
  (`file`, `kept`, `followed`), and its pipelines that fill a table
  (`fills`: the actions `fill.contract`, `fill.contracts`, `fill.shape`
  and the door `Fills`; `printed`, what `mw pipeline` prints). A
  contract itself is read by `typed::contract`.
- **`sources`**: where a table's rows come from beside an event: a
  file of a project read as rows (`read`, `csv`: its letters, what it is,
  what parts a line, whether it names its columns, each guessed; a reader
  of CSV written here, not brought in), and smart connect's actions
  (`source.read`, `connect.floor`, `connect.check`, `connect.shown`,
  `connect.make`, `source.load`) and door (`Connects`), which `std/connect`
  decides with (card 808); a round of a file kept in sync (`sync.*`,
  `sync.rs`) and its door (Sync now, keep in sync: `synced.rs`, card 821);
  a file synced by itself (`timed.rs`, card 822: `sync.begin`, and
  `source.follow` with the file followed in memory, `hosting::Watch`).
  What a column's kind is guessed to be, when a file is read again
  (`typed::when`), and what
  a contract for a file must be, are pure functions of `typed::guessed`.
  Something new that brings rows from elsewhere (SQLite, an address, a
  package's database) goes here.
- **`topics`**: the keeper of the factory's pages (the code's topics: revisions, a page's discussion and its replies, the forum's views, the
  context an agent is given), a project's library as a wiki of pages, titled by its project and its name (`shelf`: its folders and documents, read
  from the files as they are, `inbox.md`; a document's revisions from its file's git history, `filed`; a document
  moved with its file, `carried`), and a workspace's graph: its pages,
  documents, cards and records and what links them, as the reader may read
  them (`graph`; what it comes to as plain values is `kernel::graph`).
- **`extensions`**: what a package says and how one turn of its program
  runs: the manifest (`Extension`), declared actions (`declared`,
  `program`, `performed::once`), behaviours and words it brings
  (`brought`), how a manifest is read (`reading`: the syntax blueprints
  were written in, with the expressions and templates a manifest's agent
  and actions are still written with), a package as it is listed
  (`Extension::listed`), what it shows of a repository (`shown`), how its program is handed a sign-in (`handed`), wall needs (`walled::Needs`,
  `Behind`), and one turn (`Adapter`, `Turn`, `running`). Emits no event.
  Offered as `agents::extension`, `agents::adapter`, `agents::Turn`.
  Something new a package says, or a turn is run with, goes here.
  Out of `agents` at its ceiling (card 870, A0), each offered there under
  its old name: the built-in assistant (`builtin`) and what it says to do
  to give an agent a real program (`real::how`), the sign-ins as they are
  listed and handed (`signins`: `SignIn`, `Pool`, `Handed`), the keys a
  turn is handed (`keys::Keys`) and what a program sees of the device
  (`walled::seen`).
- **`slotted`** (card 1134): the agents' slots and turns as plain values
  and as their rows: a slot and what to make one be (`slot`: `Config`,
  `Provider`, `Slot`, `SlotSpec`, `SLOT`, `read_slot`), a turn asked and as
  it is kept (`turns`), how a turn came out (`together`), where turns are
  kept and what is known of them in memory (`filed`), the turns in hand of
  a channel kept to its members (`kept`), what an agent has in hand
  (`athand`), whose each row of the agents' tables is (`apart`), what a
  move and a copy carry of them (`moved`, `copy`), an external agent's
  plain values (`external`), where an agent of no project works
  (`placed`), what taking one away came to (`removed`), a package that came
  beside the installed one (`installed`), and the rows an agent is brought
  up by (`own`). Split out of `agents` when that was at its ceiling;
  `agents` offers each under the name it had (`agents::Slot`,
  `agents::apart`, …), and its suite holds their cases. What is a plain
  value or a row of the agents' that needs no `Agents` goes here.
- **`agents`**: agent slots, turns, dispatch, walls, keys and sign-ins,
  which packages are installed and the actions they bring
  (`brought::Brought`, `performed::Offered`), and `Agents::behind`.
- **`behaviours`**: the behaviours that ship, in Rust, each a pure
  `next` with its table of cases (`std/review`, `review.rs`; the card's
  round, `round.rs` and what it calls; the three stages, `working.rs`,
  `reviewing.rs`, `planning.rs`; and what a project is and who works it:
  its board, fleet, agents and setup, `std/board`, `std/cards`,
  `std/fleet`, `std/pool`, `std/role`, `std/agent`, `std/project`; the
  conductor, `conducts`; and merging), registered into what `api` hands the
  runner (`behaviours::shipped`). They call `deciding`'s blocks that only
  decide as functions (`deciding::answer`); and the
  texts of those that ship written as JavaScript (`behaviours::SCRIPTS`,
  the files of `behaviours/std/`), which `modules::Scripts` compiles as
  each is first asked for. Something new of hosting, flags, pipelines,
  A/B tests and their judges, or anything else a team is likely to
  change is a file there, with its cases in its meta.
- **`ran`**: a page's blocks of code run behind the wall: the blocks of a
  page that name their language (`blocks`), what is asked once before a
  run (`asked`: no wall, the GPU, a page somebody else wrote in), one step
  held to its limits by the system's own (`limited`), the run itself
  (scratch folder, wall with no network, build then run), the last run of
  each block kept with its page (`kept`, the factory's own tables), and
  `code.run` for a blueprint while it is on. Which languages and toolchains
  is a package's (`extensions::runners`); it is on while one that says
  runners is installed. Routes in `api`'s `routes/coded.rs`.
- **`gateway`**: devices and their hub (`hub`, `member`, `door`,
  `place`), and an invitation as it is asked for and answered
  (`invited`).
- **`folders`**: a factory's data folder as files, with no daemon needed:
  who holds the folder (`folder`), its name (`profile`), the factories on
  the device (`registry`) and where a page in one can open another
  (`reached`), a copy and a factory started from one
  (`snapshot`, `arrival`, `tree`), a project moved to a journal of its
  own (`moved`), the database written out again (`repack`), where the
  running program is (`place`), and a factory restarted by a step
  (`restarting`). Its events are in
  its own `events.rs`; its actions are `factory.snapshot`
  (`folders::register`) and `factory.restart`
  (`folders::restarting::register`). Offered as `api::snapshot`,
  `api::folder`. Something new done to a factory's files
  that needs no route goes here, and the API suite runs it through the
  daemon. Its own suite holds only what is seen of the files alone
  (what `kv` keeps, as a project is given another id), and that every
  kind kept there is said to be a project's or not (`kinds.rs`).
- **`setup`**: what a project and an agent are set up with when somebody
  asks, by applying behaviours that ship as that person: a new project
  (`usual`, which applies `std/project`; saved setups, `setups`), an
  agent added by hand through `std/agent` (`byhand`), the examples that
  come with the program (`examples`, loaded into the factory by the API's
  route), what the built-in assistant gives a project its fleet by
  (`given::fleet_up`), and a project's own texts from before said once to
  be run no longer (`retired`). Offered as `api::usual`, `api::byhand`,
  `api::examples`; its tests are the API suite's `usual.rs`, `byhand.rs`,
  `examples.rs`.
- **`served`**: what the daemon serves over HTTP beside the API routes,
  and what every request is checked against first: something attached
  to a message or a record as it is handed to whoever may read it, a file
  of a project posted as that file among it (`attachments`), the client's
  files (`client`), whether a request was addressed to this daemon and from an
  allowed origin (`guard`, `Names`), reading through what was sent past a
  route's limit before a refusal (`sent`), library pages (`library`),
  ways in (`ways`, `Ways`) and mockups and a project's pages served under
  one (`mockups`, `pages`), three under every way in (`three`) and a
  frame's folder and three written out with a site (`exported`), where a node listens (`listening`), what may
  change anything held while the daemon takes up what it was doing
  (`resuming`), a board's rules in sentences as the column menu shows
  them (`rules`, out of `agents` at its ceiling), a daemon asked to stop once what it has in hand is done
  (`drain`, handed what of the daemon it waits on as a `drain::Daemon`),
  what the search index reads of the studio's tables, installed by `api`
  as the studio is opened (`indexed`), what a search finds by what it is
  called, as its asker may read it (`named`, which came out of `api` at its
  ceiling), messages somebody saved or a channel pins as they are handed
  out, each with what it says (`marked`, card 707), a guide made a page
  (`documented::guide_page`, out of `api` at its ceiling), a project's
  site published and served live (`sites`, `sitetopics`), where a
  start's time went (`started`), a start while a copy is put in place
  (`arriving`), and the store program (`store`). Registers `system.answer_as`
  (`served::register`). Offered as `api::ui`, `api::client_file`,
  `api::store`, `api::sent`, `api::resuming`, `api::drain`. Something
  new served beside the API that needs nothing of a route goes here.
- **`modules`**: the WebAssembly host (`wasmtime`, with the prebuilt
  JavaScript engine in `engine/`, had as the build compiled it through
  `precompiled`, or compiled here, by `ahead`, with the settings that
  crate's build script shares in `configured`): a script (`script`) or a module of its
  own (`module`, `abi`) loaded as a `behaviour::Behaviour`, each asking a
  fresh instance held to its fuel, its memory (`MEMORY`) and its time
  (`held`, with the one thread that moves the epoch while a call is in
  hand), its system calls answered with nothing of the machine's
  (`system`), functions called warm for what is asked thousands of times
  a second (`warm`), what loads a kept text (`Loader`, a
  `behaviour::Loads`) and the factory's keeper of the versions loaded
  (`kept`, a `behaviour::Behaviours`). Below `shaped`, `deployed` and
  `api`, the crates that take it, which with those above them are the
  only ones that link `wasmtime`.
- **`precompiled`**: the JavaScript engine's file and its machine code,
  made by the crate's build script as the program is built, and the one
  function that loads it (`built`): the workspace's one `unsafe`. It
  denies `unsafe_code` where every other crate forbids it, and is kept to
  the build script, which never says the word, and one short file, which
  says it on one line (the `unsafe` gate): nothing else goes here.
- **`storage`**: what a factory takes on disk (card 1629, decision 0053),
  counted when somebody asks and never on a timer: every project's folder,
  the factory's place for it and the data folder walked once, each file
  counted once and sorted by `kernel::storage` into one of five
  parts. The last whole count is a `kv` value of the factory's journal,
  written with `storage.counted`; a run that ends marks its project changed
  since. It stands beside `folders` to use what it reads through, and
  frees nothing.
- **`requests`**: a project's saved requests of the API, in folders, and
  each answer they were given: rows of `requests` and `responses` (models
  `request` and `response`), declared by `std/requests`, applied as the
  first is saved. A request is sent to this daemon's own routes as
  whoever sends it, handed by `api` as a closure (`Routes`) that puts
  `commands::Within` on it, so nothing here knows the router; `{{name}}`
  is filled from an environment (`environments::filled`) and a secret's
  value is in the request handed to the route and nowhere else
  (`sent`). What a request may say is `written`, with its cases. A
  request whose path is an address (`http://…`, `https://…`) is sent by the
  daemon to that address (`outside`), only for whoever holds `http:send`. What is
  checked of each answer (status, a JSON path's value, how soon) is
  `checks`, with its cases, kept with the answer. A folder of them run as
  one is `collected` (`requests.ran`, measured), and the steps any
  blueprint can take are `actions`: `requests.run` and `http.request`,
  which find the keeper through `actions::Later`, handed by `api` once its
  routes are there. The API's routes are `routes/saved.rs`, thin.
- **`automations`** (card 158): a table's automations, the keeper of the
  rows of a project's `automations` (model `automation`, declared by
  `std/automations`, applied as the first is made, as whoever makes it).
  When one acts is `typed::automations` (pure, with its cases in the
  studio suite's `automated.rs`), asked in the write of every row of a
  table kept in the database (`studio::automated`, with the row as it was
  read in that write, so "comes to match" is what that write did and
  nothing is kept per row); that write keeps a ticket
  (`windowed::acts`, `automation_acts`) and says `automation.due`, or
  `automation.held` past its limit in an hour or at the end of a chain of
  three. `std/automations` hears that and decides `automation.due` (what
  is to be done, or why nothing), `automation.do` (one thing: a told line,
  a notice by `talk::telling::Telling::notice`, a message as the
  factory's bot, a field set with the chain said in its event so that it
  never sets itself off; or what `agent.task` is to ask) and
  `automation.done` (`automation.acted`). Each is done as the writer of
  `then` (`then_by`), and only where everybody who wrote a cell it goes
  by (`table_by`, `when_by`, `if_by`, `then_by`, written by the factory)
  may do it now (`Automations::wrong`); a table kept private or outside
  the database has none. The routes are `api::routes::automated`, thin.
- **`conducting`** (card 859): the conductors, each a `std/conductor`
  (`behaviours::conducts`) under the key `conductor`, one for each project
  and the factory's (`@`), running as a `Bot` of its own
  (`kernel::Principal::conductor`). `answer` is what the runner asks who
  looks after what it makes at the top (`runner::Supervisors`), kept by
  place from the rows and from what is said as a conductor starts and
  ends, and what refuses anybody else the conductors' key and blueprint.
  `actions` are what a conductor does (`process.owed`, `process.adopt`,
  `conductor.ensure`, `conductor.stop`), each refused all but the
  installed conductor of the step's project, read from the rows.
  `take_up` is last before the door opens: `conductor/born` and
  `conductor/since` kept once in the factory's `kv`, the answer
  installed, the factory's conductor applied. `told` (C5): what a
  conductor owes deciding of what failed (reads 2 and 3), `process.decided`,
  `conductor.say` (its project's channel, never why) and `conductor.tell`
  (the applier's inbox, with why), the policy being
  `behaviours::conducts::policy`. `unsaid`: where a conductor says what
  failed, and the failures whose word it kept as owed (`unsaid`, from
  `std/conductor` 7), said once it is a member there, and
  `conductor.more`, which asks for the next page of what is owed
  (`process.owing`, from `std/conductor` 8); `answer::follow` tells the owner a notice
  once as the factory's conductor fails, and whoever its `told_also` names
  (from 9). `conductor.ensure` takes `again_most` and `again_within`, and
  makes none, saying why (`held`), past so many failures of the project's. The routes
  (`api::routes::conductors`) and `mw conductor` ask `routes`. `greeted`
  (C8): the factory's conductor's own channel, `#conductor`, made by
  `take_up` as the owner, and what it says there once ever
  (`conductor.say` with `once`, marked in the factory's `kv` in the write
  that posts). `offered`: what a conductor's message offers, and taking it
  (`api::routes::offered`, through `apply`'s own door).
- **`shaped`**: a factory's own parts (`shaped::Shaped`): what it runs
  that a person may change (the blueprints that ship as JavaScript, the
  words agents are told, the packages' manifests, the client's themes and
  what the blueprints that ship in Rust are applied with), held as files
  of its application project (`catalog`), read from there first
  (`words::Found`, which the runner finds words through;
  `runner::words::Defaults`; `agents::Agents::came_with`), loaded as
  the factory's own blueprint as a file is saved (`followed`), and
  carried across an upgrade: what was not changed written again, what
  was offered as a card with a three-way merge (`merged`, `upgraded`,
  `settled`). The workspace given to a new factory and offered to one
  from before (`given`, `offered`). The agent templates (card 870):
  `agents/<name>.toml` read and held to what one may give (`templates`),
  and who vouched for what each says, offered at the doors that add an
  agent (`templated`). Its start screen (`started`, `start/screen.toml`),
  its loading screen (`booted`, `start/booting.svg`), the tabs every
  channel's Tools panel comes with (`tooled`, `channels/tools.toml`), the factory's own
  stylesheet (`styled`, `sheet`, `cleaned`), and the contracts of its
  telemetry tables and insights (`telemetry`, `insights`). Below
  `resources`, since it uses `modules` and `setup`; the routes are `api`'s `routes/parts.rs`.
  Something new a factory reads that a person may change goes here as a
  kind of part.
- **`resources`** (card 865, G1): a resource's address, which says every part outright
  (`page:<topic id>`, `table:<project>/<name>`, `record:<project>/<table>/<id>`,
  `channel:<id>`, `repository:<project>`, `library:<project>/<name>`,
  `agent:<name>`, `process:<instance id>`, `project:<id>`,
  `type:<name>`; `addresses`),
  and what one resolves to for whoever asks (`resolved`): the type's
  scope first, before anything is looked up, then the thing and its own
  check (`Collection::may_read`, `Channels::may_read`,
  `Projects::may_read_path`), every refusal after the lookup answered as
  "there is nothing at `<address>`". A record is found within its table
  by `Collections::record_in` (`studio`). Its routes are a router of its
  own state (`Handles`), merged by `api` under `/api/resources`
  (`routes::resourced`) behind one layer that puts who is asking on the
  request (`Caller`); a refusal is answered exactly as `api`'s are
  (`Refused`, held to `api::ApiError` by `refused_alike.rs`).
  A workspace's tree (G3, design §6; `tree`, `arranged`): its groups, own
  pages and channels implied, folders of its own (`w1`, …) and links to
  any resource by address, kept in the factory's small state
  (`workspaces::TREE`, which `Workspaces::remove` forgets in its write and
  `settle` sweeps) and changed one operation at a time in a write that
  says `workspace.arranged` (`events`), read as the reader may follow
  each node, once the workspace itself is asked (`Workspaces::asked`), its
  links to what is gone for good told to whoever opens it and arranges
  it; `GET`/`POST /api/workspaces/{id}/tree` (`trees`). Its cases are one
  table with the client's (`crates/resources/tests/cases/treecases.json`).
  A project's ready-made insights (cards 949, 950; `insights`,
  `measuring`): its Builds, Test runs and Deploys switched on and off,
  each a pipeline set through `settings::Fills` from the contract the
  factory has as a part (`shaped::insights`) and a table offered its
  charts, and the project's measuring key made, kept where its agents and
  `measure` find it, and withdrawn with the last one off;
  `GET`/`PUT /api/projects/{id}/insights`, in the same router (`trees`).
  Resource types (G4, design §7; `types`, `typekept`, `typefile`, `used`,
  `typeroutes`): kept types in the small state, mirrored as
  `types/<name>.toml` of the application project (followed as `shaped`'s
  files are), and the one door that uses one in a group; merged by `api`
  under `/api/types`. *Typed tables* in `data.md` says the rules. The agent
  templates' routes (card 870, `templateroutes`), merged under
  `/api/agent/templates` behind the same layer; what a template is and who
  may use one is `shaped`'s. Beside them: a project's telemetry switch and
  its keys for one service (`telemetry`, `servicekeys`), its captured
  exports (`captured`), and what the client measured of its frames
  (`frames`, said as `frames.measured`).
- **`channelled`** (card 954): the routes of channels (what is said and
  attached there, who is in each, documents and pins, kept, renamed,
  archived, limits), conversations, the inbox and the kinds of notice, follows and asks
  (`asked`), out of `api` when it was at its ceiling. `api` merges its
  router whole (`routes::channels`), behind the layer that puts who is
  asking on the request for `resources` (`resources::Caller`); a refusal
  is `resources::Refused`. `trashed` is the Trash as every route that
  deletes asks it, `api`'s own included. `opened` is what a route asks of the
  project or workspace a channel is to go to, `paging`'s too: the studio's
  question (`studio::whereto`), and what a channel is told is the crate's own
  suite. The API suite plays its routes.
- **`deployed`** (card 954): the routes of a project's environments, their
  variables, secrets, rules, members, builders and deploys, the factory's
  own secrets and feature flags, out of `api` likewise (`routes::environs`);
  and comparisons (`compared`, with the usual counts of a board's cards),
  out of `api` when it was at its ceiling again (train 132), beside the
  flags that are raced through them.
  A run is handed in by `api` as every run is (`App::hand`, `handed::run`);
  `vouch_as` is here, which `api`'s blueprint routes ask too. The API
  suite plays its routes.
- **`paging`** (card 1134): the routes of pages and what is around them
  (a page made, read, saved, written together, replied to, placed and
  followed; its designs; a project's outline; a row's page; the
  workspaces; the page about the program), and what the factory fetches
  of the web for pages, once, behind its setting (a site's icon, a
  bookmark's page and picture, a link's article: `fetched`, `iconed`,
  `bookmarked`, `articled`), with what is said of that (`events`). Out of
  `api` when it was at its ceiling; `api` merges its router whole
  (`routes::paging`), behind the same layer as `channelled`'s, and starts
  what follows what is written for icons and bookmarks. The API suite
  plays its routes.
- **`api`**: the node and the HTTP routes (`routes/`), the `App`, the
  event stream, the bot's command routes (`api::commands`).
- **`mcp`** (card 865, G1): the command line as one MCP tool, the thin
  door for an app with no terminal (`docs/architecture.md`, *The command
  line, not MCP*), moved out of `cli` to leave it room. It depends on
  `brand` alone: the agent it acts as, the factory's address, the version
  it reports (`api::place::version`) and which commands it refuses
  (`manual::offered::refused`) are handed in (`mcp::Asked`), and the check
  on unused arguments stays in `cli`'s `main.rs`. Its tests run the
  program, in the command line's suite (`mcp.rs`).
- **`commanded`**: half of the command line's families of commands, as
  `cli` calls them: channels and what is said to somebody (`channels`,
  `inbox`, `followed`, `follows`, `noticed`, `pinned`, `workspaces`),
  packages, sign-ins, external agents and devices, a project's
  environments and flags, blueprints, runs and comparisons (`behaved`,
  `ran`, `compare`), pages and the design library (`topics`, `designed`),
  a table's rows, Analytics and automations (`rowed`, `analysed`,
  `automated`), a service's log and the search index (`watched`), a
  project's telemetry (`telemetried`), a page's past, links and words
  and a workspace's graph (`revised`), a process and a pipeline in
  detail (`stepped`), one's themes and appearance (`themed`), a request
  of the API saved (`requestkept`), setups and starts (`setupkept`), a
  card among boards (`crossed`), what is said in channels and by the factory's bot (`spoken`), the factory's own settings and one's clock (`factoried`), what is seldom wanted (`seldom`) and elevating; with the client every command asks the daemon through
  (`client`, `joined`, `profiled`), where a command may write a file at the
  word of whoever calls it (`written`), and what every command prints and asks
  with (`shown`, offered by `cli` as `work::show`, …). Split out of `cli`
  when that was at its ceiling (card 1134); `cli` offers each module under
  the name it had. A new family of commands goes here, its word in `cli`'s
  `act`.
- **`cli`**: the `mw` command line, including the wrapper word and the
  credential helper.

## Where something new goes

**Naming a crate.** A crate is named for what it holds, in the word people
read for it (`channels`, `environments`). Where that word is already a
crate's, the new one says how it differs (`channel-routes`). Crates named
before this rule (`channelled`, `deployed`, `slotted`) keep their names.

- A function of plain values with no engine in it: `kernel`, even when
  the runner or the studio is what calls it (as `kernel::why`,
  `kernel::pool`, `kernel::rows`, `kernel::cards` are). The action that
  calls it goes in `blocks` or `deciding`.
- What a behaviour is, or what an action or an event says of itself:
  `behaviour`. What the runner fills in or works out from a definition
  and plain values: `runs` (`holes`, `ran`).
- Runner machinery that needs only a started task: `runs`.
- A block the fleet's behaviours call that uses no agent: `deciding`.
- What a table, a field or a view is, or whether a value fits one, with
  nothing asked of the rows or the other tables: `typed`.
- A project's row or files without tables: `projects`. A page or a
  document as a file: `pages`. A window of rows over a connection:
  `windowed`.
- Accounts, sessions, keys: `people`. Conversations and bots: `talk`.
  Workspaces: `workspaces`. The search index: `search`.
- A factory's files with no route: `folders`. A project or agent set up
  for somebody by applying behaviours that ship: `setup`. Something served
  beside the API: `served`. A told line's parts: `told`. A package's
  manifest or a program turn: `extensions`.
- Something that serves no route and needs nothing of the `App` but
  what can be handed to it goes into a crate below `api`.
- New capability is usually a new action (`Registry::add_fn` in a
  crate's `actions.rs`), not a change to the runner; new behaviour is
  a behaviour (`behaviours`, or `behaviours/std/` as JavaScript).

## Workspace rules that shape crates

- **Size ceilings.** Files stay under 1000 lines and crates under 25000
  (15000 until 2026-12-10, raised by the owner).
  When one grows past that it is split into two things. A crate allowed
  past the ceiling for a while is listed with its limit and the reason
  in `ROOM` in `xtask/src/gates.rs`, and owes the split; the list is
  empty now. When a crate nears its ceiling, move out what is a function
  of plain values (to `kernel`, `behaviour` or `runs`) or a
  part that needs nothing of the rest, into a crate below it.
  What each crate costs (its dependents, its part of a build from
  nothing, the program built again after a change to it, the compiler's
  peak memory) is measured by `cargo xtask crate-costs` and kept a row a
  crate a run in `docs/crate-history.csv`, so that what a raise of the
  ceiling did can be read: *What each crate costs* in
  [build-times.md](../build-times.md).
- **Every dependency is declared once**, in the root `Cargo.toml`, with
  its features. Member crates say `{ workspace = true }` and nothing
  more. After adding, updating or removing a dependency (a client
  package too), run `cargo xtask notices` and commit what it writes
  (`THIRD-PARTY-NOTICES.md`).
- **The licence is declared once**, in the root manifest; every member
  says `license.workspace = true`.
- **One test binary per crate**: `tests/suite/main.rs` plus modules.
  Libraries set `test = false`; no `#[cfg(test)]` modules in `src/`.
- **Nothing leaves the machine unasked.** No telemetry, no update
  checks, no addresses of ours in the code. The `offline` gate runs the
  whole product with the network cut off and fails if one packet heads
  outside, whichever library sent it. What a user points it at (an
  agent's model, a hub, a command a behaviour runs) is theirs.
