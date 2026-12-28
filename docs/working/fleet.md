# The fleet: stages, rounds, reviews and segments

This file covers how the fleet that ships works cards: its tables
(`agents`, `stages`, `segments`, and the `actions` and `tells` tables
beside the board), `std/arrangement`, the three kinds of stage
(`std/working`, `std/reviewing`, `std/planning`), a card's round
(`std/lane-round` with `std/work`, `std/keep`, `std/send`), reviews and
councils, segments, the blocks a stage calls to decide, and what happens
when the daemon stops in the middle. Read it before changing anything
under `behaviours/std/` or in `crates/behaviours` that a fleet uses, or a
block in `deciding`. What a
card is, buttons, sending back, cost, pools, kinds and parts are in
`board.md`. A *play* below is a scripted run in the runner's suite or
the simulation, stopped at each point and restarted.

## One fleet, driven by tables

- There is one fleet, `std/fleet`, a Rust behaviour
  (`crates/behaviours/src/fleet.rs`, with its arrangement, pools, roles,
  agents, board and cards beside it; `behaviours.md`, *As built: the board,
  the fleet and a project's setting up*). Every project is given it directly (`mw fleet init`
  applies it, and `mw apply fleet` names it). A project from before has
  its own `fleet.bp`, which only called it: that file is no longer
  run, its instance hands the fleet it started up to the top
  as the daemon starts, and one somebody changed is said so once in the
  project's channel (`setup::retired`). Who is in it and what
  they do with a card are two project tables, `agents` and `stages`,
  which it declares and fills once; after that the tables decide and no
  param is read for either. A single worker with a person reviewing, and
  a council with a testing stage, are the same blueprints with other rows.
- Applying a fleet checks the scopes its stages use before the first
  change. Add any new event they say to `fleet::SAYS` so that a key can
  hold each topic separately. The built-in assistant reads the same list.
- To take over a fleet, apply it again under its existing key. Where
  someone already took over the parent alone, use
  `mw apply --process <id> --force` to run its arrangement again.
  The stages take the new caller's authority as their current work settles.
- Something new a fleet can be told is a field of one of the tables and a
  param of `std/role`, or a cell a stage reads of its row: never a second
  kind of fleet and never a param that repeats a row. A project's own
  fleet may write its rows itself and call `std/fleet`
  (`crates/cli/tests/suite/keyed.rs`); nothing that ships targets a fleet
  assembled by hand from parts. Nothing gives a card its own instance; a
  card's journey is tested against the shipped fleet (`lanes::shop` in the
  API suite).
- **`std/arrangement` brings the fleet to what its tables say**, in one
  place. `std/fleet` calls it when applied and again for each `record.*`
  of either table, one at a time. It reads each table whole each time with
  `rows.read` (`studio::rows`), which returns each row with unsaid cells
  filled from what the blueprint passes (`fill`) and facts about rows
  together, and is idempotent.
- `rows.read` knows no table. A row default is a line of `fill` in
  `std/arrangement`; what a stage's kind implies (agents per card, how
  often it goes round) is a table there too, of forms `rows.read` computes
  per row (`fill` for an empty cell; `giving` for what a row gets once
  counted: `like`, `by` another cell, `share`, `each`, `least`), with
  nothing computed in the text. A cell a row may override over the
  fleet-wide value (`review`, `proposal`) is a `fill` line from the
  fleet's param; one that may only lower the computed value (`at_once`,
  never more cards than the role's agents can take) is a `least` form.
- Nothing in Rust goes by what a stage `does`. Anything new that follows a
  row is a step of `std/arrangement`; anything that follows the fleet
  having taken a change listens for `fleet.arranged`.
- **A row written through the API is in effect when the write answers**
  (card 484): the route waits until each handler that hears it has done
  with it, and with each such row their runs wrote (`api::taken`, over
  `Engine::handled`), so a card moved in the next request goes the new
  way. It is said of any table that `steers` or is steered, never of the
  fleet's tables by name: `agents`, `stages`, `segments` (and `contests`,
  `chain`) are, `actions` is not. Bounded at 10 s on the conductor's
  clock; past it the answer carries `untaken`, naming the handlers still
  at it. A write by a step is not waited for (a handler would wait for
  itself). The suite's `taken.rs` plays it, a stage's cell and a segment
  each, and a restart after. Tests may still wait for `fleet.arranged`
  after a write (`taken::by_fleet`); it has been said by then.
- **What the fleet could never take is refused where it is written; what
  it cannot take anyway leaves it as it was** (card 511). A row of
  `agents` says its `count` is from 0 to `deciding::counted::MOST` (1,000,
  the most of one name `agent.counted` brings up) with `least`, `most` and
  `beyond` of its field (`data.md`), so more is refused from every door in
  a sentence saying the most and that another row of the same role adds
  to it. When a row is added or its `adapter` or `permission` changes,
  the studio asks the agents whether the installed package accepts the
  mode (`check_modes_with`). An unknown package leaves the choice open.
  Other edits leave an old pair alone, even if the package has changed.
  The rows a new project starts with are given as they ship, unchecked:
  its person changes the ones their program cannot take.
  A row the fleet takes and then cannot arrange (a cell an agent's
  slot refuses) fails the arrangement, which as an update goes back to
  what it was running, as does each role and agent it was bringing there:
  `std/fleet` says the row was not taken. A second change before it is
  put right fails the same way and goes back the same way (the runner's
  `stands`, `architecture.md`); before, the second failure took the
  arrangement down with every role, stage and pool under it. A row the
  arrangement fails at holds back the rows after it until it is put
  right. `outnumbered.rs` in the API suite plays both.
- `rows.read` returns only what the table's blueprint declares and what
  `fill` names, never a column somebody added (`added` of a field). Such a
  column says no `takes`, and a row is passed whole to what runs as
  whoever applied the fleet, so an added column named like a `fill` cell
  (`key`, `push`, `remote`) or a segment param (`command`) reaches
  nothing: it is for people to read. A blueprint that is to read a column
  declares it (`crates/api/tests/suite/steering.rs`).

## When a fleet loses a stage or pool

The project's conductor checks each fleet it supervises at startup, when
the fleet is arranged and when a part is stopped on its own. It looks
under that fleet's arrangement for a pool and a stage for each row the
arrangement last took (`conductor.restore`, `std/conductor` 11).

It reports a loss once in the project's channel and to the applier's
inbox, then runs the same fleet's steps again. With several fleets over
the board, the owner gets one recommendation about which to keep.
An agent held by both stays up when either fleet stops.

## Where a fleet reports, and fleets that share a channel

