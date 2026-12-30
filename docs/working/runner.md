# The runner

This file covers the runner (the `runner` crate, `conductor` until card 859's C9, and the crates it stands
on: `runs`, `comparisons`): how an instance is given what it runs, how its
handlers hear events, what the runner records and emits of its own steps
and runs, where words are found, and how comparisons plug in. Read it
before changing anything in `crates/runner` or `crates/runs`, or before
writing a behaviour whose handlers must behave in a particular order.

**What an instance runs is a behaviour's definition.** Since the
language was removed the runner runs no blueprint text: an instance keeps a source that names a
behaviour and its version (`behaviour:std/review@12`), and is given the
definition `runs::asked::shape_of` makes of what the behaviour says
of itself (`runs::model`, which keeps the shape texts had: flows, steps,
handlers, hooks). Where this file says *text*, read the definition an
instance is given. A source that names no behaviour is refused
(`reach::retired`); what a factory from before left running on a text is
carried to its behaviour, or ended, as a conductor starts
(`crates/runner/src/upgraded.rs`, *As built: the language removed* in
`behaviours.md`). Holes (`${params.x}`, `${event.data.card}`,
`${state.n + 1}`) and conditions (a `wait`'s `where`, a decision's or a
handler's `when`) are filled by `runs::holes` in the expression language
a text's holes were written in (`runs::expr`: paths, words, arithmetic,
comparisons, `a ? b : c`, `??`, lists and pure functions). What a
behaviour decides is handed on as decided unless it says `holes`; what
is done around a step, as a run ends or an instance stops, and what a
rule that watches a step does, is filled where it is done (`behaviours.md`
section 1). The overall model (instances,
runs, generations, the three ways a text is taken) is in
`docs/architecture.md`, *Instances and runs*; it is not repeated here. What
happens when the daemon stops in the middle of any of this is in
[restarts.md](restarts.md).

## Applying and giving an instance a definition

- `Engine::apply` is someone asking: it checks everything the text reaches
  and refuses what is wrong. A step of a running instance goes through
  `apply_from` with the calling step and its kind (`Asker::Spawn`,
  `Asker::Call`), and goes on with the last text that checked
  (`crates/runner/src/reach.rs`). Code that
  starts a behaviour for a person uses `apply`; nothing but a step uses
  `apply_from`.
- A version a step names (`recipe@soup-1`) is found by whose text the step
  is of: what ships finds every version, and a text somebody loaded only
  what its own project finds (`Engine::may_name`; [security.md](security.md),
  *Where a person or an agent names a version*, and what follows it). An
  action that uses `apply` for a step asks `Engine::may_begin_for` first,
  which asks a name with no version too where it is begun in another project.
- How an instance comes to a text is one rule, held by `Engine::reapply`
  (`update.rs`) for every kind of asker (`Asker`): its steps run again, it
  takes the text where it is (`current.rs`), or it is carried over
  (`carry.rs`). The look below a parent runs steps only of a child whose
  text ships and is behind what the tree above it is held to (a take
  moved it), once that child's steps have settled; a `call` always
  asks for them. Code that gives an instance a text goes through `reapply`;
  nothing else decides.
- A settled instance applied by another bearer goes through the same
  checks and update as a change of settings. This includes children the
  new run starts or calls again and attachments it applies. Looking below
  an instance alone never hands over a child with unchanged settings.
  A holder whose projects changed since is the same bearer, so asking again
  for what is there runs nothing again.
- What is applied over an instance is the text as read while the instance's
  turn is held. An asker reads first (`Engine::read` for a step or a person,
  `Engine::there` for the look below and for following) and takes the turn
  afterwards (`Live::apply_lock`, via `Engine::turn_of`, a `Turn`), and
  someone else may have had the turn in between. So the asker notes a mark
  before its first read (`update::mark`), and once it has the turn checks
  `Turn::given_since`; if the instance was given anything since (came into
  hand, a text or params put in force, a carry asked for) it reads again and
  works out the definition, params and reach again. `reapply` is handed the turn and takes none.
- Something new that reads anything for an instance and then applies it
  takes the mark before its first read and calls `given_since` once it has
  the turn. Something new that gives an instance something to run, other
  than through `Live::redefine`, calls `Live::given`.
- The look below a parent (`Asker::Below`) uses the params the child has
  when its turn comes. `Engine::apply_again` (an instance applied again as
  it is) reads the params before the turn too, noting the mark first and
  handing it on (`apply_read`).
- A turn is let go of before a stop is waited for (`Engine::met`): a stop
  takes no turn.
- The definition an instance would go back to carries the state to go back
  to (`Definition.state`), whether its steps run again or it is carried
  over. `was` in `on_update` is read from it, so it is set before the run
  starts and survives a restart.
- Whether an instance is behind its text is worked out from two texts when
  it is shown (`Engine::shown`); a route that hands out an `ProcessInfo` as
  stored says nothing of it.
- A child's key is exactly what its step says with `as:`
  (`crates/runner/src/child.rs`); `#<position>` is only for a `for_each`
  step without `as:`.
- An apply refuses what it can see is wrong. A test that wants a called
  blueprint to be wrong when called puts it in the library after the caller
  is applied, or names it through a `${ }`.
- `Engine::compile` is for a text that was kept and does not check it
  against what its handlers hear; `compile_new` is for a text an instance is
  about to be given. Making the first strict would fail every running
  instance whose event changed.

## Taking a text: handlers and writes

- An instance's handlers are started in one place (`trigger::listen`),
  which reads the text in force while holding `Live::listening`. Anything
  that gives an instance another text in place calls `trigger::rearm` after
  `Live::redefine`, never `arm`; anything that ends a generation resets
  `listening`.
- `instance.updated` marks the point where a text is taken: every event
  emitted after it belongs to the new text, and no handler of the old text
  takes it. So whatever writes a text as taken first tells the handlers to
  take no more (`trigger::retire`; a generation ended; a carry, which waits
  for them to end). For a text taken in place, the starting place of each
  handler the new text brings is taken before the write and written with it
  (`take_in_place`: `trigger::begins`, `Store::take_text`, then `rearm`
  handed that place).
