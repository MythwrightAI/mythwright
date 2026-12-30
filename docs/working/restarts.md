# Stopped anywhere, and started again

This file covers what happens when the daemon stops at any point (killed,
asked to stop, or told to stop at a place for a test) and starts again: which
writes are atomic, what a conductor finishes as it starts, how stops,
carries and the look below a parent survive a restart, how the tests prove
all of it, and what "the daemon has stopped" means. Read it before changing
anything the runner writes, anything a conductor does in `Engine::resume`,
or any code that stops a node. The model of instances and runs is in
`docs/architecture.md` (*Instances and runs*, *Stopped anywhere, and
started again*); the runner itself is in [runner.md](runner.md).

## The guarantee and how it is tested

- A behaviour's run stopped anywhere ends as one that was never stopped. This is
  checked in the conductor's own suite, with no fleet in it
  (`crates/runner/tests/suite/anywhere.rs`, scenarios in `plays.rs`).
- A *play* is a scripted run: a small behaviour and what is done to it,
  played once, then once more for every place it passed, with the conductor
  stopped at that place and started again. There are two ways to stop
  (`Way`): the journal and its database shut at the place; or nothing
  emitted after the place while what was being written is kept. The
  simulation in the API suite (`crates/api/tests/suite/simulation.rs`) plays
  whole factories the same way.
- No place is skipped and there is no list of places known not to hold: a
  play that ends differently is a fault. Of what is done for one step (its
  action and its hooks), the one thing that was under way may be asked once
  more, never more. Differences allowed by design are said by a play's judge
  (`kept_nothing`, `left_behind`), never by a looser comparison.
- A change to the runner is tried against the plays first; a new way a run
  can go is a new play.
- The plays are of behaviours of the suite's own (`crates/runner/tests/suite/plays/`,
  each module with the behaviours it plays): every feature of the runner,
  each reached from a behaviour as the table below says, is played
  stopped and started at every place. A feature of the runner is reached
  from a decision, a decision's field or a meta field, never only from
  inside the runner; a new one is a line of the table and a play.
- Every run in every play is checked by `amiss.rs`: a run that ended emitted
  that it finished, once, and none of its steps reads as under way; a run
  that went on emitted that it started, never twice.
- A play that never reaches its end records what it kept, as one that ends
  wrongly does. A play whose fault shows only in the order of two things
  says from what each play kept whether that order came about
  (`Scenario::there`, `Found::noted`), and fails if no play reached it.

## Every feature of the runner, how a behaviour reaches it, and its play

Each play is in `crates/runner/tests/suite/plays/`, by module and
test. Every word a blueprint could use at `67fab12b` is here; what
was only the text machinery's own is at the end.