- **Where a fleet reports is its own setting, its instance's `channel`**,
  as its other settings are (`behaviours.md`, *As built: the board, the
  fleet and a project's setting up*): the project's own where it says
  nothing or the project's name, which is what setting a project up tells
  it; another channel by that channel's id, so that a rename does not
  lose it. Nothing is kept beside it: the fleet, what it attaches
  (`std/told`, `${params.channel}`) and what it starts are handed it as
  they always were, and a fleet from before reports where it did
  (`upgraded.rs`, `a_fleet_the_program_from_before_left_…`).
- **The team's file says it and changes it** (`settings::reports`):
  `channel = "<name>"` in `teams/<project>.toml` where it is not the
  project's own (`file::Kind.channel`, `Rows.channel`, read from the live
  `std/fleet` instance's param). Applied with another, it is checked
  before any row is written (`may_move`: a fleet, `blueprints:run`, and
  `channel_for`: the channel is there and read by whoever applies, open,
  not archived), and the fleet applied again with it after the rows, as
  the board's columns are, as whoever applied the file, and waited for.
  `PUT /api/projects/{id}/fleet/channel` (`mw fleet channel`) does the
  same alone. The file follows a change made any other way by
  `fleet.arranged`, which the settings follower hears. The apply is a write
  of its own after the rows, as the columns' is: a daemon stopped between
  the two comes back with the rows applied and the fleet where it was,
  and the file is written from what is so (the channel left out), to be
  applied again. A daemon stopped during the fleet's run takes the run up
  as any apply's, and says the move once.
- **The fleet moves by being applied again.** Its `up` runs again: it
  makes sure of the new channel, hands it to `std/arrangement` (roles and
  so agents, which `agent.ensure` brings into it as members and to report
  there; stages, which are started again with it), keeps it, and, where
  the channel it kept is another (`moved`, by id or by the name a version
  before kept), says so in the new channel (`moved`, `there_now`) and in
  the old (`moved_from`, a step that may fail: the old one may be
  archived). `posts_in` then finds nothing of the fleet in the old
  channel but what is still under way there (a round, a review), so it
  can be archived or removed once that is done. Agents stay members of
  the old channel until it goes.
- **A project made to report in a channel there is** (`channel` of
  `POST /api/projects`, `project create --channel`) has its fleet row
  handed the channel's id and told no channel of the project's
  (`api::routes::work::reporting_in`; `given::fleet` tells the row only
  what its `with` does not say), so no channel of its own is made. It is
  refused, with nothing made, where no fleet is asked for.
- **Several fleets in one channel.** Every message a step of a project's
  instance or an agent of a project says carries the project
  (`messages.about`, `channels.md`), so each line says whose it is; the
  client shows it beside who said it where the channel is not that
  project's, and an agent asked there is shown it in each line of the
  channel it is given. An agent asked in a channel that is not its
  project's own is told first that it answers there for its project alone
  (`whose` in `agents::heard`).
- **Who answers what names nobody, where several listen** (each fleet's
  architects listen where it reports): the one listening agent, as
  always; of several, the one whose project the message names, by the
  project's id as a word or by what it is called, and nobody where it
  names none, two, or a project two of them are of (`kernel::shared`,
  with cases; `agents::heard`). The factory does not choose whose
  question an unnamed message is: answered by every architect, one
  question in a channel of seven would be seven turns and seven answers
  that each know only their own project. A thread goes on with the agent
  already talking in it, and `@name` asks that one, as anywhere. The
  fleet says how where it reports: its greeting and its moved line say
  to begin with `@` and the name, or to name the project, where others
  listen (`agent.present`'s `alone` is false where agents of another
  project listen).

## Filling the tables

- A field added to one of the fleet's tables (`behaviours::tables`) or to
  the board's (`behaviours::board::fields`) reaches a project an earlier
  version made as the daemon starts (`setup::grown`, `data.md`, *Declaring
  tables again*): the table is given the fields it lacks and nothing else
  of the declaration, so nothing new of a field that is there (another
  kind, what a choice offers) reaches it that way: that still takes the
  fleet applied again (`mw apply fleet --project <p> --force`).
- A table's first rows are added by one idempotent action, `rows.start`
  (`studio::first`: a row is added unless the table has one of that name,
  as many per name as the list has), never by `record.add` per row. It
  adds and never changes or removes, and knows nothing of why. That an
  emptied table stays empty, and a removed row stays removed, is the
  `when` of the calling step (`first_agents`, `first_stages` of
  `std/fleet`: not once the fleet has been up, and only while empty). Which
  rows are still owed is a function with cases (`owed`, the studio suite's
  `first.rs`). Something new that gives a table its first rows calls the
  same action.
- A cell emptied in the client is kept as empty text; one never filled is
  nothing. Readers of a person-edited row treat both as unsaid:
  `rows.read` does so once for any table (`said` in `kernel::rows`). A
  blueprint reading such a row itself writes `(x ?? '') != ''`.
- Where a row says nothing of a cell and `fill` has no default, it is
  passed on as empty, and empty is what the agent gets: an emptied
  `model` means the provider's usual model, an emptied `told` means no
  instructions of the row's own (`std/arrangement` passes `told` with
  `also`, never as `""`). `agent.ensure` treats `""` for a model or
  instructions as none. The only standard words of a role are those the
  first rows are written with (`first_agents`). The Edit drawer and
  `byhand` behave the same. A value that should survive an emptied cell
  is a `fill` line (`crates/api/tests/suite/edited.rs`).
- What is wrong with a stage's row is looked for in a handler on the
  stage's own `instance.active` (`looked`), emitted each time it is
  carried over, not in its steps (which run once), since a row is added
  by name and filled a cell at a time. What is wrong, and each sentence,
  is a block (`column.wrong`, `agents::column`), a case per sentence.

## Agents of the fleet

- **Use the factory's own command before writing a script** (the owner, 2026-12-08; card 1173; the
  repository's `AGENTS.md`, *Use mw before writing a script*). The worker is told so each round
  (`behaviours/std/prompts/lane-round.md`: see whether `measure`, `emit` with a pipeline that fills a
  table, the project's blueprints and their triggers, `page` or `api` do it, write a script only where
  they cannot, and say so in the hand-back), and the architect in its row's `told` as a new fleet
  makes it (`tables::first_agents`, the `agents` setting of `std/fleet`). The words are the command's
  own, never its name, which the brand says. A change of words that does what it did keeps its
  version (`std/fleet` 35, `std/work` 13); both are parts (`prompts/lane-round.md`,
  `settings/std/fleet.toml`), so a factory that changed its own copy is offered the new words as a
  merge card as it upgrades (`shaped::upgraded`), and one that did not has them. A project's agents
  row already made keeps its words: its architect is told the new sentence once the row is changed
  (`mw settings`, or the Team table). The shaped suite's `catalog.rs` holds both texts to it.
- Every agent the factory starts is brought in by `std/agent`, whose
  params are the slot's settings (`docs/architecture.md`, *An agent is set
  up by a blueprint*): a role's agents one each under the role, an agent
  added by hand by one keyed by its name (`api::byhand`, which the add and
  change routes call, `POST /api/channels/{id}/agents` among them).
- Whose an agent is, is read from what instances hold and nothing else
  (`Agents::bringing`, `Brought`): one keyed by the agent's name is its
  own, and what is above it counts it. Something new that adds or changes
  an agent by hand goes through `byhand`; something new that asks whose
  an agent is calls `bringing`. A new slot setting is a param of
  `std/agent` (with `description`), a line of `byhand::params_of` and
  `said`, and an argument of `agent.ensure`.
- An agent's name is unique in the factory (`slots.name`), so the fleet
  names each after its project and row (`shop-worker-1`), and work asked
  of a role never goes to another project's agent
  (`Agents::available_apart`). Anything new that brings agents up for a
  project names them for it.
- Which of several equally free agents gets work is a word the asker
  gives (`pick` of `agent.task`, `picking::Order`); a stage's row says it
  for a fleet (`picks`), passed down to a round or a review's seat. A new
  way of choosing is a word there; a rank is a number of the row's and
  means nothing to the daemon. A card's assignee overrides the row
  (`std/work`).
- Who gets work, of those who could take it, is a rule
  (`agents::dispatch::chosen`, via `deciding::dispatch`): the daemon orders
  them by the asker's `pick` and asks a behaviour the factory keeps called
  `dispatch`, once (`Engine::ask_once`), else the program's own, the first
  of them. What it names must be one of those shown. A new fact a rule could use is a field
  of `dispatch::Offered` or something the asker puts in `about`.
- Choosing and queueing are one thing under `Agents::choosing`. Anything
  new that gives work to whichever agent is free holds it from choosing to
  `enqueue_chosen`; `enqueue` takes it itself.
- **A card a rule takes is given to its agent before its round asks
  anybody** (`agent.assign`, `crates/agents/src/assign.rs`, called by `go`
  of `std/working` 20 for every round it begins): who is a block,
  `deciding::rules::chosen` (the card's agent, else the agent its
  conversation was held with, else as the row's `gives` says, with cases),
  and the card's assignee is written as the step's, worded
  `assigned it to <agent> · by the rule for <Column>` (`worded.assignee`),
  so its history says it as the bot's. The round is then asked of that
  agent by name (`agent` of the round) where the rule could give it to it
  (`meant`: of the role, or named by a line of `gives_to`); otherwise the
  turn goes as before. Who is chosen is chosen under `Agents::choosing`, and
  a card given counts as in its agent's hand until that agent is given a
  turn on it (`promised`, cleared in `enqueue_chosen`, or after two
  minutes), so two cards taken at once go to two free agents. Something
  new that gives a card to an agent for a rule calls the same action.
  The action tells nobody itself: an agent the factory starts is told by
  its turn on the card, and an external agent by the `given` line its
  giving puts in its box, in the card's history words (`agents::given`,
  card 1152), once, as any giving of a card to it is. That line is shown
  only while the agent may read the board: one invited with `inbox` alone
  sees no rule's giving until it is given `board:read`. A rule that takes
  a card the agent holds already gives nothing (`came: had`), and so tells
  nothing: it was told when it was given the card.
- **Whether a rule takes a card now** is `deciding::rules::takes`
  (`rules.takes`): not while it is `paused`, not where its cards are moved
  on by hand (`driven`), not one given to a person, not one given to
  nobody where `gives: person`. Asked in `begun` before the card asks for a
  place and again in `go` as the place is given (the rule may have been
  paused meanwhile); a card not taken gives its place back and says why
  (`pool.waiting`). What lets it go is looked for: a row whose `paused`,
  `driven` or `gives` changed has the stage look at its column again, and a
  person's change of a card's assignee in the column has it due again
  (`assigned`). Where `driven` is not the bot, a card a person moves from the
  column into `doing` is the stage's (`by_hand` in `back`: `taken`, and
  `again: [hand, <note>]`, which `work.turn` takes as a new round). A
  person's change of the assignee of a card in hand (`regiven`) stops its
  round as `away` does (`again: [given, …]`, or `[left, …]` for a person),
  and `work.ended` answers `given` for that round, so `go` gives its place
  back and asks its turn again, for the new agent.