- A save of a followed file is answered when the file is written, not when
  the text is taken; whoever waits for the text waits for
  `instance.updated` with its `revision`.
- Taking a text in place is all or nothing (`crates/runs/src/whole.rs`,
  `Whole`): retiring handlers, the write, `Live::redefine` and `rearm` are
  one piece of work. If the asker goes away (a closed request, a step's call
  cut short) once it has begun, the work goes on as a task of the conductor
  (`Engine::spawn`), still holding the instance's turn (`Live::apply_lock`
  is held apart from the instance so that it can move with the work). While
  the asker is there it is the asker's work, not a task. Writing a run of an
  instance's steps and beginning its task is a `Whole` too
  (`Engine::start_main`, in `unbegun.rs`). Something new made of several
  steps that only make sense together, done for someone who may go away, is
  a `Whole`.
- A handler has a place in the journal only while its instance's text has
  it: a text that drops a handler takes its place away, and
  `trigger::prepare` gives a new one its place, either now or just before
  the event that brought the text (`during`); for a text taken in place, as
  of before the write that takes it.

## How handlers behave

- A handler listens only from when its instance is active. Work whose
  consequences the instance must hear is started in a handler, not in its
  steps: a stage takes up the cards already in its column from `first`, on
  its own `instance.active`. Anything its first run reads as it stands
  (what exists, what it owes) is read again there: what changed between
  that reading and the instance becoming active was heard by nothing
  (`std/conductor` 3 gave a project made as it first ran no conductor
  until the next start; 4 reads again on `listening`). An attachment
  is begun before its target's steps, but listens only once its own
  first run is over: `std/log-feed` 4 lists, on `listening`, the
  services its target runs already (`service.list`) and follows each,
  where 3 followed only those it heard start.
- What is sent to an instance before it is listening is not heard, and what
  an instance remembers is gone when another takes its place. So state that
  says a question was asked lives on the row it is about (`std/cards` writes
  what a card waits for on the card: `studio::cards::waiting_for`,
  `waits_on_others`, `board.held`), and whatever answers such a question
  also looks for itself when it starts (`first` in `std/cards`).
- Two handlers of one instance run side by side. Ordering across two topics
  cannot rest on state one of them sets: read the row in the handler that
  needs it, and where two handlers write the same field of one record, give
  both `turn:` by that record. A blueprint that says `one_at_a_time: true`
  has its handlers take turns (`Handler::turn`): one that waits then holds
  up the rest, and one that waits for another of its own handlers waits for
  ever.
- Handlers of one instance that take turns with each other (both by a key
  of `turn:`, or both without one under `one_at_a_time`) take what they
  hear of one journal in the order it was said, and one event in the order
  they are written in the text. Each handler is its own task, so before
  one takes its turn for an event (writes its run, or waits for the whole
  turn) it waits until each other that takes turns with it has done with
  everything of that journal it was handed before the event, and each
  written before it with the event too: put it in its turn by the key, run
  it, or passed it over (`trigger/before.rs`, `runs::written`). What a
  handler still owes is said by its inbox (`delivery::Owes`): what it holds
  or has in its tray, and what of the journal it has still to read; and
  what hands out the journal's events says how far it has got, so a
  handler nothing was for owes nothing without being woken. The handlers
  started for one text share one `Written`, and one that hears a journal
  and has not begun to listen to it owes everything there. A keyed handler
  waits for every keyed one, whatever key its events come to: the key of
  what another still has to take is not known, and one that takes turns by
  a key comes back as soon as its run is written. So the run of what was
  said later is written after, its id is later, and `Again` gives it its
  turn after across a restart; stopped between the two, the later one's
  place has not moved and it hears its event again, after the earlier one
  has begun to listen. A handler that hears two journals and waits with an
  event of one gives it back when the other has something new for it, or
  holds an event whose turn has come (`Inboxes::elsewhere`, `fronts`,
  `put_back`), and takes it again after: one that waited for it there may
  be what it waits for. What it gave back is not new: counted as new, two
  events given back by turns were taken by turns with no wait between,
  and held a runtime's one thread for as long as the handler they waited
  for could not run on it (card 1250). A shipped blueprint rests
  on the order of two events: `std/cards` puts on a card what it waits for
  when its pool says it waits (`waits`, `pool.waiting`) and takes it off
  when its turn comes (`taken`, `card.taken`), each by the card; taken the
  other way round, after a restart that found both unread, a card being
  worked said it waited.
- Three things are in no order, by design:
  - Events of two journals. Their numbers are not of one count, and a
    handler that hears everywhere would otherwise wait on every project.
  - A handler that waits for quiet (`debounce`) is waited for by nobody,
    and gives back nothing. Which event it will take is not known until
    the burst is over; waiting for it would hold every other handler for
    the window, and for ever under a steady stream. It still takes its
    turn when the quiet comes. No shipped blueprint has one.
  - Under `one_at_a_time`, a handler with `turn:` and one without do not
    take turns with each other at all (`Handler::lasting`): a keyed run is
    not held to the instance's turn so that one that waits (a stage's
    `go`, for a round) holds up nothing else, and the two run side by
    side. An order of their beginnings would promise nothing of what
    either reads. Where both hear one event in a shipped blueprint
    (`std/working`: `back` with `arrived` and `unmerged`), each reads the
    card's row as it is and asks for a turn that a second asking only
    repeats, so none depends on which is first.
- A handler that says `turn:` is not held to `one_at_a_time`, is not waited
  for when its instance takes another text, and is ended only by its
  instance being stopped (`Handler::lasting`). What it reads and then writes
  must be the row's, not the instance's state, except for a `set` that adds
  or removes one thing. Its run is written when it is given its place and
  begun when its turn comes, so a `running` run with no step may not have
  begun.
- A list a text keeps of what it has in hand is changed one entry at a time
  with `keep` and `drop` (`runner::intrinsic`), never by `set` of a whole
  list, because handlers run side by side and a whole list set from one
  handler's read removes what another just kept. Each is written with the
  record that its step has acted. Entries are matched `by` a named field; an
  entry that is not a mapping is compared whole.