| Feature | How a behaviour reaches it | Play |
|---|---|---|
| A decision done as a step | a decision `{ key, do, with }` | `asked::one_decision_of_a_behaviour_is_done_once…` |
| Several in hand at once, one after another | several decisions in one answer; the next decided once the one before is in the view | `asked::decisions_in_hand_together_are_each_done_once…` |
| A failed decision shown, or failing the run | a decision; `must` | `steps::a_decision_that_fails_is_shown_so_and_one_that_may_not_fails_its_run_once…` |
| `fail` | the decision `fail` | the same |
| A timeout | `timeout` | `steps::a_decision_out_of_time_fails…`, `around::a_step_tried_again_and_one_out_of_time…` |
| Retries | `retry` | `around::a_step_tried_again_and_one_out_of_time…` |
| What is done as a step starts, goes well, fails, runs out of time, ends; `retry`/`continue`/`fail` from it | `on_start`, `on_success`, `on_fail`, `on_timeout`, `on_finish` | `around::what_is_done_as_steps_start_and_end…`, `around::a_wait_done_around_a_step…`, `around::a_step_stopped_in_what_is_done_as_it_starts…`, `around::an_event_a_step_says_beside_one_said_as_it_starts…` |
| Rules after a while, every so often, on a line, failing the step; `when` of a rule | `watch` | `around::a_step_that_is_watched_ends_the_same…`, `steps::a_decision_that_is_watched…`, `whose::what_a_rule_says_of_another_project…` |
| A step done again from its start | `again` | `around::a_step_said_to_be_done_again_is_done_from_its_start…` |
| A step's own condition | `when` | `around::steps_passed_over_by_their_own_conditions…` |
| Holes filled as a step begins, `set` worked out at its turn | `holes` | `meta::what_an_instance_keeps_as_it_begins_and_adds_to…`, `meta::two_handlers_that_each_add_one…`, `meta::what_is_said_and_done_as_a_behaviour_is_carried_over…` |
| Measured under a name; labels | `measure`; `labels` | `around::decisions_done_as_one_and_a_run_ended_inside_them…`, `children::others_called_and_started…` |
| A failure's code; a description | `code`; `description` | `steps::a_decision_that_fails_is_shown_so…` |
| A step that cannot be done twice | an action not idempotent | `steps::a_decision_that_cannot_be_done_twice…` |
| A step taken up where its action kept its place | an action that checkpoints | `steps::a_decision_whose_action_keeps_its_place…` |
| What only decides, held | an action marked deciding | `steps::decisions_that_only_decide…` |
| What an action leaves, looked for when done again | an idempotent action | `left::what_a_decision_that_is_the_same_done_twice_leaves_behind…`, `left::a_decision_that_leaves_something_beside_one_that_acts…`, `left::a_handler_that_leaves_something…` |
| `emit`, `set`, `keep`, `drop`, `measure`, `log`, `noop` | those decisions | `steps::what_an_instance_keeps_says_measures_and_prints…` |
| `end`, ending the run, inside a list too | the decision `end` | `around::a_run_a_decision_ended_stays_ended…`, `around::decisions_done_as_one_and_a_run_ended_inside_them…` |
| The run's end, a step still in hand | the answer `end` | `asked::a_behaviour_that_ends_with_a_step_in_hand…` |
| An answer that cannot be read | any answer | `asked::a_behaviour_whose_answer_cannot_be_read…` |
| A list: an action for each | `each` on an action | `asked::what_is_done_for_each_of_a_list…`, `asked::what_is_said_for_each_of_a_list…` |
| A list: decisions for each item (a task), passed over where an item leaves one out, a wait in an item, one that may not fail | `do: each` | `asked::the_decisions_of_each_item_of_a_list…`, `steps::an_item_that_fails_at_what_may_not_fail…`, `around::decisions_done_as_one…` |
| A child for each of a list | `each` on `call` or `start` | `meta::something_called_and_started_for_each_of_a_list…` |
| A device; a step's env, the behaviour's env | `device`; `env`; meta `env` | `steps::what_an_instance_keeps_says_measures_and_prints…` |
| `wait` beside the step that brings about what it waits for, whichever is decided first | two decisions in one answer | `listened::*` |
| `wait` for an event, with `where`, `say`, `timeout`, `scope`, `after`; for a while; for what was started; taken up with its asking's answer in hand, not asked again until something ends | `wait` | `asked::a_wait_a_behaviour_decided…`, `waits::*` (`waits::a_wait_its_behaviour_reads_as_over_while_in_hand…`), `whose::a_wait_hears_as_a_handler_does…` |
| `call`, `start` (spawn), by a name told | `call`, `start` | `asked::what_a_behaviour_calls…`, `children::*`, `chained::a_chain_of_things_called_by_a_name…` |
| A child written down and not begun at a stop | `call`, `start` | `begun::*` |
| What a comparison starts in a name's place | `call`, `start` under a comparison | `compared::what_a_comparison_starts_in_place_of_a_name…` |
| Under an environment, and a child under one a step names | apply under one; `with.environment` | `children::what_runs_under_an_environment…`, `children::what_runs_under_none…` |
| A parent at rest for its children | `start` | `children::a_parent_whose_child_ended_before…`, `children::a_parent_whose_child_ends_after…`, `children::what_a_behaviour_starts_is_started_once…`, `waits::what_was_started_side_by_side…` |
| What keeps nothing, begun again by a kept step | meta `keeps_nothing` | `chained::what_keeps_nothing_and_is_begun_again…`, `children::others_called_and_started…` |
| `stop`, by name, missing, told what to leave be (`unless`); from outside | the decision `stop` | `stopped::something_stopped_by_a_decision_and_from_outside…`, `stopped::something_a_stop_by_name_leaves_be…`, `stopped::a_run_under_way_of_something_stopped…` |
| What a failed instance started, stopped | `start`, then failing | `children::what_a_failed_instance_started_is_stopped…` |
| What is called off first, taking nothing in | a tree stopped | `left::what_is_stopped_later…`, `left::what_is_stopped_sooner…`, `left::what_was_called_off…`, `left::nor_does_what_is_stopped_sooner…` |
| An apply that comes to what is being stopped | `call`, `start`, an action that applies, or somebody | `meets::*` |
| What is done as an instance stops, `when`, the runner's own there | meta `stops` | `stopped::what_is_done_as_something_stops…`, `meta::what_is_said_set_and_done_as_something_stops…`, `alone::what_a_start_itself_asks…` |
| A project's work held and gone on with; what is done around it; what is let finish | `held`, `goes_on` of a meta; `finish` of a decision; an action's `finishing()` | `held::a_projects_work_held_anywhere…`, `held::what_is_held_begins_nothing…`, `held::what_would_be_left_half_done…`, `held::a_project_held_stays_held_over_a_restart…` |
| What is done as a run goes well, fails, ends | meta `on_success`, `on_fail`, `on_finish` | `around::what_is_done_as_steps_start_and_end_and_as_a_run_ends…`, `stopped::what_a_run_does_as_it_fails…`, `around::a_run_a_decision_ended…` |
| What could not be done around a step, heard; a step passed over, heard | any of those | `stopped::a_step_passed_over_and_something_around_a_step…` |
| Carried over, a run in hand finishing on the version it began | meta `carried` | `asked::a_run_in_hand_of_one_that_takes_turns…`, `stopped::a_child_started_again_at_its_next_version…` |
| Carried over beside a run that took its turn by a key, what that run keeps kept | meta `carried`, `hears[].turn` | `turns::what_a_run_that_takes_its_turn_by_a_key_keeps_beside_its_instance_being_carried_over…` |
| What is done as it is carried over (`was`) | meta `on_update` | `meta::what_is_said_and_done_as_a_behaviour_is_carried_over…` |
| Asked as it is carried over, shown `was` | meta `asked_as_carried` | `meta::a_behaviour_asked_as_it_is_carried_over…` |
| More in hand than sixteen | meta `most_in_hand` | `meta::more_in_hand_than_the_usual…` |
| A step's tries and time, the instance's name, parent and device, the run's id | the view (`done[].attempts`, `.duration_ms`, `instance`, `run`) | `meta::more_in_hand_than_the_usual_and_what_a_behaviour_is_shown…` |
| A run of a handler the next version has not | carried to a version with fewer `hears` | `stopped::a_run_of_a_handler_the_next_version_has_no_longer…` |
| Taken where it is | meta `in_place` | `meta::a_version_taken_where_an_instance_is…` |
| What it keeps as it begins | meta `keeps` | `meta::what_an_instance_keeps_as_it_begins…` |
| Handlers: from outside, addressed, of its own, turns of the instance | meta `hears` (`where`, `scope: own`), `one_at_a_time` | `handlers::handlers_hear_what_is_theirs…`, `asked::a_behaviour_that_stands…` |
| A handler judged when its turn comes | `one_at_a_time`; a run that would end at once | `turns::an_event_heard_while_the_run_before_it_has_the_turn…` |
| A handler's condition | `hears[].when` | `meta::a_handler_begins_nothing_for_what_its_condition…` |
| Turns by a key, in the order said and written | `hears[].turn` | `handlers::what_takes_turns_by_a_key…`, `handlers::handlers_under_one_key_take_two_events…`, `handlers::handlers_that_hear_one_event_under_one_key…` |
| Two handlers side by side | two `hears` | `handlers::two_handlers_that_each_keep_one…`, `meta::two_handlers_that_each_add_one…` |
| On a timer, at a time of day, on what an action answers, after a quiet | `hears[].every`, `.at`, `.poll`, `.debounce` | `meta::handlers_that_go_by_the_clock…`, `handlers::handlers_that_go_by_the_clock…` |
| Whose events: project, fleet, none, another project's | `hears[].scope`, an event's `project` | `whose::*` |
| What is attached, hearing its host | meta `uses`, `scope: target` | `handlers::what_is_attached_hears_its_host…` |
| One that cannot be begun | `uses` handed what does not fit | `handlers::an_instance_that_cannot_be_begun…` |
| One conductor stopped alone; what one asks of another | a project with a journal of its own | `alone::*` |
| Who looks after an instance: written as it is made at the top, taken up by another (`Engine::supervise`), said on `instance.finished` from hand and from the row | what the factory installs (`Supervisors`); an action that supervises | `supervised::what_is_applied_at_the_top_is_made_looked_after…`, `supervised::an_instance_is_taken_up_by_another_once…`, `supervised::an_instance_whose_text_cannot_be_read_at_a_start…` |

What was only the text machinery's own, and gave a behaviour nothing:
the look below a parent (what brought a shipped text's child to the text
its tree was held to: a behaviour's child runs the version it was started
with, so it brings nothing, and only its note is taken off), `asks` (what
the reader wrote `if_fail_ask_agent` into, as the last entry of
`on_fail`, which a behaviour says as an entry), and `outside` on a
handler (a word the checker read; nothing in the runner does). What a
text's `outputs` gave a behaviour gives with `said`; what its `needs`
ordered and `max_parallel` held, it orders and holds by what it decides.

## Making order deterministic in plays

- Without help, which of two things a conductor is doing happens first
  depends on the machine (the database's thread may answer before or after
  the asker yields). So a play holds its databases from its beginning to its
  end (`Stepped` in `stepped.rs`; `Stepped::holding`, handed on by
  `Rig::stopped_there_told`) and they answer one piece of work per turn;
  what comes first is then how many answers each side needs. A turn in which
  nothing was asked (`Db::done`) means nothing is about to change and is
  answered where the test stands (`Stepped::asked_nothing`). Anything the
  play's driver asks of a database mid-play goes through `Stepped::through`
  (asked directly it waits for ever); a play about an asker that does not
  yield says `Does::StopsAtOnce` (`Stepped::at_once`).
- A play that exists for one order gets it by what it puts between the two
  sides, never by timing, and checks that the order came about
  (`Found::came_by_the_step`, from the `instance.begun` measurement).