- What comes of work is counted, never scored: a turn's measurement says
  what the agent chose (`decision`), a stage what it came to
  (`review.verdict`).
- Which blueprints a row's agents activate is its `activates` cell (card 1204, decision 0026): empty the usual,
  `none` alone nothing, or each by name, handed by `std/role` to each `std/agent`; giving it a value takes
  `blueprints:run` and stands, since the fleet applies each as its owner (`agents.md`, *What an agent does beyond
  the hard rules*). `std/arrangement` 22 and `std/role` 7 pass it with no new version: with the cell empty they
  hand `std/agent` the usual it was given before, as `on_stop` and `order` were added.
- An agent no longer counted always leaves by finishing what it has
  (`std/role`, `leave: finish`), so it does not take a just-begun review
  with it.

A card in Doing whose agent was removed or let go returns to the role
that took it (`std/working` 26). The stage checks as the agent leaves,
as the fleet is arranged and as the daemon starts. An agent finishing
its turn keeps the card until it finishes. An agent stopped by hand keeps
it too, and the path says it is stopped.

The stage checks again in the card's turn and clears the assignment
only if the card still says what it read. While the role is empty,
`again` says `released` and keeps the previous worker's note. With a
worker available the card asks for a place as usual, then resumes in
its own worktree.

## Stages

- A stage is a row of `stages` and an instance of the text for its kind.
  There are three texts, by what is done in the column: `std/working`,
  `std/reviewing`, and `std/planning` (a plan, or the blueprint a row
  names). `std/arrangement` starts the one a row's `does` maps to (`runs`
  and `called`, from `rows.read`) and hands it the whole row (`row`: every
  cell, how many agents its role has, and the fleet-wide stage settings),
  so something new a stage is told is a cell, not a param.
- A stage does with the cards of its column what its row says: plans them
  (`std/proposal`), works them (a round each when its turn comes,
  `std/lane-round`), reviews them (`std/review`), or, for any other word,
  starts the blueprint of that name for each (`other` in `std/planning`).
  A working stage tracks a card by its row; a planning stage has a
  long-lived instance per card while it is in the column. Either way the
  agent is whoever holds the conversation (`plan:<card>`, `lane:<card>`).
- **A card that leaves a planning column has its proposal stopped there**
  (`went` of `std/planning`, card 1493), in the card's turn, before what
  the stage begins as it comes back. The proposal stops itself too, in its
  own time: a card sent back within a millisecond of done was begun again
  under the same key while it was open, taken over, then stopped. A card
  coming back now has a proposal of its own (`planned.rs`).
  Something new done with a card in a column is a word in a row and a
  blueprint of that name, never a second pipeline or Rust.
- **The stages are Rust behaviours** (`crates/behaviours`: `working.rs`,
  `reviewing.rs`, `planning.rs`, with `stage.rs` and `going.rs`), which
  have the bare names `std/working`, `std/reviewing` and `std/planning`.
  Each run is the text's handler of the same name (`on.came`, `on.go`), deciding
  the text's steps under their names, and what the texts called
  (`std/due`, `std/looked`, `std/resumed`, `std/owed`, `std/cleared`,
  `std/segments` and `std/through`, `std/onward`) is steps of the stage's
  own run. What the text's `on_update` did is done by the run that hears
  the stage active again (`updated`), held against the row the stage kept
  (`row`).
  Where this file says a text or a handler of one, the behaviour has the
  same handler and step (`docs/working/behaviours.md`, *As built: the
  three stages in Rust*).
- A card arriving in a column is due what its stage does, emitted as the
  stage's own event (`stage.due`, `review.due`), and what is done with a
  due card is emitted once.
- The working handlers are one text because they take turns with each
  other by the card (`go`, `once_more`, `back`, `answered`, `tidied`).
  What a review emits is heard by the instance that began it
  (`scope: own`), so the reviewing handlers are one text too; two stages
  of one project would otherwise take each other's verdicts.
- Shared pieces are written once: the look at a column (`std/due`), what
  is wrong with a row (`std/looked`), pool state (`held`, `going` of
  `std/arrangement`, which has the pools under it), and every sentence and
  decision, which are blocks. What is repeated is what must be the
  instance's own: looking when first there (`first`, `staffed`) and what
  it does as its row is taken (`on_update`).
- A block is handed the whole row where it reads several words (`own`,
  `row`) and a whole event's data (`said`, `taken`) through one helper
  (`agents::begun::with`); a card's words are still passed one by one.
  Something new a stage does goes into a text it calls or a block it
  calls, never a fourth kind of handler and never a text that starts one
  of the three under itself.
- **One card's slow work holds up no other card.** A stage is
  `one_at_a_time`; a handler that may wait on one card's work (a command a
  row lays in, a merge, a review's ending) takes its turn by that card
  (`turn:`) and changes stage state an entry at a time (`keep`, `drop`):
  `due`, `came`, `decided` of `std/reviewing`; `begun`, `after`,
  `went` of `std/planning` (`segments.rs`, `planned.rs`). Something new a
  stage does that waits takes its card's turn; what stays stage-wide waits
  on nothing.
- **What has a stage look at its column** (`first`, `staffed`,
  `listening`) calls `std/due` in its own run, never by emitting an event
  for another handler, which would queue behind whatever the stage is
  doing.
- **A stage given its row with somebody in its role owes its column a
  look**, whatever of the row changed. It notes that as it is carried over
  (`carried` in `stage.rs`, asked as `on_update`), and the first of its runs
  that hears it is active makes the look, once.
- The row it kept cannot say that a look is due. A role emptied and filled
  again at once leaves the row as it was, and a card due in between found
  nobody. Whoever read the 0 read it before the 1 was given, so a look owed
  from then on finds that card.
- **That look is for what was missed, and no more.** A stage is given its row
  anew for much that is none of its row's, as a row added to `segments`. So
  `catch_up` is kept as `missed`, and each card the look says is due says so
  too. Where the row changed so that what waits may be begun now, `catch_up`
  is `true`, and the look is the whole one (`owes` in `stage.rs`).
- In reviewing, a missed card is kept as one that waits for a person, and only
  such a card is begun for by that look (`due`). A card its review or its
  merge left has no such word, and stays left until somebody moves it or the
  stage's row changes.
- Another look begins nothing twice. Planning keeps `had`, reviewing keeps
  the review under way, and a pool keeps one asking by a card's name. A card
  that could not be passed through is tried again, and not said again to be
  refused.
- **What a look costs.** One `board.list` of the column, and for each card
  waiting there one event and one short run. Where cards are worked, those
  in `doing` are listed too. In reviewing that run reads the card and ends,
  unless it waits for a person. A card's own way costs nothing more, and a
  daemon started again makes no look for this.
- This is so from `std/working` 27, `std/reviewing` 24 and `std/planning`
  10. A fleet with an older stage is arranged again as the daemon starts
  (`needs_refresh` of `setup::followed`), which carries its stages over.
- **A handler's place moves for what was addressed to it**, and a handler
  replacing one of its name carries on from that place with its `for:`
  recomputed. So a stage whose row is given another column is handed every
  move to that column since its handler last got anything. Nothing a stage
  does for a card rests on the card having been said to be due: what it is
  owed is asked of its row (`work.due` then `work.turn` where cards are
  worked; `review.owed` where reviewed; `work.owed`,
  `agents::work::coming`, where planned or a named blueprint is started:
  the card is in the column now, and this arrival, told apart by the move
  count, is not one the stage keeps as begun). The stage keeps `had`, an
  entry per card, dropped when the card leaves the column (`went`, which
  checks the row first) or the board. Something new a handler addressed by
  a param does for an event asks what is so now before acting. A pass by
  hand is heard by `came` of `std/reviewing`, which is addressed by the
  project alone and so is handed no move from before its row changed.
  What would end this for every handler is the runner giving a handler
  whose `for:` changes the place a new handler is given, written with the
  text (`Taken::places`), which is not built
  (`crates/api/tests/suite/comings.rs` says so).
- What a stage says of a restart goes only to shipped blueprints: a
  project's blueprint a stage starts is given what it always was, or it
  would be refused for an undeclared param. Where cards are planned that is
  a step each (`proposal`, `proposal_own`, `other` in `std/planning`);
  where reviewed it is one step, and the words go with who looks only where
  the shipped review is used (`restarting`, from `std/arrangement`, read by
  `segments::council`).