- A handler whose runs take the instance's turn (`one_at_a_time`, no
  `turn:` of its own) is judged when its turn comes, never as the event
  comes: its `when`, and whether its behaviour would end a run at once
  having decided nothing (`Engine::passes_by`), are asked once the run
  before it has let the turn go (`Handler::wants` leaves it to
  `Handler::begin`). Judged as the event came, it passed by what the run
  ahead was about to change (`std/merge_train`'s keeper saw a card
  still riding). Played by `plays::turns`. Any other handler is
  judged as the event comes. A handler that only removes something from
  a list says in its guard that the list is not empty: a run that finds
  nothing to do still costs a run.
- A handler does not hear what its own runs emit. A text whose handler
  emits its own topic gets an `own-event` warning, which a shipped text may
  not have.
- When a text is checked, what a handler reads of an event is checked
  against what the visible emits of that topic carry; a field no emit
  carries is refused by name. To hand a whole event to a block, pass
  `${event.data}`.
- A template that is a single hole keeps the kind of its value, quoted or
  not (`asking: "${event.seq}"` passes a number). An action argument of the
  wrong kind is refused, so an argument that takes such a value says `Any`.
- What is done as a text is taken (`on_update`) cannot call a block: each
  entry is one action and reads only what earlier entries set. Record the
  before and after there, and work out what it means once the handlers
  listen again (as `stage.taken` and `column.changed` do).
- Work done as an instance comes up is done in the run that heard it come
  up (a stage's `first`, `staffed` and `listening` look at its column
  themselves),
  not by emitting an event for another handler of the same instance, which
  would queue behind everything else it is doing.
- A handler's place moves for what was addressed to it (and, at rest, every
  few hundred events on its topic: `delivery::SAVE_EVERY`). A handler that
  replaces one of the same name goes on from where that one got to, with
  `for:` worked out from what its instance is handed now, so it can be
  handed events from before its `for:` changed. Nothing a handler addressed
  by a param does may rest on the event being new: it checks what is true
  now before it acts (a stage asks `work.due`, `review.owed`, `work.owed`;
  what it has begun for each card is its own `had` list). Not built: giving a
  handler whose `for:` changed a fresh place, written with the text
  (`Taken::places`); `crates/api/tests/suite/comings.rs` says when it is.
- A handler may be paused by its instance's settings (`hears[].paused`, a
  condition such as `params.paused`, asked as it begins to listen:
  `trigger/paused.rs`). Paused, it takes nothing, owes nothing to whoever
  waits for its hearers or takes turns with it, and its place stays.
  Applied again with the condition not holding, the handler of its name
  goes on from that place, handed what was said meanwhile in order. Stopping
  an instance and starting another of its name instead begins from then.
- An apply that asks for what an instance is now, while it waits to be
  carried over to something else, carries it back: the later asking stands
  (`carry::carried_elsewhere`). Before, it was taken for an asking for
  nothing, and the earlier carry landed after it.
- **Whoever wrote something may wait for its hearers** (`Engine::handled`,
  `delivery::Delivery::done_with`): each handler's waiter says, as it
  comes back for more (`Inbox::rest`), the last event it has done with
  (its run ended; begun, where it takes turns by a key; or passed over),
  starting from its place. A wait is for the handlers on the index that
  the event is for, in every conductor, looked at again when one stops
  listening, so one that takes its place is waited for too. And for the
  handlers coming to the index (`delivery::Expected`): each is said to be
  coming from where its places are fixed, before its instance is said to
  be active, or from where it is started after a restart, until it is on
  the index of each journal it hears or has ended, and an event of its
  topic waits for it (whatever its `for:` comes to, which is not worked out
  until then). Before, a write in that moment was answered at once: a
  pipeline set on a project whose keeper had just begun was answered with
  nothing yet there to fill it (card 1135;
  `behaved::what_is_said_while_a_handler_takes_up_its_run_after_a_restart_is_waited_for_until_it_has_done_with_it`
  makes the order). Nothing is kept; a wait ends with the daemon, and none
  begins while it holds new work. Only the API's record routes wait, for tables that steer
  (`fleet.md`); a step never does, since its own handler may be the one
  that hears it.
- A handler's run that fails does not fail its instance and does not run
  the blueprint's `on_fail`, which belongs to its steps. It emits
  `run.failed`; dealing with it is another handler's job.
- A `spawn` carries on without waiting for the child's steps. A step that
  needs what the child's steps did `call`s it.
- A `call` runs the child's steps again, which cancels whatever the child
  was doing. Something long-lived that must finish what it has in hand when
  changed says `on_update` and is `spawn`ed, so it is carried over in place.
  A `call` cut short (run cancelled, time out) stops only the child it made
  (`child::start` keeps which, only where `Applied::created`; a call taken up
  after a restart uses `had`): a child that existed before is left running
  with nobody waiting. So what a handler calls into being should own nothing
  that must outlive the handler's run, and a timeout on a call of something
  long-lived does not bound its steps. Checked by
  `crates/api/tests/suite/reapplied.rs`.

## Who hears what

- A handler and a `wait` hear what the principal that applied them may read
  (`Engine::hears`), plus what their own instance's tree emits. A test with a
  narrow key that waits on another area's event gives that key that area's
  read scope.
- With no `scope`, a handler or `wait` hears its own project's events and
  the factory's own (no project's); `scope: fleet` hears every project
  (`crates/runner/src/whose.rs`, `trigger::in_scope`). An instance
  applied for no project hears only events that are nobody's. `for:`
  narrows, never widens.
- `scope: tree`, on a handler or a `wait`, hears only what an instance of
  its own tree said: whatever was started under the same root, itself and
  the root among them (`Engine::same_tree`, `whose.rs`). The root is found
  by the chain of parents, in hand or from the rows, so what an instance
  said as it ended is still its tree's. What is said from outside names no
  instance and is never of a tree; neither is a step of something applied
  apart. It narrows the usual scope and never widens it, and a loaded meta
  that says it beside `outside: true` is refused. Played by `plays::tree`.