- The plays of one scenario run several at a time, each on its own thread,
  runtime and conductor (`crates/runner/tests/suite/anywhere/abreast.rs`),
  and produce the same plays as running them one after another (checked by
  `the_plays_made_several_at_a_time_are_those_made_one_after_another`). Each
  runtime always polls what its own thread woke first (`runtime`, `first`),
  so the order a conductor keeps things in does not depend on load. How many
  run at once is twice the tests run at a time (`RUST_TEST_THREADS`, or the
  processors). What the harness reads of a finished play is read on its own
  thread and returned as plain values (`Made`).
- How many plays each scenario makes is recorded in
  `crates/runner/tests/fixtures/played.txt` and checked by `counted.rs`
  (`Found::held`). If the plays or the runner changed,
  `WRITE_PLAYED=1 cargo test -p runner` writes the new counts, committed
  with the change; if nothing changed, a count that moves means an order now
  depends on something unwritten, which is a fault to find first. Plays
  outside `anywhere` (`alone.rs`) are not counted.

## One write

- What is written and what is emitted about it are one write
  (`Journal::write`, `journal::together`): the writer is handed the
  transaction and emits its events inside it; followers see them once it
  commits. Stopped at any instant, both are there or neither, so nothing
  looks at a start for something written and never emitted.
- Every place the runner writes a run, step or instance as begun, ended,
  settled, stopped or carried over emits its event that way
  (`runs::together`: the event is prepared with `to_say` and handed to the
  write). How a run ended and what became of its instance are one write
  (`Store::end_run`). Something new that writes and then emits goes through
  that door; `emit` alone is for an event that records nothing beside it.
- What the conductor emits about something it writes is emitted in that
  write, including its own step and run events: `step.skipped` with the
  held record (`run::Held`, `RunCx::pass_over`); `hook.failed` in the write
  that marks the entry done (`Around::keep_saying`), with a failed list
  recording why (`Around::failed`) so it is not redone; a text refused as it
  was to be taken, in the write that ends the carrying run
  (`Engine::end_carry`). A handler a text brings has its place written with
  the text (`Taken::places`, `trigger::places`). These are checked by
  handlers that hear them; a new event the conductor emits of
  its own gets a handler there.
- A handler's run is written when it is given its place and emitted as
  started when it begins. A run found running with nothing emitted is
  begun. A run taken up that never started emits `run.started`, not
  `run.resumed` (`run::gone_on`).