- **A stage stopped and applied again takes up what it had in hand**
  (`crates/api/tests/suite/stopped.rs`, both orders of agents and stages).
  A review in session is begun again by the new stage's look at its
  column. A round in hand was called off with its stage, and the new
  working stage takes each such card up again (`took`, `std/resumed`,
  `work.left`: in `doing`, taken from its column, row saying a round began
  and nothing more), giving back the card's named pool place, which is
  free already: whoever asked for it was the stage stopped. It does so
  in the card's own turn (`resumed`, heard of `stage.resumed`), asking
  `work.left` again of the row as it is then: the stage's own first round
  may have taken a card before the look, and a card it has looks just so,
  but it holds the card's turn until it has handed the card on
  (`ownround.rs`). Its agent is
  told the card is taken up again, not sent back (`again: [resumed]`,
  `resumed` of the round and `std/work`,
  `prompts/lane-round/resumed.md`); it is not counted as a retry.
- An instance never becomes another blueprint by being given its text: its
  name is what it is listed, compared and pinned by
  (`update_process_definition`). So a row told another kind keeps the old
  instance with what it had in hand, and a new instance of the new kind is
  made under another key (`working-<row>`, `reviewing-<row>`,
  `planning-<row>`; `other` and `another` in `std/arrangement`).
- What is under something stopped is taken down newest first
  (`Engine::teardown`), but everything under it is called off first
  (`Engine::call_off`), so a round is cut before its agent's turn is.
  Where an agent is stopped by itself under a running fleet, nothing above
  the round is stopped and the round fails (said in the README). A play of
  something stopped under work in hand is made in both orders (`later` of
  `held`).

### Which cards a stage is for

- **Two cells and two card fields.** A row's `only` and `skip` say which
  cards the stage is for, in `gives_to`'s words (`kind:`, `label:`, a
  label). A card's `skips` and `through` name stages by title or column.
  All are empty by default, and nothing is asked then.
- **Decided in one place.** `deciding::passing` is the pure function, with
  its cases in the `deciding` suite. `item.passes` (`agents::passing`)
  reads the card's kind words (`assign::kinds_of`) and the board's columns
  for it.
- **Asked only where something says.** `behaviours::passing::asks` reads
  the row and the card a stage has already read. With nothing said there
  is no step more, and the card's cost is what it was.
- **Where each stage asks.** `begun` of `std/working` and `std/planning`,
  `due` of `std/reviewing`, before anything else is done with the card.
  Not for a card whose plan or review is under way, nor one due again
  within a review's list.
- **A stage that merges** calls its `merges` for the card before it moves
  it, and follows what that says, as `decided` does for an approved card.
- **A row changed** to say other cards sets the stage to look at its
  column again (`catch_up`), so cards waiting there pass through.
- **No ping-pong.** A card whose last move was a pass through (its
  `moved` says so, by `deciding::passing::PASSED`) is never passed back to
  the column it came from.
- **Shown.** `rules::said` ends the rule's sentence with what it skips
  (`passing::sentence`). `path::ahead` draws a step of kind `through`, and
  `skips` and `through` may be tried over a card's path.
- **Versions.** `std/working` 27, `std/reviewing` 24, `std/planning` 10 (8 for card 1493) and
  `std/board` 26 (the two card fields); the versions before stay
  registered and run the same code. Not raced: with nothing said, what
  each decides is what it decided.
- **Held by** the API suite's `bykind.rs`, the `deciding` suite's
  `passing.rs`, and the CLI suite's `ruled.rs`.

### Limits a stage says

How often something is tried again, and how much an agent is shown, are
cells of the rows, each with what ships as its default where it says
nothing (card 720). A person changes one while the daemon runs (`mw record
set`, the board's settings file, the client's table); each is read where
it is used, so the change holds from then on as the cell says below.

| Cell | Table | Default | What it says | Taken up |
|---|---|---|---|---|
| `again_most` | `stages`, `segments` | 1 | How often a card whose agent said it was nearly done, or whose time ran out, is given again before it is left for a person (`deciding::finished`); 0 never | From the next round of a card: the stage hands it to `std/lane-round`, which hands it to `std/work` and `std/turn` as what the stage says of itself (`own`); a row of `segments` naming `std/turn` says it in its own cell |
| `regather_most` | `stages` | 3 | How often a card is gathered onto `into` where that branch moved meanwhile (`merging::into_branch`) | From the next merge: the merge reads the row as it begins |
| `rerun_most` | `stages` | 3 | How often a check that never exited is begun again: the row's `after`, and a train's `gates` (`std/merge-train-gates` takes it as `runs`) | From the next merge, or the next train |
| `train_most` | `stages` | 12 | How often a train is gathered in one run, before what is left in it is left for a person | From the next train |
| `conflicts_named` | `stages` | 20 | How many files that conflict are named to whoever works a card whose branch no longer merges, git naming the rest (`review.verdict`'s `named`) | From the next merge |
| `merge_as` | `stages` | `merge` | How a card's branch goes into the project's (card 721): `merge`, a merge commit (`--no-ff`); `squash`, one commit saying `message`; `rebase`, its commits replayed onto the project's branch in the card's place and the branch moved on to them (`places::styled`). A conflict either way is called off and put to the worker as a merge's is (`merge/*.md`). Takes `projects:write` | From the next merge |
| `message` | `stages` | `${item}: ${title}` | What the commit that puts a card in says, filled as a prompt is (`deciding::templated`); one that names another blank, or does not read, is the default | From the next merge |
| `branch` | `stages` | `lane/${item}` | What a card's branch is called, said by the stage that works it as its place is first made (`std/work`'s `branch`, `place.make`); `${title}` is made fit for a branch's name. The name is written in the repository's own folder (`.git/lanes/<item>`, `places::branched`; one a program from before wrote in its settings is still found), so everything asked of the card afterwards finds it, and a card begun keeps the branch it has | From the next card whose place is made |
| `tail` | `segments` | 1200 | How many characters of the end of what a failing command printed its card goes back with (`std/run`'s `tail`, `segments.ran`) | From the next time the row's command runs |
| `stop_after` | `segments` | none | How long `std/tests` lets its command run before the `shell` action stops it (`stop_after` of `shell`, which keeps what it printed and says `stopped`); a stopped run does not pass | From the next time the row's command runs |
| `at_once` | `segments` | 1 | How many cards run `std/tests`' command at once: places of a pool of the project's (`std/pool`, named `<project>:<pool>`), the rest waiting their turn; 0 as many as come | From the next card that asks for a place: the pool is applied again with the new limit |

What a behaviour that ships in Rust takes has its factory-wide default in
the application project's `settings/std/<name>.toml` (`std/run`'s `tail`,
`std/cards`' `history` and `comments`, `std/turn`'s `again_most`), applied
to what is begun after it changes (`mw help part`).

What follows a card's work up after it is in (`place.follows`,
`place.revert`, `place.clear`) finds it by the lines its last commit ends
in, whichever way it went in: `Item: <card>`, with `Squashed: <the branch>`
of a squash (what lets its branch be tidied away though it is no
ancestor) and `Onto: <commit>` of a rebase (where its commits begin; a
rebase's commits are taken back together, each file as it was before
them). `into` and a train gather cards with merges whatever `merge_as`
says. `place.follows` is handed where the branch was before the card's
work went in (`was` of `place.merge`, of `place.forward`, and of
`train.landed`, as `since`) and reads only what came after it, a few
commits whatever the history; it looks through the branch's whole history
only where the card's merge is not there (card 509). `place.clear` looks
for a squash only where the branch is not merged.

A behaviour's earlier versions run this code, and an instance begun before
a cell was there is handed nothing of it and does what ships. None of them
changed a version: where a row says nothing, every decision is what it was.

Beside the rows, what an agent asked on a card is shown is the board's
`std/cards` (`history`, 30 lines of what happened to it; `comments`, 40 of
what was said on it, the newest), read as each comment is heard, so
applying that instance again with them changed (`mw apply --process <id>
--param comments=80`) holds from the next comment; and a
channel says what its agents are held to (`docs/working/channels.md`,
*Limits a channel says*).

## Rounds

- **A round is a list** (`std/lane-round`): three small blueprints, each
  one thing and each ending in a word: the work (`std/work`, at 10),
  keeping it (`std/keep`, at 20), and sending it where the stage says
  `push` (`std/send`, at 30), plus whatever rows of the project's
  `segments` add between them or in place of one (a command before the
  commit: a row at 15 naming `std/run`; cards with a label to one agent: a
  row at 10 naming `std/work`, `labelled`, `with: agent=<name>`).
- **The round is Rust behaviours** (`crates/behaviours`: `round.rs`,
  `work.rs`, `turn.rs`, `keep.rs`, `send.rs`, `run.rs`), which have the
  bare names `std/lane-round`, `std/work`, `std/turn`, `std/keep`,
  `std/send` and `std/run`. Each decides its steps one after another
  under the steps' names, and the round goes through its list itself:
  each thing called as `segment-<card>-<nth>` under the round, with no
  tree a level per thing.
- The round takes the card and hands it on, so a card's history says the
  round moved it. What it does between is asked of the list
  (`segments.next`, the same block a reviewing stage calls) and called by
  the name the block returns. The round calls each thing in turn itself;
  a reviewing or planning stage goes through its list in its own run
  (`going.rs`).