- A topic is no identity. `emit:<topic>` says who may say a topic, not
  that whoever says it is the part of a fleet that is meant to: a handler
  or wait that acts on another part's word says `scope: tree`, or names the
  instance it started (`event.source.instance`, which no sender writes).
  Decision 0052 says why, and what it does not reach.
- What ships says the topics its meta's `says` names by its own word,
  whoever applied it (`declared.rs`, decision 0060): of its own project,
  where another that ships and names it in `starts` started it, with that
  one's settings. `Behaviours::ships` is asked of what is found, never of the
  name.
  - What started it is the project's own of its name: started by nothing, its
    key the name of what it runs (`Engine::projects_own`). A part of a second
    one beside that is silent, so that nothing is said twice.
  - Settings somebody changed where it runs, or a comparison did, mark it
    `_by_hand` (a label), until what started it starts it again.
  - Whose the things are that an event names is the studio's to answer
    (`Engine::set_whose_named`). With nobody to answer, nothing is said so.
  - A refusal is worded in one place (`behaviour::topics::unsaid`), so that a
    blueprint can tell it from any other failing. A second one's has words of
    its own (`beside`), and is not taken for it.
- Whose an event is, is one function, `Engine::whose`: the project its data
  names, else that of the emitting instance, else nobody's. Nothing else
  works it out, and nothing reads a project out of an id. A workspace's
  events and messages in a workspace's channel are nobody's;
  `project.placed` and `channel.placed` move a channel between projects. So
  an event of something that belongs to a project and names no instance
  carries `project` (an agent's turn via `Agents::of_slot`; a channel's
  events). A test build checks this for slots and channels
  (`crates/api/src/whose.rs`), and `crates/api/tests/suite/whose.rs` plays
  whole journeys with a short list of factory-owned families.
- An apply warns of a handler or `wait` that will hear nothing (`unheard`,
  `whose::unheard`) and goes ahead. Nothing shipped may warn; a package's
  case fails if one does. A shipped handler meant to hear nothing when
  applied for no project says `scope: fleet` and is narrowed by `for:`.
- A text applied by an earlier version goes on hearing every project's
  events until applied again: `instances.heard` says how a row hears, and is
  kept with the definition it would go back to. Anything that writes an
  instance row or a `Definition` passes the mark on unchanged; only a text
  taken by this version sets it. Never set it in a migration.
- `instance.finished` says `supervisor` where something looks after the
  instance: the instance that does, from what is in hand, else from the
  row (`instances.supervisor`, written as an instance is applied at the
  top by what the factory installs, `Engine::set_supervisors`, or by
  `Engine::supervise`). Where nothing does, the field is absent, never
  null. What a supervisor does is no part of the runner: it hears this,
  and reads the rest from the row (`crates/runner/src/supervised.rs`),
  so that what failed while nothing listened is found all the same.
- A handler hears from several journals (`Engine::hears_from`: its
  project's and the factory's, or every one for `scope: fleet` and for a
  text from an earlier version), through one inbox per journal
  (`delivery::Inboxes`), each fed by that journal's own task
  (`Deliveries::of`). Whatever a handler does with the event in hand uses
  the journal it came from (`Inboxes::last`): its place moves there
  (`Handler::start` is handed the journal), its chain is that journal's
  (`chain_of`). Never take `engine.journal()` for it. A handler given its
  first places gets one per journal (`trigger::places`); a journal with no
  place is read from its beginning, and that is the only time a place is
  zero. Checked by `several.rs`.
- A handler checks for journals made since it was last told each time it
  comes back to wait (`Inboxes::known`), not only while waiting, since it is
  at `Inboxes::next` only between runs. Something new that reads from every
  journal does the same.
- A handler's place is a place in one journal, stored with that journal's
  name (`runs::places`, `Journal::name`: `journal::FACTORY`, or
  `journal::of_project`). A number of one journal is never compared with a
  number of another, and moving a place in one touches no other
  (`crates/runs/tests/suite/places.rs`). A journal is named for whose events
  it keeps, not where its file is. Something new that keeps where it got to
  among events keeps the journal's name with the number (a `wait` and a
  comparison's count use `journal::Places`). Still a bare number in the
  run's journal: where a step, an element or a hook began.
- No order between two journals' events may be relied on, by a handler, a
  test or a blueprint.

## Events and numbers

- An event's number is unique in the factory and grows within a project;
  nothing more (`docs/architecture.md`, *A journal for each project*). There
  are gaps, and two projects' numbers say nothing of their order. Nothing
  adds to a number, waits for the next one, or orders two projects' events
  by it.