- What becomes of an instance is decided in the write that records it,
  never before. `Engine::settling` works out the outcome, then waits (for a
  failed update's work to be handed back, for children to be counted); so
  the write checks again (`Becomes::still`, the generation, read inside the
  transaction) and writes nothing for an instance an apply or a stop has
  since taken. What is in hand changes in that same write (`Becomes::then`),
  and `Engine::settled` checks once more before starting handlers or letting
  go. Likewise an instance is written as stopped, or a text as taken, only
  where it is still running (`Store::stop_process`,
  `update_process_definition`). An apply that finds the instance ended is
  retried once where applies come in (`Engine::apply_from` over
  `apply_once`), and only one that ends again in that moment is told to ask
  again (`update::ended_meanwhile`). Checked by `settled.rs`. Something new
  that settles an instance states in its write what it assumes.
- What an instance keeps is set one at a time (`Engine::set_state`, its
  `setting`), and a text taken over it, carried over or applied, reads
  what it keeps and writes what it carries in that same turn
  (`carry::replace`, `update.rs`). A run of a handler that takes turns by
  a key is not waited for: it goes on beside, on the text it began with,
  and what it keeps is kept before the text is taken or set on what was
  carried. Waited for, a carry waited on runs that waited on what only the
  carried instance gives (a pool's grant). Taken up after a stop, a carry
  whose text does nothing as it is taken goes on from what is kept, not
  from what the instance was. Checked by `turns.rs` in the plays.
- A run of steps takes no turn to end, and its ending is one write. So
  whoever decides by an instance's row and its last run together reads both
  in one database answer (`Store::standing`), never one after the other:
  holding the instance's turn stops others beginning its steps, not ending
  them. `reapply` reads them the same way. Checked by `begun.rs`, whose last
  test plays every amount of work a start could do before reaching the
  child.

## A write the journal refuses

- What the runner writes is what a restart goes by, so a refused write is
  asked again in the same words, and never passed over (decision 0049,
  `crates/runner/src/refused.rs`). The write is tried again, and never the
  action. How long goes by what rests on it (`runs::again::Patience`):

| What was to be written | Tried again | Where it is never kept |
|---|---|---|
| That a step begins (`Intent`) | four times over three seconds | nothing of it is done; its run fails and says why |
| What came of it (`Answer`) | for ten minutes | its run fails and says why; it is not done again |
| How its run ended (`Ending`) | as long as the daemon runs | the run is taken up at the next start |

- Everything else the runner writes is asked the same way where something
  rests on it: for as long as there is a journal (`Engine::until_kept`: an
  ending, a stop begun and done, that an instance is over), or a few times
  (`Engine::tried`: a handler's place, what a timer or a poll last did).
- A write whose result is let go of is listed with what is lost where it is
  refused. The runner suite's `letgo.rs` reads the source for them (card
  1558). The other crates that write are not read so yet.
- Each try is further from the one before, a minute apart at most. All of
  them are let go of at once as the conductor is halted or the journal
  shuts (`Inner.halted`, `Journal::shut`).
- A run whose ending, or what came of a step of it, is refused reads as
  running, and says so and why to whoever looks: `unwritten` of the run in
  the API, `mw runs`, `mw run` and its page (`RunCx::kept_shown`). It is in
  the conductor's hand alone. `run.unwritten` tells whoever watches, once,
  passed on and never kept. Checked by the CLI suite's `unwritten.rs`.
- That a step was passed over or called off is held for the run's next
  write instead. So is the record of a step that could not be kept
  (`Held::refused`), which its run's ending then writes.
- What was taken out of memory to be written is put back where the write is
  not kept (`Writing::once_lost`, `Held::give_back`). What is in hand of an
  instance is changed once its run's ending is kept, and not in the write.
- A journal that has shut is not one that refuses: it never answers, and
  whoever asked waits. A database that has ended says so in words of its
  own (`runs::again::gone`), and is not asked again either.
- The second write looks for nothing of the first. A commit the database
  says it did not make is rolled back by its thread, and nothing reads it:
  it cannot be kept and yet said to have failed, in the same daemon.
- Checked by the runner suite's `refused.rs`, one commit refused while the
  journal stays open, and by the runs suite's `refused.rs` and `again.rs`.

## What is owed across a restart

- An ending that cannot be one write records what is owed. An instance that
  fails emits `failed`, stops what it started, then emits that it is over.
  The failure is written with a note (`instances.owes`), removed in the
  write that says it is over, and a starting conductor finishes every
  instance that owes (`Engine::take_down_owed`, via an index of those rows
  only). Something new that does something slow between two things it emits
  records what it owes the same way; never look by a window of time.
- A table's automation that is due is owed as a ticket written with the row
  that set it off (`automation_acts`, card 158), and what it does is done
  by that ticket, each thing once: a daemon stopped anywhere between the row
  and what was said of it takes the run up as any run, and nobody is told
  twice (`automations.rs` of the API suite stops one after each row).
- A project's folder is made before its row. Who it is made for is written
  down before that (`kv` `project.making`) and taken away in the write that
  makes the row, so a making stopped between the two is finished as the same
  maker asks again, and by nobody else (`projects::claimed`, card 1875;
  `begun.rs` of the `projects` suite).
- A project added is set up in the same request, after its row: what it is
  to be given, and as whom, is written with the row (`projects::SETUP_OWED`)
  and cleared once `std/project` is begun for it. A start finds a project
  still owed: one with `std/project` begun is left to it, any other has it
  begun as whoever added it (`setup::owed`, card 1416; API suite
  `setupowed.rs`, stopped as the project is said to be made).
- At a start nothing is in hand, and an instance stopped without being in
  hand is only written as stopped (its `on_stop` does nothing). So what is
  alive under an instance that owes its taking down is brought into hand
  first (`hand_below` in `settle.rs`), only to be stopped: not begun, not
  listening. Something new that stops instances as a conductor starts does
  the same.
- A journal written by an earlier version may hold an instance written as
  active but never emitted as such. The migration that added `instances.owes`
  marks every active instance, and the first conductor to start on that
  journal checks them once (`Engine::say_active_unsaid`), emitting what was
  missing in the write that clears the mark. Anything owed once by an older
  journal is marked by the migration that makes it owed.
- An instance that keeps nothing, found alive by a starting conductor, is
  stopped with its runs in one write (`Engine::over_at_start` in `left.rs`,
  `Store::stop_with_its_runs`: stopped, why, each run cancelled, all events
  including `run.finished`), then `notify_run_finished`. A test of this has
  several items in hand, not one.
- A run found under way whose instance is over is ended as cancelled
  (`runner::left`, `Engine::end_left`): unsettled steps written as
  cancelled, `run.finished` emitted, waiters told, in one write. Never end a
  run by writing its status alone; nothing in the store writes a run's or an
  instance's status by itself. A handler run whose handler the text no
  longer has is ended the same way (`trigger::listen`). A passed-over step
  whose held record was not yet written reads as cancelled after a stop.
- A turn of an agent that is `running` at start was left by the previous
  daemon and is decided on once, in `turns::run`: taken up where its program
  is, begun again, or left. The asker said which (`again`, `most`, `until`
  of `TurnRequest`; `after_restart` and `restarts` of `agent.task`). Something
  new that asks an agent for work that can be mid-way at a restart passes
  those on. One whose asker keeps what it does and is over (stopped as the
  daemon started, or before it stopped with the turn's calling off cut
  short) is asked for again by nobody, and is let go of
  (`Agents::let_go_of_stopped` as such an instance is stopped,
  `let_go_of_the_gone` after `Engine::resume`); so is one a step taken up
  claimed and was cut before it waited on it (`StopOnDrop::over`). Card
  428, played by the simulation's `reviewedaway.rs` and `discussedaway.rs`.
- A turn somebody called off (card 715, `crate::calledoff`, `POST
  /api/turns/{id}/stop`) is written so in the write that says
  `agent.turn.called_off`: its row, still `running`, holds why it ends (its
  `error`, which nothing else writes on a turn in hand), and only then is its
  program stopped. A daemon stopped between the two finds the turn in hand
  with that said and ends it so in `turns::run`, whatever `again` says, its
  kept program stopped and never started again; the turn after it is begun as
  after any turn. Played by the API suite's `calledoff.rs` (the journal shut
  at `agent.turn.called_off`).
- A turn kept for an agent that was stopped (`on_stop` `keep`, or one
  nobody else could be handed) is a `queued` row of `turns`, and nothing
  else: a starting daemon wakes its agent's worker as any, which takes
  nothing queued while its slot is stopped (`kernel::queues::Held`, read
  from `slots` as the agents open), until the slot is written active again.
  A turn handed on is moved in the write that says so. Played by the API
  suite's `stopping.rs`.
- A squash or a rebase of a card's branch a stop cut off is found by what it
  left and made again (`places::styled`): a squash's work put forward in the
  project's folder is known by git's own message of it naming the branch's
  last commit, and is taken back; a replay under way in the card's place is
  called off; a last commit already ending in the card's lines is not
  ended again; and a project's branch already moved on to it is nothing
  more to do.
- Something new that is answered before it is done, with nobody left to ask
  again, writes what it owes with the answer, as carries and the look below
  a parent do.

## A conductor's start

- A start that fails puts away what it began before it gives its error, the
  folder's lock last, and a new step of a start that begins something hands
  it to the guard (`Begun`, `crates/api/src/begun.rs`) as it is begun. A
  database still open after `PUT_AWAY` is named in that error: the folder is
  given back all the same, so the next start does not wait for it.
- A start never fails for one instance. One that cannot be begun (what it
  attaches cannot be brought up, its first run cannot be written) is settled
  as failed (`runner::unbegun`). Anything new in `Engine::resume` that can
  fail for one instance settles that instance and goes on.
- An instance that was being given another text when it could not be begun
  has not failed; the text has. It goes back to its previous text, authority
  and state, leaving what it had running (`gone_back`). Nothing may leave an
  instance written as taking a text with no run: `reapply` settles it before
  answering.
- An instance whose kept text no longer checks against this device's actions
  and events has failed and is written owing its taking down
  (`unreadable_at_start` in `taken_up.rs`), so what it started is stopped by
  `take_down_owed` before anything is taken up (checked by `heard.rs`).
- A start makes each instance's definition from the behaviour its source
  names (`Engine::compile`); an instance whose source names none is over
  before anything is compiled (`Engine::folded`), and one a factory from
  before left on a text is carried to its behaviour first
  (`crates/runner/src/upgraded.rs`). Measured as `system.resumed` and
  `system.resumed_count`. A wrapper over a whole start is boxed, to keep
  stack frames small.
- An instance written but not yet begun is begun one way only
  (`Engine::begin_owed` in `unbegun.rs`), under the instance's turn
  (`Live::apply_lock`), reading the row and its last run together
  (`Store::standing`). Both the start and the step that asked for it may
  reach it; whichever comes second finds the run the first began, or the
  instance over, and does nothing. A step taken up looks first for the child
  it made whose steps never ran (`never_ran` in `child.rs`: a `call` by the
  instances before it asked, a `spawn` by its child having been emitted
  after the step began) and begins it or fails as it failed; it never asks
  by name for what it already made. Who began it is measured
  (`instance.begun`: `start`, `step` or `apply`). Checked by `begun.rs`.
  Something new that begins an instance's steps where none are under way
  holds the turn and calls `begin_owed`.
- An update is two writes (text taken, then the run of its steps); an
  instance stopped between them is owed its steps (`owed: again`), begun
  through `begin_owed` by an apply that asks for what is written. One being
  carried over is written as taking a text too, but is not owed steps
  (`Store::carrying`).
- A step taken up that finds the start began its child's steps, and they
  have since ended, takes that run (`never_ran`). A `spawn` likewise finds
  its child by its having been emitted after the step began (`made_here`),
  whether its steps never ran, are under way or ended.
- The runs of an instance's handlers that were under way when the conductor
  stopped belong to those handlers once started: at once for an instance at
  rest, after its steps or carry settle otherwise (`trigger::leave`, taken by
  `listen`). They are kept through the end of a generation
  (`Listening::ended`, asked by `Live::next_generation`), and whatever takes
  an instance down ends those no handler took (`trigger::unclaimed`, in
  `Engine::teardown`). Something new kept for handlers until they start is
  kept the same way and ended with the instance. A handler that takes one
  of them up waits for its turn whatever it is told meanwhile: retired by
  a carry as the start comes to the instance, it still finishes the run on
  the text it began with, and only then ends, which is what the carry
  waits for (`Handler::take_up`). Checked by the `carried` play in
  `plays/asked.rs`.
- A run taken up with one of its own steps written as cancelled stays
  cancelled (`run_steps`): a step is written so only when its run was being
  cancelled. Steps inside a task are not read this way; they may be cancelled
  by a sibling failing.

- A project's folder a stop cut off in the middle of moving is moved the
  rest of the way first thing in `take_up`, before services, instances or
  agents are taken up (`Projects::finish_moves`, from the note written
  before anything was moved; `docs/working/projects.md`, *A project's
  folder moved*). Checked stopped at each place by the API suite's
  `shifted.rs`.

- A node answers before it takes up (`Node::start`, `api::resuming`):
  reads at once, and every request but a read held at the door
  (`resuming::holds`) until `system.started` has been emitted, so what
  the plays hold is unchanged: nothing a request changes meets a start
  half done. Something new done as a node starts that a write may meet
  goes inside `take_up` in `crates/api/src/takeup.rs`, before the door
  opens; something new that says how a daemon stands reads what is
  written and waits for no conductor (`Engine::processes_written`,
  `Engine::how_far`). Checked by the API suite's `rising.rs`, which
  holds a start there (`Config::held`).
- A write is done in a task of its own, begun before the server can find
  its connection closed (`served::finished`), so one whose caller left is
  done all the same, held at the door or not. Checked by `leaving.rs`.
- However a start ends short of up, by an error at any step after it
  answers or by being dropped, what it holds at the door is let go of as
  failed and does nothing (`resuming::Settling`). So is one that comes to
  the door after: only a start that came up lets writes past at once
  (`Resuming::is_up`). Checked by `leaving.rs`, with a start told to fail
  after taking up (`Held::fails_late`), and at the door itself.
- A start says where its time went (`served::started`, card 862): each
  phase is marked as it ends (`Phases::mark`, `Resuming::mark` once the
  node is made), those before it answers apart from those after. The
  daemon prints it under the line that says it is running (`started`),
  `/api/meta` keeps it as `started` (which `status` prints),
  `system.started` carries it as `phases`, and the two times are measured
  (`system.start.answered`, `system.start.taken_up`; a phase is no label,
  labels being what blueprints say). Something new and slow done as a node starts
  is a phase of its own. Checked by `rising.rs`.
- What a start does once its agents are up waits for nothing their work
  holds. The agents' workers and every card given out hold the turn at
  choosing (`Agents::choosing`) one after another; a start that asked for
  it once for each agent (`setup::followed`, through `would_be`) waited
  behind all of them, 447 s of a start with nine thousand cards ready
  (card 862). What only asks what would be takes no such turn, and what
  is applied again at a start is applied for all before any is waited for.
- A start arranges every fleet an upgrade left on older stages again, all
  at once, as whoever holds each (`setup::rearranged`, the phase `fleets
  arranged again`); one whose project is stopped is arranged as that goes on.
  One whose holder may not do all of it is passed over whole, and that or a
  failure is said at each start (`project.fleet_left`), once in its channel,
  without the run's own words or what the holder lacks.

## Stops

- A stop that has begun is owed. It is recorded for the top of what is
  stopped before anything is done (`Store::save_stop`, `owes` is `stop` with
  why), and for what is under it from the first entry of its `on_stop`. A
  starting conductor finishes every owed stop before taking anything up
  (`Engine::finish_stops`); what was half stopped is never brought back.
  A stop of which only its beginning is recorded has done none of its
  `on_stop` (`Around::kept`) and does all of it. The plays read stops from
  what their conductor starts on (`Rig::stopping`, `STOPPING`); the entry a
  stop reached may be done once more.
- A stop is done whole once begun (`Engine::stop_as` is a `Whole`): an asker
  that goes away does not leave it half done.
- What is under something stopped is called off first, in one pass, before
  anything is taken down or any `on_stop` runs (`Engine::call_off`, called
  by `stop_as` and `teardown`): each generation ended, its handlers taking
  no more, its runs cut, parents before children. Then each is taken down in
  turn, newest first, with its `on_stop` done whole. Whoever first calls an
  instance off also calls off what is under it (via its `Cancel`). Something
  new that takes an instance down calls `call_off` first and never cancels
  one instance alone. Checked by `crates/api/tests/suite/stopped.rs`.
- An apply that reaches an instance being stopped takes nothing and changes
  nothing: it waits until the stop is over and then applies as where nothing
  runs under the key, making the instance anew (`crates/runner/src/meets.rs`).
  Both happen, in the order asked. A stop announces itself from before it
  does anything until it is written (`Stops`, in `Engine::stop_as`), and
  `Engine::reapply` checks it twice: once it has the turn and has read the
  instance, and again right after ending the generation where steps will
  run. `apply_once` waits for the stop (`Engine::met`, which also walks up to
  a stop the instance is part of) and `apply_from` retries.
- A stop takes no turn and waits for no apply. Where waiting would be the
  stop waiting for itself, the apply is refused with a sentence saying what
  to do: an apply from the instance's own `on_stop` or anything it started
  (`WITHIN`, carried by `Engine::spawn` and a run's steps), or from a step of
  the instance or anything under it (`asks`). The look below a parent
  (`Asker::Below`) skips an instance being stopped. Something new that gives
  an instance a text, or decides by what is alive under a key, calls
  `Engine::meets` once it has read the instance; work a stop waits for is
  begun through `Engine::spawn`. Checked by `meets.rs` (`test.lingers`,
  `Does::Asks`). Not checked: an apply made by something that hears of the
  stop through an event waits; nothing ties the two together.
- A `stop` step done again after a restart looks first for what it already
  stopped since it began (`stopped_since`), then at what is alive under the
  name, so it does not stop a new instance started since.
- A `stop` step that stops its own instance cannot wait for that stop (which
  cuts its run), so the stop begins beside it, announced from the moment the
  step asks (`meets::Ahead`); the run's ending leaves alone an instance a
  stop is under way for (`Engine::settling`). It is owed from then too,
  written before the step can be written as ended (`save_stop` in the
  `stop` of `intrinsic.rs`): stopped once the step had ended and before
  the stop beside it wrote anything, the instance was found alive and its
  runs went on as if it had never asked (card 428, a review whose card was
  moved away, which went on to say what its agent decided). A conductor
  stopped while that step is under way finishes the stop as it starts, and
  the run that asked is cut, as it may be with nothing in the way
  (`judged::stopped_itself`, `plays::stopped::something_that_stops_itself…`). Something new that ends an
  instance from beside its own run announces it the same way first.
- What is ended begins nothing more. A handler and a waiting run each choose
  between being ended and the next event, and `tokio::select!` picks at
  random. So each checks again once it has an event: a `wait` checks whether
  it was called off before giving the event out (`intrinsic.rs`), and a
  handler checks whether it was ended or retired in the one place it begins a
  run (`Handler::start`), leaving the event and its place for the next
  handler of the name. Something new that waits
  for an event and can be ended checks once it has the event and before it
  acts. `biased` alone is not enough on a multi-threaded runtime.
- A service stopped waits for its supervisor's last word only for a
  while (`stop_service`: its stop grace and five seconds), and is then
  forgotten, its row deleted. On a busy machine the supervisor keeps that
  it stopped after that, and the row came back: a restart found the
  service again, a second beside a slot's new one (card 101). A forgotten
  service is marked so before its row is deleted, and a save reads the
  mark inside its database call, so a late one keeps nothing. Played by
  `a_service_forgotten_before_its_stop_is_kept_is_not_found_again_after_a_restart`
  (the hosting suite), which holds the stop there (`holds_a_stop_once`).
- A step chooses between its action ending, its run being cut, a watching
  rule and a timeout (`exec_step`). A step whose run was cut before its
  action began does not begin it (it checks before first polling the
  action). After that the order is fixed (`biased`): an action that ended
  ended as it did, then a cut run is cut.
- Not checked, listed in the README: an action made of several calls is
  looked at once more as its run is cut, and may make the next call first;
  and a run that was cut may still be ending when handlers of the next
  generation have handled the next event.

## Carries, the look below, and handlers starting

- A request to carry a running instance over to a text is answered once the
  run that will do it exists, and that run waits for the handlers to be
  between runs. So the target text is written with the run, in the write
  that makes it (`Store::insert_carry`, `runs.carries`), and cleared in the
  write that takes a text or ends the run (`runs::carried`,
  `Store::end_run`). A starting conductor has each instance owed a text wait
  for it again (`Engine::carries_owed`), and carries it over once the start
  has reached the instance and started its handlers, retired at that moment
  (`Engine::reached`).
- Asked again for the same thing by the same bearer the same way, the run
  already there answers (`waits_for` in `carry.rs`). The run records which
  step asked (`runs.asked_by`, `carry::asked_by`), so a `spawn` taken up
  finds its answer there before asking again (`Store::carried_for` in
  `child::start`).
- A text asked for during a start, for something the start has not reached,
  waits for the start (`Carries::unreached`). Every carrying run is ended by
  what waits to carry it (`wait_to_carry`); the start ends only runs with
  nothing kept, written by an earlier version, saying to apply again.
  `reached` is called at the end of whatever the start does for each
  instance, and a start that gives up reaches the rest (`carry::Reaching`).
- Whatever gives an instance a text calls off any pending carry, in its
  write (`runs::carried` keeps the run as called off) and in hand in the same
  turn (`Live::next_generation`, `take_in_place`).
- That the children of an instance are owed a look, once the steps of an
  apply someone asked for settle, is recorded with the text (`owes`,
  `below`) and cleared when the look is done (`Engine::look_below`,
  `Store::looked_below`). In hand it is the generation plus one
  (`Live::owes_look`). A starting conductor looks where the note is, as the
  steps it takes up settle or at once (`Engine::resume`).
- A text taken before the look is over keeps the look owed, whoever gives
  it: the write keeps the note and reports it
  (`Store::update_process_definition` returns `runs::Below`). The write and
  the clearing are under one lock (`Engine::take_owing`, `Live::looks`), and
  a look clears the note only if no text was taken owing one since it began.
  An update reverted owes no look unless the note was there before it
  (`Started::below`; then `Settled::Reverted`, `gone_back`). Something new
  that writes a text as taken, with steps or `on_update` to run after it,
  goes through `take_owing`; `take_text` leaves the note alone
  (`Does::Put`, `Does::Again`).
- A child's text read by a step before it has the child's turn is read
  again under the turn if the child was given anything meanwhile (see
  [runner.md](runner.md), applying).
- An instance's handlers start a moment after it is written active. No
  handler starts while a carry has retired them (`Listening::retired`, set by
  `trigger::retire`, cleared by a new generation or by `rearm`), and what
  settles a generation's steps starts handlers only while that generation is
  current (`trigger::arm_of`; `Listening::ended`). How long a start was held
  back is measured (`instance.listening_late`).
  Something new that starts handlers because something settled says which
  generation it settled.
- A freshly started handler is not yet in the delivery index
  (`delivery::Index`) for one database question; events emitted before that
  are read from its place, not lost, but are not counted by
  `handler.delivery`. A test that counts deliveries does not count from an
  instance being active.
- Handlers that take turns with each other take what they hear in the order
  it was said, and one event in the order they are written, across a stop
  too ([runner.md](runner.md), how handlers behave): one that comes back
  first takes up what it had under way, and is waited for until it listens
  again, so one whose place moved less is not overtaken by one whose event
  was said later.

## Taking up a step

- An idempotent step that leaves something behind looks for it when done
  again: `emit` for its event (`said_before` in `intrinsic.rs`), `stop` for
  what it stopped. A `set` writes its value in the same transaction as the
  record that its step acted (`runner::state`), so it needs no look.
  Something new that changes instance state goes through `Engine::set_state`
  naming its record; never a "who set last" mark.
- What keeps nothing as it goes and is begun again by the kept step that
  asked for it is the same asking, and finds by that what the run before
  it said (`crates/runner/src/anew.rs`, card mythwright-63). Its run is
  another run of another instance under the same name, so it cannot find
  what it said by its run, as a kept step done again does: a card's round
  begun again said again that its agent worked it. Where a kept step
  taken up after a stop calls a child that keeps nothing (`of_call` in
  `child::start`), the runs that call begins are told the asking (`Anew`:
  the kept run and step, and below it each step that called or spawned
  and the name of what it started, carried as a task-local, `within`,
  `of_run` in `main_begun`). A step's own action there (its first try,
  not for an element, inside a task or around another: `of_step`), and a
  rule that watches it the first time it fires, looks for what the same
  step of a run of the same asking said since the kept step began: `emit` (`said_by_the_asking` in `intrinsic.rs`) and
  `channel.post` (`Channels::said_anew`, through `ActionCx::anew_since`
  and `ActionCx::alike`). Which run was of the same asking is read a
  level at a time from what every run keeps (`runs::Store::asked_of`:
  which step asked, the instance's name; for a spawn, the run of its
  parent), so nothing is written for it, and a run begun the first time
  looks for nothing. Something new an action leaves behind each time it
  is done looks there too. Checked by the simulation counting what is
  said. What a run that
  keeps nothing decides by from what it was handed is read as it is when
  the run is begun again: a step it guards by a row it changes itself
  comes before the change (`said` before `row` in `std/contended`), or a
  stop between the two loses it.
- A behaviour's decision over a list (`each`) is a text's step
  over a list (`for_each`; a task for each item where an item is several
  decisions): what it is over is written with the step as it begins,
  each item as it begins and as it ends (`step_elements`), and taken up
  at the item it was at, with what that item's own steps had done; the
  item's list is the one decided, whatever a later asking would say. The
  plays judge a task's steps done for each item by name, so one that
  ended for an item and began for the next is under way again
  (`stops.rs`). Checked by the conductor's plays of `test/marks`,
  `test/says` and `test/hears`, and by `github`'s case stopped as the
  first of three hundred things said is kept.
- Hooks around a step (`on_start`, `on_success`, `on_fail`, `on_timeout`,
  `on_finish`) and around a run's ending record how far they got
  (`hooks::Around`) in the step's or run's record: which entries ran, and
  how the action ended, recorded before acting on it. Taken up, they go on
  from the next entry; the entry in progress looks for an event it emitted.
  This is written only where such entries exist, never for a run that keeps
  nothing, and read only when taking up.
- Rewriting a step's record (taken up, saving progress, ending) leaves what
  is kept beside it untouched (`runs::put`), except the write that begins a
  new try, which clears it. Something new kept in a step's row is preserved
  by that write, never written back afterwards.
- An entry is told it is being done again only where it may have begun: a
  run records that its ending began before the first entry
  (`Around::begin`). Values set by hooks or by a watching rule never mark the
  step as acted (`Call::around`).
- `on_update` (run in the carrying run) and `on_stop` (in no run, so kept in
  the instance's row, `instances.hooks`) are kept the same way
  (`hooks::Around::alone`): begun recorded before the first entry, progress
  after each, a `set` written with the count; an entry whose `when` fails
  records nothing. Taken up, `on_update` continues from its entry with what
  earlier entries set. Something new done as an instance changes hands or
  ends goes through `alone`.
- A step with `on_start` entries is under way from the first of them; its
  action begins when the last is done. Taken up with one still to do, the
  action never began (`Around::starting`), so it is run as new, not refused.
  Taken up with all done, the action may have begun and is redone or
  refused. What the action emitted is searched from after the last start
  entry (`hooks::started`, read by `said_before`). Checked by `started.rs`.
- A `wait` has its place among the journals in the write that says
  `step.started` ([runner.md](runner.md), *Step and run records*), and
  emits `step.waiting` once its action begins. A test emits what a wait is to
  hear only after the wait says it waits (`Rig::started`; `several.rs`).
- A wait taken up after a stop is handed the first thing said since its
  place, which may be long before what was said while the daemon was
  down; a wait begun after it from now would miss the rest. So a wait may
  begin just after what an earlier one heard: `after` is the `place` that
  wait gave back (`{ in, seq }`, the journal it heard the event in and its
  number there), or a number alone, read in the journal the run's project
  keeps. A number alone of an event that is nobody's (kept in the
  factory's journal) was read in the project's where a project keeps a
  journal of its own, and the wait missed what came between.
  A card's own instance in a train waits so, from what it heard last
  (`card.routed`, `train.back`), for what becomes of it. Played by
  `simulated::rerouted`, stopped after each of its waits, and by the
  conductor's `plays::waits::a_wait_begun_just_after_what_an_earlier_one_heard…`,
  under each way the journal is kept.
- A behaviour may end its run with a step still in hand (a train's gates
  that end as a cancel is heard, the shell still running): the end calls
  that step off. Stopped in that moment, the step is written as called off
  and the end is not, and a run taken up with a step called off is
  cancelled still; so it is first asked again (`asked::steps`), and an
  answer that ends is how it ends, as the view its rows make is the one it
  ended on. Any other answer leaves it cancelled. Played by the conductor
  suite's `plays::asked` (`test/either`); before, it failed its instance.

## The simulation

- What a play came to counts each line of the channel as often as it was
  said, and each line of each card's history as often as it was written
  (`observed::said`, `observed::histories`, in `shop_came_to`): counted
  once, a line said twice at a restart was not seen. What a history
  says by design only where the daemon was stopped is left out by
  topic, with why (`card.went_on`, `simulated::WENT_ON`). A person who
  passes a card in review waits for it to say it waits for them
  (`simulated::waits`), not for its move there, after which that is said
  a moment later by chance.
- The simulation takes in what a daemon recorded as it came up, before the
  play was listening (`stop_and_start` in `simulation.rs`), in emitted
  order and before what the daemon emits once the play listens again
  (`caught_up` in `simulation/passed.rs`). Something new the simulation
  reads from a restarted daemon goes through `hooked` and `caught_up`. A
  play given up on reports how it differed from what was expected.

## Shutting the journal at a place

- `Journal::shut_after` makes the journal take nothing after a given place;
  from then its database does nothing more for anyone (`Db::hold`) and every
  caller waits for ever. It is never reopened: `Node::stop` emits one last
  event (`Journal::emit_last`). Only the simulation and `down --at` set a
  place.
- A test that set a place asks that node nothing more until it is stopped
  and started; a request in flight may never be answered. It learns the
  journal reached its place from `Rig::shut(place)`, which waits for
  `Journal::shut()` as long as any event is waited for and fails naming the
  place where it never comes (a bare `shut().await` once hung a gate for 51
  minutes), not from inside the place's own check. The rig's stop, start and
  every request it makes have time limits (`crates/api/tests/suite/rig.rs`:
  `in_time`, `Rig::call`).
- A request whose own event is the place, or one that comes before its
  answer, is raced against `journal.shut()` (`tokio::select!`), never
  awaited: what answers it may read after the place (a card's change is
  answered as its mover may see it, which reads the board again, card
  1126; an apply reads its instance back after its run has begun, card
  1139). What the test needs of the answer it learns from what the journal
  said up to the place (`restarting.rs`: `Seen`). A request of the rig that runs out of time says what it waits on
  where a shut journal holds it: each database that holds back work asked
  after the place, and where that work was asked (`Journal::held_up`,
  `Db::standing`).
- Whatever goes on after a journal may have shut asks it through
  `Journal::unless_shut`, which gives up when it shuts. Checked by
  `crates/api/tests/suite/shutting.rs`.
- A step whose action comes back with the database-gone refusal
  (`ActionError::gone`), where its journal has shut or its conductor was
  halted, writes nothing more and waits (`exec_step`); the refusal alone is
  not enough, since a step on another device may fail with the same words.
  Something new in the runner that records a
  failure checks this first.

## When a daemon has stopped

- A daemon has stopped when its database files are free, not when it has
  asked them to close (`Db::closed`, awaited by `Node::stop`). Every database
  of the node (the factory's, each project's journal, search) is asked to
  close before any is waited for, under one bound (`PUT_AWAY`, a minute). One
  not free in time is reported with what its thread was doing
  (`Db::standing`); `Node::stop` returns that, the daemon prints it, and a
  test rig fails on it (`Rig::stop`). Checked by `given_back.rs`. Something
  new that waits for a database thread reports `Db::standing` on timeout
  and never carries on as if it had finished.
- A node dropped without being stopped asks its databases to close and waits
  for none: a test that starts a node on another's data stops that one
  first.
- A served store stops the same way (`StoreServer::stop`, `put_away` in
  `crates/served/src/store.rs`), and binds its address before opening its
  database, so one that cannot listen opened nothing.
- A daemon has stopped when its address is free too. A program the daemon
  was starting holds copies of its open files until it execs, and gives the
  folder lock back before the listener. So a stopping daemon connects to its
  own address until nothing answers, for two seconds at most, saying so if
  it waits (`let_go_of` in `crates/served/src/listening.rs`, `stop_saying`), with the
  folder still held. A killed daemon cannot, so a daemon starting on its
  folder waits for the address it was served at
  (`folder::served_when_it_ended`, in `listen_at`). Both are Unix only.
  Checked by `listened_with` in the CLI suite's `daemon.rs`. Something new a
  daemon holds that a following start would be refused for is waited for in
  the same two places.
- A node that is dropped gives back what it held, stopped or not
  (`Drop for Begun` in `crates/api/src/begun.rs`, reached last by
  `Node::stop`): what it started is ended,
  and what it follows, its databases and its open logs are closed. Something
  new a node opens that holds a thread, a file or a file watch is released
  there, with a line in `crates/api/tests/suite/given_back.rs`.
- Its memory is given back too: no part of a node may hold another part that
  holds it. What one part installs into another is held weakly
  (`Engine::downgrade`) or holds only what it reads, and a task that follows
  a journal is ended with the node (`Studio::halt`). `given_back.rs` checks
  that journals and the engine are released
  (`journal::Downgraded::is_given_back`); something new that can be held
  weakly is added to it.

## Restarting on purpose

- A daemon never restarts itself; what keeps it running does. The
  `factory.restart` step (`api::restarting`) has the node stop saying it
  should come back (`Node::again`); `serve` exits with 4
  (`restarting::AGAIN`) and `up` starts it again at once. `up` tells each
  daemon it is kept (`serve --kept`, `Config::kept`). A test standing in for
  `up` holds the keeper's lock (`folder::keep`) and restarts the node when
  asked (`Node::asked_again`).
- The step is cut off with everything else and done again by the daemon
  that comes back, which finds it done from that alone (`ActionCx::again`).
  Nothing in it may answer before the stop, and nothing is kept for it.
  Where nothing keeps the daemon, the step is refused before doing anything.
- Before restarting, it waits for what is under way to end, woken by
  `run.finished`, `instance.finished`, `agent.turn.*` and by another such
  step arriving, never by a timer. Something new that is under way and ends
  in none of those is added to `under_way`, or a restart cuts it. Checked by
  the API suite's `restarting.rs` and the CLI suite's `restarted.rs`.

## Stopping on purpose

- A stop is over when nothing has the data folder, not when the daemon says
  yes: it ends what it serves at once, and then lets git end, says its
  agents away, puts its databases away (60 s at most) and lets its address
  go. Each part is marked (`served::started::stopped`), and the daemon's
  last line says where the stop's time went (`  stopped  Stopped in …`).
- `down` on this machine waits for that (`cli::gone`): until the folder is
  free and its keeper has ended, or another daemon has the folder, 90 s at
  most, and fails saying what still has it. Before card 1333 it ended with
  the yes, and a restart that went on from there met a daemon still
  stopping and a keeper waiting on it. A keeper ends with its daemon and
  starts nothing (it says so: `nothing keeps it running now`); an `up`
  started during a stop is refused its folder (`folder::busy`), says so,
  and asks again until the stop is over.
- The program's runtime is given 10 s to end what is still under way on
  its blocking threads (`cli` `main`, `wound_up`), then cut off with a
  warning: dropped, a runtime waits for that work however long it takes.
  Checked by the CLI suite's `stopping.rs`.

## One project's work held

A project's work may be stopped and started again while the daemon goes on (decision 0048, `runner::holding`). It
rests on what a restart does: the project's conductor is halted alone and started again on what it left.

- `Engine::hold` writes the row (`project`/`held` of the project's own journal) with `project.holding` in one write,
  and tells each `AroundHold` (`stopping`). From then its conductor begins nothing: no handler's run, no poll, no step
  of a run under way, no run asked what comes next, no step tried again, nothing applied.
- Then, as a task of the factory's conductor: what behaviours do as they are held (`held` of a meta, ten seconds
  together), and a wait. Under `terminate` it waits for what may not be cut; under `safe`, for that and for all that
  each `AroundHold` says is at work (`at_work`). It looks again each time either journal says something.
- Then the conductor is halted (`standing::HELD`), each `AroundHold` ends what it has at work (`ended`), and
  `project.held` says it is over. Terminate pressed over a safe stop rewrites the row, and the wait hears it.
- `Engine::start_again` writes `project.going_on`. Where it was still being stopped, it waits for what may not be cut
  and halts the conductor, cutting nothing more. It starts the conductor; then each `AroundHold` goes on, and
  behaviours do their `goes_on`. The last write removes the row and says `project.back_on` for whoever started it.
  A daemon finishing an interrupted start makes that same write, without repeating `project.going_on`.
- The press waits for the conductor. If it fails, the runner halts what started and restores the original hold
  with `project.start_failed`. Its `error` gives the person the same reason and retry instructions as the press.
  If that write fails too, the project stays stopped in memory. A daemon restart finds the interrupted start and resumes it.
- Hold and quiet writes change what the conductor remembers through `Writing::once_kept`, before listeners hear
  the event. After `project.back_on` the work reads `on`, or `quiet` if it is still turned down.
- `Engine::hold` asked while it is going on waits until the row is gone, and then holds: a stop pressed during a start
  is no mistake. Only a daemon being stopped meanwhile refuses it, saying so.
- A start passes a held project over. `Engine::finish_holds`, asked once the agents are started, finishes each hold or
  going on that the daemon stopped in the middle of, each beside the others. What a behaviour does as it is held is
  not done again then.
- What is asked of a held project is answered from its rows. What would begin something is refused for a person
  (`Engine::not_held`), and waits where a step of another project asks it (`Engine::begins`).
- **What is let finish** (`Engine::finishes`): an action whose spec says `finishing()` (`place.merge`, `place.gather`,
  `place.send`, `design.publish`, `library.export`, `docs.export`); a program run under one of the project's
  environments; an action that cannot be done twice and has kept no place; and a decision that says `finish: true`. New
  code that leaves something outside half done where it is cut says `finishing()`.
- A step's program is ended and its record says so (`hosting::holding`): taken up, the command runs again from its start.
- An agent's turn that work asked for is ended and written as queued again (`agents::projectheld`); one a person asked
  for goes on (`turns.person`). No restart is counted.
- A step waiting to be tried again is taken up as a restart takes it: it waits its time again, with no try spent.
- A wait counts only the time its project's work went on (`runner::heldtime`): each hold's span is kept with
  `project.going_on` (`project`/`held_spans`, the last 64), and a wait taken up moves its kept time on by the spans
  since it began. What is kept is never the moved time, so nothing is moved twice. A step's limit is counted afresh at
  each try, as over a restart.
- The services the project started are stopped (`hosting::holding`), their names kept first (`services.held` beside
  the factory's rows), and started again as it goes on; not where the hold says `keeps_services`.
- **Quiet** (`runner::quieted`): a row `project`/`quiet` with `project.quiet` in one write, read as a conductor is made.
  A step whose action runs a command (its spec's `runs`) waits before it begins or is tried again, saying
  `step.waiting` with `quiet`. Each `AroundHold` is told (`quiet`): hosting lowers the project's programs and services
  and each begun after (`hosting::quieted`); agents begin no more of its work turns at once than `at_once` says
  (`agents::projectheld`). At its time it is back on by itself (`project.quiet_over`), also after a restart. Agents'
  programs are not lowered yet.
- A new thing that works for a project beside its conductor is an `AroundHold`, told by `Engine::on_hold`.

The runner's `plays/held.rs` holds the project at every place of a play and starts it again, and `plays/choices.rs`
plays both choices, a start while stopping and terminate over a safe stop. The API suite's `heldwork.rs` does it with
a fleet, and stops the daemon while it is held.