- The runner caps any tree at 128 deep
  (`runner::deepest`), failing the step with a sentence naming the
  texts that looped. What bounds a round is a row cell, the most things a
  stage does in one pass over a card's list (`most`: 6 where cards are
  worked, 5 otherwise, filled by `std/arrangement`; 0 for the list's own
  length), passed to the first asking (`most_done`, `most_of`, the row id)
  and carried on. Each asking says which thing it calls (`nth`); one that
  would exceed it leaves the card for a person with a sentence naming the
  command that raises it (`segments::beyond`). What a stage begins and
  hears itself (a review) is not counted. `most` is read as a pass begins;
  it is passed to no segment (`segments::NOT_HANDED`), since `std/keep`
  uses that name for something else.
- An asking after the first is handed what the previous one answered
  (`was`) and what the called thing gave (`gave`), and nothing else; the
  first is answered back whole (`through`, `asked`), and a final answer is
  passed through to the end, so the last answer is what the round came to.
- **A round keeps nothing as it goes** (`durable: false`), nor does
  anything it calls: it costs a card no stage step or run, only an
  instance per thing done. A daemon restarted while an agent has a card has
  the stage's run for that card (`go`, which is kept and waits on the round
  with a `call`) ask for the round again; that step is the one place a
  stage acts at a restart. Begun again, the round starts at the first of
  its list and finds done what was done: the agent gets the turn it had,
  what was committed is not committed again, a command is run again. What
  it says of the card, and posts, it finds it said (`runner::anew`;
  *Taking up a step* in restarts.md). It goes through the list as it was
  when its turn came (`rows` of `work.turn`, kept in the step's record),
  not as the list was changed meanwhile: an A/B test that came to a
  winner makes its row the winner's work (`std/ab`), and a round of it
  begun again had the winner work the card a second time.
- **A turn is found again by a word**: the round says which round it is
  (`asking`, from `go`: the event that gave the card its turn) and is
  given the turn it asked for then, whether waiting, in hand or answered
  (`Agents::claim`, `crates/agents/src/asked.rs`), so the agent is asked
  once wherever the daemon stopped. A word finds only a turn asked by the
  same asker (same principal, key and starting instance; where the starter
  keeps nothing, it is named by its key under what started it,
  `keeps_nothing` in `crates/agents/src/actions.rs`). With no word only a
  turn still in hand is found. Something new that asks an agent from a
  blueprint that keeps nothing says a word unique to that asking. An
  agent's turn on a card is one text, `std/turn` (called by `std/work`,
  by a plan's round, and named by `segments` rows); something new that has
  an agent take a turn on a card calls it.
- A blueprint that keeps what it does also says a word (`std/review` its
  own instance, each seat that plus its number; a proposal round the event
  that brought the card to its agent): a step redone from its start finds
  its turn by the word, where without one it would fail and leave the
  card. A review's council keeps waiting for its turns (`Task::resume`,
  `crates/agents/src/council.rs`). Neither changes without the restart
  tests (`crates/api/tests/suite/restarted.rs`).
- **A round begun again goes by the card's moves, never by where the card
  is** (`work.held`, asked as the round begins and again before it hands
  on; `heard`, from `go`, is the move it was told of). It may already have
  handed the card on, and someone may have moved it since. Something new a
  round does to a card after its agent finishes asks the same first.