- Where someone outside has read to is an opaque place, handed out and taken
  back unread (`crates/journal/src/cursor.rs`: `cursor`, a frame's `id`,
  `since`, `after`). A new answer that says where the journal has got to
  hands out a place beside any number; the client and the CLI keep the place
  (`Stream.at` in the classic client's `src/events.ts`).
- An id is a name: nothing takes one apart except a record id
  (`Collection::owns`). The data folder layout is private to the program.
- What a program emits for itself is a printed line starting `::measure` or
  `::event` (`hosting::said`); a blueprint uses a `measure` or `emit` step.
  Neither may use a system name (`behaviour::labels::measurement`,
  `RESERVED_TOPICS`). A new family of system measurements is added to
  `MEASURED`.
- `finished` is emitted after any ending, with `status`; it is not the
  opposite of `failed`. A failing step, run or instance emits `failed` then
  `finished`, and `on_finish` runs after `on_success` or `on_fail`. Read
  `status`, never take `*.finished` to mean success. A step that never began
  emits only `step.skipped` or `step.cancelled`. A run is `cancelled` only if
  something of it was cut short (`run_flow`); one whose steps had all ended
  when its instance stopped went well. A cancelled run is not counted as
  failed (`metrics run` counts `run.failed`; agent
  turns called off are not failed, `leaving.rs` in the agents' suite).
  Something measured that can be stopped from outside uses `ok` to mean "did
  not fail".
- A failure is shown to people once, by its reason. The whole error names
  every step it came through (`kernel::why`); `reason` on `run.failed`,
  `instance.failed` and a step is the innermost alone. `instance.failed`
  says which instance's `call` waits on it (`called_by`) and whether that
  step lets it fail (`let_be`). A handler that reports failures under it
  (`trouble`, `let_be`, `slipped` in `std/fleet`) skips what a step will fail
  with. Whether a step called for an instance is checked before its run
  reads as finished (`run.rs`).
- A registry checks handlers against events only after `emits_no_more`,
  which only the node calls. The conductor's tests emit made-up events under
  the program's own families on purpose. A test rig that starts a node asks
  it what it emitted (`held`) when it is put away.

## What the runner emits of its own work

- The runner's own topics (`runner::owed::OWN`: `step.started`,
  `step.finished`, `step.failed`, `step.retrying`, `step.skipped`,
  `step.cancelled`, `step.waiting`, `run.started`, `run.resumed`,
  `run.failed`, `run.finished`) are stored only while some text in force
  could be owed them (a handler, a `wait`, or a topic with a hole), worked
  out from the texts and never from who is listening now; while a conductor
  takes things up at a start all of it is stored. Otherwise the event is
  passed on (`runs::Say::kept`, made by `Engine::own_say`): emitted and
  numbered in the same write, delivered to followers once it is committed,
  but not stored (`journal::Writing::pass_on`; `Journal::pass_on`).
  No text of the fleet that ships is owed any but `run.failed`, so a card
  keeps none of them: the card's budget test reads the journals and fails
  where one is kept (`stored_own` in the API suite's `costed.rs`). A
  count of what was *said* (the rig's `said`, `cargo xtask rate`'s events
  a card, which are numbered) has them in it: three in four of what a
  card says.
- So nothing reads these back from the journal. What a restart needs is on
  the row, written in the same write: where and when a step's try began
  (`steps.began`, `began_at`, `Say::begins_step`, read by
  `Store::step_began`) and that a run began (`runs.begun`,
  `Engine::begin_run`, read by `run::said_started`). Something new a restart
  must know of a step or run goes on its row; a new topic of the runner's
  own is a line of `OWN` emitted through `own_say`.
- A test reads emitted events, stored or passed on, through the order its
  rig records (`Order::read_every`, `follow_every`, `follow_from`,
  `read_after`; every rig's `events`, `event`, `follow`, `said`). Such a
  follower hands over passed-on events its journal streams missed without
  moving any of its places. A follower catching up from the log goes by what
  it read there (`Follow`). A journal that passed a number on records that
  it has holes (`numbered::HOLES`), so pruning counts from its rows.
- A follower that falls behind live events goes back to the log, where
  passed-on events are not. Whatever acts on one of these topics as it is
  emitted calls `next_or_behind`, which returns nothing when it fell behind,
  and then reads what it needs another way (`Studio::watch_runs_from`,
  checked by the API suite's `rescanned.rs`).
- The client's stream: `/api/events` resumed from a place after which
  something was passed on (`Last-Event-ID`, a `cursor`), or falling behind,
  first sends a `behind` frame with `runner::PASSED_ON`, which is no
  event and moves no place (`Journal::passed_after` decides). Opened from
  now it sends a frame with an `id` alone. In the client a subscription
  says how it reads again (`again`, last argument of `useEvents` and
  `stream.on`; `followsAny` in the classic client's `src/events.ts`). Anything that follows
  `run.*` or `step.*` must pass `again`: `events.test.ts` reads the source
  for it, and the classic client's `scripts/reconnected.mjs` plays a cut stream.

## Step and run records

- A `shell` step keeps up to `output_bytes` bytes per output file, 16 MiB
  each by default. Its wrapper drops the oldest lines even while the daemon
  is away. The step sets `incomplete` and logs how many bytes each file lost.

- The decisions of one answer are begun side by side, each a task of its
  own, so the order they are written in is no order they start in.
- The waits of an answer come first (`crates/runner/src/listens.rs`, card
  1567). Each has its row, and no step of the answer acts before they all
  do, a wait that says something included. So what a step brings about is
  heard by the wait beside it, whichever was decided first (card 1487).
- A wait's row is written with `placed`, where in the journals it listens
  from, and `from`, when it began (`intrinsic::begins`). Both are in the
  write that says `step.started`, before its `on_start`. Taken up, it hears
  from `placed` and counts its `timeout` or `for` from `from`.
- A wait with a `say` writes its row once more, as `cursor`, before it says
  it. That write is tried again where it is refused, and refused for good
  the wait fails having asked nothing.
- A wait over a list (`each`) keeps no place of its own and is placed anew
  at a start: nothing that ships decides one.
- A wait whose `where` cannot be tested of an event it heard fails (`holds`
  in `crates/runner/src/waited.rs`, card 1855). Its error names the event's
  topic and number, and holds no word of the event nor of the `where`. A
  `where` that does not read fails before anything is heard, and is quoted.
- A wait that names an operation (`replies_to`, beside its `event`) is handed
  only an event whose data says `replies_to: <that id>` (`crates/runner/src/waited.rs`).
  The topic says who may answer; the id says which call is answered.
- The id is the runner's, random: `operation.begin` gives one as a step's
  output, and a wait with `replies_to: own` makes one as it first begins.
  That one is kept in the wait's row (`operation`) over every try and start.
- `mw emit --operation` (`?operation=new`) makes one as the event is taken
  in and keeps it beside the event (`event.source.operation`, the events'
  `operation` column), as who said it is. A sender writes what an event
  carries, so a field of theirs called `operation` stays theirs and counts
  for nothing: a second order cannot name the first one's operation.
- A wait names an operation as `own` (with a `say`) or as an id shaped as the
  runner makes one (`kernel::id::is_operation`). Anything else is refused as
  the wait begins: an empty value, a word, a hole that found nothing, or
  `replies_to` beside `after`.
- Such a wait takes where every journal stands, then looks its answer up in
  each journal's `replies` table up to there, then says its `say` if it was
  not said, then follows from there. An answer said before the bound is
  found, one said after it is heard, and each once.
- Looking before saying means a try begun again finds the answer to an
  earlier try, said while it paused, and asks nothing a second time. Called
  off as it looked, it takes in nothing.
- `replies` is kept by triggers on `events` (the journal's last table step):
  written with an event that answers, taken out with it, and so moved and
  copied with it. A row is read with its event in one statement
  (`Journal::answers`), so a prune between two reads is never taken for a
  row whose event was lost.
- One let go of for its age stays said `gone`, keeping the event's topic,
  the project its data names, the process that said it and what hearing it
  takes. A wait it could have been handed ends `expired`: on its topic, in
  its reach, heard by its applier, with no `where` and nothing taken.
  Any other wait passes the row over and waits on.
- Of several answers found by the lookup, the one the step keeps is first by
  time, then journal, then number. That order is only a tie-break among the
  answers found: two journals' clocks may tie, and a later time may be
  written first, so it is never the earliest there was. Live answers are
  taken in the order they are heard.
- Played: an answer said between the bound and the lookup (`Engine::at_bound`,
  a seam for tests), and a project moved to a journal of its own while
  stopped with an answer waiting: the row moves with its event, none is
  left behind, and the wait is handed it once after the start.
- Still open: each wait follows every journal and passes over what is not
  its own (one listener a journal, handing each answer to the wait that
  names it, is not built). Doing an operation once on the other side is
  that side's to hold; no receiver here is played.
- A passed-over step (its `when` failed, or its run ended first) has no
  write and no journal place of its own (`RunCx::pass_over`). Its record is
  held and written with the run's next write, held only while no other step
  of the run is at work, and written before anything slow after the last
  step (`RunCx::write_held`) and always where the run ended early. Anything
  new that passes a step over uses `pass_over`; to learn afterwards which
  steps were passed over, read the run's steps, never the journal.
- A step whose action only decides has no write either (`ActionSpec::deciding`,
  `RunCx::hush`, `Held::quietly` in `crates/runner/src/run.rs`): when
  nothing is done around it (no hook, no watching rule, no list, no other
  device) and no other step of its run is at work, its records are held and
  written with the run's next write. Stopped before that, it has no record
  and runs again from its start. So an action is `deciding` only if it emits
  nothing, writes nothing and reaches nothing outside the factory; an
  intrinsic is never marked (`set` writes into the step's row).
- A step whose action is idempotent (`.idempotent()`, including `emit`,
  `set`, `wait`, `stop`) and does more than decide has its ending held the
  same way and its beginning written as usual (`Quiet::Ending`,
  `runner::holds`). Stopped while its ending is held, it is taken up as a
  step stopped mid-action, told so (`ActionCx::again`), from what it saved,
  without re-evaluating `when`. Its beginning is never held. The API suite's
  `quiet.rs` lists every action by what is held of it and checks that a
  `deciding` action makes and runs nothing and is idempotent. Something that
  reads a step's record between its action ending and the run's next write
  reads `Engine::run`, which includes what is held.
- **A step's output is what it decided, never what it read whole** (card
  1130). It is kept with its run for as long as the run is (packed after
  so many days, never let go by itself), shown on the run's page and in
  every view of the run after it, and taken up by a restart. A step that
  reads a table to decide on some of its rows keeps those rows, their ids
  or counts: `rows.keyed` gives the rows a key names (two at most), and
  `rows.read` given `only` keeps only the outputs it names (`chosen`,
  `count`, ...). A later step that needs the table reads it again; one
  that must know it saw the same table keeps a version or a digest. A
  round of the insights example's shaping read the table of trains whole
  each time and kept it (330 KB a round, 2,000 rows 620 KB): on one
  factory such steps came to 14 of a 15 GB journal. The API suite's
  `filledsmall.rs` holds every step of a pipeline's rounds over tables of
  thousands of rows to 16 KB. What is kept already is not rewritten.
- A step's record is where its own action keeps its place
  (`ActionCx::checkpoint`, a `wait`'s `wake_at`). What is done around a step
  (hooks, a watching rule) keeps no action place there and is redone from
  its start; it is told apart by the kind of call (`Call::around`,
  `ActionCx::around`), never by the try number.
- An instance of a blueprint with `durable: false` keeps nothing as it goes:
  whatever records a step's progress (checkpoint, loop element, a stored
  `step.*` event) checks `RunCx::kept` first and emits via `RunCx::say`. Step
  records go through `RunCx::put_step`, which holds them until the run ends
  (`run::Held`) and writes them together.
- A run's steps are read in the order they began, given by `steps.nth`, not
  by `steps.started` (milliseconds; many steps share one). `nth` is assigned
  in the statement that first writes the row (`runs::put`: one above the
  highest of the run), never changed after, and is the sort key (`IN_ORDER`).
  Held steps are kept in begin order and read after written ones
  (`Engine::run_here`). Rows from an earlier version have no `nth` and sort
  first. The number is handed to nobody (`STEP_COLUMNS`, `StepInfo`), and
  nothing re-sorts steps after reading. New writes of `steps` go through
  `runs::put`. Checked by the runs suite's `ordered.rs`.
- A journal made now keeps no index of events by instance or by run
  (`journal::events::UNKEPT`). Every read by instance or run after a restart
  says where to begin (`EventQuery::after`: where the step began, a stored
  place, or `runs.place` via `Store::run_place`). Nothing new reads by them
  on the path of a factory at work.
- An instance's row keeps no text: the version row does, and the instance
  names it (`instances.text`, read through `INSTANCE_COLUMNS` in
  `crates/runs/src/read.rs`), because the row is rewritten on every state or
  status change. Rows written by an earlier version, and one reverted after
  an update (`store::end_update`), keep the text inline with no version.
  Something new that gives an instance a text does one or the other, never
  both.

## A step on another device

- A step with `device:` naming another device is sent there through the
  gateway (`Remote::run_action`), by whoever holds `fleet:write`. It waits
  for a device that is not linked, saying so in its log, and fails after
  the hub's grace (`gateway::hub::DEFAULT_GRACE`).
- A step whose action could run on a linked device from what its step hands
  it (`ActionSpec::sendable`) and whose step names none asks the runner's
  `Remote::placed` where it goes: here, on a device the factory names, or
  nowhere, with the sentence it is refused with (`elsewhere.rs`). Only a
  factory started with `--runs nothing` answers anything but here
  (`gateway::programs`, `docs/working/security.md`).
- The runner knows no device's rule: it asks, and sends as `device:` would.
  A new action that starts a program another device could run as well says
  `sendable()`; one only this device can run refuses by itself
  (`Hosting::may_start`).

## Runs kept: packed after so many days, each night

The design, its measures and its cards are `docs/design/runs-kept.md`.

- **An ended run's steps and its event's data are packed** into its
  project's archive (`runs::archive`: `archive/runs/<project>/` of the data
  folder, `@` for nobody's, parts `<day>.<part>.<n>.gz` of gzip members a
  run a line) once it ended before the days its project keeps runs whole.
  Its row stays, naming its member (`runs.archived`), and `Store::run`
  reads it back off the journal's thread; what reads only the row reads
  `Store::run_row`. A part is never changed once named: a removal's
  clearing writes it again under the next `n` (`Archive::rewrite`), which
  follows the part to whatever `n` its rows name, so two rewrites that
  meet each keep their change. Whatever writes a part, or clears a run
  packing could take, holds the project's archive lock.
- **Who checks a project's gates.** Each project's conductor (`std/conductor`
  7) applies the checker its gates' rows name in `ready` (`std/ready` where
  none does) as itself, at the top under `ready-<name>`, looked after by it
  (`ready.keep`, `conducting::ready`), while a row guards a column, and again
  as the project's fleet is arranged; it stops one no row names. The checker
  runs as `Principal::conductor_checking`, holding beside the conductor's own
  only reading the board and tables, moving and commenting on a card and
  saying `card.left`. Keys beginning `ready-` are refused to anybody else
  (`Answer::refuses`). Version 7 was raced against 6 where no row guards a
  column (`conductedraced.rs`).
- **Who packs, and when.** Each conductor (`std/conductor` 5) keeps its
  place's runs as it first runs, at each start and once it listens
  (`runs.keep`): it applies `std/runs-kept` (`behaviours/std/runs-kept.js`)
  as itself, at the top under the key `runs-kept`, looked after by it,
  with what the project's setting says. Each night at its `at`, that
  process asks `runs.pack`, which `conducting::kept` refuses to anything
  else: a person's blueprint, an agent's, or another process of the
  conductor's (`Answer::refuses` refuses applying `std/runs-kept`, or
  anything under its key, to anybody but the conductor). A setting
  changed, or the owner's zone, is heard (`conducting::kept::follow`) and
  the process applied again with it. A project forgotten has its conductor
  stopped, and then this process, as the forgetting is answered
  (`conducting::actions::let_go`); the factory's conductor stops either
  where it finds one live of a project gone (`conductor.stop`, a start
  after a stop between the two). `kept::keep` and `actions::ensure` look
  at the project before the apply and after it: one made for a project
  gone, or for a conductor no longer there, is stopped again and refused.
  Deleting a project for good looks again for what runs for it until it
  finds nothing (`agents::forgotten`). So a project in the Trash or gone
  has none, once its forgetting is answered (card 1378).
- **The days are the zone's.** The cut is the start of the day so many
  days before today in the zone of `at` (`behaviour::at::Days::cut`), and
  a part is named by the day of that zone its runs ended in
  (`Days::day`); never UTC's unless `at` says UTC.
- **The setting** is the one row of a project's table `runs-kept`
  (`typed::runs_kept`, checked by its model at every door), given as its
  `runs` settings file is first exported or applied, or its span first
  said (`/api/projects/<project>/runs-whole`): `whole_days` or `always`,
  `at`, `within` minutes. What it does not say is the factory's: the
  owner's `mw logs --runs-whole` (90), three in the morning in the owner's
  zone (UTC where none), 60 minutes.
- **What is said.** Each part named is `runs.packed`; each night's counts
  are `runs.kept`, and the night's run gives them as its outputs; the
  first pack of a factory is told once in its owner's inbox (`kv`
  `conductor`/`runs.first-pack`), with the counts, that the files do not
  shrink by themselves (`mw repack`) and how to keep every run whole.

- **Deleted after a year, through the Trash** (card 1042). `std/runs-kept`
  2 asks `runs.delete` after `runs.pack` each night (an instance begun
  under 1 goes on as 2); `conducting::deleting` refuses it as `runs.pack`
  is refused. A packed run that ended more than `deleted_days` ago (the
  owner's `mw logs --runs-deleted`, 365; a project's own in its `runs`
  file, `deleted_days` or `never_deleted`, counting where it is longer or
  the owner wrote it, `deleted_by`) is deleted a batch at a time
  (`Archive::delete`, `runs::archive::deleted`), but those held: the
  latest main run of each instance, the latest that ended well, every
  run of an instance whose parent has a run under way, and every run of an
  instance a comparison under way counts (the labels
  `comparisons::Comparisons::under_way` gives, which `conducting` hands
  in: `runs` knows no comparison), asked again inside the batch's write.
  A batch is at most 8 parts and 8,000 runs, a part split where it has
  more (measured in the design's §2): its
  deletions file (`deleted/<night>.<batch>.<n>.gz`, each line the run's
  part line with its row and its logs) and every part it touches written
  again are on the disk first; then one write, waiting for the disk,
  checks every row still names what was read, takes the runs' rows and
  their `steps`, `step_elements` and `under_way`, writes `runs_gone` and
  `runs_deleted` and names the new parts; the old parts and the logs go
  after (`forgotten`, which a stop before it leaves for the next pass).
  `run_named` stays, reached through `runs_gone`, so a removal finds a
  deleted run and writes its deletions file again
  (`Archive::rewrite_deleted`, which names the new file in the batch's
  row). Nothing is deleted before the factory's `deleting_from` (kv
  `runs.deleting`), set by the first night that finds runs due to 14 days
  on and told once in the owner's inbox with the counts; each night that
  deletes tells the owner once (`runs.deleted.told`). Said: `runs.deleted`
  (a batch), `runs.given_back`, `runs.erased`; measured `runs.delete` and
  `runs.delete.write`. Given back (`Archive::give_back`) and let go
  (`Archive::erase`) from the Trash, each one checked write under the lock.

## Behaviours, versions and words

- A name finds a behaviour (`Engine::source_named`): of the program's own,
  then what packages bring, then what the factory keeps (`behaviour::Among`).
  `name@version` finds that version; the name alone, the latest or current
  one. An instance keeps the version it was started with until it is
  applied again by name; nothing moves it by itself.
- A behaviour's version is one meaning. A change to what it decides is a
  new version beside the old, registered for as long as instances may be
  on the old (the Rust behaviours keep their earlier versions in
  `behaviours::register`, as `std/reviewing` 18 and 19 are).
- Words a behaviour asks in are found through `runner::words`: those
  that ship are built into the program with the behaviours
  (`behaviours/std/prompts/`, `behaviours::words`) and a package's beside
  its manifest; a project's own (`text.put`'s `own:`, a role's prompt)
  are files of the factory's place for the project
  (`projects::own::kept_at`). The node installs where (`Engine::set_words`).
  A behaviour and its words are released together, so nothing holds an
  instance to the words it began with. Words the daemon tells agents
  itself (a brief, a checklist, a decision line) are found the same way
  by `blocks::told::Prompt`, a project's own first, and filled in code;
  `docs/working/agents.md`, *The words an agent is told are files*.
- What moved between two definitions is said by version (`runner::Moved`
  went with texts).

## Comparisons

- One behaviour started several ways lives in its own crate
  (`crates/comparisons/src/compared.rs`) and is chosen in the one place a
  step starts a child (`child::start`). No blueprint is written for it, and
  it knows nothing of the work. It counts and never scores: `compare show`
  prints measurements labelled `compared`, `way` and `text` (the version a
  way ran); nothing adds counts across versions. A way's own behaviour may
  start what it stands in for: started from inside that way, the name is
  started as written and counted with the way (`within_its_way`). Something new a comparison could go by is a field of
  `Comparison`. Pure shapes and functions are in
  `comparisons::shaped`.
- A way names a behaviour, or a version of the one compared
  (`<behaviour>@<version>`); a way's own is held to the version found as
  the comparison began. A way that sends a text of its own is refused.
  A way's behaviour that says its version in its name
  (`std/merge-train@1`) is kept as the name and the version apart, as one
  given with `version` is: kept whole, every start of that way asked for
  `std/merge-train@1@1`, found nothing and went as written, unlabelled,
  while the thing was counted as given to the way (card 763). A way whose
  behaviour is not there as a thing is started says so
  (`instance.call_kept`) rather than going as written unsaid.
- A way may read other words where a behaviour names a file
  (`--prompt <way>.<file>=<other file>`, `Way.prompts`,
  `crates/comparisons/src/instead.rs`): the file stood in for is words that
  ship, the other is words that ship or a project's own, kept by its
  revision as the comparison begins. `text.put` calls `read_instead` before
  it reads the words that ship; what an instance reads is
  recorded when it is started under a way (`keep_reads`), never looked up
  from labels at run time. Something new that starts things under a way
  (`way_for`) records what they read where it gives them their labels.
- What came of a thing under a way is a counted event
  (`crates/comparisons/src/counted.rs`, `system.comparison.came`): whoever
  starts the comparison says which events, which field names the thing and
  which fields say the outcome. The usual list for cards is `CARDS` in
  `crates/deployed/src/compared.rs` (`counts: "cards"`, the CLI's
  `--per item`); a request that says nothing counts nothing. Something new
  worth counting for a card is an event a blueprint emits plus a line of
  that list.
- The counting follower is told of changes by `Notify::notify_one` and
  checks for it before taking its next event (`biased`, in `count` of
  `counted.rs`); `notify_waiters` would miss a follower busy with an event.
  Its place is taken by whoever starts the comparison (`count_from_here`),
  and starting, telling and ending are under one lock (`Kept::counting`).
  Something new that tells a daemon task that something changed keeps the
  notification for it the same way.
- The runner knows only that something may answer for comparisons and asks
  it three things (`crates/runner/src/comparing.rs`,
  `runner::Compared`): what a step starts instead (`way_for`), what an
  instance reads instead (`read_instead`), and that a conductor is starting
  (`Engine::resume`). `Comparisons::attach` installs the answers, and must
  be called before `resume`. With nothing installed the runner behaves as if
  no comparison ever ran; comparison tests live in the `comparisons` suite,
  since `runner` may not depend on it even for tests (the `layers` gate).
  What is installed is handed the engine per call and holds none.
- What a comparison shows is laid out once by the daemon
  (`crates/comparisons/src/beside.rs`, `beside` in `/api/comparisons/<name>`):
  columns by way and text, rows by kind (`came`, `chose`, `spent`,
  `accepted`, `per_accepted`, `took`). The CLI and client only render it. A
  new figure is a cell field or row kind there. Accepted is a count's word
  (`comparisons::shaped::accepted`), counted once per thing. A thing another
  process continues with is recorded as the way's (`compare.went`). A count
  reads no board: a board's last column is read when the comparison starts
  and handed in (`last_column`). An ended comparison keeps where it ended
  (`Comparison::until`) and counts what was emitted before then. Rows are in
  the order things happened; nothing orders, marks or names a column as
  better. Sums are divided by how many things the column was given
  (`counted: given`).
- A measurement is a duration unless its name's ending says otherwise
  (`behaviour::labels::unit`, `UNITS`: `_usd`, `_tokens`, `_mb`, ...).
  Whatever hands series out says each `unit` (`served::measured::with_units`), and displays go by it, never by a list
  of measurement names.