- What a thing gives beside its word goes to what follows it if that
  declares a param of the name (`by`, who worked the card; `available`,
  how the stage knows the card's pool place was given back).
- `back` from a thing in a round is the card given to its agent again in
  another round, told what was said, and counted on the row
  (`again: [again, words, tries]`, or `[unkept, …]` from keeping), as
  often as the stage allows; then it is left. A question is the round's:
  the card keeps where in its list it asked (`at`, a `quiet`, `hidden`
  board field), and the round its answer begins starts there. A failure in
  a thing fails the round, which leaves the card saying why.
- A whole round as an earlier version wrote it (a copy under its own name,
  named in a row at 10) gives no word and is read as what it did
  (`segments::gave`): it handed its card on itself. Comparisons of ways of
  working are of `std/work`; of whole rounds, `std/lane-round`. Something
  new done in a round is a segment and a row, or a change to one of the
  three; never a step of the round, whose text is only the pass.
- **The card is taken (moved to `doing`) by its round**, begun when the
  card has its pool place (`go` in `std/working`); a waiting card stays a
  row in `ready`. Its worktree is made by the round too, then and not
  before, so it is cut after the cards it waits on were merged.
- **When the next card is taken** is a row cell, `next_after`
  (card 479). `handed`, the default and what was always so: as soon as
  the last card's round hands it on, so the next card's worktree is cut
  from the project's branch while the last waits in review, and has
  nothing of its work (`ordered.rs` in the API suite plays it). The
  default is kept because `merged` idles the stage's agents while a
  review waits for a person, and cards that build on each other can say
  so (`after`). `merged`: a card waiting in the column is taken only once
  no card the stage took (`taken` is its column) is in `doing` or in the
  column it hands on to (`hands_to`, given by `std/arrangement`: `pass`,
  or `review` where that says none). It is one card at a time
  (`std/arrangement` makes `at_once` at most 1). What is decided is a
  block, `work.ahead` (`deciding::ahead`, with cases), handed the board's
  cards whole (`board.list` gives each card's `more`): asked in `begun`
  before the card asks for a place, and again in `go` as the place is
  given, since two cards can both be due before either is taken; a card
  behind gives its place back (`gone`). It says why on itself through
  `std/cards` (`pool.waiting` with `why`, said once while it says the
  same), and `caught_up` in `go` takes that off once it is taken. Only a
  card waiting in the column is held back: a card taken already (sent
  back, answered, taken up again) goes on, or a stage carried over from
  `handed` with two cards in review would leave one in `doing` behind the
  other. What lets a card behind go is looked for, never remembered:
  the stage looks at its column again (`std/due`) when a card goes on
  from `hands_to` (`unmerged`), is moved out of `doing` by somebody
  (`away`), is taken off the board (`unboarded`), or the row's
  `next_after` changes (`on_update`). Nothing is kept of a card behind
  but its `waiting`, so a restart finds it as it was
  (`ordering.rs`, a play stopped about the wait).
- **A card that comes back to be worked keeps its worktree as it was**
  (`place.make` answers `there`): it is not brought up to date with the
  project's branch, which may have moved on since it was cut. Only the
  remote's own additions to the card's branch are taken in, where the row
  says `fetch` (`--ff-only`). Under `next_after: merged` nothing moves the
  project's branch while a card is out, beside a person's own commits.
  What happens when such a branch no longer merges is the review stage's
  (card 480).
- Removing a card calls off its turns, including those queued by Stop.
  The working stage (24) stops its round without clearing its worktree.
  If the daemon stopped between removal and cancellation, the worker
  checks the card before taking up the turn. Restoring a card starts no round.
- A card somebody moves out of `doing` while its agent works has its round
  stopped where the row says `moved_away: stop` (the default): `away` in
  `std/working`, which no card turn holds up. What a move means is a block
  (`work.away`, `deciding::work::away`, with cases): only a person's move
  of a card the stage took that a round has (`again: [heard, n]`); a
  blueprint's move is a round handing on. A move says which of the card's
  moves it is (`moves` of `board.item.moved`), and a round told of that
  move or a later one (`n` not less than it) began after it and is left:
  a card moved back to `ready` may be taken by a new round before `away`
  is asked, and the round it would stop by its key is then that new one
  (card 690). A round can also end, and a new one be begun for a later
  move, after `away` read the card and before it acts (a round that fails
  just as a person moves its card): so `std/working` 22 stops `round-<id>`
  only `unless` the round it finds then says it was told of this move or a
  later one (`heard` of its params, at least the move's count; the runner's
  `stop` asks it of what it finds as it finds it), and writes the card's
  `again` only where it is still what was read (`was` of `board.update`,
  asked under the card's turn), so a new round's `[heard, n]` is not
  written over (card 755; `spared.rs` in the runner's suite forces that
  order). The card keeps
  `again: [away, <column>]`, written before the stop, and `work.turn`
  takes it up where it was left (`resumed`), or as sent back where a stage
  put it back in hand.
- What `go` makes of the round's ending is asked with the card as it is
  after (`status`, `moved`, `heard` of `work.ended`): one moved since its
  round was told (`moved_since`) leaves nothing for a person, since someone
  has it. `go` then lets go of what its round asked (`unasked`, action
  `agent.let_go`, `crates/agents/src/letgo.rs`): each turn an earlier
  daemon left in hand or queued, that nobody asked for since and that the
  round or anything it started asked for, is called off and its program
  ended (`Agents::let_go_under`, by `asked_by`); one not yet begun by this
  daemon is left as it begins (`turns::run`, `Left::LetGo`). Something new
  that starts something that keeps nothing, asks agents, and can end
  without asking again lets go the same way (the simulation's
  `takenout.rs`; `restarted.rs`). What keeps what it does is not begun
  again, and nobody asks again for what it asked once it is over: as such
  an instance is stopped (the agents' stop hook, `let_go_of_stopped`), and
  as the daemon starts for one that was over before it stopped, its turn
  not yet called off (`let_go_of_the_gone`, after `Engine::resume`), each
  turn left in hand that it or anything under it that keeps nothing asked
  is let go of the same way, with nothing for a factory that has none
  left. A review stops itself as its card is moved away, a discussion as
  what offers them is stopped: stopped as the daemon starts, or with its
  turn's calling off cut short by the stop, their agent was otherwise at
  work for nobody (card 428; the simulation's `reviewedaway.rs` and
  `discussedaway.rs`). A turn a row of `segments` lays in a review's list
  is a step of the stage's own run, which goes on with it after the card
  is moved away and is taken up at a restart. What a stage says of itself
  as text is handed to no segment that takes a list by that name
  (`fitted`): a reviewing stage's `not` failed every `std/turn` a row
  laid in a review's list.
- **What a round came to that someone acts on is emitted by the run that
  asked for the round**, which is kept (`go` in `std/working`), from what
  the round returns, never by the round, which would repeat it after a
  restart. The agent's question (`card.asked`) is emitted that way
  (`work.ended` gives `asks`, `asker`, `question`). What a round still
  emits itself (`card.worked`, `card.pushed`, `card.unkept`, posts) may be
  repeated after a restart, and nothing acts on it.
- **What a worker has for a person is said where its row and card say**
  (`docs/fleet.md`, *Where a worker's questions and reports go*). Which
  of `asks_first`, `asks_wait`, `asks_then`, `asks_lead` applies is pure:
  `deciding::asks` (the card's own over the row's, a field at a time, as
  `deciding::policy` is), worked out in `go` of `std/working` (19, 18
  kept) from the row and the card as the round is begun, and handed to
  the round as `posts` (`card` or `channel`). `std/lane-round` (17, 16
  kept) then posts nothing of a card left for a person, and hands `posts`
  to `std/work` (13, 12 kept), whose turn then posts its agent's answer
  nowhere (its prompt says where it goes, `lane-round/on-card.md`); the
  round gives out `posts`, `by`, `reply` and `says`. `go`, which is kept,
  asks who leads the card (`record.lead`, `agents::lead`: the agent that
  follows its comments, else an agent it is given to, never the worker),
  names it in `card.asked` (`naming`, which `std/told` 7 hands to
  `record.ask`), and starts `std/asks` (`asks-<card>-<seq>`), which keeps
  what it does: it says it on the card as the worker's (`record.ask` with
  `asker` and `naming`; a question is said there by `std/told` already,
  `posted`), waits for anybody but the worker to say something there
  (`wait` on `record.commented` and `board.item.moved`, `after` the
  saying, `timeout` the wait; a card moved on before the wait listens is
  found so by a look at its `moved` first), and where nobody did and the
  card did not move on, posts where the fleet reports. Another agent's
  turn a `segments` row lays in the round (`std/turn` 10, 9 kept) is
  handed `posts` too, posts nothing and gives out `reported` (by whom,
  what), which `segments.next` gathers over the round
  (`deciding::segments::REPORTED`) and `go` says one `std/asks` each. A round
  from before (`posts` unsaid) said it as before, and nothing is started.
  Held by the API suite's `leads.rs`, and across stops by `asksplayed.rs`.
- **Work that could not be committed does not go on to review**
  (`std/keep`, which calls `place.keep` to answer rather than fail,
  `unkept_ok`, and ends in `back` or `left`). Where the agent can fix it,
  the card is given back to it with git's message by whatever asked for
  the round (`given_again` in `std/working`), bounded by the stage's
  `rounds`, passed as `most`. Where git has no identity to commit as
  (`named`), nobody is asked again.
- A card's place that cannot be made fails its round (`unplaced` in
  `std/work`). The project's own folder is where a card is worked only
  where there is no repository or no history yet; anything new that lets a
  round go on without its place puts an agent's work among the project's
  files with nothing saying whose it is.

## Reviews and councils

- A review is an instance of its own each time, named after the event that
  asked for it (`review-<card>-<event.seq>`), so a card back in review while
  its last review is ending is not handed that one.
- Its seats are not instances but one step, `agent.task` with `seats`
  (`crates/agents/src/council.rs`): asked side by side under one choosing
  turn, each answer counted with the tally, whoever is still looking
  called off once that decides, and in the step which turn is whose and
  what was decided, so the kept review waits for the same seats after a
  stop. A council anywhere else is that step (the agents' suite's
  `council.rs`, the simulation's `seated.rs`).
- **A seat may be an external agent's, and may keep out the worker's
  program** (cards 1336, 1337; `agents.md`, *External agents*): `std/review`
  14 and `std/seat` 2 ask `agent.task` with `external`, and with
  `program_apart` (the card's assignee) where the row says
  `another_program`, and `waits` where it says `seat_waits`. The two cells
  reach a review through `segments::council` (`SEATED`, only to the review
  that ships and only where said) and a seat through `councils::begin`, so
  a stage whose row says neither begins what it always did. With nobody
  eligible, each seat says why and the review comes out undecided: the
  card is left for a person with those words. 13 and 1 are kept registered.
- **An external agent of a review's role is counted among who looks**
  (card 1345). `std/arrangement` 23 asks `agent.outside` (the external
  agents listed with the project that sit in a role, active, not a kept
  channel's alone) and hands each to `rows.read`'s `counting.agents` as a
  row `{ role, count: 1, does: review }`, with `for: does`: a row of the
  list that says something in `for` counts only for a stage row that says
  the same there (`kernel::rows`). So a review's `agents`, and from it its
  `seats` and its pool's `at_once`, count them, and a work stage of the
  same role does not, nor is it spared the *no row has that role* line.
  `std/fleet` 36 hears `agent.slot.created`, `.updated`, `.stopped` and
  `.removed` of its project where `adapter` is `external` (the last two
  say it since) and arranges again (`asked: agent <name>`); the stage
  takes the row in, and a card that waited for a person is due again
  (`stage.taken`, `staffed`). 22 and 34, 35 are kept registered. The API
  suite's `seatedout.rs` plays it. `std/fleet` 37 (card 1348) holds the
  same and declares its team's `activates` taking each blueprint written
  by its own permission (`security.md`); 36 is kept registered.
- **A council of a row of `segments` seats external agents** (card 1345):
  `std/turn` 11 with `seats` asks `agent.task` with `external` and, where
  said, `waits` from its `seat_waits` (which a review row's `seat_waits`
  reaches as anything the stage says of itself does, by `fitted`). Its one
  agent's turn says neither. 9 and 10 are kept registered.
- A council that is a member of a channel (`std/council`, asked by
  `@<name>`) is not that step: its seats are steps of its session's own
  run, one `agent.task` each, so that a seat may be of any kind and what
  they come to may be a verdict, a score or a summary (`council.tally`).
  `channels.md`, *Councils*.
- **A card has one review under way at a time**, tracked by its stage
  (`reviewing` in `std/reviewing`) from when a review begins until it says
  how it came out, or the card leaves the column or board. A card said to
  be due while it has one gets no other; only a review that says of its
  own card that it is to begin again does (`again` on `review.due`).
- A card leaving and arriving are heard by one handler in the card's turn
  (`came`), so in emitted order.
- With each card the stage keeps which review it has, by name
  (`review-<card>-<seq>`, which it says itself and so keeps before the
  review exists; never the instance a spawn returns), and removes it when
  that review is over however it ended (`ended`, on its child's
  `instance.finished`, which carries the `key`). A review that stopped,
  failed, or kept nothing and went with the daemon says nothing of how it
  came out: its card then waits for a person, and is reviewed again when
  put back or when a role gains somebody.
- **Which kind of ending it was is never worked out where the ending is
  heard.** `ended` only emits that the review is over (`review.ended`),
  and that is heard by `decided`, which also heard the verdict: one
  handler takes events in emitted order, so the verdict comes first, and
  what an ending means is a word of `review.decided` (`waits`). Something
  new a stage decides from two things a review emits, or from a verdict and
  an ending, is heard by one handler the same way (`concluded.rs` in the
  API suite makes the order).
- A review that asks for another in its place and then stops emits
  `review.due` with `again` and says which review it is (`review`);
  `decided` hears that and removes that review by name before its ending,
  so the card is not said to wait while its replacement is coming.
- The shipped review does not end itself after its verdict: it says which
  review it is with it (`review` of `review.passed`, `review.failed`,
  `review.undecided`), and `decided` ends it once it is removed (`closed`),
  so its ending sets nothing off. A project's own review that ends itself
  is heard as before.
- A card left for a person after being sent back as often as allowed is
  tracked the same way with no review named, so it is said to be left once
  per arrival.
- Not built: a stage carried over from a text that kept none of this has
  nothing in `reviewing` for reviews already in session, so such a card
  could be given a second review. Filling it would need an action that
  gives an instance its live children with their keys and params.
- `in_flight` (a row of `stages`, read by `std/reviewing`) decides what
  becomes of a review in session, and nothing else: of a row changed, and
  of a card's own policy changed (below).
- **A card's review policy is the row's with the card's own over it**, a
  field at a time (`seats`, `needed`, `picks`, `seating`, `decides`: model
  fields of a card, set by name by whoever may change it; what is taken,
  what it comes to and what is shown are `deciding::policy`, with cases).
  `due` hands `review.owed` the layered row as `own`, so a card's council
  is checked against the role as a row's is. The word a shipped review is
  begun under (`arranged`) is the row's as it always was unless the card
  says something of its own or the row says `seating` or `decides`; then
  that, `|`, and those cells (`policy::word`). `std/review` 13 weighs a
  `review.arranged` whole (`policy::same`): one said of a card (`card`) is
  that card's and no other's, and one said of the row alone is weighed
  with what the review's card says beside it. 12 is kept registered.
- A card's policy changed is heard by `retold` (`board.item.updated` of a
  card in the column whose `changed` names a policy cell), a column's by
  `taking`, which says `review.policy` for each card with a review under
  way, heard by `policy` in the card's turn. Both are
  `councils::retake`: a review seated together is told
  (`review.arranged` with `card`), a council of seats taken each takes the
  change in, a card waiting for a person is looked at again. A change
  that does not reach the card says nothing.
- **Seats taken each** (`councils.rs`): the card's entry in `reviewing`
  keeps its `council` (the policy as last taken, the seats `live` by
  their instance's key, the `marks`). Each seat is `std/seat`
  (`seat.rs`), an instance of its own under the stage keyed
  `seat-<card>-<seq>-<seat>`, which asks one agent of the role apart
  from the other seats' (`review:<card>:<seat>`, `apart`), in that
  agent's queue, and says its mark (`card.marked`, a line of the card's
  history), which `marked` keeps and weighs (`policy::weigh`). A verdict
  is said as a review's (`review.passed` …, naming `council-<card>-<seq>`)
  and `decided` takes it as any. Under `enough` the seats still looking
  are stopped with it. A card that leaves the column has its seats
  stopped (`came`).
- **A run that changes what the stage keeps and then reads it changes it
  last.** A view's `kept` has what the run set so far, so a run asked
  again after its own `keep` reads the new entry: `retake` keeps the
  council, and drops an entry, as its last decision, and finds nothing to
  take in when it is asked after.
- **An approved branch that no longer merges is brought up to date for
  its worker**, which behind its wall reads the repository's own files
  and cannot write them (so it can neither begin a merge nor end one).
  `std/merge` asks `place.merge` with `bring` (`crates/places/src/
  merged.rs`): the project's merge is called off, and the project's
  branch is merged into the card's in its place. With nothing conflicting
  that way it is made and the card's branch merged again, and the card
  goes on with nobody asked. Otherwise it is left under way (`MERGE_HEAD`
  in the place) and the card goes back, told the files and to change
  files only (`review.verdict`, `begun`, `files`); `place.keep` ends the
  merge with the worker's commit, even where nothing else changed, and
  refuses one with git's markers left in (`unkept`, so the card is given
  again as unkept work is). Asked again after a stop, a merge of the
  project's branch as it is now, under way with files to put right, is
  found as it was (`conflicted.rs` in the API suite, both places).
- **A clash git cannot mark is settled by name.** A file git does not
  merge line by line (a picture), or one a side took away, holds nothing
  that says it clashed. `place.merge` names each (`unmarked`), and the
  worker is told so (`merge/unmarked.md`, `merge/behind-unmarked.md`).
- `place.keep` reads what git left unmerged before anything is put
  forward (`crates/places/src/clashed.rs`). Such a file still as the card's
  branch had it is unsettled, and the work is not kept. A person keeps
  the card's with `git add` on the file, which leaves it merged.
- Going back for that is no verdict (`behind` of `review.verdict`, passed
  on by `segments.next` and `std/segments`): the stage keeps it in `back`
  marked `behind` and moves the card with `uncounted`, so neither the
  stage's count nor the card's `rounds` has it. `review.owed` counts those
  apart and leaves the card after `reviews::BEHIND` (3) of them, so a
  project's branch that keeps moving in the way cannot loop it.
- **A card a person passes is merged as one agents approve** (card 482).
  `came` of `std/reviewing` hears a person's move (`through` none) from
  the column to the row's `pass` where the row says `by_hand: merge`,
  which is what `std/arrangement` fills an unsaid `by_hand` with where the
  row says `merge` (`{ by: merge, … }`), and `leave` otherwise. Once it
  has taken the card off what it keeps as under way (`left`), in the same
  run, it calls `std/pass-by-hand`: heard by a handler of its own, which
  of the two came first was chance, and so was a run of `ended` for the
  merge's ending while the card was still kept, a place of the simulation
  one play passed and the next did not. `std/pass-by-hand`
  asks whether whoever moved it holds `projects:write` (`actor.holds`,
  which also gives their name) and then calls `std/merge` with `person`
  and `by`: the one merge, with `bring`, and the one block
  (`review.verdict`, whose `person` words its sentences as a pass and
  says nothing where verdicts are reported). A branch that
  no longer merges goes back to `fail` with `uncounted` as an approved one
  does (the card was already in `pass`, so back is the least surprising:
  its worker is the one who can put it right, and a person passes it
  again); anything else in the way is said in the channel and the card
  stays where they put it. `card.merged` carries `by`, so its history line
  says who passed it. Any other move out of the column merges nothing,
  and a card with no branch (`place.merge` answers `nothing`) moves as
  ever. A stop anywhere between the move and the merge ends as one never
  stopped (`passed.rs` in the API suite: the move, the asking, the merge
  made, `card.merged`); `std/merge` keeps nothing and finds a merge made
  as made. Where the stage that works says `next_after: merged`, such a
  pass is looked past only once its place is tidied (`tidying` of
  `std/working`, on the `stage.tidy` `std/pass-by-hand` emits after the
  merge), not as it moves (`unmerged` skips it), so the next card is cut
  from what it left. Not held: a daemon stopped between that move and
  the merge has the stage look at its column as it comes up, which may
  take the next card before the merge is made again; and a stage whose
  `pass` is not `done` is looked past as the card moves.
- **A pass may name the commit that was looked at** (`seen`, card 1827).
  `board.item.moved` says it, `came` of `std/reviewing` 23 hands it to
  `std/pass-by-hand` 7, and that hands it to `place.merge`. In the
  repository's own turn, right before it merges, `places::exact` reads
  where the branch is. Only that commit goes in, or one that is it with
  the project's branch merged into it (`only_brought_up`).
- Anything else is `came: "later"`: nothing is merged, and the card goes
  back to the column it was passed from, uncounted, with the commits that
  came after (`looks_again`). One moved on meanwhile stays where it is.
- What `hands` names may take no `seen`: a project's own blueprint, or a
  version from before. The call is refused then, never made without it,
  and the stage puts the card back with why (`not_passed`).
- Not held: a stage whose row does not merge on a person's pass
  (`by_hand: leave`) hands the commit on to nobody. Nor does a review by
  agents name the commit they looked at.
- A card left for a person having been sent back as often as allowed says
  what it was last sent back with (`words` of `card.left`, the card's
  `sent`), and may be given more rounds alone by a move (`board.md`,
  *Sending a card back*; `sentback.rs`).
- A card left for a person having been sent back as often as allowed is
  kept with the limit it was left under (`most`); a row whose `rounds`
  changes drops those entries (`on_update` of `std/reviewing`), and its
  look at the column has each looked at, or left, by the new limit.
- A card that waits for a person because nobody, or too few, could review
  it is kept with what that was judged under (`under` of `review.owed`:
  how many there are, how many look, how many must approve). Due again with
  somebody in the role and those counts changed, it is asked about anew. A
  card left for a person for another reason stays theirs.

## Blocks a stage calls to decide

- What a stage decides is a block: what a turn for a card means
  (`agents::work::turn`, `work.turn`) and what an ended round means
  (`ended`, `work.ended`). A block gets a row's words as plain arguments,
  never a record; answers a word (`came`) and what goes with it; refuses
  nonsense with a sentence; and has a case table reaching every word it can
  answer (`crates/deciding/tests/suite/work.rs` fails for an unreached
  word).
- What an agent's answer means is `deciding::turn::came` (`turn.came`,
  called by `work.worked`), by the words a turn may end with and what each
  maps to (`ends`: `done=on ask=asks` for work, `propose=on ask=asks
  leave=left` for a plan), so a new word is a setting, never an
  expression. Votes are counted by the words for and against
  (`review.tally`'s `yes` and `no`, `tally.rs`).
- A council is a setting of the one turn (`seats`, `needed`, `yes`, `no`
  of `std/turn`, passed to `agent.task`; one agent when `seats` is 0), so a
  `segments` row can lay one into any stage. What the seats come to
  (`passed`, `failed`, `undecided`) is mapped by the row's `ends`
  (`Ends::council`: `passed=on failed=back`, and `undecided=left` unless
  said). A card a council fails goes back to whoever worked it with what
  those against said. The words a `segments` row hands a segment (`role`,
  `picks`, `seats`, `needed`, `ends`, `yes`, `no`) need no more than
  writing the row; only what reaches a command or secret (`command`,
  `with`) needs `shell` (`tidied.rs`, `seated.rs`).
- What a card due a review is owed is `agents::reviews::owed`
  (`review.owed`). What a verdict means (merge first, card on or back and
  with what words, sentences for a blocked merge or an undecided card,
  what is told where the stage reports) is `agents::reviews::verdict`
  (`review.verdict`), called by `std/merge` with its merge result. What
  becomes of a card for each way a stage hears of it is one answer,
  `agents::decided` (`review.decided`): do more first (`after`: the list,
  or the merge alone), or the word to act on. No block is handed what a
  stage `does`. Something new a stage decides is a case in a block's
  table before it is a line of the text.
- **A card left for a person is emitted as `card.left`**, by the stage,
  once per time and with `why` (`rounds` where it was sent back as often
  as allowed): by a reviewing stage (`said`, `gone`), a planning one
  (`gone`), a proposal (`leaves`), and for a round by the run that asked
  for it (`left` of `go`, from `work.ended`'s `left` and `leaves`), never
  by the round. Something new that leaves a card for a person emits it
  where it says so in the channel, or `std/told` and whatever counts
  outcomes never hear of it.

## Segments

- What more is done with a card in a column, beside what its stage usually
  does, is a row of the project's third table, `segments`, naming a small
  blueprint (a *segment*: `std/run`, or the project's own). It is handed
  the card and what it declares of its row and stage, and ends in a word
  (`came`: `on`, `back`, `again`, `asks`, `left`). The contract is in
  `docs/fleet.md` (*Writing a segment*).
- It runs as whoever applied the fleet, so what its row hands it is
  checked against the row's writer at the write: `command` and `with` need
  `shell`, `with` also `secrets:use`, and `with` says only what is more
  than the row's own cells.
- What a segment's `command` (and a stage's `after` and `gates`) runs is
  walled whoever applied the fleet, its owner too: it runs code the card's
  work wrote. What the wall shows besides the card's worktree (the
  toolchains found, folders to read and change) is the project's
  `command-wall` setting (`docs/working/security.md`, *Commands run for
  somebody*).
- Rows are changes to the usual list, not the list: a usual thing is at
  10, a row at 5 comes before it. A stage with no row, and a card no row is
  for, do the usual. What a card is owed says, in one call, which thing is
  begun and whether anything comes first (`lists` of `review.owed` and
  `work.owed`, i.e. `agents::begun::first`, with cases); the list is gone
  through before a review or plan only then. Where nobody of the fleet
  reviews (`review.owed` says `person`), it is gone through all the same,
  and the card waits for a person only once the list comes to the review
  (`std/reviewing` 22). Version 21 skipped it there and said nothing, so
  no comparison was raced: it never ran the list for those cards.
- What comes next, what a segment is handed, what a command's exit means,
  and what is wrong with a list are blocks that know no card or stage
  (`agents::segments`: `segments.next`, `fitted`, `segments.ran`,
  `segments.wrong`), each with cases. What a segment is told of the card's
  arrival is what the pass said, filled in with the card's labels and
  column where missing (`segments::coming`).
- **Where cards are reviewed**, the list is gone through in the stage's
  own run, in the card's turn (`going.rs`: what `std/segments` did): each
  thing is called by the name the block returned, until there is a review
  to begin, which it hands back for the stage to begin and hear from
  (`begins`, with reviewers and quorum where a row names its own review:
  `segments::council`), or until the list ends, which the stage emits to
  itself (`review.came`) so the card goes on, back or is left in the one
  place that does that (`decided`). What came before a review is still
  emitted of the card (`stage.came`, once per pass).
- After a review passes, what was laid after it is gone through from where
  it was, which the stage kept with the review (`reviewing`: `row`,
  `order`, and `usual`, whether only the usual came after); where only the
  usual did, the merge is called directly (`std/merge`). The runner's
  suite checks what this rests on (`chained.rs`).
- **Nothing of a pass is read from `params` after the call**: a handler
  that takes turns by a key keeps going while its instance gets new
  params, and each later step reads the new ones. So the pass is handed
  the rows as they are, and each thing's name, input and retry count are
  the block's answer inside it. A row added mid-pass applies to the next
  arrival; what runs after a passed review is what was laid after it when
  that review began. A card moved mid-pass has left it: the pass looks at
  the card again as it ends (`last`, with its column and move count) and
  answers `nothing`.
- The name a row gives is called by that name (`call`): a project's own
  only as somebody who may load it loaded it; one that cannot be run
  leaves the card for a person with a sentence.
- **A segment that runs something keeps nothing** (`std/run`, `std/tests`,
  `durable: false`), so after a stop its command is simply run again. It
  gets its card in its environment (`CARD`, `CARD_TITLE`, `CARD_LABELS`;
  `segments.next` adds labels and `fitted` joins a list with commas for a
  text param) and runs where its row's `in` says (`segments.where`,
  `run_in`): the card's worktree or the project's own folder. A card
  meant to be worked in its own place that has none (`place.changed` says
  `there`) is left; its command never runs in the project folder instead.
- **The gate that ships is JavaScript** (`behaviours/std/tests.js`): what
  it decides of a run is that file and its settings, never Rust. It tells
  a run the machine ended (an exit code of its `machine` setting, 137 by
  default, or none at all) from a failing test: that one ends `again`,
  counted by the row's `rounds` apart from a card sent back, and is kept
  as `cut`. A run past `stop_after` is the `shell` action's to stop, as
  a limit on a process; that it was stopped is said in its output
  (`stopped`), never read from the error's words. When the system reports
  a memory kill, the step's `memory` gives the reason, limit and peak
  where available. The gate keeps it on the card outside the output tail
  and includes it in the run's record. The fleet lays the row
  in from its settings `tests` and `gate` (`tables::first_gate`, `gated`)
  where `segments` is empty.
- Where its row names a table (`record_to`, a cell needing `shell` like
  `command`), each ended run is kept there as a row (`record.add` with
  `declaring`, which creates a project table the first time, fills only
  fields the table has, and never writes a table that says `takes`,
  `reads` or `steers`, or is a model's); the row is a block
  (`segments.recorded`) and the commit `place.head`. A run cut by a stop is
  not kept; one redone after a stop is another run. Keeping it never
  changes what the card comes to (`allow_failure`).
- Where its row gives a time (`warn_after`, refused by `fitted` where
  invalid: `segments::TIMES`), the command step is watched (`after:`
  computed as the step begins; an empty time is never timed,
  `runner::hooks::timed`) and past it the card is emitted as
  `card.slow`, which `std/told` tells to whoever `tells` names for `slow`.
  Nothing is stopped. It is told once per arrival whichever run says it
  (`once` of `inbox.tell`, from `tells.whom`, kept as the inbox line's
  `said_by`) (`slowed.rs`, the simulation's `slowing.rs`). Something new a
  fleet tells of a segment's progress is an event the segment emits and a
  word of `tells.whom`, told once by `once`.
- **Where cards are planned**, or handed to a blueprint the row names, the
  usual is that one thing (at 10), begun by the stage: rows before it are
  gone through first (`listed` in `begun`), rows after it once what was
  begun says what it came to and leaves handing on to its stage
  (`stage.came` with `hands`, heard `scope: own` by `after`, which goes
  through the rest and moves the card). `std/proposal` does that where
  something is laid after it (`hands: false`); a project's own blueprint
  does it by emitting the event and moving nothing. Nothing is sent back
  from such a column (`work.came` maps `back` to left).
- The card is then handed on by something that keeps nothing and looks
  first (`std/onward`, called by `after`, which keeps how the row said the
  card arrived): a kept step's move can be repeated after a stop, which is
  harmless only where nothing takes the card up at once. The behaviour
  looks as its run goes and hands the move how often the card had been
  moved then (`had` of `board.move`), so a move taken up again moves a
  card already moved nowhere. Something new
  that hands a card to a column another stage has looks first, as a round
  does (`work.held`).
- Something new a stage does with a card is a segment and a row before it
  is a handler of a stage's text; something new a segment may be told is
  a param it declares.
