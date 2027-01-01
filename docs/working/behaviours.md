# Settings and behaviours: what replaces the blueprint language

This file is the design for moving the application from its blueprint
language to **settings** (rows, and plain TOML files that mirror them) and
**behaviours** (native Rust for what ships; JavaScript or TypeScript, run
in WebAssembly with no build step, for what agents and users write). It
says what a behaviour is shown and may answer, where the code sits in the
layers, how a behaviour is named, versioned, pinned, loaded live and
raced, which of today's blueprint jobs become settings, the order in which
every shipped blueprint is replaced, how a factory in use is carried
across, what each step's tests are, and what it all costs, measured. Read
it before working on anything that runs a behaviour. Sections 1 to 8 are the design as written before anything
was built (the trial that measured the costs was thrown away, *What it
costs*); what was built, and where it departs, is in the *As built*
sections after them. The people's guide is [../blueprints.md](../blueprints.md). The races, texts and
contract files the *As built* sections name as checks (`rounds_raced.rs`,
`stages_raced.rs`, `contract/lines.txt` and the like) were removed with the
language (*As built: the language removed*): they say what held when each
step landed.

**What people see says blueprint.** A behaviour is called a blueprint
wherever a person or a script sees it: the commands (`mw blueprint`,
`mw help blueprints`), the routes (`/api/blueprints`,
`/api/projects/{id}/blueprints`), every field of the API that names one
(`blueprint`, and a `call` or `start` decision's argument), the events
(`blueprint.loaded`, `blueprint.current`, `blueprint.refused`,
`blueprint.removed`), the measurement `blueprint.asked` and its label, a
package's `blueprints:` and its `blueprints/` folder, a project's
`mythwright/blueprints/`, and the client's Blueprints. The code keeps
`behaviour`: the trait, the crates `behaviour` and `behaviours`, module,
type and field names, the database's columns and kept namespaces, and an
instance's source (`behaviour:<name>@<version>`). A decision's
`behaviour`, as one loaded before said it, and a package's `behaviours:`,
as a build before installed it, are still read.

It was written from the application at `67fab12b`, from earlier
prototypes of a runner of durable actors with behaviour modules in
WebAssembly and of behaviours as pure functions, and from a settings
format worked out on paper first.

## The decision, and the one rule that shapes everything below

The application moves toward settings plus behaviours; the blueprint
language is retired entirely; a factory in use is carried across. The
long-term direction is one durable runtime of our own, owning no more
runtime than is needed. So:

- **No second engine.** A behaviour runs on the conductor as it is: an
  instance, its runs, its steps, its handlers, its pins, its comparisons,
  its restarts. What is new is only *where a run's next steps come from*:
  from a behaviour's answer instead of from a text's list. Folding the
  conductor into an actor model is a later question; nothing here
  depends on it, and nothing here gets in its
  way (a behaviour's interface is the same pure function either way).
- **The runner still knows no process** (`general`). The conductor knows
  a behaviour, a view, a decision and an answer; it never knows a card.

## 1. The behaviour interface

### What a behaviour is

A behaviour is one pure function, `next(view) -> answer`, and a little
about itself (its *meta*). It is asked what is to be done next; the runner
does it, records it, and asks again when anything it waits for has come
back. It keeps nothing of its own: everything it knows is in the view, and
the view is made from what the runner recorded.

This is a pure function, not the `gen_server` shape (`init`, `apply`,
`handle`, `resumed`, `code_change`) an earlier prototype tried. That
shape needs a fold the behaviour writes (`apply`) and a restart path it
writes (`resumed`), and both were where it went wrong: a fold that
changed what an event meant broke every actor that had recorded one, and
a council's panel lost 7 of 7 places by asking again with a shorter
prompt after a stop. With
`next(view)` the runner does both: the fold is the runner's record of
what was done, and a restart is simply asking again.

### Meta

Given once, when a behaviour is loaded (a Rust behaviour's `meta()`; a
script's top-level `var meta = {…}`), checked then, and kept with the
version:

| Field | What it says | Checked at load |
|---|---|---|
| `name`, `version` | What it is called and which meaning this is. A script's version is its content's hash unless it says one | A version is one text: loading other text under a version is refused |
| `takes` | Its settings: each a name, a kind (`text`, `number`, `flag`, `list`, `table`), a default, a sentence and the words a person reads it as (`label`, card 1572; its name where none); one whose words are blueprints it has begun says `offers: "blueprints"` (card 1865); one handed rows whole says which of their cells do, `offers_in: ["does"]` (card 1892); words said there for something else are listed, `words: { does: ["work"] }` | Kinds known; every default fits; `offers` is a word known, `offers_in` a list of names, `words` a list for the setting or a cell. A version named in either is asked for whoever hands it (security.md) |
| `takes_more` | That it may be handed settings beside those it names, and is shown only those it names (below) | A flag |
| `hears` | For a behaviour that stands (a stage, a keeper): what it is begun for, each `{ on, where, turn }` (a topic, plain equalities on the event's fields, the key it takes turns by) | Topics are events the program emits; `where` is equalities only |
| `does` | The actions it may decide, by name; one written `"code.run?"` it uses only where it is here (`Meta::optional`) | Each is an action of the registry, but for one it uses only where it is; the principal it will run as holds what each needs; what one it uses only where it is takes is granted by the rest of what it holds (`Engine::needs_of`), since it may come after whoever loaded it vouched; deciding one not here fails that decision with `behaviour::not_here` |
| `ends` | The outcomes it may end with (`passed`, `failed`, `undecided`; `on`, `back`, `left`) | Words |
| `words` | Words files it reads (prompts), by name | Each is found and pinned with it, as a blueprint's linked files are |
| `cases` | Optional: views and the answer each must give | Each is run at load; one that differs refuses the load, with the case named |

A behaviour of the program's own (Rust) gives the same meta, so the
client (a project's Behaviours page, an instance's page) and `mw blueprint show` read every behaviour alike.

**Beside these, what a text could say of itself**, each done
as a text's was:

| Field | What it does | A text's word |
|---|---|---|
| `on_success`, `on_fail`, `on_finish` | What is done as a run of it goes well, fails, and ends however it went: entries `{ "do", "with", "when" }`, filled from the run (`${run.status}`, `${params.x}`, `${state.n}`) | the same |
| `stops` | What is done as its instance stops: actions of `does` or the runner's own (`emit`, `set`, …), each with `with` and `when` | `on_stop` |
| `held`, `goes_on` | What is done as the work of its project is held, and as it goes on (decision 0048): written as `stops`, given ten seconds together, kept nowhere | none |
| `carried`, `on_update` | Applied over, it is carried over where it is, and the entries of `on_update` are done in place of its steps (`${was.state.n}`) | `on_update` |
| `in_place` | Applied over, it takes the other version where it is, nothing run again or done in place of its steps | a text that began as its own did |
| `asked_as_carried` | Carried over, it is asked too: a run called `on_update`, its `by` `on_update`, shown `was` (`version`, `revision`, `state`, `params`), decides what is done in place of its steps | `on_update`'s steps |
| `most_in_hand` | How many decisions may be in hand at once (16 where not said) | `max_parallel` |
| `keeps` | What its instance keeps as it begins (`{ "n": "${params.start}" }`) | `state` |
| `keeps_nothing`, `one_at_a_time`, `env`, `uses`, `holds` | As before | `durable: false`, `one_at_a_time`, `env`, `uses`, `permissions` |
| `labels` | What each of its processes is labelled where a person sees them (`pipeline`, `keeper`, `conductor`), with what a person adds and removes (`PUT /api/processes/{id}/labels`, card 858) | none |
| `process_name` | What each of its processes is called where a person sees it (`${params.pipeline}`), filled from its settings as each is read (`Engine::process_name_of`, the API's `process_name`), so a process running is named as the blueprint says now; none, its blueprint and key (card 901) | none |
| `hears[].every`, `.when`, `.debounce`, `.at`, `.poll` | A handler on a timer; one that begins nothing where its condition (`event.data.n > 0`) does not hold, asked as the event comes and again when its turn comes; one that takes a burst as one run after a quiet | `every`, `when`, `debounce`, `at`, `poll` |
| `hears[].paused` | A handler paused by a condition of the settings (`params.paused`): it takes nothing and keeps its place, so applied again with it not holding it is handed what was said meanwhile | none |

What a text's steps gave as its `outputs` a behaviour says with `said` as
it ends; what a text's `needs` ordered a behaviour orders by deciding the
next once the one before is in its view.

The view shows beside what is above: each decision's
`attempts` and, once ended, `duration_ms`, as its record says them;
`instance` with `name`, `parent` and `device` beside `id`, `key`,
`project` and `target`; `run`, its `id` and `flow`; and, in a run that
carries it over, `was`. Each is what the run's rows and the instance's
row say, so a restart shows the same.

Beside these, a meta may say what the runner does as a run of it fails,
however it fails (`on_fail`: each `{ "do": action, "with": { … } }`, an
action of `does` or one of the runner's own, whose texts may name its
settings, what it keeps and why the run failed: `${params.item}`,
`${state.row}`, `${run.error}`), as a text's `on_fail` did; a script
says it as a Rust behaviour does.

**A setting it does not name is refused** where it is handed one, so a
setting misspelt is said and not passed over. A behaviour called as others
are, with all of what they take (a project's own judge, called as the
judges that ship are), says `takes_more: true` and declares only what it
uses: it is handed only those (`Engine::handed`, as an instance is made or
applied over). That is the behaviour's to say, and not the caller's to
narrow to what each takes: a caller is a behaviour too, which sees no
other's meta, and a runner that dropped whatever a behaviour does not take
would pass over every misspelt setting, of every behaviour.

### The view

What `next` is shown, as plain JSON, and nothing else:

```json
{
  "about": { "card": "shop-12", "role": "reviewer", "seats": 3, "needed": 2 },
  "words": { "review-seat.md": "Review {item}: {title}. {changed} …" },
  "heard": { "topic": "card.moved", "data": { "card": "shop-12", "to": "review" } },
  "kept": { "had": ["shop-9"] },
  "done": [
    { "key": "card", "do": "board.get", "status": "ended", "output": { "title": "…" } },
    { "key": "round-1", "do": "agent.task", "status": "in hand" }
  ]
}
```

- `about`: the settings it was started with, every default filled and
  every reference (`{ var = }`, `{ secret = }` names, never values)
  resolved, as the instance's params are today.
- `words`: the words files its meta names, at the versions it is pinned
  to.
- `heard`: the event this run was begun for (a run of something that
  stands), or nothing (the main run of something started for one piece
  of work).
- `kept`: the instance's kept values as this run began, with what this
  run has set since (today's instance `state`).
- `done`: every decision of this run so far, in the order it was decided:
  its key, its action, `in hand`, `ended` with its output, or `failed`
  with the sentence.

**No clock, no random number, no id, no host call.** A time is something
that happened (an event's data) or a `wait` decided and come back. An id is
in `about` or an output. So the same view always gives the same answer.

### The answer

One of three, read by a function with a table of cases (`behaviour::read`,
below), which refuses anything else with a sentence:

- **Decisions:** `{ "do": [ { "key": "round-2", "do": "agent.task",
  "with": { … } }, … ] }`. Each is one action of the registry or one of
  the runner's own (`emit`, `set`, `keep`, `drop`, `wait`, `start`,
  `call`, `stop`), with its arguments, checked as a step's are
  (`runner::check_args`). A key is unique in the run (1 to 80
  characters). A decision whose key is already in `done` is not done
  again: it is waited for if in hand, and its output is in the view if
  ended. So an answer may name everything the behaviour wants so far;
  only what is new is begun.
- **Nothing new:** `{ "do": [] }` (or `{ "wait": true }`): wait for what
  is in hand. An answer of nothing new with nothing in hand is a fault,
  refused ("it waits, and nothing it asked is in hand: it would wait for
  ever").
- **The end:** `{ "end": "passed", "said": { … } }`: the run ends with
  that outcome (one of `ends`), and `said` is its output, which is what a
  `call` of it returns and what its instance's `outputs` were. What a
  stage hears of a review (`review.passed`, …) is decided as an `emit`
  before the end, as the shipped review emits it today.

**What a decision may say beside its action** (all a text's
step could say, read by `behaviour::read` and `behaviour::around`, and
done as a text's step was):

| Field | What it does | A text's word |
|---|---|---|
| `with` | What the action is done with. Handed on as decided, `${` and all, unless `holes` | `with` |
| `holes` | `with`, `as`, `device`, `env` and `labels` are filled as the step begins from the run's `params`, `state`, `event` (`${state.n + 1}`, in the expression language of `runs::expr`), and a `set` works out what it sets again when its turn comes | every `${ }` |
| `must` | The run fails where this does; otherwise a failed decision is shown in the next view | not `allow_failure` |
| `timeout` | How long its step may take (`2m`) | `timeout` |
| `retry` | `{ "max", "backoff", "factor", "max_backoff" }`: tried again where it fails | `retry` |
| `on_start`, `on_success`, `on_fail`, `on_timeout`, `on_finish` | What is done as its step starts, goes well, fails, runs out of time, ends: each `{ "do", "with", "when" }`, filled from the step (`${self.error}`); as it fails or runs out of time an entry may be `retry`, `continue` or `fail` | the step's hooks |
| `recoveries` | How many times at most an entry of `on_fail` or `on_timeout` saying `retry` sends the step back for another go: 2 where not said (`runner`'s `MOST_RECOVERIES`), so an agent that keeps answering retry cannot loop for ever; a behaviour hands it from a setting of its own where people are to change it (card 720) | none: the runner's two |
| `watch` | Rules while it runs: once `after` so long, `every` so often, or on a line it prints (`log`); each `emit`s an event or does an action (`do`, `with`), `when` a condition holds, and may `fail` the step | `watch` |
| `again` | Done again from its start where a restart came in its middle, though its action does not say it is safe to | `again: true` |
| `finish` | Let finish where its project's work is stopped meanwhile, since cut half way it leaves something outside half done (decision 0048) | none |
| `when` | A condition asked as the step begins (`state.n > 2`); where it does not hold the step is passed over | `when` |
| `each` | Done for each of a list: an action, a `start` or `call` for each (each child as its item says `as`, or `<key>#<position>`), or (`do: each`) a list of decisions for each item, any but another list | `for_each`, a task |
| `device`, `env`, `labels` | Where it is done, what its program's environment holds beside the run's, what it is measured under | the same |
| `measure` | A name its step's time and outcome are measured under too | `measure` |
| `code` | What its failure is called, beside why (`error.data.code`) | `else` |
| `description` | What it is for, shown with its step | `description` |
| `desired` | The state its step is meant to reach (card 904): `says` (in at most 300 characters), and as may be `check` (a path of its output there once it is reached), `by` (how long, from its beginning) and `waits` (for a person or an event: never stuck). Nothing the runner does: kept with the step and read where a run is read alone (`runs::track`) | none |

And two more of the runner's own: `end` (`{ "status": "ok" | "failed",
"reason" }`), which ends the run where it is done, inside a list too;
and `noop`.

At most 16 decisions are in hand at once and 256 are made in one run;
past either the run fails, saying which (16 and 64 in an earlier
prototype, with room for a council's rounds here). What is done for each
of a list is one decision however long the list (`each`: *As built: what
is done for each of a list*),
so these bound what one run's view and answer grow to, not how much work
a run may carry.

### Why answers must be pure decisions

- **A restart re-asks and gets the same answer.** Every decision is a step
  of the run, named by its key, begun in one write and ended in one write
  with its output, as a text's step is today (`steps.began`, the held
  endings of `runner::holds`). A daemon stopped anywhere comes back,
  takes up the steps that were in hand as it takes up any step (told
  `again`, from its checkpoint: *Taking up a step* in `restarts.md`),
  makes the view again from the rows, and asks again where the stop came
  before the asking that was due was answered. Where it came after, with
  that asking's answer in hand and nothing ended since, it is not asked
  as it comes back but when one of what it has in hand ends, as it would
  have been had it not been stopped: the view then, that asking's with
  what it decided in hand, is one a run never stopped is never shown
  (`runs::asked::answered`; each decision's record keeps how many had
  ended when it was decided and how many its asking began, `asked`). A
  reminder that read its `wait` in the view as over, in hand or not, told
  as the daemon came back two hours early (card 889). The rows are what
  they were, so the view is what it was (or one where a step in hand has
  since ended), so the answer is what it was: nothing done is done again,
  and what was in hand is asked once more, never more. That is the
  runner's rule, now held for a behaviour by construction, with nothing
  the behaviour writes for it. A run whose decisions were made by a
  program from before `asked` was kept is asked as it comes back, as it
  always was.
- **The asking itself writes nothing.** It is a decision of the runner's,
  held as a `deciding` action's record is (`RunCx::hush`): what an answer
  sets off is written with the first step it begins. A card's cost goes
  down, not up (*What it costs*).
- **It can be tested as a function.** A behaviour is a table of cases,
  views in and answers out, as every deciding block is today
  (`deciding`'s suites), whether it is Rust or a script. A script can
  carry its cases (`meta.cases`), run at every load.
- **It can be raced and replayed.** Two versions handed the same view can
  be compared answer by answer (a shadow race needs no agent at all).
- **It needs no sandbox for effects.** Nothing it does reaches anything:
  it hands back data. The wall is only around what it may compute
  (fuel and memory), not around what it may touch.

What a behaviour may not rely on: being asked once per change (it is asked
again after a stop that cut an asking short, and whenever a step ends); being asked at a time; any
order of two steps in hand ending; anything kept between two askings but
the view. A script that keeps something at its top level between calls
does not get it back (each call is a fresh instance; *Fresh or warm*).

### Errors, fuel, time and memory

| What goes wrong | What is said (the run's `reason`) | Bounded by |
|---|---|---|
| It throws | "its `next` threw: TypeError: cannot read property 'votes' of undefined (at next (function.mjs:31:12))" | |
| It runs out of fuel | "its `next` ran out of fuel (400,000,000 instructions) and was stopped" | Fuel: every instruction spends it; a fresh call is given 400 million (the engine starting takes some 3.4 million of it) and 1,000 for each byte of its view (below), a call of a behaviour of the factory's own may be given less by its settings |
| It grows past its memory | "its `next` asked for more than 64 MB and was stopped" | The store's limiter (`modules::held`, in place of `wasmtime::StoreLimits`, so that the growth stops the call at once and says why): an instance's memory is held to 64 MB |
| It runs past its time | "its `next` ran for more than 10 seconds and was stopped" | The epoch and its one thread (`modules::held`), below |
| It answers what cannot be read | "it answered `{"do": [{"key": "r2", "do": "agent.tsk"}]}`, and `agent.tsk` is no action here; it may decide: agent.task, board.get, …" | `behaviour::read`, with a case for every sentence |
| A Rust behaviour panics | "its `next` failed: index out of bounds (crates/behaviours/src/review.rs:88)" | `catch_unwind` around the call |
| The daemon stops while it is asked | Nothing: it is asked again after the start | |

**Reading the view is given fuel beside a call's own.** A script is
handed its view as JSON and reads it whole before `next` is asked: some 81
instructions a byte for one long text (an agent's answer), 108 for JSON
kept as text, 392 for many small values, and nearly twice as much where
one letter of it is beyond ASCII, which makes all of it read wide (157,
184, 468; `modules` suite, `costs.rs`). So each call is given 1,000 a byte
of what it is handed
(`modules::script::READING`) beside its own 400 million, and what its
steps gave, however long, is never what runs it out: its own fuel is for
what it does. What it writes is its own to pay for, and an answer carries
nothing long: a decision passes on what a step gave by naming it,
`{ "$output": "<key>", "at": "<path>" }` (a path of names and places in a
list, `data.files`, `files.0.after`), and the runner puts that there as
it reads the answer (`behaviour::passed`, in `read`): a name of a step
not ended, or of nothing, refuses the answer with a sentence. What a call
spent is measured (`blueprint.fuel_count`, beside `blueprint.asked`), so a
blueprint near its fuel shows before one runs out. `std/design` 1 carried
a site's worth of files through `next` once a call and ran out after its
designer's ten-minute turn (card 813, design.md *Agents*).

**Time is bounded by fuel, and by the world's clock behind it.** A call
asks the host for nothing while it runs, so how long it takes is mostly
how many instructions it runs, and fuel bounds that. The host holds each
call to a time on the world's clock as well (`modules::TIME`, 10 s; "its
`next` ran for more than 10 seconds and was stopped"), for what fuel does
not count: a host slowed down, an engine stuck between two instructions it
counts. It is held by `wasmtime`'s epochs without a ticking thread: one
thread for the program (`modules::held`) waits only while a call is in
hand, and only until the earliest deadline of those in hand, being told of
each call as it begins and ends; a program that asks no behaviour has no
such thread (a row in *Being told, not looking*, `docs/architecture.md`).
Every asking is measured (`blueprint.asked`: how long, which version,
under which way; `blueprint.fuel_count`: how much fuel) so a slow one shows. A call runs on a
blocking thread (`spawn_blocking`), never on the conductor's tasks, so a
slow behaviour holds up only its own run.

**What a failure does to the card.** A failed asking fails the run, as a
failed step does, with the sentence (`run.failed`, `reason`). What started
the run hears it, as it hears any run fail today: a stage leaves the card
for a person where it is (`card.left`, `why: behaviour`, `words` the
sentence, said in the project's channel), gives back the card's place,
and goes on with the next card. A failure of `next` comes again for the
same view, so the runner never asks again on its own: a thrown error, an
answer it cannot read or fuel run out are given up at once, not after
four tries. What is asked again is only the asking a stop cut short.

**A behaviour that takes the daemon down with it** (a fault of the engine
or of the program, a process killed for memory) cannot loop the factory.
The run row counts how many times it was taken up with an asking in hand
(`runs.asked_again`, grown in the write that takes the run up at a start);
at the third, it is not asked again but failed: "it was being asked when
the daemon stopped, three times running, and is not asked again". That is
the lesson of an earlier prototype on Erlang/OTP (a session that failed
at every start wore OTP's restart intensity out in milliseconds) without counting
lives in memory, which a crashing daemon forgets.

**A version that fails often** is not taken out of use by the runner (each
card's failure is its own, and leaves only that card); `mw blueprint show
<name>` lists each version with how many runs it ended, failed and why,
and a comparison counts a failed run under its way (`came: failed`).

### Fresh or warm

A script's call is a fresh instance of the engine each time: started,
handed the view, asked, thrown away. Nothing a call leaves in memory is
there for the next, so the view is all a call has. That is what makes
`next` pure whatever the script does. A warm engine (started once a
thread, the script run once in it, called many times: `modules::warm`) is about seventeen times cheaper a call but keeps whatever a
script puts at its top level. Card work asks a behaviour a handful of
times a card, where a fresh call's half a millisecond is nothing beside an
agent's turn, so card work is always fresh. Warm calls are for a
behaviour asked thousands of times a second (rules of a swarm) and
need their own guard; none is planned here.

### Two kinds, one interface, ported from an earlier prototype

As in an earlier prototype's host, a behaviour loaded while the
daemon runs is one of two kinds, and either is a `behaviour::Behaviour`
like one written in Rust:

- **A script** (`modules::script`): JavaScript text (or TypeScript,
  stripped) defining `function next(view)` and `var meta = {…}`, run by
  the one prebuilt engine in WebAssembly. Loading compiles the text to the
  engine's bytecode once (`compile-src`); each call is a fresh instance
  (`initialize-runtime`, then `invoke`), handed the view as JSON on its
  standard input and writing its answer as JSON on its standard output.
  The prototype's `DRIVER` is kept, with its switch over `init`, `apply`,
  `handle`, `resumed`, `code_change` replaced by two calls, `meta` and
  `next`, and its `host` object gone (there is nothing to ask the host).
- **A module of its own** (`modules::module`): WebAssembly from any
  language, which exports `memory`, `alloc(len) -> ptr`, `meta() ->
  packed` and `next(ptr, len) -> packed`, every value JSON text in its
  memory, an answer's place packed as one `i64` (where it begins shifted
  up 32 bits, and how long it is), exactly the prototype's
  convention. Its imports are only `json.get`, `json.set` and `json.is`,
  for a language with no JSON of its own; the prototype's `actor.record`,
  `act`, `post`, `keep` and `log` are gone, since a behaviour decides and
  the runner does.

Kept from the prototype as they are: `modules::engine()` (one
`wasmtime::Engine` a program, fuel on), `modules::compiled(bytes)` (each
module compiled once a program, by its hash), `modules::system` (the
engine's WASI calls answered with nothing of the machine's: input is the
view, output is kept, the clock says 0, random numbers are the same each
call, no files, no environment), `modules::warm` (not used for card work),
the sentences of `crashed` (out of fuel, trapped, failed), and the
engine's file and its `README.md` (`crates/modules/engine/`). What
changes: no `actors` dependency; the `Asked` list and `done` go; a
`StoreLimits` of 64 MB is put on every store (the prototype had none); the
trait implemented is `behaviour::Behaviour`.

### The names to build with

| Crate | Name | What it is |
|---|---|---|
| `behaviour` | `trait Behaviour: Send + Sync { fn meta(&self) -> &Meta; fn next(&self, view: &serde_json::Value) -> Result<serde_json::Value, Failed>; }` | Every behaviour, Rust or loaded |
| | `struct Meta { name, version, takes: Vec<Setting>, takes_more, hears: Vec<Hears>, does: Vec<String>, ends: Vec<String>, words: Vec<String>, cases: Vec<Case>, on_fail, … }` | What a behaviour says of itself (section 1, *Meta*) |
| | `struct View { about, words, heard, kept, done: Vec<Done> }`, `struct Done { key, does, status: DoneStatus, output, why }`, `enum DoneStatus { InHand, Ended, Failed }` | What `next` is shown; built by `runs::asked` and serialized |
| | `enum Answer { Do(Vec<Decision>), End { outcome, said } }`, `struct Decision { key, does, with }` | What an answer is read as |
| | `fn read(meta: &Meta, view: &View, answer: &Value) -> Result<Answer, String>` | Reading an answer, or the sentence that refuses it; with a table of cases |
| | `struct Failed(pub String)` | Why an asking failed, as a sentence |
| | `trait Behaviours: Send + Sync { fn find(&self, name: &str, version: Option<&str>) -> Result<Arc<dyn Behaviour>, String>; }` | What the conductor is handed to find one (`Engine::set_behaviours`) |
| | `trait Loads: Send + Sync { fn load(&self, kind: Kind, source: &str) -> Result<Arc<dyn Behaviour>, String>; }`, `enum Kind { Script, TypeScript, Module }` | What loads a kept text as a behaviour (`modules` implements it; `sandbox` and the factory's keeper are handed it) |
| | `const MOST_IN_HAND: usize = 16`, `const MOST_DECIDED: usize = 256`, `const ASKED_AGAIN: u32 = 3` | The bounds of section 1 |
| | `Decision.each`, `mod each` (`items`, `parts`), `const MOST_EACH: usize = 100_000` | A decision over a list (*As built: what is done for each of a list*) |
| `modules` | `fn script(source: &str, fuel: u64) -> Result<Arc<dyn Behaviour>, String>`, `fn module(bytes: &[u8], fuel: u64) -> Result<Arc<dyn Behaviour>, String>`, `struct Loader` (implements `Loads`), `script::FUEL` (400,000,000), `MEMORY` (64 MB), `engine()`, `compiled()`, `system`, `warm` | The WebAssembly host |
| `runs` | `mod asked`: `fn view(about, words, heard, kept, steps: &[StepInfo]) -> View`, `fn fresh(answer: &Answer, view: &View) -> Vec<Decision>` (what is new), `fn step_of(decision: &Decision) -> runs::model::Step` | The pure half of an asked run |
| `runner` | `mod asked` (`asked::steps`, the third arm of `run_flow`), `Engine::set_behaviours`, `runs::model::Flow::asked: Option<Asked>` with `struct Asked { name, version }` | The one door |
| `behaviours` | `fn register(into: &mut Shipped)`, one module a behaviour (`review.rs` for `std/review`, …), each `impl Behaviour` with `meta()` and `next()` | What ships, in Rust |
| `settings` | `enum Kind { Team, Board, Hosting, Pipelines, Bots }`, `struct Definition { kind, name, version, rows }`, `fn export(&Definition) -> String`, `fn parse(kind, text) -> Result<Definition, Vec<Refused>>`, `fn diff(&Definition, &Definition) -> Vec<Change>`, `struct Refused { line, cell, sentence }` | Section 4 |

Events: `blueprint.loaded` (name, version, kind, by), `blueprint.current`
(name, version), each in `modules`' and `settings`' own `events.rs` as
every event is; `definition.applied` (kind, name, version, by, changes).
Measurements: `blueprint.asked` (took, fuel, version, way). Routes:
`/api/blueprints` (`GET`, `POST` to load), `/api/blueprints/{name}`,
`/api/blueprints/{name}/current`, `/api/blueprints/{name}/try`;
`/api/projects/{id}/definitions/{kind}` (`GET` export, `PUT` apply,
`POST …/diff`). Commands: `mw blueprint load|list|show|versions|current|try|types`,
`mw board|team|hosting|pipelines|bots export|diff|apply|versions`.

### TypeScript

After JavaScript (the answer at the end), a behaviour may be
written as TypeScript: its types are taken out before
it is compiled, by a stripper of our own in Rust (type annotations,
`interface` and `type` declarations, `as` casts, generics on calls and
declarations), which refuses what it cannot strip plainly (`enum`,
`namespace`, decorators, parameter properties) with a sentence naming the
line. There is no compiler to install and nothing is built: the stripped
text is JavaScript the engine reads. A declaration file of the view, the
answer and every action's arguments is written from the meta and the
registry (`mw blueprint types`), for an editor; nothing checks types at
run time but `behaviour::read`.

## 2. Where it sits in the layers

Four new crates, one new door in the conductor, and nothing of
WebAssembly below `api`:

| Crate | What it holds | Stands on | Lines (estimate) |
|---|---|---|---|
| `behaviour` | The interface as plain values: `Meta`, `View`, `Answer`, `Decision`; the trait `Behaviour` (`meta`, `next`); `read` (an answer to decisions, or the sentence); the TypeScript stripper. Each function with a table of cases | `kernel`, `serde_json` | 900, and as many of cases |
| `modules` | The WebAssembly host: `wasmtime` with fuel and memory limits, the prebuilt engine (`engine/javy-plugin-9.1.0.wasm`, built in with `include_bytes!`), its system calls answered with nothing of the machine's (`modules::system`), a script, or a module of its own, loaded and asked fresh; implements `behaviour::Behaviour` for each (section 1, *Two kinds*) | `behaviour`, `kernel`, `wasmtime` | 700 (an earlier prototype's host is 1,082 with its actors' shape) |
| `behaviours` | The behaviours that ship, in Rust: each a `Behaviour` with its meta and its cases, calling `deciding`'s functions directly as functions (no step for what only decides) | `behaviour`, `deciding`, `typed`, `kernel` | grows card by card (section 5) |
| `settings` | Section 4: the definitions (team, board, hosting, pipelines, bots) as typed rows, their versions, the TOML files, export, diff and apply in one write | `typed`, `studio`, `journal`, `toml` | 1,500 |

The layers, with them (the new crates in bold):

`brand`, `link`, `reader` → `blueprint`, `kernel` → `journal`,
**`behaviour`** → `runs`, `people`, `manual`, `windowed` → `texts`,
`environments` → `runner`, `projects` → … → `studio` →
`deciding`, … → `agents`, **`behaviours`** → `gateway` →
`folders` → `setup`, `served`, **`settings`**, **`modules`** → `api` →
`cli`.

- Each goes on one line of `LAYERS` (`xtask/src/gates.rs`): `behaviour`
  beside `journal`, `behaviours` beside `agents`,
  `settings` and `modules` beside `setup` and `served`.
- **`modules` sits just below `api`** so that only `api` and `cli` can
  take it: the `layers` gate itself keeps `wasmtime` out of every lower
  crate and every lower crate's test program, with no new rule. The
  conductor's, the runs', the agents' and the deciding suites never link
  it, and test a behaviour with one written in Rust.
- **The conductor is handed the behaviours**, as it is handed the
  comparisons (`Engine::set_compared`): `Engine::set_behaviours(Arc<dyn
  behaviour::Behaviours>)`, which finds a behaviour by name and version
  among the program's own (`behaviours`) and the scripts the factory
  keeps (`modules`). `api` installs it at the node's start, before
  `Engine::resume`. With nothing installed, a run that would ask a
  behaviour fails with a sentence, and nothing else changes.
- **The one door in the runner.** Today `run_flow`
  (`crates/runner/src/run.rs`) runs either a text's steps
  (`run_steps`) or what a carry does (`carry::steps`). A flow may now be
  *asked*: `runs::model::Flow` gains `asked: Option<Asked>` (the
  behaviour's name and version), and `run_flow` gets a third arm,
  `asked::steps`, which asks, reads the answer, begins each new decision
  as a step built from it (a `Step` of `StepKind::Do`, its id the key)
  through the same machinery `run_steps` uses (hooks, held records,
  checkpoints, logs, `again`), and asks again as each ends. The pure
  parts go below it: what the view is from a run's step rows, which of an
  answer's decisions are new, and what a run's ending is from an `end`
  (`runs::asked`, which needs no engine, about 350 lines);
  `crates/runner/src/asked.rs` is the rest (about 250).
- **A behaviour's definition is a model, not a text.** An instance of a
  behaviour is given a `blueprint::Blueprint` built from its meta (params
  from `takes`, a handler for each of `hears` whose flow is asked, a main
  flow that is asked, `outputs` from the end's `said`), never read from a
  text. Its `Definition.source` names the behaviour and version
  (`behaviour:std/review@12`). So pins, carries, comparisons, `mw
  instances`, `mw run`, the graph and every play work on it unchanged.
  When the language is gone (section 5, last step) this model is what
  stays of `blueprint`, as the conductor's own `Definition`.
- **`general`**: `behaviour` and `modules` join the crates that may name
  no card, board, stage, lane or fleet. `behaviours` is above them and
  may.
- **`manifests`**: `wasmtime = { version = "51.0.0", default-features =
  false, features = ["cranelift", "runtime", "std"] }` declared once in
  the root (no `wat`, no WASI, no component model, no cache, no threads;
  the trial needed nothing more), with the eleven `opt-level = 3` lines
  for Cranelift's crates in the dev profile that an earlier prototype measured
  (16.9 s to compile the engine unoptimised, 1.6 s optimised), each with
  `debug = false` beside it (a debug program that links it is 29 MB
  larger instead of 76: *What it costs*). Each new
  crate is `test = false` with one suite.
- **`size`**: the conductor has 606 lines of room (14,394 of 15,000).
  Before `asked.rs` goes in, the pins and vouching (`pinned.rs`,
  `vouched.rs`, 503 lines) move to `texts`, which keeps what a conductor
  keeps of texts already (`crates.md`). `runs` has 9,455 of room.

## 3. Naming, versions, pinning, loading live and racing

### How a stage names a behaviour

- **A cell names it.** Where a stage's row names a blueprint today
  (`review`, `proposal`, `does` naming any other word; a `segments` row's
  `does`), it names a behaviour: `review = "std/review"` (the program's
  own) or `review = "council"` (one the project keeps). The cell means
  the same as before; what it finds is a behaviour first, then a text,
  while texts last (section 5).
- **Where a name is found** is `texts::library`'s order, with behaviours
  in it: a project's own (`behaviours/<name>.js` or `.ts` in the
  project's folder, vouched for as a project's blueprint is today, so
  `follow` and `held` mean what they mean now), then the factory's shared
  ones, then the program's own (`std/…`, Rust). As built, a project's own
  is loaded for it rather than read from its folder (*As built: a
  project's own under a name that ships*).

### Versions and pinning

- **A version is one meaning.** A script's version is the hash of its text
  unless its meta says one (and then other text under that version is
  refused); a Rust behaviour's is the number in its meta, bumped as a
  shipped blueprint's was (in `contract/versions.txt`, gone with the
  tests of texts), with its words files' versions beside it.
- **A script is kept by the factory** as a version row of the texts it
  keeps today (kind `script`), so a running instance names its version
  row and keeps running it whatever is loaded since: **pinned per run**
  for what is started for one piece of work (a card's review, a round),
  since that is an instance of its own; **per card** across several runs
  where a comparison holds it (`--per item`), as today.
- **Something that stands** (a stage) is pinned as a tree is today
  (`pinned.rs`): it goes on with the version it was applied with, and
  starts children on the versions it reached, until someone applies with
  `take`. A Rust behaviour of a program since upgraded is not held (its
  code is the running program's); its instance says the version it began
  under, and a comparison's counts split by it (the one loss the
  settings format has).

### Loading live

- `mw blueprint load <name> <file> [--project P]` (or saving the file in
  the project's folder, followed as project files are): the text is
  stripped where TypeScript, compiled to the engine's bytecode, probed for
  `next` and its meta, its `does` checked against the actions and against
  what its runner holds, its cases run; then kept as a version and made
  current for what begins after. Refused, it says why in a sentence and
  nothing changes. Measured (*What it costs*): loading one takes a few
  milliseconds once the engine is compiled.
- **The engine is compiled as the program is built** (`precompiled`,
  `modules::ahead`): `Engine::precompile_module` for the system cargo
  builds for, with no feature of the building machine's processor
  assumed, put in the program's own file with `include_bytes!` and loaded
  with `Module::deserialize` in about 3 ms. Compiled as a program started
  (from 2026-12-01 every daemon did, for what draws a site's topics),
  it was 1.7 to 1.8 s of the 1.9 s a daemon took to be ready. Where the
  build could not compile it (a target of another kind of processor than
  the building machine's) or wasmtime refuses what it compiled, the
  program compiles it as it first needs it, as before. A node measures
  which it was as it starts (`blueprint.engine`, labelled `kind`: `built`
  or `compiled`), and the command line's suite holds a daemon to
  `built`. Nothing is kept in the data folder: what is loaded is part of
  the program, so no file anyone could replace is ever run as machine
  code.
- `mw blueprint list | show <name> | versions <name> | current <name>
  <version> | cases <name>`, and `mw blueprint try <name> --view <file>`
  (one asking, nothing done), each a route under `/api/blueprints`.

### Racing two versions (A/B)

- **A comparison of a behaviour** is a comparison as today
  (`crates/comparisons`, chosen in `child::start`, counting and never
  scoring): its `of` is the name a stage starts (`std/review`), and its
  ways name versions or other behaviours (`--way rust=std/review@12
  --way js=council@4a1c…`, or the blueprint `std/review@11` itself while
  texts last). `way_for` hands back which to start; nothing else of the
  comparisons changes. Shares, rules, `--per item`, `compare show` and
  `compare end --goes` are as today.
- **The race against the blueprint** is a comparison
  whose one way is the shipped text and whose other is its replacement,
  on stand-ins that make each card's outcome known, so that the counts
  must come out the same: the replacement is landed only when they do.
- **A shadow race** (no agent asked twice): the runner may ask a second
  version with the same view and record its answer beside, doing
  nothing of it (`compare start --shadow`); answers that differ are
  counted. This is cheap because answers are pure, and is later work.

## 4. Settings

### What becomes a setting

Rows that say what exists and who does what, with defaults and checks in
Rust, and no logic. Of today's blueprint jobs:

| Today | Becomes |
|---|---|
| `std/fleet`'s four tables, their first rows and its params (`review`, `proposal`, `push`, `fetch`, `base`, `remote`, `key`) | The **team** (`agents` rows) and the **board** (`settings`, `columns`, `stages`, `steps` (today's `segments`), `actions`, `tells`, `chain`), as the settings format has them |
| `std/arrangement`'s `fill` tables (defaults, `rounds` and `most` by `does`, `by_hand` by `merge`, `at_once` least of the role's agents) | Defaults of typed settings, worked out in Rust (`settings`, over `typed::models`); what brings the fleet to its rows is a Rust behaviour (section 5) |
| `std/board`'s columns and fields | The board's `columns` |
| `std/role`, `std/agent` params (model, permission, wall, git, reads, secrets, holds, told) | Team rows; a Rust behaviour brings each row's agents up (`std/agent`) |
| `std/project` (what a project starts with) | A setup: which definitions a new project is given, as rows (`setups`) |
| `std/profile`, `std/environments` | **Hosting** rows (`environments`, as today) |
| `std/table`, `std/docs`, `std/mockups`, `std/topics`, `std/timed-table` (declarations) | Tables declared as rows of the definition that owns them (`typed::Collection`), with no text |
| `std/dispatch`, `std/signin` (rules, asked, never run) | The team's `picks` and a sign-in setting, decided by the program's own Rust; a project's own rule is a behaviour of one asking |
| `std/pipeline`'s triggers, `std/pipeline-at`, `std/pipeline-timed` | **Pipelines** rows (`pipelines`, `pipeline_steps`, `triggers`) |
| `std/flags`, `std/flags-due` | Hosting's `flags` rows (what each flag is; the values stay work data) |
| `std/slot`, `std/store`, `std/log-feed`, `std/site`, `std/watch`, `std/bot` params | Hosting and **bots** rows, each brought about by a Rust behaviour |

Work data stays rows and never a file: cards, `contests`, `entries`,
`features`, a flag's values, secrets' values, comparisons under way.

### The files

As the settings format has them: one TOML file per definition
(`teams/shop.toml`, `boards/shop.toml`, `hosting/shop.toml`,
`pipelines/shop.toml`, `bots/shop.toml`), each starting `kind`, `name`,
`version`; a table per kind of row, a row per `[[…]]`, keyed by `title`;
cells that say their default left out; literal values only, with the three
one-name references (`{ var = }`, `{ secret = }`, `{ from = }`). Where a
cell names a behaviour, it is a name, never code. TOML because it cannot
look like a program, its keys `on`, `yes` and `no` are keys, and a row is a
cell a line; the `toml` crate is in the lockfile already (0.8, through the
desktop window's `system-deps`) and adds no package.

- **The rows are the truth; the file mirrors them.** Each write to a
  definition's rows makes its next version (`definition_versions`: rows as
  JSON, by, at, why), in the write of the rows and their events, and the
  daemon writes the file again into the project's folder from that
  version: exported in a fixed order, so two exports of the same rows are
  the same bytes and a diff is a cell a line.
- **A file changed by hand or by an agent is applied live.** The daemon
  hears the file change (as it hears a project's files now), parses it
  strictly, checks each row as a write would (its table, each cell's
  kind, a behaviour named that exists and takes those settings, every
  role against the team, the writer's scopes for what needs them:
  `command` and `with` need `shell`), and writes every change in one
  journal write with `definition.applied`. It is in effect when that write
  is committed, since stages read their rows when they decide (a row's
  write in effect when it answers, without waiting on handlers).
- **Refused with sentences, nothing half applied:** "boards/shop.toml,
  line 14: the stage `review` says `seats = "three"`, and `seats` is a
  number", "line 22: the step `Tests` names `std/rn`, which is no
  behaviour here; did you mean `std/run`?", "this file was exported from
  version 7 and the board is at 9: version 8 changed `rounds` (Ada) and 9
  added the step `Lint` (shop-architect-1); apply with `--over` to write
  over them". A refused file stays as it was written, and the board's
  page and channel say why.
- `mw board export|diff|apply|versions`, and the same for `team`,
  `hosting`, `pipelines`, `bots`; `mw board apply shop@4` writes version
  4's rows again as the next version.

What the settings format has as blocks a row names (`work`, `review`,
`turn`, `run`, …) are here behaviours a row names (`std/work`,
`std/review`, `std/turn`, `std/run`), so a project may name one of its
own in the same cell. Its *doings* engine (1.8) is not built: the
conductor is that engine.

### How work merges: a behaviour a setting names

How a project's approved work is put with the rest is a **named behaviour
chosen by a setting**, never the runner's and never built into a stage. The
runner knows no merge (`general`); the stage that merges knows only the
name its row gives it.

- **The setting.** The row of the stage whose cards are merged (where it
  says `merge = true` today) gains one cell, `merges`, naming the
  behaviour: `merges = "std/merge-each"` (the default, what is done today)
  or `merges = "std/merge-train"`, or a project's own. In the board's file
  it is one line of that stage's `[[stages]]`. Each behaviour's own
  settings are cells beside it, as a review's `seats` are (below).
- **How the stage starts it.** For each card that is to be merged, the
  stage starts the behaviour its row names, as a child keyed by the card
  (`merge-<card>-<arrival>`), and hears what it ends with: `on` (merged),
  `back` (to whoever worked it, with what to put right), `left` (for a
  person, with the sentence). Both strategies have that same shape to the
  stage, so the stage, the comparisons and the restarts treat them alike.
- **Switching is changing the cell.** The card's strategy is chosen when
  it is due to be merged and is the instance started for it, pinned to
  its behaviour and version as every instance is (section 3): a card whose
  merge is under way, or that has joined a train, ends under the strategy
  it began under; every card due after the change follows the new one.
  Nothing is carried over and nothing is drained first.
- **Racing the two on one project first.** A comparison of the merge
  (`compare start --of std/merge-each --way each=std/merge-each --way
  train=std/merge-train --per item`) gives each card one strategy through
  `way_for`, as any race does, and counts what each came to (`came`, how
  long from passed to merged, how many sent back after a merge, how many
  reverted, `place.follows`' `reverts` and `again`). The counts are shown
  side by side and nothing is scored.

**`std/merge-each`: each card merged as it passes.** What `std/merge` and
`std/pass-by-hand` do now, as one Rust behaviour: the card's branch merged
into the project's with `place.merge` (with `bring`, so a branch that no
longer merges is brought up to date in the card's place and the card goes
back told the files), with no lock but the repository's own turn
(`Place::turn`, held for the length of one git command, never across
cards), so cards merge one after another as they pass. Then, where its
settings name one, the project's tests are run on what was merged
(`after = "<command>"`, run as `std/run` runs it, in the project's folder
at the merge's commit). A failure there does what `after_fail` says:
`card` (the default: a new card is added, saying which merge broke what,
linked to the card it follows up, and the merged card goes on) or `revert`
(the merge is taken back as a commit of its own, `place.revert`, and the
card goes back to whoever worked it with the tests' words). What its merge
follows up is said as today (`place.follows`).

**Held for its tests (version 2, card 766).** The tests after a merge run
in the project's folder, so in version 1 a card merged while another
card's tests ran was in what they tested: with `after_fail = revert` a
card whose own work was sound was taken back for the work of the card
merged before it (found by card 763, reproduced 8 times in 8). Version 2
takes a merge whose row names `after` one at a time: before it merges it
stands up the project's pool of one place (`std/pool`, `name =
<project>:merging`, applied at the project's top level under `merging`
with `instance.start`, as the train's keeper is; applied again by each
card, which changes nothing), and asks for the place as a wait for
`pool.granted` begins (`held`, saying `pool.asked` about the card); the
merge, its tests and its being taken back are done holding it, and it is
given back (`given-back`, `pool.released`) once they have said, or by the
pool as the instance ends however it ends (`instance.finished`). Two
other ways were weighed. Running the tests under the repository's own
turn in `place.merge` holds every git of the project (every card's place
made, every agent's commit) for the length of a test run, and an action
cut off by a stop is one that cannot say where it was. Running them in a
fresh worktree misses what git does not keep (`node_modules`). The pool
is a behaviour that stands and keeps who holds its place in its kept
values, so a stop anywhere leaves the place held by the same instance,
whose wait, merge, tests (begun again under `after-again-<n>`) and
taking back are taken up as any step is; the runner knows nothing of it
(`general`). The hold is by project, not by stage, since the tests run in
the project's folder whichever stage merged and onto whichever branch. A
row with no `after` asks for nothing and costs nothing more. With
`after_fail = card` the merges are held the same way, so that a card's
tests see its merge and those before it, never one after it; a merge
after one that broke the tests and was kept still fails them, as before.
Version 1 is kept registered, without the hold, for instances begun
under it (`MergeEach::unheld`), and so are the texts' versions it stood
in for then (`std/merge@6`, `std/pass-by-hand@5`). Version 2 holds, and
stood in as `std/merge@7` and `std/pass-by-hand@6`. Version 3 also takes
`seen`, the commit whoever passed the card looked at (`fleet.md`, *Reviews
and councils*); a row from before the merge cells now starts it as
`std/merge@8` and `std/pass-by-hand@7`. **Not raced**: with no `seen`,
version 3 decides what 2 decided, and with one, 2 refuses it. The train's is
`std/merge-train@3`, on the keeper it had. `std/merge-train@1` merges a card passed by hand as version 1
does. Raced first: the API suite's `mergeheld.rs` races `@1` against
`@2` per card on cards merged one after another, where version 1 was
right, and every card comes to the same; and holds the fault itself,
with the first card's tests held at a named pipe until the second card
has come to an end or waits its turn. The simulation plays it stopped at
each step of the hold (`simulated::mergedheld`).

**`std/merge-train`: a group gathered, gated once, landed together.** A
behaviour that stands, one for the stage (`train-<stage>`), with the cards
waiting to be merged in its kept values; each card's own instance hands
its card to the train (`train.joined`) and waits for the train to say
what became of it (`train.landed` or `train.refused`, naming the card).
Its settings: `size` (how many cards make a train; 4), `wait` (how long
the first card waits for more before a smaller train goes; `"15m"`, a
`wait` decided), `gates` (the command run once on the group, as
`std/run` runs it), `on_fail` (`back`: each card that broke the group is
found and sent back to whoever worked it; `fix`: a card is added for the
role its `fixer` cell names, worked on the train's own branch). Each train:

1. The cards are gathered into the train's own place, cut from the
   project's branch, each card's branch merged in after the last
   (`place.gather`: taken whole or not at all; a card whose branch does
   not go with the ones before it is sent back with git's words, and the
   rest are gathered again without it).
2. The gates are run on the gathered place, once.
3. Passed: the project's branch is brought forward to the commit the
   gates ran on (`place.forward` with `commit`, which `place.gather` gave:
   a fast-forward, nothing merged again; where the project's branch moved
   meanwhile, the train is gathered again onto it),
   sent where the row says `push` (`place.send`), and each card is said to
   be merged (`train.landed`, then `card.merged` with `train`).
4. Failed: which card broke it is found by gathering again without half
   the cards (a decision of the behaviour's, each half a step keyed by
   the cards in it, so a stop finds what was found), and those cards go
   back (`on_fail = "back"`) with the gates' words; the rest go on in the
   next train. Or a card for the `fixer` role (`on_fail = "fix"`), and the train
   waits for it.

**What of `places` stays, as the mechanism both call.** Everything that
touches git stays in `places` as actions, decided nothing by them:
`place.merge` (with `bring`, `places::merged`), `place.gather`
(`places::gathered`), `place.forward` (`places::forwarded`), `place.send`,
`place.head`, `place.changed`, `place.follows` (`places::follows`),
`place.make`, `place.keep`, `place.clear`, and the repository's turn
(`Place::turn`). One action is new: `place.revert` (a merge taken back as
a commit of its own that says which card, refused where something since
depends on it, with the sentence). What goes is only the deciding that is
in `std/merge`'s text today (which word a merge result comes to, which is
`review.verdict` and stays a function the behaviours call).

**As built.** Merging is the core everyone uses, so the two
strategies ship in Rust (`crates/behaviours`: `merge_each.rs`,
`merge_train.rs`, what both share in `merging.rs`); a team's own is
JavaScript, loaded with `mw blueprint load` and named in the same cell.

- **The cells.** `stages` gains `merges` (default `std/merge-each`, filled
  by `std/arrangement`), `into`, `routes`, `after`, `after_fail`, `size`,
  `wait`, `gates`, `on_fail` and `fixer`. The stage calls what `merges`
  names with exactly `std/merge`'s params, and a person's pass with
  exactly `std/pass-by-hand`'s (`hands`, which is `std/pass-by-hand` where
  `merges` is the text, and `merges` otherwise). The behaviour reads its
  own cells from the stage's row as it decides (`record.list` of
  `stages`, the step `row`), so every strategy, the text included, is
  started alike and a race between them is a comparison's way and nothing
  else. A project's own merge behaviour takes those params too (the API
  suite's `merging.rs` has one, `merge-quietly`, in JavaScript). The
  cells are a stage's like any other, so the board's file
  (`<product>/boards/<project>.toml`) says them, a line each, and applies
  them; a `merges` or `routes` that names neither a behaviour nor a
  blueprint there is refuses the file with its line (`settings::named`).
- **The train is two behaviours.** What the stage calls for a card is
  `std/merge-train`, which ends as a merge ends; the train that stands is
  `std/merge-train-keeper`, applied once at the project's top level under
  `train-<column>` by the first card's instance (`instance.start`, which
  is the same apply again for every card after), so the train outlives
  each card's instance. A card's instance hands its card over and waits
  for what becomes of it in one `wait` that says `train.joined` once it
  has its place in the journal; where it waited `wait`, it says
  `train.go` and the train goes with what it has. The keeper takes a train
  in one run of its own, each gathering, gating, halving, forwarding and
  saying a step keyed by what it is of (`gather-1`, `gates-1a`,
  `landed-shop-3`), so a run taken up after a stop decides what it decided.
  Halving: each half is gathered and gated alone, a half that fails is
  halved again, and where neither half fails alone the later half is what
  broke it with what came before; the rest are gathered again and land.
- **A train lands the commit its gates ran on, and no other** (card 1563,
  version 2 of both). Its own branch may move after the gates, by anybody
  who may write in the project's folder or by the gates' own command. Then
  nothing is landed, and each card is left with the sentence that says so.
  Gates that commit leave the branch as they found it. Version 1 lands
  wherever the branch is, and stays for trains begun under it.
- **A card merged by itself is not held so.** `std/merge-each` merges into
  the project's branch first and runs `after` on what that made; nothing is
  tested before. Where that fails, `after_fail` says what is done.
- **`into`: chained trains are configuration.** Both strategies merge
  onto the branch the row's `into` names (the project's own where none):
  the card's or the train's branch is gathered onto `into` in a place of
  its own (`place.gather` with `start`, the project's branch, where `into`
  is not there yet), gated there, and `into` brought forward to it
  (`place.forward` with `make`). Three stages each `std/merge-train` with
  `into = "train/c"`, `"train/b"` and the project's own make the chain C,
  B, A: a stage that lands moves its cards on to the next column, whose
  stage reviews them and gathers each card's own branch onto its `into`.
  Several stages whose `pass` (or router) names one column feed one train.
- **`routes`: where a landed card goes, decided per card.** A behaviour
  asked once for each card that went on, shown the card (labels, the paths
  it changed and how many lines, who made it, what `after` printed) and
  every stage, which ends `{ "to": "<column>" }` or `{ "into": "<branch>" }`
  (the column of the stage merging onto that branch). The default,
  `std/next-column`, says the row's `pass` and is not asked at all, so a
  card with no router costs nothing more. A team's router is JavaScript
  (`merging.rs` has `hotfix-first`). It is asked as a `call` keyed
  `route-<card>` in the card's own run, so what it answered is a step of
  that run: a restart takes the card up the same way, and a rule changed
  since does not move a card already routed.
- **A card moved away while it waits.** The keeper hears its column's
  moves: a card moved out of it while it waits for a train is taken out of
  those waiting and its own instance told (`train.left`, `why = moved`),
  which ends having merged nothing; a card already riding a train whose
  gates run goes on with it and lands or goes back with the rest.
- **Re-routing a card by hand** (`mw board route <card> <stage> [--why
  TEXT]`, `POST /api/board/items/{id}/route`): a card riding a train whose
  gates run is never moved in the middle of it. What was asked is said
  (`card.routed`, who and why, one write); the card's own instance, which
  waits on its train, hears it, keeps it as a step of its run (so a stop
  takes it up exactly) and goes on waiting, and once its train lands the
  card goes there and no router is asked. Any other card is moved there
  at once, the move saying who and why (one write with its event); one
  waiting for a train in the column it leaves is taken out of the train.
- **A routing rule changed for cards already routed**: the
  row's `reroute` says what a change of its `routes`, or a new version of
  the router it names (`blueprint.current`), does to the cards the stage
  routed already. `new` (where nothing is said): nothing; only cards
  routed from now follow the new rule. `waiting`: each such card in no
  train is asked the rule again and, where it now says another stage,
  sent there. `unlanded`: also each in a train still gathering, which is
  taken out of it by the move, as a card moved away is; and each in a
  train whose gates run is never moved in the middle of them, but told
  (`card.routed` with `rule`, the stage's column), so that its own
  instance asks the rule again once its train lands and goes where it
  says (on as the train's own stage says where it says here), or once its
  train is cancelled and it gathers again, and is moved then. The stage
  (`std/reviewing`, taking its row in as `row-reroute`, or hearing the
  router's version as `rerouted`) starts `std/reroute`
  (`crates/behaviours/src/reroute.rs`) as a child keyed
  `reroute-<column>-<seq>`. Which cards are the stage's is what each
  card's row says of how it came where it is (`moved`): moved from the
  stage by what it runs, and in a column some stage has, not its `fail`;
  or sent on by an earlier rerouting of the same rule, whose move says so
  (`reroute::note`, `marked`). Where a card is is read with
  `instance.live` (the instances alive in the project under a key: its
  merge, `merge-<card>-`, and the train's kept `waiting` and `riding`):
  one being merged by itself where it is, or landed and not yet sent on
  by that stage, is left to that stage's own rule. Each card is a few
  steps keyed by it, the rule asked (`route-<card>`), `card.routed` said
  (`why: rule changed`) and the move (`routed to <column>: the rule of
  <column> changed`), each one write with its event, so a stop anywhere
  takes the run up where it was. The row's rule is read as it is when the
  card is asked: a card's own instance reads the stages again
  (`rows-landed`, `rows-back-<n>`). The board's file writes and applies
  the cell, a `choice` the Rust fleet declares among its stages' cells
  (`tables.rs`; the text, which is retiring, does not). Held by the
  API suite's `rerouted.rs` (each mode, a card whose gates run, a
  cancelled train, a new version of the router, the board's file), the
  behaviours suite's `rerouting.rs` (which cards are the stage's, and
  each mode by where the card is), and five plays, one for each way a
  card can be held, stopped at every place of the rerouting, the card's
  merge, its train, its gates and the stage taking its row
  (`simulated::rerouted`).
- **A train cancelled while its gates run** (`mw board train cancel
  <project> <stage> [--why TEXT]`, `POST
  /api/board/{project}/trains/{stage}/cancel`): said as `train.cancel`
  (one write, naming the gates it cuts off as `gates`), refused where the
  train's gates are not running, and where a cancel was said for those
  gates already (`Journal::said`): gates that heard a cancel run on until
  they have ended, and a person asking again meanwhile (one whose answer
  was lost to a stop, the gates ending once the daemon is back) had said
  it twice. One asking at a time is answered for a train, holding a turn
  (`Collections::changing`) from the look to the saying. The
  gates are a child of the train's own (`std/merge-train-gates`,
  `gating.rs`, keyed `gates-<seq>-<tag>`) that runs them and, beside them,
  waits for that cancel: heard first, it ends saying so and the gates are
  cut off with it. The train then puts each card still in it back among
  those waiting, before any that waited, as a train that waits for a fix
  does, and only then tells each (`train.back`, `why = cancelled`): a
  card's own instance, told, may move it at once, and the train takes
  out a card moved away only where it finds it waiting (it judges the
  move as it hears it, before the run ahead of it has ended). Told
  first, a card moved in that moment was passed by as riding, kept
  waiting, and its merge waited for ever;
  halving cut off by a cancel finds nothing. A card's own instance hears
  `train.back` and goes on waiting, but one routed while it rode goes
  where it was routed now (by hand, there; by a rule changed, the rule
  asked again). A run that ends with a step in hand, as the gates' does,
  is taken up as it ended where the daemon stops as that step is called
  off (`restarts.md`, *Taking up a step*).
- **`on_fail = "fix"`**: the card added for the fixer is put in the column
  of the stage whose role the `fixer` cell names (its first column where
  no stage has that role), with `fixes` naming the train's cards, and the
  train's cards wait for the next train with it; it is worked on a branch
  of its own as any card is, and joins the train once it is approved
  (the API suite's `merging.rs`). Asking for a `role` field, which a board
  has not, had failed the train's run.
- **What a merge onto `into` follows up** is read on that branch
  (`place.follows` with `onto`), where each gathered merge says its card
  (`Item:`); read on the project's branch, it found nothing until the card
  reached the last stage.
- **The texts stay shipped** (`std/merge`, `std/pass-by-hand`) as a way
  for a race and for whatever a project's own rows or running instances
  name; they go with the language (section 5, after step 14).

## 5. The order of replacement

*Complete.* Every step below landed, and the language was removed after
them (*As built: the language removed*). The table is kept as the record of what each
text became.

Every shipped blueprint (`blueprints/std/`, 76 texts, 14,061 lines) with
what it becomes: a **setting** (section 4), a **Rust** behaviour that
ships, a **JS** behaviour, or **removed** (what it did is the runner's own
now, or another behaviour's). Each step lands only after a race against
the text it replaces comes out the same (section 7). Lines are the texts'
today (`contract/lines.txt`).

| Order | Blueprints | Lines | Becomes |
|---|---|---:|---|
| 1 | `std/review` | 351 | Rust `std/review`; and `council.js` (an earlier prototype's, 89 lines, as `next`), raced against the blueprint `std/review` on the same cards |
| 2 | `std/lane-round`, `std/work`, `std/turn`, `std/keep`, `std/send`, `std/run` | 1,523 | Rust `std/round` (the list, `most`, what each thing gave handed on), `std/work`, `std/turn`, `std/keep`, `std/send`, `std/run`, each a behaviour a `steps` row can name |
| | `std/through` | 71 | Removed: a behaviour goes through its list itself; no tree a level per thing, no 128-deep cap to meet |
| 3 | `std/merge`, `std/pass-by-hand` | 274 | Rust `std/merge-each` (both texts, and the tests after a merge), raced against `std/merge` and landed as the default of `merges`; then the new Rust `std/merge-train` (no text to replace; `place.revert` comes with the first), raced against `std/merge-each` on one project before any project's row names it (section 4, *How work merges*) |
| 4 | `std/reviewing`, `std/working`, `std/planning` | 1,915 | Rust behaviours that stand (each `hears` a stage's events, takes turns by card), deciding through `deciding`'s functions called as functions |
| | `std/due`, `std/resumed`, `std/segments`, `std/onward`, `std/cleared`, `std/owed`, `std/later` | 512 | Removed: folded into the three (`due`, `onward`, `segments` are what a stage does next; `resumed` is a restart, which is asking again; `later` is a `wait` decided) |
| | `std/looked` | 51 | Removed: a row is checked and refused at the write (section 4) |
| 5 | `std/pool`, `std/cards` | 763 | Rust behaviours that stand |
| 6 | `std/fleet`, `std/arrangement`, `std/board`, `std/project` | 1,623 | Settings (team, board, setups), and one Rust behaviour that brings a project to its definitions (`std/arrange`) |
| | `std/role`, `std/agent` | 366 | Settings (team rows), and Rust `std/agent` |
| 7 | `std/proposal`, `std/proposal-round`, `std/plan`, `std/feature`, `std/feature-round`, `std/features` | 1,710 | Rust behaviours |
| 8 | `std/ab`, `std/contest`, `std/contended`, `std/entry`, `std/judge`, `std/judge-seat`, `std/judge-talk`, `std/judge-scores` | 1,361 | Rust behaviours (a prototype in Rust did these in 1,098 lines); a judge of a project's own is a JS behaviour. As built, JavaScript (*As built: A/B tests and their judges in JavaScript*) |
| 9 | `std/told`, `std/chain`, `std/chain-wait` | 992 | Rust behaviours that stand, over `tells` and `chain` rows |
| 10 | `std/discuss`, `std/discussion`, `std/discussion-turn`, `std/bot`, `std/watch` | 518 | Bots rows; Rust behaviours |
| 11 | `std/slot`, `std/canary-stage`, `std/store`, `std/log-feed`, `std/site`, `std/rolling`, `std/rolling-step`, `std/snapshot` | 639 | Hosting rows; Rust behaviours (`canary-stage` and `rolling-step` folded into `slot` and `rolling`) |
| | `std/profile`, `std/environments`, `std/flags`, `std/flags-due` | 283 | Hosting rows; one Rust behaviour for flags past their day |
| 12 | `std/pipeline`, `std/pipeline-timed`, `std/pipeline-at` | 517 | Pipelines rows; Rust `std/pipeline` (a trigger's run is a run asked of it) |
| 13 | `std/timed`, `std/timed-card`, `std/timed-table`, `std/table`, `std/docs`, `std/mockups`, `std/topics` | 439 | Tables declared as rows; Rust `std/timed` |
| 14 | `std/dispatch`, `std/signin` | 153 | Settings and the program's own rule; a project's own rule is a JS behaviour |
| | **All 76** | **14,061** | |

Of the 14,061 lines, 634 go with nothing in their place (`std/through`, the seven folded into the stages, `std/looked`); the jobs of `std/fleet`, `std/arrangement`, `std/board`, `std/project`, `std/role`, `std/agent`, the hosting texts' params and the rules become rows; the rest becomes Rust behaviours, which a prototype written all in Rust came to at 0.8 to 1.15 lines of Rust a line of text (1,098 for 1,361 in the A/B tests), with as many again of cases.

Why this order: the review is one instance per card that is started by
name and ends with a word, so it is where a behaviour stands in for a text
with nothing else changed (the stage stays a blueprint and cannot tell);
the round is the same shape, larger. The stages come only once what they
start is behaviours, and the fleet's settings once the stages read rows
directly. What is not the fleet comes after, each on its own, smallest
risk first.

**What goes with the texts, beyond their 14,061 lines:** the 65 lines of
`crates/projects/src/fleet.bp` and the 536 of `examples/*.bp` (rewritten as
settings files and behaviours); the packages' blueprints and expressions
(about 3,100 lines of blueprint in six `extension.yaml`s, and some 1,330
lines with an expression), which keep `reader`
until they are settings and behaviours too (the step after 14); then the
language: `reader` (2,558 lines, 802 of tests), most of `blueprint`
(12,185, 5,209 of tests; its model stays as the conductor's definition),
the text half of `texts` (3,898), the step-reading half of the conductor
(templates, expressions, `for_each`, `when`), the plays that watch a
text's words (`held.rs`, `fixtures/words`), and the action wrappers of
`deciding` (11,791) whose only reason was to keep expressions out of texts
(the functions stay, called by the Rust behaviours). A prototype that
took the language out whole came to 114,000 lines fewer net, of which
14,876 were texts and about 65,000 tests; this design keeps the conductor and its plays, so it
removes less of the runner's suite and more stays.

## 6. Carrying a factory in use across

A factory in use is carried by the program it is upgraded to, at its
own `mw up`, played first on a copy shaped like it.

- **What runs keeps running.** A factory's running trees hold the shipped
  texts they reached (`pinned.rs`), so an upgrade moves nothing by itself:
  a review in session, a round in hand and a stage keep their blueprint
  texts, kept in the journal, until they end. That is today's rule, and
  the language stays in the program until the last running instance of a
  text has ended or been carried over (the step after 14 refuses to start
  while any does, and says which).
- **Short-lived instances** (a card's review, a round) are taken up by
  their replacement simply by ending: once its owner takes what ships
  (`mw apply fleet --project P --take`, which the upgrade's notes say to
  run), the stage starts each next one as the behaviour of the same name.
  Each replacement takes the params of the text it replaces and emits the
  same events, so a stage still a text cannot tell (that is what the race
  holds).
- **Instances that stand** (a stage, the pool, the cards' books, `told`,
  `chain`) are carried over in place, by the conductor's carry (`carry.rs`,
  `Engine::reapply`), to a definition whose flows are asked: the instance
  keeps its key, its children and its kept values; its handlers' places
  are written with the new definition (`Taken::places`) so no event is
  heard twice or missed; what the old text's handlers had in hand is
  waited for, as a carry waits now. What the old text kept (`had`,
  `reviewing`, `back`, `came`, `decided`) is handed to the behaviour as
  `kept`: each Rust behaviour that stands has a `taken(version, kept)`
  function with a table of cases made from the kept shapes of every
  version of the text it replaces (they are in `contract/versions.txt`'s
  history), refusing what it does not know with a sentence, and the carry
  is then refused and the old text goes on.
- **Settings** are made from what is there, once, by `mw upgrade` (asked
  by hand, not done at a start): each project's `fleet.bp` params and
  its `agents`, `stages` and `segments` rows become version 1 of its team
  and board, as the settings format says (`listens` and `plans` to the
  board, `picks` to the role, a `review` naming `std/review` dropped as
  the default, one naming the project's own kept as a step at 10). Rows
  that cannot be converted are left, paused, with a note in the channel.
  `mw upgrade --say` says what it would do and does nothing.
- **Agents' turns in hand are found again by their word.** A round or a
  review the upgrade cuts short is begun again as a behaviour whose
  decision keys give the same asking word the text gave (`asking` from
  `go`, `review-<card>-<seq>` and its seat numbers), so the agent's turn
  is found and nobody is asked twice. A behaviour's key for an agent's
  turn is therefore chosen to match the text's word, and the race checks
  it.

**What is running in a factory in use** (one factory in daily use,
counted by blueprint and version, 200 of the 205 instances alive;
nothing else of its data was read):

| Instances | Blueprint and version | Ships now | Taken up by |
|---:|---|---|---|
| 33 | `std/owed` 2 | 2 | Removed (step 4): each ends as it is; a stage that is a behaviour says what was owed as it starts |
| 23 | `std/turn` 8 | 8 | Rust `std/turn` (step 2), found by its asking word |
| 23 | `std/work` 11 | 11 | Rust `std/work` (step 2) |
| 22 | `std/review` 11 | 11 | Rust `std/review` (step 1) |
| 22 | `std/lane-round` 15 | 15 | Rust `std/round` (step 2) |
| 16 | `std/keep` 2 | 2 | Rust `std/keep` (step 2) |
| 16 | `std/through` 2 | 2 | Removed (step 2): ends with its round |
| 16 | `std/merge` 3 | **5** | Rust `std/merge-each` (step 3); these were applied two versions ago and are pinned there |
| 14 | `std/cleared` 2 | 2 | Removed (step 4) |
| 5 | `std/looked` 3 | 3 | Removed (step 4) |
| 4 | `std/due` 2 | 2 | Removed (step 4) |
| 3 | `std/merge` 5 | 5 | Rust `std/merge-each` (step 3) |
| 2 | `std/role` 6 | 6 | Settings and Rust `std/agent` (step 6) |
| 1 | `std/agent` 2 | 2 | Rust `std/agent` (step 6) |

Nearly all are per-card instances (rounds and what a round calls,
reviews, merges, the stage's looks), so nearly all are taken up simply by
ending, and the 16 of `std/merge` at version 3 show that a factory keeps
texts two versions old for as long as anything runs them. **The upgrade
play must take each of these kinds up mid-flight**: its old factory is
made by programs whose shipped versions are these (the program of main
for every kind at its version now; for `std/merge` 3, the program of the
last commit whose `contract/versions.txt` says `std/merge 3`, found with
`git log -S "std/merge 3" -- contract/versions.txt`), and it is stopped
with at least one instance of every kind of the table in hand: a turn
asked and not answered, a round between its work and its keeping, a
review with its seats looking, a merge of version 3 and one of version 5
begun, a `through` between two things, an `owed` with something not yet
said, a `cleared`, a `looked` and a `due` running, and a role and an
agent being brought up.

**The upgrade play**, before anything that touches `crates/` is
installed: the program of main makes a factory
under `target/upgrade/` with a home and data of its own on a port of its
own (7751), shaped like the factory in use (several projects, each with its fleet
and a council laid in by a `segments` row, a review stage, cards in every
column, one card with its round in hand and one with its review in
session, a comparison under way, pipelines and a flag), with stand-in
agents (`--adapter builtin`, `--walls off`); it is stopped with work in
hand; the new program is started on the same data; `mw upgrade --say`,
`mw upgrade`, `mw apply fleet --take`; then checked: every card where it
was, none worked twice, no agent asked twice (each turn's asking word
found), every instance on its old text or carried over or saying why,
`events --topics run.failed,instance.call_kept` empty but for the
stand-in's own sentence, three new cards through the behaviours, and `mw
apply fleet --back` putting the texts back. Nothing of the factory in
use's data is read for it: what "shaped like" needs is a count of its
running instances by blueprint and version (questions, at the end).

## 7. The test plan for each step

For every step: `cargo xtask check --fast`, then the whole gate on four
processors (`CARGO_BUILD_JOBS=4 taskset -c 0-3 cargo xtask check`),
`cargo xtask build-times` where the Rust grew a tenth or a dependency
came in (the `budget` gate asks), and the upgrade play for anything that
touches `crates/`. What each step adds:

| Step | Gates and figures | Plays | Beyond the suites, and the client |
|---|---|---|---|
| The WebAssembly host (`behaviour`, `modules`) | `layers` (no crate below `api` takes `modules`), `manifests`, `general` for both crates; `cargo xtask notices`, with `notices.rs` given the list of what is built in from outside (the engine; *Notices*, section 8); `budget`: `packages` raised from 419 to 474 with the reason, the build figures measured again | None yet: no run asks. The `modules` suite: a script's answer for a view; fresh calls share nothing; fuel, memory, a throw, an answer not JSON, each a sentence; the TypeScript stripper's cases; the system calls answer nothing of the machine's | None |
| A stage's work decided by a behaviour | `general` on `runs::asked` and `conductor/src/asked.rs`; `size` (the pins moved to `texts` first); `costed.rs`: a card whose review is the Rust `std/review` is held to `plain_*` and should come under it; the contract (`offered.txt`) gains the behaviours' routes; `the_steps` for `runs.asked_again` | The conductor's `anywhere` plays get scenarios of asked runs with behaviours written in Rust in the suite: one decision, several in hand, a wait, a child called, an end, a failure, a run taken up three times; stopped after every event, two ways, and `played.txt` written. The simulation (`SIMULATE=everything`): the card plays with the review a behaviour | A whole factory's work played with `review = "std/review"` naming the behaviour, and its load measured against the figures before |
| The council as JS, raced | The `modules` suite: `council.js`'s cases; `costed.rs` `council_*` | The simulation's council play with the council a script: stopped at every place, comes out as one never stopped; a script that throws, runs out of fuel, grows, answers nonsense, each leaves its card with the sentence and the next card is reviewed (four cases, as an earlier prototype had them) | The four council arrangements (argue, critic, relay, panel) as `module` ways (each a script loaded with `mw blueprint load`, and rows), restarts at every turn; the A/B race (below) |
| Settings files | `settings`' suite: export is canonical (export, apply, export gives the same bytes), each refusal's sentence, apply is one write, `--over`; `the_schema_kept` for `definition_versions` | A file applied, stopped after every event: all of it or none | Each kind of change to how work goes, with each `setting` way written as a file; the client's checks for the board's and team's pages (`docs/working/client-checks.md`), and one for a refused file |
| The merges | `places`' suite: `place.revert`'s cases; `general` (no merge word below `behaviours`) | A card merged each way and a train of four, stopped at every place (gathered, gates begun and ended, halved, forwarded, sent): every card merged once or sent back once, never both, the project's branch never holding part of a train; the setting changed with a card under way each way: each ends under the strategy it began | A change "merge as a train" (a row's cell) and its check; the race of the two strategies on one project (`compare show`), with stand-ins whose gates fail on a known card |
| Each replacement | `contract/lines.txt` loses the texts' lines (written by a test since gone; nothing grows); `contract/versions.txt` keeps the texts' last lines and gains the behaviours'; the count of lines by kind before and after | Each replaced text's plays and the simulation's scenarios for it run against the behaviour, at every place, and hold as before (no list of places allowed to differ); the upgrade play | A whole factory's work, the councils, each kind of change, and the cost of 20, 100 and 200 cards (card cost and elapsed against the blueprint's); the client's checks that read runs (the classic client's `scripts/`, the Activity and run pages show asked steps by key) |

**The race against the blueprint, for every replacement.** A comparison
in a factory with a fleet and a review stage (`compare start --of std/review --way
text=std/review@11 --way behaviour=std/review@12 --per item`), twenty
cards each way on stand-ins whose every card's outcome is written in its
script (approve, send back, split, slow), then
`compare show`: the two columns must be the same in `came`, `chose` and
`accepted` (the runner counts and never scores; here the counts are
required to be equal, since the outcomes were fixed). Then the same with
the daemon stopped once at every place of one card (the council test's
restart play). A replacement lands when both hold; until then the text
stays the default and the behaviour is only a way.

**The count of lines** (`contract/lines.txt`, `crates/api/tests/suite/lines.rs`): each replacement lowers
the shipped texts' count by what it took out, and the counts of Rust and
JavaScript it added are reported beside, by crate.

## 8. What it costs

Measured on 2026-11-27 on this machine (32 processors, WSL), once each,
with other workers' builds and suites beside (a load of 13 to 32 on the 32
processors throughout), each run held to one lane of eight processors:
so a figure within a fifth of its other is
the same, and the test times say more of the machine than of the change.
*Before* is the application at `67fab12b`. *After* is a trial branch
(a worktree under `target/trial`, never committed, thrown
away after): the root `Cargo.toml` given `wasmtime` 51.0.0 (`cranelift`,
`runtime`, `std`) and the eleven `opt-level = 3` lines; a crate (called
`scripts` there) of an earlier prototype's `system.rs` and `warm.rs` and a
fresh-instance `next(view)` with fuel and a 64 MB memory limit, the engine
built in; `api` taking it, with one call of it reachable from
`Node::start` behind an environment variable never set, so that the
linker keeps all of it in the factory and in the API suite's program; and
nothing else. Measured by `cargo xtask build-times --clean` (the
`budget` gate's own figures), a script timing `cargo build` and `cargo
test --no-run` three times after touching a file, and the trial crate's
own suite. The raw lines were kept with the trial, which was thrown away.

### Building

| | Before | After | |
|---|---:|---:|---|
| `cargo build -p cli` from nothing (a target folder of its own) | 149.9 s | 146.8 s | The same: `wasmtime` and Cranelift build beside the program's own crates, on processors the build had to spare |
| `build-times`: from nothing (`clean_dev_s`, budget 300) | 161 s | 139 s | The same, with the load lower after |
| The trial crate alone from nothing, `wasmtime` and all (`cargo build -p scripts`, its own folder) | | 51 to 53 s | Three runs; what a first build of the host costs a worker who builds only it |
| `build-times`: a change to `kernel` (`rebuild_bottom_s`, budget 30) | 11.7 s | 16.6 s | |
| `build-times`: a change to `cli` (`rebuild_top_s`, budget 10) | 2.0 s | 3.3 s | |
| `build-times`: the test programs after a change to `kernel` (`test_binaries_ms`) | 16.6 s | 24.9 s | The test programs that link it are larger (below) |
| `build-times`: the runner alone (`rebuild_runner_ms`) | 1.1 s | 1.0 s | The conductor never links it |
| The factory after `crates/cli/src/main.rs` is touched (link alone), three runs | 2.1, 1.9 s | 2.2, 2.1 s | Under a tenth of a second more |
| The factory after `crates/api/src/lib.rs` is touched | 4.0, 4.2, 5.6 s | 5.1, 5.4, 6.0 s | About a second more |
| The API suite's program after its `main.rs` is touched | 11.5, 10.7, 10.4 s | 8.7, 9.4, 9.2 s | The machine, not the change |
| The API suite's program after `crates/api/src/lib.rs` is touched | 11.7, 11.6, 11.7 s | 11.8, 13.1, 14.4 s | About a second more at most |

### Size

| | Before | After | |
|---|---:|---:|---|
| `factory`, release (`cargo build --release -p cli`, thin LTO, one codegen unit) | 70.5 MB | 84.6 MB | +14.1 MB, a fifth: `wasmtime`, Cranelift and the engine |
| Release build of `factory` from where the debug build left it | 389.5 s | 359.7 s | The same (the machine was quieter after) |
| `factory`, debug | 225.2 MB | 301.1 MB | +76 MB: `wasmtime` and Cranelift with their line tables, and the engine (1.3 MB). With `debug = false` beside the eleven `opt-level = 3` lines, 254.4 MB (+29 MB): the host's landing takes that |
| The API suite's program, debug | 299.3 MB | 375.2 MB | +76 MB, the same |
| The CLI suite's program, debug | 230.6 MB | 306.5 MB | +76 MB, the same |
| Packages in `Cargo.lock` (budget 419) | 419 | 474 | +55: `wasmtime`'s 54 and the crate itself |

### Tests

| | Before | After |
|---|---:|---:|
| Every test (`build-times`, `test_run_s`, budget 200) | 277.0 s | 247.4 s |
| of which the API suite | 172.0 s | 151.8 s |
| the runner's suite | 55.0 s | 40.0 s |
| the CLI suite | 28.9 s | 25.9 s |
| the trial crate's suite (two tests that measure, below) | | 8.2 s |

No test of the API's or the CLI's asks a script, so what changed there is
the machine (both runs are over the 200 s budget, which a quiet machine
met at 161.7 s the day before). What the new crates add is their own
suites: each test program that compiles the engine pays its compiling
once (about 1.9 s in a debug build, below), so `modules`' suite and the
API suite's tests of behaviours share one compiled engine a program
(`modules::compiled` keeps it), and the API suite's behaviour tests should
come to seconds.

### What the `budget` gate would say, and what to raise

- `packages = 419` must be raised to **474**, with the reason: the
  WebAssembly host, `wasmtime` 51 with Cranelift (54 packages), for
  behaviours an agent or a person writes, run with fuel and a memory
  limit (`docs/working/behaviours.md`). It is the one figure the trial
  goes over.
- `rebuild_bottom_s` (30), `rebuild_top_s` (10) and `clean_dev_s` (300)
  stay: the after figures are 16.6 s, 3.3 s and 139 s.
- `test_run_s` (200) was over before and after on this busy machine; the
  change adds the new suites' seconds only. The host's landing measures
  again on a quiet machine.
- The card's cost (`[card]`) is not touched by the host; the first
  behaviour's landing measures it with the review a behaviour and should
  lower `plain_*`
  (fewer steps: what only decided is no step).

### Notices

`cargo xtask notices` (which runs `cargo about generate --frozen`, so
fetches nothing) wrote 8,656 lines where there were 8,214: **49 crates
more** in the programs (Apache-2.0 from 5 to 30, MIT from 252 to 276; no
licence outside `about.toml`'s list), every one of the Bytecode
Alliance's (`wasmtime`, `wasmtime-internal-*`, `cranelift-*`, `pulley-*`,
`regalloc2`, `wasmparser` and what they stand on). The tool reported 11 of
them (Cranelift's and wasmtime's small crates) carrying no licence file
and named by their licence's standard text, as it already does for 19
others.

**The JS engine is not in it.** `javy-plugin-9.1.0.wasm` is a binary built
into the program from outside both the crates and the client's packages,
which is all `cargo about` and `node build.mjs --notices` read; and the
file is made from nothing each time, so a line written by hand would be
lost at the next run. The host's landing gives `xtask/src/notices.rs` a short list
of what is built in from outside (the engine: javy 9.1.0, Apache-2.0 WITH
LLVM-exception, which `about.toml` accepts; with QuickJS inside it, MIT,
whose notice goes too), each with its file's SHA-256 so a new engine is
refused until it is read, and has the `shipped` test hold the list to
`crates/modules/engine/`.

### One review decision, asked three ways

The council's decision after a round of three votes (two approve, one
sends back: passed), written once as JavaScript (`next(view)`, 25 lines)
and once as Rust, the view as the runner would build it. The trial
crate's suite, one thread:

| | Debug build (Cranelift optimised) | Release build |
|---|---:|---:|
| The engine compiled, once a program | 1.89 s | 1.25 s |
| The engine compiled ahead and read back (`Module::serialize`, `deserialize`; 4.6 MB) | 2.3 ms | 2.9 ms |
| A behaviour loaded (bytecode made, probed), the engine compiled already | 4.1 ms | 2.4 ms |
| A call, a fresh instance | 627 µs | 562 µs |
| A call, a warm engine | 38.8 µs | 32.1 µs |
| A call in Rust, on the view as a value | 4.8 µs | 1.4 µs |
| A call in Rust, the view read from text and the answer written | 13.7 µs | 3.3 µs |
| Fuel one call spent (the engine started already) | 650,612 | the same |
| A `for (;;) {}` stopped by its 400 million of fuel | 22 to 25 ms | 23 ms |
| A script that grows without end, stopped at 64 MB | 112 to 128 ms, "out of memory" thrown | 123 ms |

Measured again on 2026-12-02, once the engine was compiled as the program
is built, for the least of its kind of processor (on x86-64, nothing past
SSE2) where these were taken with code for this machine's processor: a
fresh call of a small review (the modules suite's `REVIEW_JS`), 200 calls
five times on one thread in a debug build, came to 579 to 612 µs with the
engine as the build compiled it, and 597 to 625 µs with the engine
compiled here with this processor's features, in the same session. The
interpreter the engine is does not gain from them, and the row above
stands.

What that means:

- **A fresh call is cheap enough for card work.** A card's review asks its
  behaviour a handful of times (once as it begins, once as each round
  comes back): a few milliseconds a card against an agent's turn of
  minutes. Warm calls are some seventeen times cheaper and not needed.
- **Rust is two to four hundred times cheaper than a fresh call** (3.3 µs with the view read from text, 1.4 µs without, against 562 µs), and both
  are far under what a step costs to write. That is a reason for what
  ships to be Rust, not a cost of scripts.
- **Loading a behaviour is milliseconds**; what costs is compiling the
  engine. Reading a compiled engine back takes 2 ms instead of 1.9 s, but
  `Module::deserialize` is `unsafe` (it trusts its bytes), which the
  workspace did not allow. The design first compiled the engine when it
  was first needed. Once every start came to need it (2026-12-01, what
  draws a site's topics), that was nearly two seconds of every daemon's
  start, and the exception was taken (2026-12-02): the build compiles the
  engine (`precompiled/build.rs`) and the program loads it with
  `Module::deserialize` in the crate `precompiled`, the one `unsafe` of
  the workspace: every other crate forbids `unsafe_code`, and the `unsafe`
  gate keeps another from coming in unnoticed. No hash of the bytes is
  checked: they are in the program's own file (`include_bytes!`), so
  whoever could change them could as well change a hash kept beside them,
  and checking it would prove nothing. What makes the load sound is where
  the bytes come from (`precompile_module` of the one locked wasmtime,
  from the very file the program runs); wasmtime's own checks as it loads
  are a second line. Nothing is kept on disk.
- **Fuel bounds time well.** 400 million of fuel is about 600 times what
  a council's call spends and stops a loop in tens of milliseconds, so no
  timer is needed.
- **Memory is held.** A script that grows is stopped at 64 MB by
  `StoreLimits`, as a thrown JavaScript error the behaviour's sentence
  carries, and the program is not touched.

## As built: a review decided by a behaviour, and where it departs

The first step built sections 1 to 3's runner side: the `behaviour` crate (the
interface, `read` with its table of cases, `Shipped`), `runs::asked` (the
view from a run's rows, what is new of an answer, the step a decision is
done as, the definition a behaviour's instance is given), the third arm
of `run_flow` (`crates/runner/src/asked.rs`), `Engine::set_behaviours`
(installed by `api` before the node takes anything up), and the
`behaviours` crate with `std/review` (`review.rs`, version 12). What it
departs from above, and why:

- **A bare name finds a text first.** A cell or a step that names
  `std/review` gets the text while the text ships; `std/review@12` (a
  name and a version, `behaviour::split`) names the behaviour, and a name
  no text has finds a behaviour by its latest version. Section 3 says a
  behaviour first; section 3 and 7 also say the text stays the default
  until the race against it holds. Both are kept by naming the version
  until the race lands, when the bare name is to find the
  behaviour first. (It landed: *As built: the race of the review, and the councils*.)
- **What an instance of a behaviour is.** Its definition's source is
  `behaviour:std/review@12`, and its definition is named the same
  (`std/review@12`), so `mw processes`, a run's `blueprint` and what is
  measured say which it is beside the text. Its params are its `takes`
  (a `kind` may also be a word of the language, `int`, so a Rust
  behaviour takes what a text took exactly). What it may use is what the
  actions of its `does` need, and `blueprints:run` for `start` and
  `call`. It keeps whatever it sets: `set`, `keep` and `drop` need no
  declared state.
- **Beside the design, in `Meta` and `View`, each with a default so that
  a script's meta and a view read the same without it:** `Hears.scope`
  (`own`, `fleet`, or the project where nothing is said), since what an
  instance says of itself (`instance.active`) has nothing in its data to
  match by; and `View.instance` (`id`, `key`, `project`), since an
  agent's asking word and what a stage hears a review by are the
  instance's own (a text's `instance.id`, `instance.key`). `Hears.where`
  values may name a setting (`${params.item}`), filled once as a
  handler's `for:` is. A handler of what a behaviour hears is called
  `heard-1`, `heard-2`, … in the order its meta says them.
- **The runner's own decisions** are the eight named, and `measure`,
  `log` and `fail` besides (`behaviour::OWN`). A key has no dot (a step's
  name with a dot is a step inside a task) and no space.
- **A decision that fails does not fail the run.** It is in the next
  view as `failed`, with the sentence, and the behaviour decides what
  that comes to (the text's `allow_failure` everywhere); a `fail`
  decision fails the run with what it says, as a text's failed step
  would.
- **What a step's record keeps** (one table step at the end, `conductor` 22:
  `steps.decided`, `runs.asked_again`): what it was decided as, whole the
  first time it is written in hand (what it is taken up as after a stop,
  `with` and all), and once it has ended its key, its action, its
  `timeout` and what it was handed (`with`, `each`) cut to the owner's
  `received_kept` (16 KB unless said; its largest values first, each made
  `… cut: <n> bytes`, so the row still reads as a decision), written once,
  by the first write that says it settled (`runs::received`, card 904). A
  view shows only its key and action; a run's page shows the rest as the
  step's Received, and whoever the run is kept from is handed its key and
  action alone (`runs::asked::key_and_action`, card 906). A run taken up at a start with nothing in
  hand (so an asking was due or under way) is counted, in a write of its
  own; at the third time running it fails with the sentence of section 1,
  and the count begins again once an asking after a start is answered.
  A run taken up with steps in hand is not counted, so a long agent's
  turn across several restarts is never failed for it.
- **Asked on the run's own task, not on a blocking thread.** A behaviour
  that ships answers in microseconds, and an asking that waited on a
  thread of its own would look like a runner at rest to the plays, which
  go by turns of the runtime and answers of the databases
  (`docs/working/restarts.md`). A script's asking (the WebAssembly host) takes a few
  milliseconds; where that is measured to matter, it goes to a blocking
  thread with something the plays can see waiting on it.
- **`kept`** is what the instance keeps as it is at each asking (the
  instance's state), not as the run began with what it set since: a
  view made after a restart can only read what is kept now.
- **How a run ends.** The `said` of an `end` is the run's outputs, and
  `run.finished` says the outcome (`ended`). A run a behaviour ended
  writes what is held of it with its ending, in the one write.
- **`std/review` calls nothing of `deciding`:** the counting of a
  council's votes is inside `agent.task` (`deciding::tally`), as it is for
  the text; the stages' behaviours (*As built: the three stages in Rust*) are where `deciding`'s
  functions are called as functions. `behaviours` depends on `behaviour`
  alone for now. `std/arrangement` tells only `std/review` what becomes
  of its agents at a restart (`restarting`), so `std/review@12` is given
  its own defaults for `after_restart` and `restarts`, which are the
  arrangement's: the same outcomes, and a named rung's agent (`by`) is
  not handed to it until the bare name finds it.
- **The pins and vouching** did not move whole: what they do that needs
  nothing of the runner moved to `texts` (`texts::held`: a text by its
  version, what is unpinned below an instance, what a part is held to
  above it, what a tree reaches by name), and `pinned.rs` and
  `vouched.rs` in the conductor keep only what asks which conductor
  keeps what or reads what is in its hand. That made 135 lines of room;
  with the door in, the conductor is at 14,638 of 15,000.
- **Not built here:** the `/api/blueprints` routes and `mw blueprint`
  (a loaded script is the host's and the race's to name), `blueprint.loaded`
  and `blueprint.current` (`modules`' and `settings`' events), words
  files for a Rust behaviour (`meta.words` is read into the view, but
  `std/review` asks with `text.put` of the text's own files, so its
  prompts are the text's word for word), and a behaviour's `cases` run
  at load (`Meta::check_cases` is there for a loader to call).

What holds it: `behaviour`'s suite (each sentence `read` refuses), the
conductor's `behaved.rs` (one decision, several in hand, a failure shown,
a throw, a panic and an unreadable answer, the restart cap) and its plays
(`plays/asked.rs`: one decision, several in hand, a wait, a call, one
that stands and hears, one that cannot be read; each stopped at every
place, two ways, and twice, `played.txt`), `behaviours`' table of cases
for `std/review`, and the API suite's `behaved.rs`: a review stage whose
review is `std/review@12` comes to what it comes to with the text on the
same cards (all approve; sent back until left; nobody decides), with the
same verdicts, statuses and every reviewer's prompts word for word. A
card reviewed by the behaviour costs no more than one reviewed by the
text at the same place (`costed.rs`, `behaved_*` in `build-budget.toml`).

## As built: the race of the review, and the councils

**The race.** `raced.rs` in the API suite races `std/review@12` against
the text `std/review@11` through a comparison as anything is raced
(`compare start review --of std/review --per item --way
text=std/review@11 --way behaviour=std/review@12`): six cards, turn
about, on stand-ins whose outcome for each card is written beforehand
(two all approve, two sent back by two of three until left, two nobody
decides). It holds, and is held by the gate:

| Per card | The text | The behaviour |
|---|---:|---:|
| Verdicts, status, reviews begun | the same, card by card | the same |
| Runs of its reviews | 2 | 2 |
| Steps of its reviews | 15 | 10 |
| Events its reviews said | 34 | 32 |
| From ready to settled, the six cards together (debug, a busy machine) | 659 ms | 653 ms |

`compare show`'s columns came to the same in every `came`, `chose` and
`accepted` row (3 cards each; `verdict passed`, `failed`, `undecided`
1 each; `left` 2; `agent.turn approve` 4, `send_back` 2; accepted 1 of
3), but for `after changed_again`, which a later card's merge counts
under the earlier card's way and so goes by the order the cards were
worked in. What a card costs (`costed.rs`, the behaviour named by its
version against the text at the same place) came to 223 events and 222
writes and to no more than the text's; the plain card, now reviewed by
the behaviour, came to 223 events and 217 writes within `plain_*`.

Played at every place (`SIMULATE=everything cargo test -p api --test
suite simulated::`, 2026-11-27, with each line of the channel and of a
card's history counted as often as it was said), every scenario whose
card is reviewed now has it reviewed by the behaviour, and each came out
as one never stopped: a card reviewed and merged 224 of 224 places, the
same with the review left at a restart 224 of 224, sent back and worked
again 298 of 298, waiting for its turn 471 of 471, a board file applied
and a card worked under it 349 of 349, a fleet brought up 418 of 418 and
over a waiting card 404 of 406 (the two it never reached go either way
by design, as before); nothing said twice or lost.

So the behaviour took the bare name:

- **What a name finds** is `Engine::source_named`: a text of the
  project's own by that name; else a behaviour (`name@version`, or the
  name alone for its latest or current version); else the library's
  text; else, for `name@version` no behaviour is, the text of that name
  that calls itself that version. So `std/review` is the behaviour,
  `std/review@11` the text until texts go, and a project's own
  `std/review` still wins. `text_for` and `text_within` (what a row's
  `does` is read as) both go through it, so a segment may name a
  behaviour as it names a text, its params read from what it `takes`
  (`deciding::segments::declared`, through `Engine::behaviour_checked`).
- **A running tree keeps what it reached**: a stage applied before keeps
  starting the text its pins say until it is applied with `take`.
- **The arrangement** says `restarting` for `std/review` and
  `std/review@12` both (version 20), so an agent named by the project's
  chain (`by`) is handed to the behaviour, with the stage's
  `after_restart` and `restarts`; `std/fleet` 32 says what the cell
  means now. Tests that named the instance `std/review` now name it
  `std/review@12`, which is what an instance of the behaviour is called.
- **A comparison's way may name a behaviour**: a version no text has is
  the behaviour's of that name, a name no text has a behaviour
  (`--way js=argue`), and what it starts is named as the behaviour is.
  A way that reads other words for a review's files is checked against
  the text the behaviour stands in for, since it asks in that text's
  own words (`std/prompts/review-seat.md` and the rest).

**Councils as JavaScript.** The council test's four arrangements are
`examples/councils/{argue,critic,relay,panel}.js` (111, 55, 83 and 112
lines), each `next(view)` deciding `agent.task`s and the rest, each
played as a table of cases in the `modules` suite (`councils.rs`), and
found by the runner after what ships among what the factory keeps
(`behaviour::Among`, installed by `api`), loaded with `mw blueprint
load` and named by a `segments` row (`does=argue`). Two changes made
them possible: a failed decision shows what its step said as it failed
(`runs::asked::view`), so a relay can ask another editor than the one
that failed; and the segment's params are what the behaviour takes.
Played as the four arrangements of the council test, each a way loaded
while the factory ran: every case of the four held;
each in effect 2.2 to 2.8 s after it was taken, most of which is the
JavaScript engine compiled at the first load (1.9 s in a debug build),
the daemon going on; the card in hand went the new way in C1 and C4 and
the old in C2 and C3 (its round had begun); and stopped at each of the
24 places (9, 4, 4, 7), it carried on every time. The simulation plays
C1 stopped anywhere (`simulated::argued`, 196 of 196 places as meant,
`SIMULATE=everything`). It found one thing the council test's places do
not reach: stopped after the merge and before the card moved, the review
stage goes through its list again (`std/segments` keeps nothing) and
calls the council again, whose seats are found again by their asking
word only where they are asked in the same words; a prompt with what the
card's place changed was not the same once merged, and the three were
asked twice. So a council's words are made of what does not change once
the card is merged (the card and the rounds before), and the seat works
in the card's place to see the change. The API suite has a
council that throws leave its card with the sentence (`step `one`
failed: its `next` threw: TypeError: …`) while the version loaded after
it reviews the next card (`councilled.rs`).

What the factory keeps current is compiled as the daemon starts, on a
blocking thread and before anything is taken up (`Kept::open`), so a
script's first asking after a start never compiles the engine on a
run's own task; a factory that keeps none pays nothing.

**Left as it is:** the sentence a failed segment leaves in the channel
names its step, not its card, as it does for a text.
## As built: the card's round in Rust

The round is six Rust behaviours in `crates/behaviours`, each with the
name of the shipped text it stands in for, at the version after the
text's last: `std/lane-round` 16 (`round.rs`), `std/work` 12, `std/turn`
9, `std/keep` 3, `std/send` 3 and `std/run` 9. With the race's naming
they have the bare names, so a factory runs them from when this lands;
the texts stay shipped, reached by their versions (`std/lane-round@15`),
for the race, for the instances that run them, and for the language's
later removal. What it departs from above, and why:

- **Each decides its text's steps one after another, under the steps'
  names** (`stepped.rs`): a step whose `when` does not hold is not
  decided; one the text lets fail is read as it came out; one it does not
  fails the run with what the text's run would say (`step `x` failed:
  …`), after the text's `on_fail` where it has one (the round's leaves
  its card for a person). They call the same actions with the same
  arguments, so the events, channel lines and prompts are the text's, and
  `segments.next`, `work.held`, `turn.came` and `work.worked` are still
  decided as steps, not called as functions: what the text asked of them
  is what the behaviour asks. Each calls the next by its bare name, so a
  comparison of `std/work` still speaks for the work of a round.
- **No `std/through`.** The round goes through its list itself: it asks
  `segments.next`, calls what it names under the name the text calls it
  by (`segment-<card>-<nth>`, now directly under the round), asks again
  (`after-<nth>`), until the list has ended. `std/through` stays shipped,
  since `std/segments` still goes through its list with it (until the
  stages were behaviours).
- **It keeps nothing as it goes**, as its texts (`Meta::keeps_nothing`,
  a text's `durable: false`): a round the daemon stopped is begun again
  by the stage's `go`, which finds done what was done and its agent's
  turn by its word. A kept round cost a card 50 events and 24 writes more.
- **A step the text does not let fail is decided as one that `must`
  not** (`Decision::must`): its run fails with it at once, as the text's
  does (`step `x` failed: …`), and what it called is not let fail, so a
  failure is told once, where it stops, as the text's is (decided as
  tolerated, each level was told). What the text does as it fails is the
  meta's `on_fail` (the round's leaves its card for a person), done by the
  runner as a text's hooks are, and what each holds is what its text's
  `permissions` said (the meta's `holds`: `secrets` for a remote's key,
  `shell` for what a round calls).
- **An agent's turn is found again by its asker** as a text's is: a
  behaviour that keeps nothing is named by its key under what started it
  (`agents`' `keeps_nothing`, asking the runner of a behaviour's source),
  so a round begun again after a stop gives its agent's turn the asker it
  had.
- **A tree that reached a text goes on with the behaviour that took its
  place** where what it reached is the text that still ships
  (`Engine::text_for`): a pin holds a tree to what it began with, and a
  stage applied before still has it at its next round. One that reached
  an older text goes on with that.
- **What the runner gained for it:** a decision may carry `env` (a step's
  environment, a secret by name, for `place.make` and `place.send`) and
  `watch` (`{ after, emit }`, filled from the step as it runs, for a
  command run past `warn_after`); a failed decision's view keeps what it
  gave (a command's output); a run failed by what may not fail before a
  stop is failed still when taken up; and an asking is measured under
  `blueprint` (the behaviour's name and version), a label no blueprint
  may give, in place of `behaviour` and `version`, which one may.
- **The race** is `crates/api/tests/suite/rounds_raced.rs`: the same
  cards played twice, once with a comparison of each of the six names
  whose one way is the text's last version, once with one whose way is
  what is written (the behaviours), on a worker whose stand-in reads each
  card's outcome from its title (done, asks, refused): each card's status,
  history, channel lines and prompts, the comparison's counts and the
  agent's turns come out the same, with fewer steps. And a command laid
  into the round with the branch sent comes to the same.

## As built: the three stages in Rust

The stages are three Rust behaviours that stand, in `crates/behaviours`,
each under the name of the text it stands in for at the version after the
text's last: `std/working` 18 (`working.rs`), `std/reviewing` 18
(`reviewing.rs`; 19 since the text took 18 with the merges' `merges`, and
calling what `merges` and `hands` name and sending a card where its router
said, with 18 kept so that a stage begun under it goes on under 19) and
`std/planning` 7 (`planning.rs`), with what they
share in `stage.rs` and the going through a list in `going.rs`. With the
race's naming they have the bare names, so the arrangement's `spawn` of
`std/working` starts the behaviour; the texts stay shipped, reached by
their versions (`std/working@17`, `std/reviewing@17`, `std/planning@6`),
for the race, for instances that run them and for the language's later
removal. A tree that reached a text goes on with the behaviour, as the
round's step made it (`Engine::text_for`), and an instance of a text applied over by
the behaviour is carried, keeping what it kept. What it departs from
above, and why:

- **Each run is the text's handler of the same name.** Each of what a stage
  hears is named as the text's handler was (`Hears.name`: `came`, `go`,
  `decided`), so a run's flow is `on.came` as before, what takes turns with what is the
  text's (each `turn` and `scope` as written, in the text's order, and
  `Meta.one_at_a_time`), and the plays' places and what they let go either
  way are the same. Within a run the text's steps are decided one after
  another under their names (`stepped.rs`), and a handler's `when` is the
  run's first answer, so a run it would not have begun is passed by.
- **What only decides is called as a function** (`deciding::answer`, which
  each such action calls too): `work.due`, `work.ahead`, `work.turn`,
  `work.ended`, `work.left`, `work.away`, `work.came`, `column.changed`,
  `column.wrong`, `place.tidied`. What reads what the stage keeps
  (`review.owed`, `review.over`, `review.decided`, `work.owed`) is still a
  step, so that its answer stands when the run is asked again after
  another card's run has changed what is kept; so is `segments.next`,
  which asks the runner what a named thing takes. A condition on what is
  kept that a text's step read (`left` of `came`, the guard of `ended`) is
  read at the run's first asking only.
- **The row changed where it is.** A behaviour has no `on_update`: one
  that says `carried` (beside the design) is carried over as a text that
  has one, with nothing done then, and keeps the row it last took
  (`row`). What the text's `on_update` did is done by the first run after
  that hears the stage active again (`updated`, before anything else that
  hears it, and nowhere else, so that it is taken in at one place as the
  carry took it, and the look it has done is that run's own): `stage.taken`
  and what it comes to,
  the reviews waiting for a person dropped, `catch_up`, each a step
  `row-…`, with the row kept last. A stage the text was, carried to the
  behaviour, kept no row: it keeps the one it has, and nothing is changed.
- **The small texts are steps of the stage's own.** `std/due` (the look at
  a column, each card said one after another as `look-<n>`), `std/looked`
  (the row checked, `said-<n>`), `std/resumed` (`again-…` of `took`),
  `std/owed` (`board.settle` as the stage hears the daemon start),
  `std/cleared` (`cleared`, `let_go`, `unsaid` of `tidied`) and
  `std/onward` (the move of `after`, handed how often the card had moved
  when it was looked at, so that a move taken up again after a stop moves
  the card once, as `std/onward`, which kept nothing, did). `std/segments`
  and `std/through` are `going.rs`: a reviewing or planning stage goes
  through its list itself, each thing called as
  `segment-<card>-<seq>-<nth>` under the stage, and a step of it that
  fails fails the going through with what the text's run said
  (`step `first` failed: …`), not the stage's run, where the text let it.
- **The texts stay shipped** while the stage texts do, since those call
  them by name: `std/due`, `std/resumed`, `std/segments`, `std/onward`,
  `std/cleared`, `std/owed`, `std/looked` and `std/through` are reached
  by nothing that runs by default, and go with the stage texts. `std/later`
  is not the stages' at all (`std/chain` and `std/pipeline` wait with it).
- **The race** is `crates/api/tests/suite/stages_raced.rs`: a comparison of
  each stage's name made before the fleet is brought up, whose one way is
  the text's last version or what is written, on five cards each planned,
  worked and reviewed (done, asks, refused, sent back until left, done),
  and again on two with rows laid before and after the review and after
  the plan. Each card's status, history, channel lines, every agent's
  prompts and how often each thing was said of it, the comparisons'
  counts and the agents' turns come out the same; the five cards took the
  texts 193 runs, 688 steps and 1,797 events and the behaviours 183, 647
  and 1,729 (with the rows, 177, 617, 1,531 against 147, 546, 1,462).
- **The play of a late look** (`ownround.rs`) said what a late look says by
  holding a fork of `std/resumed` at a gate; the look is the stage's own
  now, so what it says of the card it finds is said by the test while the
  stage's own round has the card, and the card is not taken up as left.

## As built: hosting, flags and pipelines

The rule after section 5 was written: Rust for the core everyone
uses (the card's round, merging, reviews), JavaScript for the rest and
for anything a team is likely to change. Hosting, flags and pipelines are
the rest, so they ship as JavaScript, run by the WebAssembly host; no
measurement asked for Rust (an asking is a few milliseconds against a
service's start, a go-ahead or a pipeline's run).

**What ships as JavaScript.** The texts are `behaviours/std/*.js`, built
into the program (`behaviours::SCRIPTS`) and compiled the first time a
name is asked for (`modules::Scripts`, found after the Rust behaviours and
before what the factory keeps: `Among([shipped, scripts, kept])`), so a
program that runs none pays nothing. Each says its version in its meta
(the one after its text's last) and carries its cases, which run at every
load. A team copies one, changes it and loads it under a name of its own
(`mw blueprint load`).

| Behaviour | Stands in for | Lines (with cases) | Texts' lines |
|---|---|---:|---:|
| `std/slot` 3 | `std/slot`, `std/canary-stage` | 213 | 237 |
| `std/store` 3 | `std/store` | 109 | 113 |
| `std/site` 3 | `std/site` | 88 | 96 |
| `std/log-feed` 3 | `std/log-feed` | 80 | 65 |
| `std/rolling` 3 | `std/rolling`, `std/rolling-step` | 135 | 80 |
| `std/snapshot` 2 | `std/snapshot` | 45 | 48 |
| `std/profile` 2, `std/environments` 2 | the texts of those names | 79 | 82 |
| `std/flags` 3 | `std/flags`, `std/flags-due` | 204 | 201 |
| `std/pipeline` 5, `std/pipeline-at` 3 | `std/pipeline`, `std/pipeline-timed`, `std/pipeline-at` | 384 | 517 |

The texts stay, reachable by their versions (`std/slot@2`,
`std/pipeline@4`) until texts go, so `contract/lines.txt` is unchanged.
What became settings is what the settings files already mirror: a project's `triggers`
(`pipelines/<project>.toml`) and its `flags` (`hosting/<project>.toml`),
declared by the behaviours' `collection.ensure` as the texts did. Slots,
stores and sites are not rows yet: each is applied, and its params are
what it is.

**What the door gained**, each beside the design, each defaulted so a
meta or an answer that says nothing reads as before:

- `Hears.at` (a time of day, which may name a setting: `${params.at}`)
  and `Hears.outside` (only what is said from outside, as a text's
  `outside: true`); `scope: target` for what is attached (`uses:`).
- `Meta.one_at_a_time` (a text's `one_at_a_time`) and `Meta.holds`: what
  it holds beyond what its actions take, which is what something it calls
  may use at most (`std/pipeline` holds what its text's `permissions` said).
- `Decision.device`: the device a step is done on (`std/rolling`).
- **An instance of a behaviour is keyed by its bare name** where nothing
  says its key (`std/slot`, not `std/slot@3`), as the text's instance was,
  so applying the bare name over a text's instance after an upgrade brings
  that instance to the behaviour (played: a slot the text rolled out is
  rolled out next by the behaviour, retiring the text's version). A name
  finds its behaviour's instances (`ProcessFilter::blueprint`), and what
  a project uses lists the bare name (`in_use`), so pages and starts go on
  matching `std/pipeline`.
- **A behaviour keeps what it set across an apply over it** (`initial_state`
  keeps a behaviour's state whole; a text keeps what it declares).
- **A text's call of a name a behaviour answers calls the behaviour**: a
  tree no longer pins the shipped text of such a name when it is applied
  (`check_reaching`), so `std/board`'s `call: std/store` and a project's
  `call: std/slot` reach the behaviours.

**The races**, each the same asking of the text (by its version) and of
the behaviour in one factory, comparing every event said by the instance
and what is below it beside the runner's own, in order, with their data
(`hostraced.rs`, `hostscripts.rs`; debug build, busy machine):

| Race | Runs, steps, events: text | behaviour |
|---|---:|---:|
| Rolling update on one device, then one stopped at its canary | 2, 4, 14; 2, 4, 20 | 1, 2, 8; 1, 2, 12 |
| Slot: two versions, the second promoted unwatched | 4, 28, 83 | 2, 22, 69 |
| Slot: rolled back for want of connections | 3, 25, 68 | 2, 18, 60 |
| Slot: replaced at once | 2, 22, 54 | 2, 15, 50 |
| Flags: told past its day, approved, declined | 11, 27, 57 | 7, 17, 55 |
| Pipelines: by hand, refused, as a card comes to a column | 25, 101, 238 | 19, 55, 162 |

In every one the events, their order and their data came out the same,
and the outcomes and errors (by `kernel::why::reason`) too.

**Played at every place** (`SIMULATE=everything`): a slot rolled out
(`simulated::rolled`, 45 of 45 places as meant, every step of the rollout),
a flag waiting for a go-ahead (`simulated::flagged`, new, 15 of 15), a
pipeline run by hand (`triggering.rs`, 55 of 55).

**Left as they are:** a behaviour that stands is begun for every event
it hears and ends at once where a text's `when:` would not have begun a
run (`std/site` hears every file of the project changing); and
`std/log-feed`'s feed is still a line of the system's shell, as the
text's was (`portable` lists the text's).

## As built: the rest in JavaScript

The rule for what ships: Rust for the core everyone uses, and
JavaScript for the rest and for whatever people are likely to make their
own. So the three groups that are "the rest" (bots and discussions, a
project's tables and documents, and who work goes to) ship as scripts.

**How a script ships** is as hosting, flags and pipelines built it: a file of
`behaviours/std/`, listed in `behaviours::SCRIPTS`, built into the
program and compiled by `modules::Scripts` the first time it is asked
for, found after what ships in Rust and before what the factory keeps.
As the race made names work, a name with a behaviour finds it before the
text that ships under it: so a script listed is the default, and is
listed only once it has been raced against its text. The texts stay
shipped for what is running them, and for a race to name. Every script's
meta carries cases, run at every load (`shippedjs.rs` loads each of these).

**Beside the design, in the interface.** `Meta.stops`: what is done as an
instance stops, as a text's `on_stop` (each an action of `does`, with
what it is done with filled as it stops, `${state.channel}`), since a
stop is no run and nothing is asked then. `View.by`: which of what it
hears a run was begun for (`heard-2`), since two of what one behaviour
hears may both be woken by one event (a watch of one card applied in a
project). And **a run a behaviour would end at once, having decided
nothing, is not begun** (`Engine::passes_by`, asked where a handler
weighs an event): as a text's handler whose `when` does not hold, so a
bot is not a run for every message in the factory, nor a watch for every
line of its project's history. `where` stays plain equalities; the rest
of what a text's `when` said is the behaviour's own first answer.

**Discussions, the bot and the watch.** `std/discuss` 2,
`std/discussion` 2 (with what `std/discussion-turn` did: the turns are a
loop of the one run, keyed `turn-<nth>`, `counted-<nth>`, `next-<nth>`,
each agent asked by the text's word `<root>:<stretch>:<nth>`), `std/bot`
4 and `std/watch` 4. The bot's and the watch's params are their settings,
as an instance's params are; no definition file was made for them.
Raced against their texts through comparisons on the same work
(`racedjs.rs`; a text of the test's own starts each thing so that a
comparison holds for it), each way given every other thing:

| Raced | Per | Things each way | What each way came to |
|---|---|---:|---|
| `std/discussion` | root | 6 | 2 agreed, 2 needing a person, 2 capped; 10 turns, 22 lines in the threads, 6 told; every line the same |
| `std/discuss` | channel | 2 | 2 agreed, 6 lines; the same |
| `std/bot` | name | 3 | a command's words, a command that failed, said back: 6 answers, the same word for word, each where it was asked |
| `std/watch` | name | 4 | one card, a kind, everything, a kind with none: 11 lines, the same |

From a discussion begun to ended, the six of each way together, a debug
build on a busy machine: 201 to 222 ms as the text, 254 to 296 ms as the
behaviour (a fresh call of the engine each asking, about half a
millisecond, and a stretch asks some twenty times).

Played at every place of the behaviour (`discussing.rs`, two agents that
agree; `answering.rs`, a bot asked twice and a watch of a card, each
played also as the text it was, at the same places): each came out as
one never stopped, but where the daemon stopped while a bot's command
ran, which is not run again (it is not safe to run twice) and the bot
says so, as the text did.

**Card times and the tables.** `std/timed` 3 (with what
`std/timed-table` and `std/timed-card` did: the table declared from the
board's columns, by `timed.fields`, as it is applied and whenever the
columns change; a card's row kept as it comes to the last column), and
`std/timed-cards` 1, which fills in the cards done before, a hundred to
an instance so that a project with thousands done stays within what one
run decides. What it hears is held by `where` to the board's moves and
cards added, so it is woken as the text was. `std/table` 2,
`std/docs` 2, `std/mockups` 2 and `std/topics` 3 each declare their
table, the declaration a plain value in the script (what the text's step
said, a row of `typed::Collection` as `collection.ensure` takes it), and
give what the text gave out. Every door that applies them by name (New…
and Table, a project's setup rows, the first topic) is unchanged, and an
instance applied with no key is keyed by the behaviour's name without its
version (`std/docs`), as the text's was, so that applying it again over
one a text made is the same instance. Raced on the same work: two
projects whose cards were moved the same way at the same times on one
clock, one given the text and one the behaviour (a table of a project's
is one a project, so the two ways are a project each rather than things
of one comparison): the same three rows, field for field, and 11 runs
each (the text under 2 instances of its own, the behaviour 1). The four
declarations, applied as the texts and as the behaviours: the same
fields, views, history and folder, and the same outputs. Played at every
place (`timedplayed.rs`): card times applied over a card done before and
two cards done after, and a table, a library and mockups declared; each
came out as one never stopped.

Two things differ, both in what JavaScript is or in what the text got
wrong. A minute worked out as `75.0` is handed on as `75`, since a
script has one kind of number; what a row says is the same. And applied
again, the text went by the columns its first `std/timed-table` gave
(a called child that had ended was not called again), so a column added
since kept no time in a row filled in again; the behaviour reads the
board each time, so such a row says `0` for it.

**Who work goes to, and which sign-in a turn is handed.** These
were texts asked and never run (`std/dispatch` 3, `std/signin` 2), each
saying what the program's order had already put first. Now the settings
are what they were (a stage's or role's `picks`, an agent's `signins`
and each sign-in's `at_once`), the program's own rule is Rust
(`deciding::dispatch::first`, `agents::rule::shipped`: the first that
could take the work; the free sign-in of the earliest choice handed out
longest ago, or wait), and the texts are no longer read for it. A rule of
somebody's own is, first, a text of that name other than the one that
ships, as before (the project's own, vouched for where work is given, or
one put in the shipped one's place); and else a behaviour the factory
keeps called `dispatch` or `signin` (JavaScript, `mw blueprint load`),
asked once by `Engine::ask_once` with what the text was handed as its
`about` and answering with an `end` whose `said` is what the text's
`outputs` were (`take`; `take`, `wait`, `says`). It is shown the project,
so one rule may go by each. One that throws, answers with something to
do, or names somebody not offered has said nothing, and the step's log
says why, as for a text. Nothing decides here that the texts decided:
there was nothing to race but the first of a list, held by the suites
(`given.rs`, `signins.rs`, each with the factory's own rule too).

**Played at every place** (`SIMULATE=everything`, 2026-11-27, `simulated::`
and the plays above, with each line of a channel and of a card's history
counted as often as it was said): two agents that discuss and agree 44 of
44 places as meant; a bot asked twice 32 of 32, as the behaviour and as
the text; a watch of a card 48 of 48, both ways; card times applied over
a card done and two cards done after 55 of 55; a table, a library and
mockups declared 21 of 21. The simulation's own scenarios, now running
these behaviours wherever they come in, held as before: a card worked and
passed by a person 176 of 176, reviewed and merged 224 of 224, its review
left at a restart 224 of 224, sent back and worked again 298 of 298,
waiting for its turn 474 of 474, a board file applied 349 of 349, a
council of three 196 of 196, a fleet brought up 418 of 418 and over a
waiting card 405 of 406 (the one it never reached goes either way by
design), a rollout 57 of 57, a worker that finishes while the daemon is
away and one that goes on without it 176 of 176 each.

The instance of a behaviour is called by its name and version
(`std/bot@4`), which is what a channel that cannot be archived because
something posts in it now names and the side panel and a channel's
list of what runs in it show; the client finds a channel's discussions,
and the settings of what runs in a channel, by either name.

## As built: a table studied as flashcards (`std/spaced`)

`std/spaced` 1 (`behaviours/std/spaced.js`) schedules the rows of any
table for review, as flashcards. It takes the project, the table, the
names of four of its fields (`due`, a date; `interval` and `ease`,
numbers; `grade`, the field a row is graded in; each defaults to that
name), the four words a grade is (`grades`, default `again`, `hard`,
`good`, `easy`) and the zone its days are counted in (`zone`, default
`UTC`; the client's Study layout applies it with the reader's own).

- **As it is applied** the table is made to keep the history of a change
  to its rows (`collection.history`, `{ record.updated: "" }`), where it
  keeps none of that event: a table made from the side panel
  (`std/table`) before card 824 kept no history at all (one made since
  keeps a change to its rows, and is given that as the daemon starts),
  and what the schedule writes is said in it. Nothing else of the table is changed, and words of its
  history it has stand.
- **A row graded** (`record.updated` naming the grade, or a row added; in
  the row's own turn) is read, and where its grade is one of the four its
  next interval and ease are worked out (SM-2 with fixed first steps; the
  rule is written at the top of the script, and its cases are a table,
  `SCHEDULED`, beside six more): again, a day and ease less 0.2; hard,
  the interval times 1.2 and ease less 0.15; good, 1 then 3 days then the
  interval times the ease; easy, 3 days new, else 1.3 times what good
  gives, and ease plus 0.15; the ease never under 1.3, whole days, good
  and easy at least a day more than before, at most 36,500 days. The day
  is asked of `day.after` (`blocks::days`, the factory's clock and
  `behaviour::at::days_from`), since a behaviour has no clock: today in
  the zone, and so many days after. The due day, interval, ease and the
  grade cleared are one `record.update`, whose `worded` (new: a field's
  change said in the writer's words, `kernel::became::WORDED`, carried in
  `record.updated`) says the line: `<bot> studied: good, next in 6 days`.
  Its own write is not heard by it again.
- **A row with no due day is due now**, and is not written: the Study
  layout and `mw study` count it among the due.
- A day is the shortest step, since the row keeps a day: a card graded
  again is due tomorrow, not in ten minutes.

API suite `spaced.rs` (a table made as a person makes one, graded through
every grade in a zone behind UTC, the ease floor, a table that is not
there); `shippedjs.rs` loads it and runs its cases; the behaviour suite's
`at.rs` holds `days_from`.

## As built: A/B tests and their judges in JavaScript

Section 5 had these in Rust; the later rule (Rust for the core
everyone uses, JavaScript for the rest and for whatever people make their
own) puts them in JavaScript, and judging is what teams change most. No
measurement asked for Rust: a test asks its behaviours a few dozen times
beside two contenders' turns and a judge's.

| Behaviour | Stands in for | Lines (with cases) | Texts' lines |
|---|---|---:|---:|
| `std/ab` 6 | `std/ab` | 318 | 243 |
| `std/contest` 5 | `std/contest` | 191 | 139 |
| `std/contended` 7 | `std/contended` | 332 | 349 |
| `std/entry` 5 | `std/entry` | 172 | 134 |
| `std/judge` 3 | `std/judge`, `std/judge-seat`, `std/judge-talk` | 223 | 370 |
| `std/judge-scores` 3 | `std/judge-scores` (and `std/judge-seat`) | 156 | 126 |

- **The judges ask their agents themselves.** Each seat is an
  `agent.task` of the judge's own run, all in hand at once, keyed by the
  seat (`seat-1`; `seat-1-2` in a talking council's second stretch), with
  the text's thread and asking word (`judge:<card>:seat-1`,
  `seat-1-<round>-<stretch>`), so a judge's turn is found again after a
  stop as the text found it. A talking council is a loop of stretches in
  one run, not a text that calls itself. A seat whose turn failed said
  nothing, as a failed `std/judge-seat` gave nothing. So at most sixteen
  judge at once (`MOST_IN_HAND`). `std/judge-seat` and `std/judge-talk`
  stay shipped, for a project's own judge text that names them.
- **A contender is still a behaviour of its own** (`std/entry`), started
  for each and waited for together (`wait` with `ended`), so any number
  work at once. What its text did as it failed (its row saying `failed`)
  its meta's `on_fail` does, on the row whose id it keeps as it finds it
  (`set`, `${state.row}`).
- **They keep nothing as they go** (`keeps_nothing`, which a script's
  meta may now say): the round that begins a test begins it again after a
  stop, and every decision is the same done twice. Kept, a test said 58
  step events where its texts said 19.
- **What the text does not let fail, the behaviour decides as `must`**,
  so it fails with the text's words; what it lets fail (`compare.went`,
  a place cleared, a comparison ended) is tolerated.
- **A judge of a project's own** is a script it loads (`mw blueprint
  load house-judge.js`) and names in a test's `judging`. It takes what the
  judges that ship take and ends with what they said (`judged`, `winner`,
  `why`, `said`, `question`, `by`); the API suite's `ownjudge.rs` has one
  asked in the house's own words, whose pick is taken.
- **One departure:** a test set up wrongly (`contest.ways` came to
  `wrong`) is left saying why, where the text went on to `place.take`
  with nothing to take and failed there.

**The race** (`abraced.rs`): the same card tested the same way in two
factories, one whose project keeps the eight texts as its own (so that
every name the test calls finds a text, the round being the behaviours
of *As built: the card's round in Rust* in both), one running what ships; the test's row, each attempt
(way, letter, state, verdict, agent, what the judges said) and the
card's assignee came out the same, and so did every event said under
the test and `std/ab` beside the runner's own, with its data, in order a
lane at a time (a contender's work, an agent's turns, `std/ab`, the test
itself: contenders work at once). Runs, steps and events, text against
behaviour (debug build, busy machine):

| Race | Text | Behaviour |
|---|---:|---:|
| Picked by one judge | 16, 101, 107 | 15, 80, 97 |
| Sent back after its test | 16, 101, 107 | 15, 80, 97 |
| A shadow test judged by ways | 16, 101, 107 | 15, 80, 97 |
| Scores, and a person takes B | 19, 135, 128 | 18, 95, 116 |
| A council of two that votes | 17, 102, 111 | 15, 81, 97 |
| A council of two that talks for two stretches | 21, 114, 127 | 15, 85, 97 |

**Played at every place** (`SIMULATE=everything`, 2026-11-27, with each
line of the channel and of a card's history counted as often as it was
said): a card's A/B test, its contenders and judge stopped anywhere, 474 of
474 places as meant; a shadow test, 474 of 474; and a card sent back after
its test, worked again by the winner's agent wherever the daemon stopped as
the work was handed over (the play a prototype written all in Rust
lost 13 of 107 places of), 654 of 654. Nothing said twice or lost. The simulation's other
scenarios, run in the same go, held as before (a card sent back and worked
again 290 of 290, a council of three 192 of 192, waiting for its turn 466
of 466, a fleet brought up 413 of 414, the one it never reached going
either way by design).

**Since:** a judge of a project's own may declare only the settings it
uses, saying `takes_more` (`ownjudge.rs` has one that declares only
`entries`); and a script's meta says `on_fail` as a Rust one does, which
`std/entry` uses to mark its row (`scripted.rs`, a script whose run fails
doing what its `on_fail` says).

## As built: plans, features, told lines and chains

Section 5 had these in Rust; the later rule puts them in
JavaScript, since how a team plans, tells and chains its work is what it
changes. No measurement asked for Rust: each is asked a handful of times
beside an agent's turn or a person's word.

| Behaviour | Stands in for | Lines (with cases) | Texts' lines |
|---|---|---:|---:|
| `std/told` 6 | `std/told` | 254 | 468 |
| `std/chain` 3 | `std/chain` | 192 | 305 |
| `std/chain-wait` 6 | `std/chain-wait` | 215 | 219 |
| `std/proposal` 6 | `std/proposal` | 267 | 365 |
| `std/proposal-round` 8 | `std/proposal-round` | 212 | 186 |
| `std/plan` 5 | `std/plan` | 182 | 166 |
| `std/features` 5 | `std/features` | 151 | 169 |
| `std/feature` 6 | `std/feature` | 431 | 637 |
| `std/feature-round` 5 | `std/feature-round` | 203 | 187 |

Each is one behaviour a text, as the texts call each other (a proposal
calls its round, the chain its wait, a feature its round, the features
start each feature), so a comparison of any one name still speaks for
it. Each of a text's handlers is one of what its behaviour hears, under
the same name, and its steps are decided one after another under their
names, with the same actions, arguments and words files; a step a text
does not let fail is decided as `must`. They are kept as they go, as the
texts were. The texts stay, reachable by their versions (`std/told@5`).

**What the door gained**, each defaulted so that a meta or a view that
says nothing reads as before:

- `Hears.name`: what a handler is called, as a text's handler is
  (`waited`), so a behaviour's runs are `on.waited` and not `on.heard-4`:
  every play and test that names a text's handler names its behaviour's.
  Two of the same name are refused at load.
- `View.instance.target`: what an instance is attached to (a text's
  `target.id`), which `std/told` holds what it hears of a fleet's
  failures to.
- **What is attached is attached the way a comparison says** (`uses`),
  as what a step starts is (`child::attach` asks `way_for`), so that what
  a fleet attaches can be raced.
- **A run that waited its turn is asked again whether it would end at
  once** (`Engine::passes_by` after the turn is taken), as a text's
  `when` is asked again there.
- **What a behaviour's step did to a record says the behaviour by its
  name alone** (`through`, `kernel::worded::bare`), as the text was said:
  a card's history says `via std/feature`, and `std/feature` knows its
  round's plan by `through` as the text did.
- What is kept is shown as it is at each asking, and a step before may
  have changed it: where a text's `when` read what is kept, the behaviour
  asks it where the run first comes to that step and keeps the answer
  (`when` in the scripts), and a handler's own `when` only as its run
  begins.

**One departure:** a feature's round now asks its agent by a word of its
own (`asking`, `round-<seq>` of what brought the feature to it), as a
proposal's round always did. Stopped as it asked its agent, the text's
round failed (`agent.task` with no word is not done twice) and its
feature was never planned; played at every place, the text lost those 4.

**The races** (`toldraced.rs`, `plansraced.rs`): the same work played in
two factories, one with a comparison of each name whose one way is the
text's last version (and `std/features@4` applied by its version), one
whose way is what is written; every event said by what is raced and all
below it, but the runner's own, in order with its data (made-up ids,
places in the journal and times aside), came out the same, and so did
every line of each person's inbox, every card's and feature's history,
the board, and every prompt the architect was given. Runs, steps and
events, text against behaviour (debug build, busy machine):

| Race | Text | Behaviour |
|---|---:|---:|
| `std/told`: a card waiting for review, one that asks, one left, one put where nobody works | 4, 17, 37 | 4, 12, 37 |
| `std/chain` (with `std/chain-wait`, `std/later`), the same cards and a rung's four hours | 16, 108, 161 | 16, 52, 161 |
| `std/proposal` (with its rounds): asked, answered, planned, moved on | 8, 43, 70 | 8, 28, 70 |
| `std/plan`: a plan of two tickets, and one that cannot be read | 3, 39, 46 | 3, 14, 43 |
| `std/features` (with a feature and its rounds): planned, accepted, done | 11, 92, 148 | 11, 50, 149 |

A feature says one event more: a text's step over a list is one step,
and a behaviour's one decision for each of the list (`added-1`, …).

**Played at every place** (`SIMULATE=everything`, 2026-11-27, with each
line of a card's history and of each box counted as often as it was
said; `planplayed.rs` new): a card asked about, answered and planned, 142
of 142 places as meant; a plan written into the project, 204 of 204; a
feature planned and accepted, 150 of 150; and, now running the
behaviours, a card that asks with somebody told 107 of 107, a card its
round leaves 249 of 249, a command that runs past its time 244 of 244, a
card that climbs its chain 332 of 332. Nothing said twice or lost. The
simulation's own scenarios, run in the same go, held as before (a card
sent back and worked again 290 of 290, waiting for its turn 466 of 466, a
council of three 192 of 192, a fleet brought up 412 of 414 and over a
waiting card 401 of 402, the ones never reached going either way by
design).

## As built: the packages' blueprints in JavaScript

What a package does with somebody else's service is what people are most
likely to change, so by that rule it is JavaScript, shipped in the
package. A package now carries behaviours: its manifest's `behaviours:`
names files of its `behaviours/` folder (`issues: behaviours/issues.js`),
which `mw extension add <folder>` hands the daemon beside the manifest
and the daemon keeps beside the manifest it installs
(`extensions::brought::scripts`, `agents::Agents::add_package`). They
are loaded as the package is installed, and each version is kept as the
factory's own are (`modules::Brought`, rows of `behaviours.brought`, said
by `blueprint.loaded`): one that does not load refuses the package, a
version brought again with another text is refused, and an instance
started on a version goes on with it after the package changes or is
removed. The runner finds them after what ships and before what the
factory keeps (`Among([shipped, scripts, brought, kept])`), by the
package's name, so the name finds the behaviour before the blueprint the
package still brings under it, which is reached by its version.

What each version a package brings comes to is written down in the
package's folder (`texts.txt`; an example built into the program that
says a version, in `contract/texts.txt`), and a text that ships under a version written down with
another fails the API suite's `texts.rs`: a release once changed the
words of nine of them and left their versions, and every factory that
had installed the packages refused the update. A new version's line is
written by `WRITE_TEXTS=1 cargo test -p api the_texts`. The blueprints of
`behaviours/std/` are not held there: no factory keeps their texts, an
instance of one names only its name and version, and what answers it is
the text the running program ships, so their versions are meanings, as a
Rust behaviour's are.

| Behaviour | Stands in for | Lines (with cases) | Texts' lines |
|---|---|---:|---:|
| `github/pull-requests` 4 | `github/pull-requests` 3 | 196 | 105 |
| `github/issues` 4, `github/issues-timer` 2 | the texts of those names | 725 | 965 |
| `github/work` 3 | `github/work` 1 | 304 | 203 |
| `jira/issues` 3, `jira/issues-timer` 2 | the texts of those names | 729 | 938 |
| `notion-pages/pages` 3, `notion-pages/pages-timer` 2 | the texts of those names | 703 | 884 |

(The versions and lines once each list was one decision.)

Each handler's steps are decided one after another under the names the
text gave them (a hundred lines of the same `Run` in each file), so that
`down --at <step> --of <package>/<name>` stops where it stopped the text
(the route now matches a behaviour by its name whatever its version) and
what may not be done twice is looked for again as the text looked.

**Beside the design, each defaulted so that a meta or an answer that
says nothing reads as before:** `Meta.env` (a text's `env`: what every
step is run with, a secret named only by a setting, so which secret a
program is handed is never decided from what a run heard); `Hears.poll`
(a text's `poll:`, `{ every, do, with }`, its topic `poll.changed`); and
`Decision.timeout` (a step's `timeout`). `Hears.name` came with the plans and features.

**The race** is the packages' own cases (`raced.rs` in the CLI suite):
every case of a package that brings a behaviour and a text of a name it
applies is played twice, as written and with each such name applied by
its text's version, and both ways hold every step of the case (what the
program was asked, exactly and in order; what the stand-in holds; what
the command line said) and come to the same main runs and the same runs
the case waited for, each of the same handler, begun for the same thing
and saying the same things, their ids, the journal's numbers and the
clock left out. What nothing in a case waited for goes by the clock in
the texts as in the behaviours (a look heard before or after a ticket it
brought was written down says it is due again or does not) and is held
only by the stand-in's calls and folders. 59 cases (47 of `github`, 7 of
`jira`, 5 of `notion-pages`) hold, in the gate. All runs, steps and kept
events of the packages' instances, every case together (`RACED_FIGURES=1`;
the behaviour's figures include `github`'s three cases with no text to
race):

| Package | Runs: text, behaviour | Steps | Events kept |
|---|---:|---:|---:|
| `github` | 414, 413 | 3,529, 1,737 | 656, 657 |
| `jira` | 96, 94 | 883, 383 | 148, 148 |
| `notion-pages` | 56, 55 | 513, 239 | 82, 82 |

A step a text passes over is a step of its run; a decision not made is
nothing, so the behaviours take half the steps. The runs one fewer are a
text's handler begun and ended at once (`moved` of a card the text moved
itself), which a behaviour is not begun for.

**Played at every place** (`EVERYWHERE=1`, `everywhere.rs`): each of the
six cases that stops the daemon as a step of a package's behaviour
begins is played once with nothing stopped, to learn the steps of the
run it stops in, and then stopped as each of them begins (44 places:
`jira/issues`' `make` at 7, `notion-pages/pages`' `make` at 7,
`github/issues`' `make` at 8 in two cases, `bring` at 7 and `say` at 7):
each came to what the case says, one issue, page, card or thing said,
and its link saying which.

**Left as it is:** the texts stay in the manifests, reached by their
versions, for what runs them and for the race; the manifests are as
long as they were until texts go. (An issue with more than about eighty
things said on it that its card had not heard of was not brought across
in one run, a run deciding at most 256 things; since then each list
is one decision, *As built: what is done for each of a list*.)

## As built: what is done for each of a list

A run decides at most 256 things (`behaviour::MOST_DECIDED`), and two
kinds of real work came to more: a stage's look said each card of its
column as a decision of its own, so a column of more than about 250 cards
failed its run (a stage given a column of 1,000 said 485 cards due and
failed at the 257th decision); and a package's behaviour said each thing
said on an issue as three or four (`hear-<n>-said`, `-kept`, what it
emits), so a card stopped being brought up to date at about eighty. The
texts had no such bound: their step over a list (`for_each`) was one step.

**The shape: a decision over a list.** A decision may say `each`:

- an action and a list of mappings (`{ key: "look-each", do: "emit",
  with: { topic: "stage.due", … }, each: [{ card: "shop-1" }, …] }`): the
  action done for each, one after another, each with what the item says
  said over `with`; it gives the list of what each gave;
- `each` and a list of lists of decisions (`{ key: "hear", do: "each",
  each: [[{ key: "said", do: "record.comment", … }, { key: "kept", … }],
  …] }`): each item's decisions done one after another, a key an item
  leaves out passed over for it, a key the same action, `must` and
  `timeout` in every item; it gives, for each item, what each of its
  decisions gave by key.

It is one decision however long the list, and it is done as the text's
step over a list was: `runs::asked::step_of` makes it a step whose
`for_each` is the decision's items (`behaviour::each::items`, handed to
the step beside what a step is handed, under `each`), its `with` the item
(`${item}`, so nothing in it is read as a hole), and for `each` a task
whose steps are the keys (`behaviour::each::parts`), each with the item's
`with` and passed over where the item has none. The runner's own
machinery does the rest, as it did for every text: the list is written
with the step as it begins, each item as it begins and ends
(`step_elements`), and a step taken up after a stop goes on at the item
it was at, with what that item's own steps had done.

**Why this shape, and not pages.** A behaviour asked again for the next
page once a page is begun (the answer saying it has more) keeps each
decision a step of its own, so a column of a thousand is a thousand
steps, a thousand rows and two thousand events beside the thousand said,
and the view and each answer still grow with it: a stepped behaviour
(`crates/behaviours/src/stepped.rs`, the packages' `Run`) names every
decision so far in each answer, and each asking reads every one against
the view, so the work of a run is the square of its decisions. And a
page would be something the runner keeps of a behaviour beyond its rows,
or a count the behaviour carries in what it keeps, which a stop between
the two could lose. A decision over a list is a thing the runner already
does well and that every play has held for texts: one step, an item
recorded as it ends, taken up where it was. The behaviour stays a pure
function of its view (the list is in the decision, written whole the
first time its step is), and its view grows by one entry, not a thousand.

**The guards stay.** `MOST_DECIDED` (256) and `MOST_IN_HAND` (16) are as
they were: they bound what one run's view and one answer come to, so a
behaviour that decides without end fails where it would otherwise flood
the journal. `MOST_EACH` (100,000) bounds what one decision over a list
does, its items or, for `each`, all of their decisions together: a
hundred times a column of 1,000 cards, and short of what a runaway
answer would reach. What is done for an item is an action (or `emit`,
`set`, `keep`, `drop`, `measure`, `log`), never `start`, `call`, `wait`,
`stop`, `fail` or another list: those are the run's own, each once.
`behaviour::read` refuses each of these with a sentence (the suite's
`read.rs`).

**What changed.** The stages' look (`stage::look`) is `look-each` in place
of `look-0`, `look-1`, …, at the versions they had (`std/working` 18,
`std/reviewing` 18, `std/planning` 7): Rust behaviours ship with the
program, an instance names its version, and a look taken up across the
upgrade that decides `look-each` where it had begun `look-<n>` says some
cards due twice, which a stage makes nothing of (`std/due` was written to
be done twice). The packages' behaviours decide `due`, `say`, `heard` and
`hear`, as the texts' steps over a list were named, and are new versions
(`github/issues` 4, `github/work` 3, `jira/issues` 3, `notion-pages/pages`
3), since a factory keeps each version a package brought and refuses
other text under one; their `Run` has `each` and an `Item` for an item's
decisions.

**What holds it.**

- The runner's suite: a thousand marks as one decision, each once and
  in order, one step whose record keeps what it was decided as only
  until it ends (`behaved.rs`); three items of two decisions, one left
  out. Played at every place and twice (`plays/asked.rs`): an action for
  each of four, something said for each of four (a place after each),
  and the three items of two decisions (16 places, 73 plays, a place at
  each item's each step). The plays' judge counted a task's step under
  way by its name once it had ended once, which a task done for each item
  of a list (never played before) begins again for the next item; it now
  counts it under way again (`stops.rs`).
- The API suite's `overfull.rs` (was `thousand.rs`): a stage given a
  column of 30 cards in a factory given a limit of 24 decisions a run
  (`api::Config::most_decided`), where it was 1,000 cards under the
  limit of 256 every factory has. Before, its run failed at the 257th
  decision, 485 cards said; now the look says each card due once and
  each is given what the stage does once (about 1 s, debug; 41 to 64 s
  with a thousand cards, most of it their own runs; card 765).
- `github`'s cases: three hundred things said on a linked issue its card
  has not heard of are each said on the card once and the link keeps
  every one; and the same stopped as the first is about to be kept as
  said (inside the list). Before, the run failed at the 257th decision;
  now both hold, played as written and as the texts (the race), and the
  stopped one at every place of its run (`EVERYWHERE=1`: 10 places). A
  case's `given` may say `times`, a `run` `counts`, and a stop a call
  brings about is played everywhere too.
- `std/flags` told every flag past its day as a decision of its own, all
  in hand at once, so the seventeenth was more than a run holds
  (`MOST_IN_HAND`); it now decides `told` for each of them, as its text's
  step over them did (`flags.rs`: twenty flags, before the seventeenth's
  run failed and was told nothing; now each is told once).
- Played at every place (`SIMULATE=everything`, 2026-11-27, every line of
  a channel and of a card's history counted as often as it was said),
  with the stages' look now one decision: a fleet brought up over a card
  made ready (the look over the column, at every place) 378 of 378 as
  meant; a card reviewed and merged 212 of 212; its review left at a
  restart 212 of 212; sent back and worked again 280 of 280; waiting for
  its turn 452 of 452; a board file applied 330 of 330; a fleet brought up
  387 of 388 (the one never reached goes either way by design); worked
  and passed by a person 166 of 166; a worker that goes on without the
  daemon and one that finishes while it is away 166 of 166 each; a
  rollout 45 of 45; a flag waiting for a go-ahead 15 of 15. A council of
  three came to 189 of 190: stopped as the first seat's program began,
  the critic's program was asked six times where five are allowed; that
  play has no decision over a list in it (its card was said due by the
  stage's `came`, not a look), and played again alone the scenario came
  to 190 of 190. It is a fault of its own, seen under load, not taken up
  here.
- At scale, on the release build (`cargo xtask rate`, debug off, a lane
  of eight processors, the machine busy with other work). The step
  `1x1000` needs a span of at least 990 s (its agents are held 900 s), so
  it was run with `--span 17m`. With `--laid 1000` (new: a thousand cards
  laid ready before the workers' role has anybody, then the role given
  its thousand workers): the working stage looked at the column whole,
  and all 1,000 were said due, worked, reviewed and merged, the last 490 s
  into the step, about one every half second through the repository's one
  turn for git (*A day at 30,000 merges*, `docs/build-times.md`); that
  queue held up the step's own cards' worktrees behind them, so none of
  those merged inside the step's window. Run again without the laid
  column: the step held, 0.99 merged a second against 1 made ready, 901
  to 902 in flight, the factory's share 1.04 s at the median and 2.09 s at
  the 99th, 0.73 s of processor, 232 events and 232 database writes a
  card, the daemon at 1.13 to 1.15 GB.

## As built: pools, pipelines and plans over a list

Three behaviours that ship still decided one thing for each of a list
after a list became one decision, and each was found to fail past a size, by a test that
failed before and holds now.

| Behaviour | What it decided | Where it failed | Test |
|---|---|---|---|
| `std/pool` 9 | each given a place (`granted-<n>`), each that waits, paused (`say-<n>`) or still (`still-<n>`), one after another | past about 250 at once: a pool of 300 waiting, paused, failed at the 257th decision and told nobody why | `queued.rs`: 301 ask a pool of one place, it is paused, goes on and is given as many places as ask; each told once each time |
| `std/pipeline` 5 | each row that fires (`fire-<n>`), is refused (`refused-<n>`) or cannot be read (`<at>-wrong-<n>`), all side by side | past 16 rows at once (`MOST_IN_HAND`): forty rows a card coming to a column fires were never said, nothing ran | `pipelines.rs`: rows fired by a column, each runs once (twice `MOST_IN_HAND` and one, 33; forty until card 1226) |
| `std/pipeline` 5 | what goes by the clock: a `start` of `std/later` or `std/pipeline-at` for each row of `every` or `at`, side by side | past 16 such rows: every row written from then and every start of the daemon failed ("would have 18 decisions in hand"), and the rows after the sixteenth never had their wait | `pipelines.rs`: rows of `every`, each begins its wait and runs when the hour comes (33, as above) |
| `std/plan` 5, `std/feature` 6 | each ticket's card (`added-<n>`), what it waits on (`linked-<n>`) and its being made ready (`readied-<n>`), one after another | past about 80 tickets (three decisions a ticket); forty held before, both ways (tried) | `featured.rs`: a plan of 150 tickets, each waiting on the one before, written into the project and accepted as a feature's plan, a card for each in order |

**What changed.** `std/pool` 10 says `granted`, `say` and `still` each as
one decision over what `pool.turn` hands it (`Steps::must_each`).
`std/pipeline` 6 says `fire`, `refused` and `<at>-wrong` each as one.
`std/plan` 6 and `std/feature` 7 decide `added`, `linked` and `readied`
each as one, their `Steps.each` handing the list as the decision's
`each`, an item's arguments whole over an empty `with`.

**What a `start` for each row is.** A `start` is the run's own, never one
of a list (the guards of a decision over a list), so `std/pipeline` keeps a decision for each row
of the clock and waits its turn with them: its `Steps.decide` decides
nothing new while sixteen of the run's decisions are in hand (`IN_HAND`,
`MOST_IN_HAND`), and leaves the rest undecided. The run is asked again as
each in hand ends, so they are begun sixteen at a time, as one ends the
next, in the order of the rows; what comes after them (a `stop`, the
list of what cannot be read) waits behind them the same way. The
people's guide says so, for a script of anyone's own. What is left is
`MOST_DECIDED`: a project with more than about 250 rows of the clock
still fails, a start a row. `std/features` starts each feature that is
not done as it is applied (`each-<n>`), one after another, never more
than one in hand; it would fail with more than about 250 features not
done at once, and is left as it is.

**Retiring one that ships.** A blueprint that ships no more is taken out
of `behaviours::SCRIPTS` (or `register`) and its last versions written in
`behaviours::retired::RETIRED`, with what does its work now. Found by its
name and version only, it keeps nothing, so a starting conductor stops an
instance from before, saying why (`Meta::retired`); by its name alone it
is found nowhere, so nothing begins it or loads one of its own in its
place. `std/features`, `std/feature`, `std/feature-round`, `std/timed` and
`std/timed-cards` went so (card 1414); API suite `retired.rs`.

**Versions.** Each is a new version, and the version before stays found,
answered by what ships now, so an instance begun under it goes on with
what it keeps: `pool::was` (9), as `reviewing::was` keeps 18, and, for
the scripts, `behaviours::WAS` (`std/pipeline` 5, `std/plan` 5,
`std/feature` 6, `std/proposal` 6: 7 takes a move into its column said
late, as the daemon came back, for the card coming and not for a sending
back, card 629; raced against 6 through a comparison on the same work in
`proposalraced.rs`, 6 as it last shipped kept as `raced/proposal6.js`:
in 240 plays 7 came to what 6 did in all but 5, 30 runs, 99 steps, 263
events, 11 said and 6 turns of the architect each, the same cards, plans
and history lines; in those 5, with the daemon stopped while the fleet
was still settling, 6 planned a late card twice, 33, 113, 293, 12 and 7;
7 never did), which `modules::Scripts::was` finds under the version
named (`hostscripts.rs`). A run begun under the version before and taken
up across the upgrade had begun deciding item by item: one whose view has
the first item's decision (`granted-0`, `fire-1`, `added-1`, …) goes on
so, and says, starts or adds none twice (the cases of each).

**Played at every place** (`SIMULATE=everything`, 2026-11-28): a
pipeline run by hand 53 of 53 as meant; two cards where one is worked at
a time, the pool telling each it gives a place, 465 of 465; three rows a
card coming to a column fires, said as one decision (`triggering.rs`,
new) 147 of 147; a pool of one place that four ask, paused, going on and
given as many places as ask (`queued.rs`, new) 122 of 122; a plan
written into the project 200 of 200; a feature planned and accepted 146
of 146, each stopped inside its lists too. The gate plays the two new
ones inside the telling and the firing over the list.

**Found, and not of the lists.** An apply that reaches a standing
instance while one of its handler's runs is in hand (here the pool, given
another limit while it tells those waiting), with the daemon stopped
before the run ends, has neither the run nor the carrying over go on
after the start: nothing more is said of either. So it is on release
before this card (a probe of the pool at version 9 stopped so came to
nothing in 7 of 12 crowded). The pool's play gives its places only once
going on is over, and the fault is left for the runner's carries.

`plansraced.rs` fails now and then, as it does on release: crowded three
at once on two processors, 15 of 24 there and 17 of 24 here (the
proposal's history in another order, or the features' one run more).

## As built: the board, the fleet and a project's setting up

The last shipped texts a project runs as it is made are Rust behaviours in
`crates/behaviours`, each under the name of the text it stands in for at
the version after the text's last, deciding the text's steps one after
another under their names (`stepped.rs`) with the same actions and
arguments, so the events, channel lines, history lines and agents' slots
are the text's. The texts stay shipped, reached by their versions
(`std/fleet@33`), for the race, for instances that run them and for the
language's later removal; a running tree that reached the text that ships
goes on with the behaviour, as `Engine::text_for` already does.

| Behaviour | Stands in for | Lines | Texts' lines |
|---|---|---:|---:|
| `std/pool` 9 | `std/pool` 8 | 283 | 404 |
| `std/cards` 8 | `std/cards` 7 | 266 | 359 |
| `std/fleet` 34, with `tables.rs` | `std/fleet` 33 | 313 + 215 | 828 |
| `std/arrangement` 22 | `std/arrangement` 21 | 381 | 455 |
| `std/board` 16 | `std/board` 15 | 139 | 231 |
| `std/project` 3 | `std/project` 2 | 115 | 143 |
| `std/role` 7 | `std/role` 6 | 134 | 210 |
| `std/agent` 3 | `std/agent` 2 | 105 | 156 |

The table of cases is `crates/behaviours/tests/suite/fleeted.rs`.

**What became settings.** What is only declared is plain values, with
nothing worked out: the fleet's four tables, the team (`agents`) and the
board's rows (`stages`, `segments`, `actions`), declared word for word as
the text declared them, with the merge cells (`tables.rs`), which
the settings files mirror (`teams/`, `boards/`); the rows a fleet starts
with (`tables::first_agents`, `first_stages`); the board's table and its
columns (`board.rs`, its `columns` the board file's); the defaults a row
is filled with, which are `rows.read`'s `fill`, `giving`, `counting` and
`gathering` as plain values in `arrangement.rs`; and what a project
starts with, the shipped setup's rows (`project::rows`, which
`setup::usual::shipped` reads in place of the text's param). The fleet's
own settings (`planned`, `review`, `proposal`, `push`, `fetch`, `base`,
`remote`, `key`) are the instance's, as the bot's are; no
definition file was made for them.

**What decides** is little, and is the behaviours: the pool's turns (by
`pool.turn`, a step, since it asks whether each holder is still there),
what a card's move, answer, wait or turn means for its row (the board's
`board.came`, `board.said`, `board.waits`, `board.after`, steps), the
greeting said once a fleet is up, which row the fleet could not take,
how many of a role there are and which leave (`agent.counted`, now a
function `deciding::answer` calls, as is `column.paced`).

**Where it departs from the design, and why:**

- **Named as the texts are, not `std/arrange`.** Section 5 calls what
  brings a project to its definitions `std/arrange`; it is
  `std/arrangement` 22, and `std/role` stays a behaviour of its own, so
  that a fleet a factory in use runs (`std/role` 6 twice and
  `std/agent` 2 once, section 6) is carried in place: the same instances,
  keys, kept rows and slots, and `mw apply fleet --take` brings the text's
  instance to the behaviour (`tells.rs` plays a fleet of version 13 taken
  so).
- **A new project's fleet is `std/fleet` itself.** The project's own
  `fleet.bp` is no longer written as a project is made (`setup::given`):
  the setup's fleet row is `std/fleet`, told the project and its channel.
  A setup a factory kept with a row of `fleet` gives the same. A folder
  that came with a fleet text of its own is still given none. `mw fleet
  init` still writes the text for whoever wants one, and a project from
  before keeps its own text, which calls the behaviour. The dialog's
  settings for the fleet row are still read from that text
  (`usual::settings`), the four it always offered.
- **`std/project` is kept as it goes.** Setting a project up is one step
  (`project.set_up`) of a behaviour, not a request: a daemon stopped half
  way sets it up the rest of the way when it is back.
- **A `for_each` is one element after another** (`Steps::in_turn`), as the
  runner runs a text's: done side by side, a role's agents came up in
  either order and a council's seats were given in another, which the
  seat plays found.
- **What the door gained**, each defaulted: `Meta.uses` (what is attached,
  as a text's `uses`: the fleet's `std/told` and `std/chain`);
  `Setting.choices` (a text's `enum`, refused as it is applied: a board's
  `store`, an agent's `permission`, a pool's `order`); and
  `Engine::passed_over` says the project's own text a behaviour that ships
  passes over, as applying the text did.
- **A guard on what is kept is read as the run begins.** The pool's
  `ended` (whoever held a place has ended) asked whether the instance was
  held at each asking; once what came of it was kept, it was not, and the
  place went to nobody. It is weighed at the first asking only, as the
  text's `when` was (the suite's `waited.rs` found it).
- **The reviewing stage merges by its row** (`std/reviewing` 19): the
  landing of the merges changed the text (18) to call what the row's `merges`
  and `hands` name and to send a merged card where its merge says
  (`to`), and the Rust stage still called `std/merge`, so on release a
  row's `std/merge-train` or router was never asked; it is now the
  text's, and `merging.rs` holds. And a card moved out of the review
  column always has its run (`came`): weighed as the move was heard, with
  nothing yet kept of it, the move had none, and a review the stage began
  for the card while the move waited its turn was kept after the card had
  left (one in 24 of `passed.rs`'s card moved back, crowded; none in 24
  after).

**The race** (`crates/api/tests/suite/fleet_raced.rs`): one factory runs
the board and the fleet as texts (`std/board@15`, `std/fleet@33`, and a
comparison of each name they start, `std/cards`, `std/arrangement`,
`std/pool`, `std/role`, `std/agent`, whose one way is the text's last
version), one as what ships; the same work each way, on stand-ins that
read each card's outcome from its title: six cards planned, worked and
reviewed (done, asking and answered by a person, sent back until left,
two at once where one is worked at a time, one waiting on another), then
the fleet's rows changed (a reviewer more, a row called what another is,
a stage for a role nobody has and that stage taken away, a reviewer
fewer) and a pool paused and resumed. Each card's status, kept cells,
history, every agent's prompts and how often each thing was said of it;
every line of the channel; every agent's slot (role, rank, adapter,
model, permission, instructions, wall, git, reads, changes, secrets,
scopes, channels); every instance's key, what it is under, what it runs
and whether it is there; the comparisons' counts and the agents' turns
came out the same. Runs, steps and events, text against behaviour (debug
build, busy machine): 281, 1,051 and 2,909 as texts, 281, 1,030 and 2,871
as behaviours. The stages' race now runs beside a fleet that is a
behaviour both ways, and holds: 193, 667, 1,784 against 181, 626, 1,712
(with rows laid, 177, 608, 1,528 against 145, 537, 1,455).

**A new project runs no text.** `setups.rs` holds that a project made
with what ships has every instance a behaviour's (named by its version)
and no fleet text in its folder; and a new factory (`up` on a home and
data of its own, `project create shop`) runs fifteen instances, every one
a behaviour (`std/board@16`, `std/cards@8`, `std/fleet@34`, `std/told@6`,
`std/chain@3`, `std/arrangement@22`, two `std/role@7` and two
`std/agent@3`, two `std/pool@9`, `std/working@18`, `std/reviewing@19`,
`std/docs@2`) and no text, `std/project@3` having ended.

**Played at every place** (`SIMULATE=everything` on `simulated::`,
`segmented::`, `ordering::`, `takenout::` and `pressing::`, 2026-11-27,
29 scenarios, 52 minutes on a busy machine), the board, the cards, the
fleet, its pools, roles and agents now the behaviours wherever they come
in: a fleet brought up 371 of 372 places as meant (the one it never reached goes either way by design, as before), and over a card made ready 362 of 362; a
project made while the daemon stops anywhere (`simulated::made`, new)
396 of 396, set up the rest of the way when it is back, and running no
text; two cards where one is worked at a time 460 of 460, a card reviewed by an agent and merged 216 of 216; and every other
scenario held as before. Three faults were found, none of them of these
behaviours: the train's keeper taken up with its taking of a
train in hand read what it kept as though nothing were taken and never
began the train (1 of 944 places of a train of four, 3 of 1,482 of a
chain of three, found now that the reviewing stage starts trains), fixed
here and played again at every place of the keeper (64, 176 and 21
places, all as meant); and the council written as JavaScript asked its
critic's program six times where three and two more are allowed, at one
of 196 places once (the first critic's program begun), which did not
come again in six plays of that place alone: what the play allows of a
council's seats under load, left to be crowded with the councils.

**Left as it is:** the dialog reads the fleet row's settings from the
text a project's own fleet was written from. (A pool told to pause with
more than two hundred waiting decided past what one run may, each told
in a decision of its own; it tells them as one since *As built: pools,
pipelines and plans over a list*.)

## As built: nothing runs a text by default, and an upgrade carries what runs

After this card a new factory, a project made in it with everything it
may start with (board, fleet, docs, features, card times, A/B testing,
pipelines, environments, flags) and a card carried through work, review
and merge run no text: every instance is a behaviour's, and no run of a
text finishes (`setups.rs`,
`a_new_factorys_project_given_everything_it_may_start_with_runs_no_text_through_a_card_worked_reviewed_and_merged`).
The language stays in the program for the next card; a text is reached
only by naming its version (`std/review@11`), as the races do.

**What still reached a text, and what it is now:**

- `std/later`, which `std/chain` and `std/pipeline` (both JavaScript)
  start for a rung's or a row's while, was a text: it is a Rust behaviour
  (`later.rs`, `std/later@2`), keeping what it does.
- `std/merge` and `std/pass-by-hand`, which a stage's row from before the
  merge cells names (`merges` unsaid, and `hands` filled from it), ran
  their texts: `std/merge-each` is registered under each of their names
  at the version after the text's last (`std/merge@6`,
  `std/pass-by-hand@5`, `merge_each::STANDS_IN`).
- A project's own text under the name of a behaviour (a fork, or a copy
  of the text as it ships) was found before the behaviour. It is not run
  at all now, whoever wrote, saved or trusted it (`Engine::source_named`,
  and `text_for` asks no vouching for a behaviour). One that is not the
  text as it ships word for word is said once, as the daemon starts, in
  the channel the project's fleet reports in, by leave of whoever applied
  the fleet, and as `project.text_retired`; the file is left
  (`setup::retired`). The plays and tests that held a fork to stop a run
  half way (`reapplied.rs`, `vouched.rs`, the harness's own faults in
  `simulated.rs`) play a factory of texts (`Config::texts_only`), or a
  project's blueprint under a name of its own (`held-hand` in
  `passed.rs` and `segments.rs`, named as the row's `merges`).
- A project's own `fleet.bp` from before only called `std/fleet`. It is
  no longer run (`Library::retired`): as the daemon starts, its instance
  hands what it started up to the top, keyed as a new project's fleet is
  (`std/fleet`), and ends (`why: retired`). `mw fleet init` (and
  `POST /api/projects/{id}/fleet`) applies the fleet that ships as
  setting a project up does and writes nothing; `mw apply fleet` for a
  project is `std/fleet` told its project and channel
  (`setup::given::named`). The built-in assistant's "set up the fleet",
  which writes the template and has it applied by its file, is left for
  the card that takes out the blueprint tools, whose walk it is.
- The project dialog's settings for each row are the behaviour's own
  `Meta` settings (`usual::settings`); a package's or somebody's own
  blueprint is still read as its text says.

**The upgrade.** As a conductor starts, before anything is taken up, each
live instance of a text that ships (`texts::library::is_standard`) whose
name a behaviour has is carried over to it in one write
(`Store::carry_to_behaviour`, said as `instance.updated` with
`upgraded`): it keeps its key, parent, children, params, what it keeps
and where each handler had got to, and is called by the behaviour's
name and version from then. Its runs under way are the behaviour's: a
handler's run is no longer finished on the text it began with
(`trigger::began_with`), and the behaviour is shown what the text's steps
did as decisions done, under the steps' names (`asked::steps`; a done
step of a text has no action of its own, which `behaviour::read` lets
match any), and a step the text had in hand is taken up as it was once
the behaviour decides it again under its name. So a behaviour that
stands in for a text must hear under the names its text's handlers had:
the review and ten JavaScript behaviours did not (`ab`, `bot`,
`discuss`, `flags`, `log-feed`, `pipeline`, `pipeline-at`, `site`,
`timed`, `watch`), and now do; `upgraded.rs` holds every one to it (but
`std/reviewing`'s `taken`, which the stage does as it is carried). What
keeps nothing is over with the stop as it always was, and what called it
calls again, finding the behaviour; a text that ships and that nothing
stands in for (`std/through`, `std/owed`, `std/due`, `std/looked`,
`std/cleared`, `std/segments`, the folded hosting and pipeline steps) is
over the same way. What a comparison started runs as it was asked, and a
package's texts are kept by their versions for what was applied with
them. Each is once: a start finds behaviours and nothing more to carry.

**What holds it.**

- `upgraded.rs` plays it: a factory of texts (`Config::texts_only`) with
  two workers and a reviewer, stopped with a review in session (its
  reviewer looking) and a card's turn asked and not answered, started
  again as this program, and the same started again as the program from
  before. Both come to the same: each card done, every agent asked as
  often, every history line and channel line the same. Alive at the stop
  were `std/fleet`, `std/arrangement`, `std/board`, `std/cards`,
  `std/chain`, `std/told`, `std/working`, `std/reviewing`, `std/pool` ×2,
  `std/role` ×2, `std/agent` ×3, `std/review`, `std/lane-round`,
  `std/work` and `std/turn`; each was carried over once (19), and
  nothing ran a text after the start.
- The real thing, played on scratch data (`target/upgrade/play.sh`): the
  installed build's program (`67fab12b`) made a factory and a project
  (`project create`, which wrote its own `fleet.bp`), two workers and two
  reviewers on stand-ins, five cards: one merged, two with a worker's
  turn held, one with its review's seats looking, one waiting its turn.
  Stopped with `down` and started as this branch's program on the same
  data: 26 instances carried over (`std/agent` 5, `std/role` 3, `std/pool`
  2, `std/turn` 2, `std/work` 2, `std/lane-round` 2, and one each of
  `std/fleet`, `std/arrangement`, `std/board`, `std/cards`, `std/chain`,
  `std/told`, `std/docs`, `std/working`, `std/reviewing`, `std/review`),
  the project's `fleet` retired and its fleet at the top, every live
  instance a behaviour, nothing failed; let go, all five cards were
  reviewed and merged, four by `std/merge@6` (the rows from before name
  no `merges`). The old program's `down` ends the agents' programs, so
  the two held turns and the review's two seats were asked again once
  each, as the texts were when that program was stopped (the API play's
  oracle counts the same).
- Every other suite holds as before: the API suite (1,196), the CLI suite
  (206), the conductor's, `behaviour`, `behaviours` and `modules`.

**What was left before the language could go** (taken next: *As
built: what was still a text and used*): the packages' `blueprints:`
(reached by their versions, for the races and for what was applied with
them; not carried at a start); `examples/` (`research`, which the
program offers to put in a project, `blueprints/`, `scenarios/` and the
`tracker` package's `tickets`), which are texts still; the built-in
assistant's fleet text and the client's walk that reads it; the races,
and the plays and tests above that play a factory of texts; and the
kinds that keep nothing that a factory in use had alive (`std/owed`, `std/through`,
`std/cleared`, `std/looked`, `std/due`, `std/merge` 3 and 5), which no
play had alive at its stop (each ends in a moment) and which a start ends
as it always has.

## As built: what was still a text and used

After this card nothing a person is shown, offered or taught is a text of
the language: the examples, the packages, the built-in assistant's fleet,
the client and the guides are behaviours and settings, so that the
language can be taken out whole (the card beside it).

**The examples** are behaviours written as JavaScript, each loaded and
held to its own cases by the API suite's `examples.rs`
(`every_blueprint_of_an_example_loads_and_answers_its_own_cases`):

| Was | Is |
|---|---|
| `research/ask`, `research/answer` and two words files | `research` and `research-answer` (`examples/research/`): how the agent is asked is the second's setting `words` (`brief`, `careful`), so a comparison gives each question a way by `--with careful.words=careful` where it read another file (`--prompt`) |
| `blueprints/kv-cache.bp` | `kv-cache` (`examples/kv-cache/kv-cache.js`), calling `std/slot`; the example's own suite runs it on the shipped behaviours and nothing of the slot as a text (the stages are the slot's `watch-<n>` steps, where they were `std/canary-stage` instances) |
| `blueprints/logged-service.bp` | `logged-service`: a script's meta may now say `uses` (`modules::said`), as a Rust behaviour's could |
| `blueprints/period-notes.bp` | `period-notes` (`examples/period-notes/`) |
| `scenarios/compare-agents.bp` | `compare-agents` (`examples/compare-agents/`): a decision may now say `labels`, what is measured under its step (`behaviour::Decision::labels`, handed to the step by `runs::asked::step_of`), as a text's step's `labels:` |
| `scenarios/flaky-build.bp` | gone: it showed a text's `task:` and `retry:`, which a behaviour decides for itself |
| `councils/*.js` | as they were |
| the tracker package's `tickets` | `tracker/tickets` and `tracker/tickets-timer`, in its `behaviours:` |

`mw example add <name>` loads an example's behaviours into the factory
(`POST /api/examples/{name}`, `blueprints:run`), each kept as a version
and made current; `POST /api/projects/{id}/examples`, which wrote texts
among a project's own, is gone.

**The packages** bring no `blueprints:` (nor `prompts:`). A manifest from
before that says them loads; nothing of them runs or is found by name,
and that is said once (`extension.retired`, and a line of `mw extension
add`). Their cases are played against the behaviours alone; the race of
the cases against the texts (`raced.rs`) went.

**The built-in assistant's fleet** is the fleet that ships, given as
`fleet init` gives it (`setup::given::fleet_up`, handed to the assistant
as the daemon starts, since `agents` comes before `setup`), and no file is
written. The fleet runs as whoever starts it, and an agent holds only
what somebody gives it: so where the assistant's slot does not hold what
starting a fleet takes (`blueprints:run`, the fleet's `holds`, `emit`;
`setup::given::fleet_lacks`) it starts nothing and says what it lacks and
that `fleet init` does it. Both walkthroughs (the API suite's and the
client's) give it those, the client's after showing the refusal.

**The client** has no blueprint page, editor, completion, graph or
language copies; a behaviour's settings are changed (Settings… on an
instance, applying it again by its name), its runs read and a comparison
of it begun (Compare…) from its project's Behaviours page; a project is
given its board by a press; nothing asks `/api/blueprints*`.

**The guides** teach behaviours and settings (`behaviours.md`,
`settings.md`, and `fleet.md`, new); `blueprint-pages.md` went, and
`blueprints.md` is no guide (no mark, not in `manual::GUIDES`), kept for
the tests of the language that read it until the language goes.

**What still reaches the language, for the card that removes it:** the
`blueprint` crate's tests and the API suite's `contract.rs` (its events
table) and `inside.rs` read `docs/blueprints.md`; the manifests' `${ }`
expressions are read by `blueprint` (`extensions`); a profile's or an
environment's variables are read only by a text's expressions, so a
behaviour is told them as settings; `projects::templates::fleet` is kept
only to know a project's own fleet text from before
(`Projects::fleet_as_written`, `setup::retired`); client checks that set
something up by applying a text (`compared`, `pipelines`, `phone`,
`walkthrough`'s labelled trial, `devices`, `columned`, `byhand`, `noted`,
`deployed`, `returned`, `projectenvs`, `pathlinks`); and the help of the
commands that go with the language (`check`, `explain`, `graph`, `schema`,
`fmt`, `texts`, `own`, `project trust`, `project blueprints`), under its
"retired" heading.

## As built: the language removed

What was removed, by where it was (lines at the base, `322afa8e`):

- The crates `reader` (3,386), `blueprint` (20,987) and `texts` (4,520),
  and the shipped texts `blueprints/std/` (14,251 with their prompts,
  which moved). With them `yaml-rust2` and `arraydeque`: five packages
  fewer in the build (`build-budget.toml`, `packages`).
- The conductor's arm for texts (about 23,000 lines with its suite): pins,
  vouching, following (`taking`), forks, putting a tree back, what moved
  between two texts (`runner::Moved`), reach through texts, and the
  plays of each word of the language (`held.rs`, `fixtures/words`).
- The routes `/api/blueprints/*` (list, source, check, format, summary,
  used, stands, language, schema), `/api/projects/{id}/blueprints`,
  `/api/projects/{id}/own`, `/api/system/texts`, `/api/examples` and
  `/api/projects/{id}/examples`; a text's `source` or `path` given to
  `/api/apply` is refused, with what to do instead. `mw fmt` and applying
  a file went with them.
- The gates and contract only for texts: `plain`, `portable`, the lines
  rule (`contract/lines.txt`, `grown.txt`), `contract/offered.txt`,
  `contract/blueprint.schema.json`, `contract/versions.txt`, the
  vocabulary, and the pages `mw docs export` wrote of the language and
  of each shipped text (`contract/docs.txt` written again).
- The races of a behaviour against the text it replaced (`*_raced.rs`,
  the packages' races) and the tests that held `Config::texts_only`.

What moved, and where:

- `kernel`: durations (`duration.rs`), what a value reads as in a sentence,
  a slug, truth and a text's revision (`text.rs`), and `kernel::came!`.
- `behaviour`: what the catalog of actions and events is (`catalog.rs`,
  without examples), events, labels, types, what is inside an argument,
  `at`, and the names of topics (`topics.rs`).
- `runs`: the definition an instance is given (`runs::model`: flows,
  steps, hooks, handlers, params, without spans), the filler of holes and
  conditions (`runs::holes`: paths, words, numbers, `==`, `!=`, `<`, `>`,
  `<=`, `>=`, `in`, `??`, `!`, `&&`, `||`; `$${` for a literal), and
  addresses and what a run was handed (`address.rs`, `ran.rs`).
- `blocks`: what parts of words come to (`parts.rs`), and `text.put`
  reading the words that ship and a project's own.
- `runner`: where words are found (`runner::words`, the trait the
  node installs: `api::words::Found`), reach as one check of a behaviour
  (`reach.rs`), and the carry of an upgrade (`upgraded.rs`).
- `projects::own`: where a project's own words are kept (`@blueprints/`,
  `kept_at`), which `text.put`'s `own:` and a role's prompt read.
- `behaviours::words`: the prompts that ship, built in from
  `behaviours/std/prompts/`.
- `extensions::reading`: the reader of a package's manifest (syntax,
  expressions, templates, diagnostics), the one piece of the language
  left, since a manifest is written in its syntax. A package's
  `blueprints:` section is read and not kept.

A behaviour's view now shows it the factory's profile and the
environment it runs under (`View.profile`, `View.environment`), which
every text could read (`profile.vars`, `environment.name`).

**The upgrade.** As a conductor starts, an instance a factory from before
left running on a text is carried to the behaviour of its name
(`upgraded.rs`: any live instance whose name has a `/` and a behaviour of
that name), a project's own top-level `fleet` text hands its fleet up and
ends, and any other source that names no behaviour is over before
anything is compiled (`Engine::folded`). Nothing parses a text to do it:
it works from the rows and the names that ship. Old runs are read from
their rows. Held by the API suite's `upgraded.rs`, now over a fixture of
the data a texts-only program (`67fab12b`) left
(`crates/api/tests/fixtures/upgraded/`: its two databases, the project's
`fleet.bp`, its repository as a bundle with three lanes, and the runs'
files): every instance carried by name (`std/agent@3` ×5, `std/role@7`
×3, `std/lane-round@16`, `std/pool@10`, `std/turn@9`, `std/work@12` ×2
each, and one each of `std/arrangement@22`, `std/board@16`, `std/cards@8`,
`std/chain@3`, `std/docs@2`, `std/fleet@34`, `std/review@12`,
`std/reviewing@19`, `std/told@6`, `std/working@18`), the project's
`fleet` retired, all five cards done, nothing failed.

The real thing, played on scratch data as when nothing ran a text by
default: the `67fab12b` program made a
factory and a project with two workers and two reviewers on stand-ins and
five cards in every state; stopped with `down` and started as this
branch's program: 26 instances carried as above, the project's `fleet`
retired, nothing failed; let go, all five cards were reviewed and merged.
The kinds that keep nothing that a factory in use had alive (`std/owed`,
`std/through`, `std/cleared`, `std/looked`, `std/due`, `std/merge` 3)
were not alive at the stop, as before, and end at a start as they always
have.

Played again once what was still a text was merged in (`std/pool` was at version 10
by then, and is what its two instances were carried to): the same 26
instances carried, the project's `fleet` retired, nothing failed, and once
the stand-ins were let go all five cards were reviewed and merged.

**What is left of the language:** `extensions::reading`, for manifests;
the runner's model keeps hooks, retries, `for_each` and watchers, which no
behaviour decided then (each was offered to behaviours later: *As built: every feature of the runner reached and played*); and the word *blueprint* in names that are the
API's and the events' (`blueprint` in `/api/apply`, `instance.blueprint`,
the `blueprints:*` scopes), kept so that nothing that talks to the daemon
breaks.

**Tests.** The suites that played texts were moved onto behaviours: a
test's text is read as a package manifest is (`extensions::reading`) and
loaded as a behaviour of the suite's own (`crates/api/tests/suite/texted.rs`
and `texted.js`; the CLI suite's rig the same for a file it applies), and
the smaller suites have a plan of their own in Rust
(`crates/runs/tests/suite/plan.rs`). What was about texts only went with
them: the checker, the language for an editor, pins, vouching, forks, a
project's own texts, and the races. As landed: the API suite 1,022
(simulation included), the CLI suite 178 (11 of them, on packages,
examples and the guides of examples, wait for what was still a text to be one no more), the
conductor's 21 (its plays of the language's words went with it; the plays
of decisions stay), `kernel` 196, `behaviour` 26, `runs` 40,
`behaviours` 66, `modules` 33, `hosting` 114, `agents` 207, `studio` 183,
`gateway` 64, `comparisons` 39.

## As built: a project's own under a name that ships

With texts, a project could fork any shipped text, the round and the
stages among them, under the same name in its own folder, change it and
have it run with no restart: work in flight finished on the text it began
with, a standing tree stayed on what it reached until applied again with
`take`, and new work took the fork. Once nothing ran a text by default a
project's own text under a shipped name was not run, and the removal of
the language took the pins and `take` out with it: an instance kept the version it was applied with, and
applying one again by hand re-applied that same version, so nothing but a
parent starting it again moved it. This step gives every name that ships
the same parity as a behaviour.

**Naming.** What the runner finds among is now `Among([kept,
Among([shipped, scripts, brought])])` (`shaped::packaged::found_by`): what the
factory keeps first, then what ships. `Behaviours::find_for(project,
name, version)` is the door with a project: with no version, the
project's own current for the name (`behaviours.own`, keyed `<project>
<name>`), else the factory's current (`behaviours.current`), else the
latest that ships. A version is one text wherever it is kept, and a
project's own or the factory's under a name that ships is refused at a
version that ships, so `name@version` finds one behaviour whoever asks,
and nothing below the runner needs the project for it. `Among` tries each
in turn and says, where none has it, the sentence of the last that knows
the name (whose versions it lists). The conductor's `source_named(name,
project)`, which every `call`, `start`, apply by name and comparison
already went through, asks `find_for` with the project: so a stage's
round, a review, a stage started by the arrangement, a stage row's cell
and a comparison's way all find the project's own first.

**Loading.** `mw blueprint load [<name>] <file> --project <p>` (`POST
/api/blueprints` with `project`, and `name`, which the text must call
itself) keeps the version and makes it the project's current, said as
`blueprint.loaded` and `blueprint.current` with `project` (and
`replaces`, the version that ships, where one does). With no project it is
the factory's, for every project with none of its own. A name with a `/`
is kept only where something ships under it (`Kept::ships`, told what
ships as the node starts); the 19 texts that are no behaviour now are
refused by name. The loader holds what the behaviour may use
(`Engine::needs_of`: its actions' scopes and its `holds`, an area held by
holding what there is of it), since it runs as whoever started what it is
used in, as a project's own text ran only as somebody vouched for it.
`mw blueprint current <name> <version> --project <p>` makes another kept
version the project's.

**What is in hand keeps its version.** A run asks the version its flow was
made with, so a run under way is untouched by a load. Across a stop there
were two holes, both closed: a `call` taken up after a stop asks for its
child again where the child kept nothing (a round, a turn), and the child
was begun on what its name found then; and a run begun again under a
kept step (the round begun again by its stage) calls what it calls
afresh. Now the first is begun on what the child made before the stop
ran (`child::began_with`, from `child_since`), and the second on what the
run before it began each child on (`Anew::made_before`, a level at a time
from the kept step's run), wherever that or what the name finds now is
somebody's own. The work play below lost 6 of 10 of its gate's places
without the second.

**What stands keeps its version until taken.** A child that is running,
started or called again by what is above it (a stage the arrangement
starts again as a row changes, an arrangement its fleet calls again, a
round its stage asks for again as it takes up what it had), is held to the version it runs
(`Engine::held_to`, asked in `apply_over` for a `start`, a `call` and the
look below; never for a person's apply) where that or what its
name finds is somebody's own: the pin of a tree, for behaviours. Between
versions of what ships it follows the program, whose code it is, as
before. What became of `take`: `mw apply --process <id> --take`
(`POST /api/processes/{id}/apply` with `take`) applies the instance by
its bare name, so it takes what the name finds for its project; and `mw
behaviour take <name> --project <p>` (`POST
/api/projects/{id}/blueprints/{name}/take`) does that for every instance
of the name there that stands (its meta hears something) and runs
another version. Something started for one piece of work is left with
what it began with. An instance given another behaviour as its definition
is called by that behaviour and its version from then (`runs::called_after`
in each write of a definition, and `Live::redefine`), so `mw processes`,
a run's `blueprint` and the plays say which runs.

**Removing.** `mw blueprint remove <name> --project <p>` (`DELETE
/api/blueprints/{name}?project=p`) takes the project's pointer away in one
write with `blueprint.removed` (`now`: what is found from then): new work
finds the factory's or what ships; the versions stay kept for what runs
them; what stands keeps the project's own until it is taken, the same way.

**Saying which runs.** `mw blueprint list --project <p>` lists each name
the project runs or has its own of: what begins there now (its own, the
factory's, or as it ships, with the version) and what still runs another
version, by key. `GET /api/projects/{id}/blueprints` gives each behaviour
`from` (`program`, `package`, `factory` or `project`) and `finds`, and
each instance its version and `from`; the client's Behaviours page says
"This project's own" beside the version and, where new work runs another
than what runs now, which. `GET /api/blueprints/{name}?project=p` says
`finds` too, and each kept version the projects that run it, of those
whoever asks opens ([security.md](security.md) says which versions are
there for whom).

**Forking a behaviour that ships in Rust: no JavaScript copy** (core
behaviour can be changed in JavaScript without one). A copy of
each Rust core behaviour in JavaScript (the round with its work, turn,
keep, send and run, the three stages, the review, the merges, the pool,
the fleet, the board, the cards, the arrangement, role and agent: 8,490
lines of Rust in `crates/behaviours`, held by 2,358 of cases) would be a
second program held
equal to the first, every change made twice and raced, and a copy that
drifted would be a fork that did not do what it seemed to. So a Rust
behaviour is replaced by writing one from its interface and cases, and
the program hands out exactly what that needs, read from the code that
runs (it cannot drift): `mw blueprint show <name> --source` (`GET
/api/blueprints/{name}/source`) gives a JavaScript file whose `var meta`
is what the behaviour says of itself (`modules::forked::start`: takes,
hears with their names, does, holds, ends, `on_fail`, `stops`, `uses`,
`carried`, `keeps_nothing`, `one_at_a_time`) and whose `next` is to be
written, with a header that says so and how to load it; `mw blueprint try
<name> --view v.json` now asks one that ships too (it asked only the
factory's before), so a person's answer can be set beside the shipped
one's on the same view; and `mw blueprint cases <name>` gives a script's
cases and says for a Rust one that its cases are the program's suite.
`mw blueprint show <name>` of one in Rust says it is replaced by writing
a JavaScript behaviour from its interface and cases, and names two that
ship as JavaScript to read as models: `std/told`, which stands and hears
as a stage does, and `std/proposal-round`, started for a piece of work
and asking an agent as a round or a review does (`models` in `GET
/api/blueprints/{name}`).
For a JavaScript one, `--source` is its text, which loads as a project's
own once its `version` line is taken out. So that such a file can say
everything a Rust meta says, a script's meta may now say `carried`, a
setting's `choices`, and a setting of any kind the runner reads (`int`,
`duration`). A fork that does what ships and something more is a few
lines: the tests' round posts in the channel and calls `std/lane-round@16`
with what it was given, and their work does the same of `std/work@12`.

**What holds it.**

- `modules`' suite (`kept.rs`): a project's own under a name that ships is
  found for that project alone, by version for anyone, again after a
  restart, and taken away; refused at a version that ships, under another
  name than asked, by whoever vouches; the factory's under the name, for
  the rest.
- The API suite's `replacing.rs`, a row for each of the 75 texts that
  shipped at the installed build (`67fab12b`): of the 56 that are
  behaviours (21 Rust, 35 JavaScript), each is begun from what `--source`
  hands out and loads as a project's own; then, with a project's own of
  that name loaded with no restart, (1) it is what the shop finds and
  `till` finds what ships; (2) one of it begun before another version is
  loaded and waiting finishes as the version it began with; (3) what
  begins after runs the current one; (4) one that stands answers as its
  version until `take`, and as the new one after; (5) removed, the shop
  finds what ships, what stands keeps the shop's own, and the project's
  list says both. The 19 that are no behaviour now are refused by name.
- `replaced.rs`, with real work and stand-in agents: the round replaced
  while a card's worker is held (the card in hand is worked by
  `std/lane-round@16`, the next by the shop's own, `till` finds 16, and
  removed, the third by 16); the review replaced while a review is in
  session (the one in session is the shipped review's, the next card's
  reviewer is asked in the shop's own words, and removed, the third in
  the shipped words); a stage that stands (`std/reviewing`) loaded while a
  card is in review (the card ends under 19, a change of the stage's row
  starts it again and it stays 19, `take` brings it to the shop's own,
  which passes the next card with nobody asked, `remove` leaves it so
  until `take` again, and the third card is reviewed).
- Plays (`simulated::replaced`), two cards with the own loaded while the
  first is under way, stopped at every place (`SIMULATE=everything`,
  2026-11-28): the round replaced while a card is worked, 362 of 362 as
  meant; the round's work (`std/work`) replaced so, 361 of 361; the review
  replaced while a review is in session, 410 of 410; a stage replaced
  while a card is in review and then taken, 345 of 345. Each card's
  history and every line of the channel counted as often as said, and
  which version worked or reviewed each card. The gate plays the places
  of the own behaviour's runs, of the load and the take, and every
  agent's turn. What the plays found, each fixed and played again: a
  round its stage asks for again as it takes up what it had (a `call` of
  a child that is running) was begun on what its name found by then, so
  `held_to` holds a running child called again, as it does one started
  again; a call taken up after a stop read what its name found once to
  decide and again to apply, and a load between the two had the card in
  hand run the project's own (1 of 362, twice in three runs), so what it
  begins the child on is read once; and two cards passed by a person in
  one act merged in either order, which the scenario now does one after
  the other.

**Left as it is:** the reviewing stage's `rule` handler hears
`blueprint.current` of the router its row names whatever project it was
said for, so a project's own router loaded for another project asks the
stage's rule again, which finds the same and moves nothing. A carry says
`instance.updated` with the name the instance had (`blueprint`), not the
one it took. And a run of the factory's own behaviour (no project) that
stands is held the same way, so a factory-wide one is taken with `take`
in each project.

## What a blueprint could do, and how a behaviour does it

The switch was made on one condition: everything an author could
say and do with a blueprint, a behaviour can say and do too. This is the
inventory of what the language offered at the installed build
(`67fab12b`: `crates/blueprint/src/vocabulary.rs`, `catalog.rs`,
`crates/reader`, `docs/blueprints.md` and `contract/offered.txt`), each
with how a person does it now and whether that is the same. *How* names
where it is said: a field of a decision (`{ key, do, with, … }`) or a
decision of the runner's own (`do: wait`), a field of the meta, an
action, a setting (a row and its file), or `mw` and the client. Each
line says **same**; **closed by** the commit that made it so, with a
test that a person's own JavaScript behaviour does it (a feature of the
runner made reachable from a behaviour is **closed** too, each with a
play stopped everywhere: *As built: every feature of the runner reached
and played*; a project's own behaviour, and one under a shipped name
taking its place: *As built: a project's own under a name that ships*);
or **cannot**, with why and what comes nearest.

The tools made for blueprints (the checker, `mw explain` of a text, the
graph, the editor and its completion, the schema, the formatter, the
sandbox and `mw test`, a text in plain words, side by side) are out of
scope: they went with the language. What a behaviour may say and do
is in scope.

### What it is and what it is given

| A blueprint could | A behaviour now | |
|---|---|---|
| Be named, with a version of its own (`blueprint`, `version`) | Meta `name`, `version` (or its text's hash); `mw blueprint load`, `show`, `list` | same |
| Say what it is for (`description`) | Meta `description`, shown by `mw blueprint show` and `GET /api/blueprints/{name}`; every one that ships says it in one sentence (a Rust one's `DESCRIPTION`), held by `shippedjs::every_blueprint_that_ships_says_what_it_is_for_in_one_sentence` | closed by 7d05f011 |
| Take params, each with a type, a default, `required` and a `description` | Meta `takes`: `{ name, kind, default, optional, sentence }`; `mw apply --param`, the client's Settings…, a definition's file where a row names it | same |
| A param that is one of a few values (`enum`) | `takes[].choices`, refused as it is applied; a default or a choice that does not fit the kind refused at load | closed by 75c7a644 for scripts, the refusals at load by 7d05f011 (Rust had it, 503e) |
| A param of type `int` or `duration` | `kind: "int"`, `kind: "duration"` (any kind the runner reads), checked as a default at load and as a value when applied | closed by 75c7a644 for scripts (Rust had it) |
| Hand a whole mapping on (`...: ${params}`) | The behaviour writes it (`Object.assign`), with its own keys over it; a callee that takes what others do says `takes_more` | same |
| Durable `state` with starting values | `kept`; `set`, `keep`, `drop` decided, needing no declaration; a value not yet kept is read with the behaviour's own default (`view.kept.x \|\| 0`), and in `on_fail` and `stops` with `??` | same |
| Hold permissions (`permissions`) | What its `does` take, and meta `holds` beyond them | same |
| Set an environment for every action (`env`, a secret by `{ secret: }`) | Meta `env`, a secret named by a setting only | same |
| Attach others to every instance (`uses`) | Meta `uses` (`{ key, blueprint, with }`) | same (for scripts as well, once examples became behaviours) |
| Give `outputs` to whoever called it | The `said` of `{ end, said }` | same |
| Keep nothing as it goes (`durable: false`) | Meta `keeps_nothing` | same |
| Handlers taking turns (`one_at_a_time`) | Meta `one_at_a_time` | same |
| Up to `max_parallel` steps side by side, any number | At most 16 decisions in hand in one run (`MOST_IN_HAND`); children started each work on their own beyond that | **closed**: meta `most_in_hand` (16 where not said); played by `plays::meta::more_in_hand_than_the_usual…` |

### Steps

| A blueprint could | A behaviour now | |
|---|---|---|
| Do an action (`do`, `with`) | A decision `{ key, do, with }` of any action of the registry: all 162 offered at `67fab12b` are still registered, and `instance.live` beside them (`mw actions`) | same |
| Run steps in an order (`needs`), or side by side | Decide the next only once what it needs has ended in the view; decide several at once to have them in hand together | same |
| Pass a step over (`when`) | Not decide it | same |
| Let a step fail (`allow_failure`), or not | A failed decision is in the next view with `why`; one that `must` not fail fails the run | same |
| A step's `timeout`, and `on_timeout` | Decision `timeout`; it comes back failed, saying it ran out of time, and the behaviour decides what that comes to | same |
| `retry` with `max`, `backoff`, `factor`, `max_backoff` | Decide it again under a new key after it failed, with `wait` (`for`) between, counting the tries in the view | same |
| `again`: done once more from its start after a stop | A step of an action that is not safe to repeat comes back failed after a stop ("not safe to repeat"); the behaviour decides it again under a new key, as `again` would have | same |
| Hooks on a step (`on_start`, `on_success`, `on_fail`, `on_finish`), and a failure hook deciding `retry`, `continue` or `fail` | Decide what the hook did before the step, or after it as the view shows it ended or failed; decide again, go on, or `fail` | same |
| `if_fail_ask_agent` and `else` | After a failed decision, decide `agent.task` with what failed, then decide the step again or `fail` with the name it fails under | same |
| A `task` of steps, one failing failing the rest | `each` with one item of decisions done in order, or the decisions one after another, `must` where one failing stops the run | same |
| `for_each` over a list or a number, in turn | Decision `each`: an action for each, or each item's decisions in turn, taken up at the item it was at | same |
| Start a child for each of a list (`for_each` over `spawn` or `call`), any number | `start` and `call` are never items of `each`, so at most 16 in hand and some 250 a run (`std/features`, `std/pipeline` keep to that) | **closed**: `each` on a `start` or `call` decision, each child named by its item's `as` (or `<key>#<position>`), and any decision as an item of `do: each`; played by `plays::meta::something_called_and_started_for_each_of_a_list…` |
| Run a step on another device (`device`) | Decision `device` | same |
| A step's own environment (`env`) | Decision `env` | same |
| `labels` on a `call`, `spawn` or `task` | Decision `labels`; labels from outside with `mw apply --label` | same |
| `measure: <name>`: how long a step took and whether it went well, under a name | Not said of a decision, and a decision's `done` shows no time to measure it from | **closed**: a decision's `measure`; played by `plays::around::decisions_done_as_one_and_a_run_ended_inside_them…` |
| Read a step's `duration_ms` and `attempts` | `done` shows `key`, `do`, `status`, `output`, `why` only | **closed**: `done[].duration_ms` and `.attempts`, from the step's record; played by `plays::meta::more_in_hand_than_the_usual_and_what_a_behaviour_is_shown…` |
| `description` of a step, shown in a run | Not said of a decision | **closed**: a decision's `description`; played by `plays::steps::a_decision_that_fails_is_shown_so…` |
| `watch` after so long, saying an event filled from the step (`${self.…}`) | Decision `watch: [{ after, emit }]` | same |
| `watch` every so often, or on a line the step prints (`log:`), doing an action (`do`), under a `when`, or failing the step (`fail`) | Only `after` and `emit` are read | **closed**: `watch` rules with `every`, `log`, `do` and `with`, `when` and `fail`; played by `plays::around::a_step_that_is_watched_ends_the_same…` |
| `${ }` holes in a step's `with`, filled by the runner as the step begins | A decision is written as decided, `${` and all (`runs::asked::literal`), unless it says `holes` | **closed**: a decision's `holes: true` has its `with`, `as`, `device`, `env` and `labels` filled as its step begins, in the language a text's holes were written in (`runs::expr`), and a `set` works out what it sets when its turn comes. Restarts stay exact as a text's did: what is recorded and shown is the decision as decided, holes and all, so a restart asked again gives the same answer; a step taken up is filled again from what it reads then, as a text's step was. Played by `plays::meta::what_an_instance_keeps_as_it_begins_and_adds_to…` and `plays::meta::two_handlers_that_each_add_one…` |

### Waiting, handlers and time

| A blueprint could | A behaviour now | |
|---|---|---|
| `wait` for a duration, an event (`where`, `timeout`, `after`, `scope`, `say`), or for what it started to end (`ended`) | The runner's own `wait`, with the same arguments | same |
| A handler on an event, with `for:` (plain equalities, `${params}`, `${instance}`, `${target}`) | Meta `hears: [{ name, on, where }]` | same |
| A handler's `when` | Its run's first answer: one that ends at once having decided nothing begins no run (`Engine::passes_by`) | same |
| A handler's `scope` (`project`, `fleet`, `own`, `target`) | `hears[].scope`; a scope that is none is refused at load | same (refusal closed by 7d05f011); and `tree`, which no text had (decision 0052) |
| A handler at a time of day (`at`) | `hears[].at`, which may name a setting | same |
| A handler on a timer (`every`) | `hears` says no `every`; the runner has the timer (`TriggerSource::Every`) | **closed**: `hears[].every`; played by `plays::meta::handlers_that_go_by_the_clock…` |
| A handler on what an action gives when it changes (`poll`) | `hears[].poll: { every, do, with }` | same |
| A burst of events made one run (`debounce`) | `hears` says no `debounce`; the runner has it | **closed**: `hears[].debounce`; played by `plays::meta::handlers_that_go_by_the_clock…` |
| Events said from outside only (`outside`) | `hears[].outside` | same |
| Runs that take turns by a key (`turn`) | `hears[].turn` | same |
| Several handlers, each named | `hears[].name`, the run's `by` | same |

### Calling, starting and carrying

| A blueprint could | A behaviour now | |
|---|---|---|
| `call` another and wait for its outputs | Decision `{ do: "call", with: { blueprint, with, as, environment } }` | same |
| `spawn` one and go on | Decision `start`, the same arguments | same |
| Name the child (`as`), start it under an environment (`environment`) | `with.as`, `with.environment` | same |
| Call itself | `call` of its own name | same |
| Stop an instance, or a child by its key (`stop`, `missing_ok`) | The runner's own `stop`, which may also be told what leaves the one it finds be (`unless`: a param or label of it compared with a value, asked as it is found) | same |
| End the run (`end`), or fail it on purpose (`fail`) | `{ end: outcome, said }` (one of meta `ends`); decision `fail` | same |
| Say an event (`emit`), of a project (`project`) or to one instance (`to`, with the receiver's `for`) | The runner's own `emit` | same |
| `log`, and a measurement of its own (`measure` with `name`, `value`, `ok`, `labels`) | The runner's own `log` and `measure` | same |
| Hooks of the whole blueprint: `on_success`, `on_finish` | Decided before its `end` | same |
| `on_fail` of the whole blueprint, with `${run.error}` | Meta `on_fail` (`${params}`, `${state}`, `${run.error}`) | same |
| `on_stop`, filled from params and state | Meta `stops` | same |
| A `when` on a hook of the blueprint (`on_fail`, `on_stop`) | `on_fail` and `stops` say no `when`: every one is done | **closed**: `when` on an entry of `on_fail`, `on_success`, `on_finish` and `stops` (and `stops` may do the runner's own `emit`, `set`, …); played by `plays::around::what_is_done_as_steps_start_and_end_and_as_a_run_ends…` and `plays::meta::what_is_said_set_and_done_as_something_stops…` |
| Take a new text in place with `on_update` (carried, not begun again) | Meta `carried`: an apply over it keeps what it keeps and its runs, and nothing is asked | closed by 75c7a644 for scripts (Rust had it, the stages); 7d05f011 refuses one that is not a flag and holds both ways with a script |
| `on_update` steps that see `was` (`version`, `revision`, `state`, `params`) and set what is kept from it | A carried behaviour is not asked at the update, and no view shows `was`; the stages do it at their next run (`updated`, in the stages) | **closed**: meta `on_update` entries (`${was.state.n}`), and `asked_as_carried`: a run `on_update` asked of the behaviour, its view's `was`; played by `plays::meta::what_is_said_and_done_as_a_behaviour_is_carried_over…` and `plays::meta::a_behaviour_asked_as_it_is_carried_over…` |
| A failed update put back to the text and state it had | The runner's own, for an apply over a behaviour as for a text | same |
| What it reaches checked as it is applied | `reach.rs`: a behaviour named is found and its settings checked as it is applied | same |

### What a run is shown

| A blueprint could read | A behaviour now | |
|---|---|---|
| `params` | `view.about` | same |
| `state` | `view.kept` | same |
| `steps.<id>.ok`, `.failed`, `.skipped`, `.status`, `.out`, `.count`, `.error`, `.reason` | `view.done[]`: `status`, `output`, `why`; a count is `output.length` | same |
| `event.topic`, `.data`, `.source`, `.ts`, `.seq` | `view.heard`, whole | same |
| `item`, `index` | Its own JavaScript, over `each` | same |
| `instance.id`, `.key`, `.project` | `view.instance` | same |
| `instance.name`, `.parent`, `.device` | `view.instance` has no `name`, `parent` or `device` | **closed**: `view.instance.name`, `.parent`, `.device`; played by `plays::meta::more_in_hand_than_the_usual_and_what_a_behaviour_is_shown…` |
| `target` | `view.instance.target` | same |
| `profile.name`, `profile.vars` | `view.profile` | same |
| `environment.name`, `environment.vars` | `view.environment` | same |
| `run.id` | Not in the view | **closed**: `view.run.id` (and `.flow`); played by the same |
| `was` | Not in any view (above) | **closed**: `view.was`, in the run that carries it over (`asked_as_carried`); played by `plays::meta::a_behaviour_asked_as_it_is_carried_over…` |
| `self` in a hook or a watch | In `watch`'s `emit` only (`${self.duration_ms}`) | same (the rest are hooks, decided) |
| The functions and operators (`len`, `matches`, `where`, `sort`, `sum`, `from_json`, `?:`, …) | JavaScript, with its regular expressions and `JSON.parse` | same |

### Words, texts, versions and packages

| A blueprint could | A behaviour now | |
|---|---|---|
| Ask an agent in words from a file beside it, linked and held to its version (`text.put` `from:`) | Meta `words`; the `.md` files of `prompts/` beside the file are handed with it by `mw blueprint load` (`words` of `POST /api/blueprints`), kept with that version and in its hash; in `view.words` and read by `text.put` `from:` | closed by b983f49f |
| A project's own words (`text.put` `own:`, a role's prompt) | The same | same |
| A comparison's way reading other words (`--prompt`) | The same | same |
| A package bringing texts (`blueprints:`) | `behaviours:` in its manifest (`<package>/<name>`), each version kept | same |
| A package bringing the words its texts link (`prompts:`) | The `.md` files of the package's `behaviours/prompts/`, kept with the version that reads them; one a meta names that the package has not refuses the package | closed by 5e986a75 |
| A version of its own, held: other text under a kept version refused | The same, for a script and a package's behaviour, and for other words under a version | same |
| A running instance on the text it was applied with (pins), moved on with `take` | An instance names its version and keeps it whatever is loaded since; what stands, started or called again by what is above it, is held to its version where a project's own is in play (`Engine::held_to`); `mw apply --process <id> --take`, and `mw blueprint take <name> --project P` for all that stands of the name | closed by 6cb9dbf6 and 2b7f40f8 |
| Go back to an earlier text | `mw blueprint current` an earlier version (`--project P` for a project's), apply `name@version`, or `mw blueprint remove <name> --project P` to go back to what ships | same (`remove` by 75c7a644) |
| The history of what an instance was given | `GET /api/processes/{id}/versions` | same |
| Trust and vouching: a project's own text written by somebody who may not run it does not run until somebody who may vouches | A behaviour runs only once somebody holding `blueprints:run` loads it, and the loader must hold what it may use (its actions' scopes and `holds`, `Engine::needs_of`), since it runs as whoever starts what it is used in; nothing in a project's folder runs by being written there | closed by 2b7f40f8 |
| A project's own texts (`@blueprints/`, in the project's repository, taking effect live) | `mw blueprint load [<name>] <file> --project P`: kept as the project's own versions, found for that project first, live with no restart; `mw blueprint list --project P` says which runs where. Where the project's files are followed (`mw settings follow`), a file saved as `<product>/behaviours/<name>.js` of its folder is loaded so as it is saved, as whoever follows them; one that does not load changes nothing and is said in the project's channel or the follower's inbox (`blueprint.refused`) | closed by 75c7a644 and 2b7f40f8, saved files by add01f97 |
| Fork a shipped text in a project, the fork running in its place there | A project's own behaviour under any name that ships, found for that project first; work in hand finishes on what it began with; `mw blueprint show <name> --source` hands out a starting file (a Rust one's meta, its `next` to write) | closed by 75c7a644 and 7377a9fa |
| An example put into a project | `mw example add <name>` loads its behaviours | same |

### Settings, comparisons, devices and secrets

| A blueprint could | A behaviour now | |
|---|---|---|
| Be what a row names (a stage's `review`, `merges`, `routes`; a segment's `does`; a pipeline's trigger) | The same cells name a behaviour, the program's own or one the factory keeps, and its own settings are cells beside it | same |
| A project's pipelines (`pipelines/<name>`) | A `triggers` row names a behaviour, called under the row's key and environment | same (a project's own by 75c7a644) |
| Be a way of a comparison: a version, another text, other params, other words; `--per item`, shares, rules, `compare show`, `end --goes` | Ways name a behaviour, `name@version`, `--with` settings and `--prompt` words; the rest as it was | same |
| More than one device, and where there is room (`device.pick`) | Decision `device`, the action `device.pick` | same |
| Secrets, only by name in an environment | `env` of the meta or a decision, `{ secret: … }` | same |
| Its own events heard by its own handlers | `emit`, and `hears` of the same topic | same |
| Started by hand with params, a key, a project, an environment and labels | `mw apply <name> --param … --key … --project … --label …`, `POST /api/apply`; the client's Settings… on an instance | same |
| Stopped by hand | `mw stop`, `POST /api/processes/{id}/stop` | same |
| Its runs and steps read | `mw runs`, `mw run <id>`, `mw logs <id>`, the client's run pages (each decision by its key) | same |
| Stopped at a step to see it taken up (`mw down --at <step> --of <name>`) | The same, a behaviour found by its name whatever its version | same |

### Counted

Of 99 lines: 75 same; 3 closed here (7d05f011: what a script is for,
with a misspelt scope, a choice or default that does not fit, and a
`carried` that is no flag refused beside it; b983f49f: words beside a
behaviour of somebody's own; 5e986a75: words beside a package's
behaviour); 7 closed by a project's own under a name that ships (a
setting's choices, `int` and `duration`, `carried`, pins and `take`,
vouching, a project's own, a fork of what ships), of which a project's
own saved as a file of its folder is closed here too (add01f97); 14
closed by every feature of the runner reached (holes filled by the runner
among them). Those lines cite their commits (`75c7a644` to `14a544ce`);
the tests here of `carried`, `choices` and `int` hold from a script what
was built there.
What each closing holds:

- `crates/api/tests/suite/ownscript.rs`: a script with a description and
  settings of choices, `int` and `duration` is shown with them, refused
  a value outside them as it is applied and given one inside; a meta
  that says any of them wrong (a default not among its choices, a choice
  of the wrong kind, an `int` that is not whole, a duration that is not
  one, a scope that is none, `carried` that is not a flag) is refused at
  load with the sentence; a script that says `carried`, applied again
  with another step, keeps its count and adds the new step without its
  main run begun again, and one that does not is begun again; a script
  loaded with `prompts/ask.md` reads it in its view and fills it by
  `text.put`, other words are another version, and the older version
  still reads its own words.
- `crates/cli/tests/suite/behaved.rs`: `mw blueprint load` hands the
  `.md` files of `prompts/` beside the file, refuses one whose meta
  names a words file not there, and loads other words as another
  version.
- `ownscript.rs` again: with the shop's files followed, a behaviour saved
  as a file of its folder (and its words beside it) is loaded as the
  shop's own and runs there; saved broken, nothing changes, the last good
  one runs and the follower is told why in their inbox (the shop has no
  channel); put right with other words it is loaded again; and one saved
  while the daemon was away is loaded as it starts. Crowded 24 times,
  three at once on two processors: none failed.
- `crates/api/tests/suite/brought.rs`: a package whose behaviour reads
  `behaviours/prompts/hello.md` is refused without it, reads it once
  installed and after the daemon starts again, and other words under
  the same version are refused.

Of these, only the words and the saved files reach across a stop: the
words are kept with the version, so a view made again after a start shows
the same words, and a file saved while the daemon was away is looked at as
it starts (each test starts the daemon again). A file is looked at again
whole wherever it is heard of, and loading the same text again is
nothing new, so a stop in the middle of a look leaves it to the next. A load and the refusals are
one write or none. A `carried` instance across a stop is the runner's
carry, played at every place for the stages and for a project's
own taken (`simulated::replaced`).

## As built: an agent's reactions, activated by its slot (`std/agent-reactions`, card 1177)

The first of decision 0026's blueprints that a slot activates, a script of `behaviours/std/` like the rest:
it hears its agent's turns queued, begun and ended and decides `agent.react` for each that answers
something, the agent's 👍 and ⏳ on it, the ⏳ taken off at the end; its cases in its meta (taken, begun,
ended, failed or called off, begun again after a restart, a card's round passed by, an emoji set to
none, a react that failed ended, the main run). How a slot activates it, whose reaction it is and how a
restart goes are in `agents.md`, *What an agent does beyond the hard rules*.

It was raced against nothing: it is a new blueprint, the first version of its name, so no instance ran
an earlier one, and the rule that a new version changing what a running instance does is raced against
the one before has no version before to race. What it replaced was no blueprint but the client's line
"… is on it", which the daemon never said. `std/agent` takes one more setting (`activates`) whose empty
default is the usual list, which is what an instance of it from before is given as the daemon starts;
what its own steps decide is the same (one more argument of `agent.ensure`), so it stays version 3.

**Version 2 (card 1204).** `std/agent-reactions` 2 also hears `agent.turn.handed` of its agent: a turn handed
to it as another of its role was stopped (`hand_on`) has that agent's 👍 taken off (`agent.react` with `from`) and
its own put on, each a decision of the run, which ends once both are done however they went; three cases more in
its meta. 1 is answered by what ships now (`behaviours::WAS`): an instance of 1 is found with 2's meta, so it hears
the handed turn as 2 does, as the API suite's `agentreacted.rs` holds with an agent activating
`std/agent-reactions@1`. Nothing of a version kept is written down (`WRITE_TEXTS` holds a package's blueprints,
not those of `behaviours/std/`). **Not raced**: on every turn 1 hears, 2 decides what 1 decided, step for step;
what differs is a turn handed on, which 1 never heard, so a race would count only that 2 moves a 👍 where 1 left
it, which the test holds. `std/role` 7 and `std/arrangement` 22 pass the row's `activates` with no new version: an
empty cell hands `std/agent` the usual list it was given before.

**Version 3 (card 1312).** The owner's word (2026-12-11): an agent does not thumb up every message it sees; its ⏳ is
enough. `std/agent-reactions` 3 puts nothing as a turn is taken unless it is told an emoji for that, and its ⏳ as
before. Its two settings, `taken` and `working`, are optional with no default: said (empty for none) they are the
agent's own, given to its instance (`mw apply --process <id> --param taken=👍`); not said, the factory's variables
`reactions_taken` and `reactions_working` (`view.profile.vars`) choose; and neither said, none taken and ⏳ working.
Each is read at the next turn, the daemon running on: an instance's params and the profile's variables are both read
as a run is asked. A turn handed on moves nothing where no emoji for taking it is chosen. Eight cases more in its meta.

- **Carried as the daemon starts.** 2 stays registered (`behaviours::WAS`), answered by 3's text; but an instance of 2
  holds 2's filled default (`taken: 👍`) in its params, so 3's text would go on putting it. `Agents::activate_owed`
  now counts an activated blueprint on another version than its name finds now as owed, and applies it again, which
  carries it to 3 with 3's settings: the owner's factory puts no 👍 after an install and a restart, with no command of
  theirs (`agentreacted.rs`, an instance left on 2 by hand in its rows). One named with its version
  (`std/agent-reactions@1`) is held to it, as before.
- **What a person told one agent is kept.** `Agents::activate` applies each activated blueprint again as the agent
  is brought up; it now hands an instance on the version its name finds now the params it has, so an agent's own
  emoji survive `mw agent set` and a fleet's row changing. One carried to another version starts from that one's.
- **The runner's pass-by** (`Engine::passes_by`), which asks a behaviour once before a run is begun and begins none
  where it would end at once, now shows it the profile, the environment and the words its run is shown. Before, a
  behaviour that read `view.profile` was passed by on a view that had none: the factory's `reactions_taken` was never
  put, while `reactions_working` was (its fallback ⏳ was not empty, so the run was begun and shown the profile).
- **Not raced.** A race counts what two versions do on the same work; what 3 changes is which emoji `agent.react` is
  handed, the 👍 as a turn is taken, and nothing of what any other step or turn does: no card, no turn, no message is
  decided otherwise. It is cosmetic, the owner asked for it by name, and the tests hold each case.

## As built: a card's own review policy

The case: a work item in flight is to have a council added to its
review, for that card alone, with nothing interrupted. A card carries its
own review policy over its column's, a field at a time, and either is
taken from the moment it changes (`docs/fleet.md`, *A card's own review
policy*).

- **Versions.** `std/board` 17 declares the card's five fields (16 kept);
  `std/reviewing` 20 reads them and hears their changes (18 and 19 kept);
  `std/review` 13 takes `decides` and weighs `review.arranged` whole (12
  kept); `std/seat` 1 is new. Each earlier version is the same behaviour
  under its old number, so an instance on it goes on with what it keeps.
- **Where it lives.** What is pure is `deciding::policy` (what is taken
  from where, the word a review is begun under, what marks come to, what
  a change between marks does), with cases in the `deciding` suite; what
  the stage does with it is `behaviours::councils`; a seat is
  `behaviours::seat`; `agent.task` with `seats` takes `decides: all`
  (`agents::council`). The card's fields are `typed::models::CARD`, set
  by name through `studio`'s board.
- **`seating: each`** has a council with no review instance and no pool
  place: the agents' own queues are its queue, so it holds no other card
  back. `together` is `std/review` as it was.
- **Defaults.** `decides` unsaid is `all` where seats are taken each and
  `enough` where together, which is what every review was: no row and no
  running factory changes until somebody says otherwise.
- **The route by hand** (`mw board route`) moves a card in work
  out of `doing` at once, which stops its round (`moved_away: stop`); it is
  held only for a card riding a train whose gates run. It is not changed
  here: a card's own policy is the way to give one card a council.
- **Held by** the API suite's `carded.rs` (the case with another
  card in the column, a change between marks, a column change that
  reaches one card and passes by another, a card's change in session
  under `finish` and `restart`, `each` against `together`), the play
  `simulated::policied` (a council given in work, the card's and the
  column's policies changed between marks, stopped at each place of the
  council), the CLI suite's `board review`, and the classic client's `src/cardreview.test.ts`.

## As built: where a worker's questions and reports go

The case: a worker's report that its change was written but not run went
to the project's channel, while the person worked from the card with an
agent following it there, and was never seen. What a worker has for a
person is now said on the card first, naming the card's lead, and in the
channel only where nobody answers on the card within a wait (`docs/fleet.md`,
*Where a worker's questions and reports go*).

- **Versions.** `std/working` 19 (18 kept; 20 since, *a board's rules*) works out where it goes and
  starts `std/asks` 1 (new) once the round has ended; `std/lane-round` 17
  (16 kept), `std/work` 13 (12 kept) and `std/turn` 10 (9 kept) take
  `posts` and then say nothing of it themselves; `std/board` 18 (16 and 17 kept) declares a card's four
  fields; `std/told` 7 (6 kept, `WAS`) hands `naming` on. Each earlier
  version is the same behaviour under its old number. A round asked for
  without `posts` (by a stage or a project's own text from before) says
  what it always said, where it always said it.
- **Settings.** Four cells of `stages` (`asks_first`, `asks_wait`,
  `asks_then`, `asks_lead`, grown into older tables as the daemon starts)
  and the same four fields of a card (`typed::models::ASKS`), read by
  `deciding::asks` with cases in the `deciding` suite; shown by `GET
  /api/board/items/{id}/asks` and `mw board asks`.
- **Events.** `card.asked` is described where it is emitted
  (`behaviours::events`, `naming` among it). An event of a family anybody
  may say (`card.*`) was held to its description only where the family
  was the program's own, so one described is now held to it whatever its
  family (`behaviour::EventList::fault`); and the API suite's
  `emitted.rs` reads the behaviours' source for every topic they emit,
  listing those not described yet.
- **The timer** is the runner's own `wait` (an event with `timeout`, kept
  in the step's checkpoint), a row of *Being told, not looking*.
- **Held by** the API suite's `leads.rs` (followed and answered, nobody
  answering with and without a lead, a question answered by the lead,
  each setting by the row and by the card, what is shown) and
  `asksplayed.rs` (stopped at each place of the saying and the wait).

## As built: a board's rules, and the bot giving the cards it takes

The case: the bot already made a board's moves (a card's history said
*conductor moved it from ready to doing · via std/lane-round*), but people
saw a "stage" on the column a card was taken from, nothing on the column
it went to, and nobody's name in its Assigned to. A stage is now said as a
rule of the bot's, the bot gives each card it takes to an agent, and how a
rule goes is three settings with defaults that are what it always did
(`docs/fleet.md`, *A stage is a rule of the bot's*).

- **Versions.** `std/working` 20 (18 and 19 kept, the same behaviour under
  their numbers): `agent.assign` before each round, `rules.takes` in
  `begun` and `go`, and three handlers more (`assigned`, `regiven`, and
  `by_hand` in `back`), heard last. A stage carried over from 19 runs 20's
  code, as a Rust behaviour does: its row says nothing of `driven`,
  `paused` or `gives`, which `std/arrangement` fills with `bot`, `false` and
  `role`, so the one thing it does that it did not is to write whom a card
  is given to. The round, the work and the turn are unchanged: a round is
  asked of the agent the card was given to by its `agent`, which it always
  took.
- **Settings.** Four cells of `stages` (`driven`, `paused`, `gives`,
  `gives_to`; grown into older tables as the daemon starts), read by
  `deciding::rules` with cases in the `deciding` suite.
- **Blocks.** `rules.takes` (whether a card is taken now, and why not),
  `rules::chosen` (who gets it), `rules::said` (each column's sentences,
  what a rule says where it brings cards, the head's few words), and two
  words of `work`: `given` and `hand` of `work.turn`, `given` of
  `work.ended`.
- **Shown by** `GET /api/board/{project}/rules` (`served::rules`), `mw board
  rules`, `mw help rules`, and each column's one menu in the client
  (the classic client's `src/views/columnmenu.tsx`), with each column's filter and sort kept
  with the board's view (`lanes` of a view, `typed::views::Lane`).
- **Not raced.** What a running stage does is unchanged where its row says
  nothing new, but the assignee it writes; no comparison was run of 19
  against 20.
- **Held by** the API suite's `ruled.rs` (given by the bot and said so,
  paused, moved on by a person, each way of choosing, a card given to a
  person, one given to an agent, one given to another agent while worked),
  the CLI suite's `ruled.rs`, and the classic client's `scripts/ruled.mjs`.

## As built: who works a card and which stages it goes through, by what it is

The case: bugs to one worker and design cards to the architect, bugs
skipping design and docs cards skipping the tests, each a setting that
holds from the next card (`docs/fleet.md`, *Which cards it is for*).

- **Who works it.** `gives_to` lines are read where `gives` says `role`,
  its default, as well as `labels`: one cell to write. A kind in a line
  is any word it is known by (`agents::assign::kinds_of`). A table
  automation that sets the assignee by kind works with no change.
- **Which stages.** Two cells of `stages` (`only`, `skip`) and two
  fields of a card (`skips`, `through`), read by `deciding::passing`
  through the action `item.passes`; `docs/working/fleet.md` says where.
- **Versions.** `std/working` 24 (18 to 23 kept), `std/reviewing` 21 (18
  to 20 kept), `std/planning` 8 (7 kept) and `std/board` 26 (16 to 25
  kept, 25 being card 1032's kind hierarchy). Each earlier version is the same behaviour under its number.
- **Not raced.** A stage with nothing said decides what it did, with no
  step more; a stage now reads its card before it looks whether its role
  has anybody, one step more only where it has nobody.
- **Held by** the API suite's `bykind.rs`, the `deciding` suite's
  `passing.rs` and `rules.rs`, and the CLI suite's `ruled.rs`.

## As built: a table's automations (`std/automations`, card 158)

The case: "set up an alert from the conductor that gives me an inbox
message if the build time is greater than 20 minutes ... some sort of
trigger when an entry has a cell with a particular value or meets some
condition to then have the conductor do something". An automation is a
row of its project's `automations` (model `automation`): its `table`,
`when` (`matches`, `added`, `changed`), `if` (a view's filter, as JSON),
`then` (what is done, as JSON), `on` and `limit`; the factory writes who
wrote each of the cells it goes by (`table_by`, `when_by`, `if_by`,
`then_by`).

- **What decides whether one is due is no run.** It is asked in the write
  that keeps the row (`studio::automated`, in `save_also`,
  `put_many_saying` and what lays rows in), with the row as it was read in
  that write: one comes to match where the row meets its conditions now
  and did not before, or was not there. Nothing is kept of which rows
  matched; a row that matched before the automation was made, or while it
  was off, is not acted on until it stops and comes to match anew. A value
  that moves by itself (a day said as `today`) is judged at the write: a
  row is never set off by the clock. That write keeps a ticket
  (`automation_acts`) and says `automation.due`, or `automation.held`
  once an hour past its limit or at the end of a chain of three, so a row
  that sets nothing off begins no run, and an import of a thousand rows
  none where nothing matches.
- **`std/automations` 1** (`behaviours/std/automations.js`), applied for a
  project by whoever makes its first automation (`automations::Automations::make`),
  declares the table and hears `automation.due`: `automation.due` (what is
  to be done, as the row says now, or why nothing: switched off, deleted,
  its row gone, done already, or whoever wrote it may no longer), each of
  `automation.do` in turn, `agent.task` for one that asks an agent, a
  thing that fails said and the next done all the same, and
  `automation.done`. Its cases are in its meta.
- **As whom.** What is done is done as the writer of `then`, credited to
  the factory's bot, within what everybody who wrote it may do, asked again
  each time (`Automations::wrong`). A set field's event says the chain
  (`automated`), so an automation never sets itself off.
- **Once.** The ticket is what each thing is done by: a told line says
  `once <ticket> <step>`, a message keeps the step that said it, a field
  set again is no change; `automation.done` writes what came of it once.
  A daemon stopped anywhere tells nobody twice (the API suite's
  `automations.rs`).
- **Not raced**: a new blueprint, with nothing before it.

## As built: every feature of the runner reached and played

The removal of the language took the runner's plays with it: what they played
was written in its words. Each is played again, stopped at every place,
on behaviours of the runner's suite (`crates/runner/tests/suite/plays/`,
from 23 tests to 108), and every feature a blueprint could use at
`67fab12b` is reached from a behaviour: a decision's fields and the
runner's own `end` and `noop` (section 1, *What a decision may say
beside its action*), the meta's (*Meta*), and the expression language a
text's holes were written in, which fills holes again (`runs::expr`).
The table of every feature, how a behaviour reaches it and its play is
in `restarts.md`.

Played so, the runner was found wrong in five places, each put right:

- A handler whose runs take the instance's turn was judged as its event
  came, on what the run ahead was about to change: now when
  its turn comes (`Handler::wants`, `plays::turns`).
- An instance that rests once what it started has ended said its last
  run gave nothing where the run ended in the moment it was read: what it
  gave is read in the write that rests it (`Store::rest_process`).
- A run taken up a second time with an item of a decision over a list
  over read that item's steps as steps a text had left, and failed in
  the decision's place (`runner::asked::steps`).
- A `call` taken up after a stop said again that a comparison left the
  name it starts as written (`Engine::way_for`, `plays::compared`).
- A decision's own `emit`, done again, found what its `on_start` said
  and took it for its own (`said_before`).

And one in a shipped behaviour, met by the API suite once the fix of a
wait that names where it heard its event was in: a stage taken up with its row's keeping in hand ended its
run and called the keeping off, so the next change it heard routed the
cards again (`stage::take` waits for it now).

## As built: pipelines that fill a table (`std/fills`, `std/fill`, card 805)

What a table's rows come from is a setting: a contract, a row of the
project's `fills`, read by `typed::contract` (`docs/working/projects.md`,
*Pipelines that fill a table*). Two blueprints run them, each with its
cases in its meta: `std/fills` 1, the project's keeper, which declares the
table and starts or stops a `std/fill` for each row (`fill.contracts`
says which can run, and why not); and `std/fill` 1, one a contract, which
hears its contract's topic and fills a row each round (`fill.contract`,
the shape blueprint by `call`, `fill.shape`, `rows.read`,
`record.add`/`record.update`), saying what it came to as it ends. The new
actions are the settings crate's (`settings::fills::register`); writes are
the actions every blueprint has.

**What the door gained**: a hole in what an outside handler hears
(`on: "${params.topic}"`), filled from the instance's settings as `where`
and `at` are, and only to a topic that may be said from outside
(`behaviour::outside::sayable`); a handler whose hole fills to another
hears nothing and says so (`handler.failed`). Since an outside topic is
never the runner's own, such a hole is not taken to be owed `run.*` and
`step.*` (`runs::ran::heard_by`), so a factory with pipelines keeps no more
of what the runner says than one without. Nothing else of the runner
changed.

**Not raced**: two new blueprints, with nothing before them. The insights
example was a blueprint of its own (`insights`), loaded by whoever used
it: it is now four contracts and a shape blueprint, making the same rows
(the API suite's `outside.rs` holds them to what it held the blueprint
to). A factory running `insights` keeps it until moved by hand
(`examples/insights/README.md`).

**What a round keeps (card 1130).** A step's output is kept with its run
(runner.md, *Step and run records*): a round keeps what it decided, never
a table it read. `std/fill` finds its row by `rows.keyed` since version 3
(card 843), two rows at most; the insights example's shaping
(`examples/insights/shaping.js`) found its train with `rows.read`, which
gave every row of the table as the step's output, and read every install
to pick one. It now finds the train by `rows.keyed` and the installs of
its release by `rows.read` with `saying: { built: { starts: ... } }` and
`only: ["chosen"]`. The shaping is a loaded blueprint whose version is
its text's hash, so a factory has the new text when it is loaded again
(`mw blueprint load examples/insights/shaping.js`); a call begun under
the old text finishes on it, and the new one reads a train found by
either (`row`, or `chosen` of a run taken up). **Not raced**: it decides
the same rows and writes the same fields; what changed is what its steps
keep (the API suite's `outside.rs` and `trainsdated.rs` hold it to the
rows they held before).

## As built: smart connect, a file once (`std/connect`, card 808)

A file of a project made a table from a contract an agent proposes and
the person who asked approves (`docs/working/projects.md`, *Smart
connect*). `std/connect` 1, JavaScript, a main run of keyed decisions
(`Steps.need` as `std/visualise`), each stage an action of the `sources`
crate. The person's answer is heard by the runner's own `wait`, begun
after the place where the proposal was said (`after`), so an answer said
between the two, or while the daemon is away, is heard; the door accepts
one only while the wait is in hand. The load is one step that keeps its
place in what it says in each window's write, as `record.add` finds what
it left. Nothing of the runner changed.

**Not raced**: a new blueprint, with nothing before it.

## As built: a file kept in sync (`std/connect` 2, card 821)

`std/connect` 2 keeps a file in sync (`docs/working/projects.md`, *a file
kept in sync*): a connect may say `sync`, and an instance whose `pipeline`
is a row of `fills` is a round of it, its own main run of keyed decisions
(`sync.*`, crate `sources`). The approvals a round asks for (the next
version of its contract, every round's changes, removals past its guard)
are each a `connect.shown` and a `wait` for `project.connect.decided`
after it, at the steps `decided`, `allowed` and `guarded`, decided at the
same door. Version 2 decides, for a connect with no `sync`, what version 1
decided, step for step and with the same arguments, and its texts are
answered by the program's own, so an instance begun under 1 is taken up by
2 where it was. Nothing of the runner changed.

**Not raced**: what it changes of a connect is a part it did not have.

## As built: a file synced by itself (`std/synced`, card 822)

A file kept in sync may sync by itself, on a timer, at a time of day, or
as it changes (`docs/working/projects.md`, *a file synced by itself*).
`std/synced` 1 (2 since card 891, below), JavaScript, one a pipeline (`synced-<row>`), kept going by
`std/fills` 2: its main run starts what waits for its rounds (`std/later`,
`std/pipeline-at`, or `source.follow`), and each of its handlers asks for a
round (`sync.begin`, crate `sources`), which `std/connect` 3 runs as Sync
now's. `std/connect` 3 takes `when`, `began` and `late`: a connect kept in
sync is held to the `when` asked for where 2 held it to `asked`, and a
round begun by itself says what began it and tells its line about the
pipeline. With none of the three said, 3 decides what 2 decided, step for
step, so 2 is answered by what ships now (`behaviours::WAS`), and so is
`std/fills` 1, which 2 decides as it did but for a file synced by itself,
which 1 never had, and for a row taken away, where it also stops what
syncs it (missing, a step that changes nothing). Nothing of the runner
changed.

**Not raced**: what each changes is a part none had.

**`std/synced` 2 (card 891).** 1 followed a watched file in a step of its
main run. What is said before an instance is active is heard by nobody
(runner.md, *How handlers behave*), so a change said between that step and
`instance.active` was lost, and one written before the step was taken by
the follower's first look for how the file is: either was read only once
the file changed again. 2's main run follows nothing; its handler `first`
(its own `instance.active`, not a timer's) follows the file and asks for
a round with `first` (`sync.begin`: begun only where the file is other
than the last round read, and not said to be late). 1 is answered by what
ships now (`behaviours::WAS`): an instance of 1 is already active and
following, follows again on `system.started` as 2 does, and never hears
its first moment again. **The race** (run as 2 was built, 1 as it last
shipped loaded as the factory's own): a file connected and written at once,
written once it is followed, written while paused and resumed, and written
while the factory was stopped. 2 began a round for each, each `synced`;
1 began none for the first and the third, its rounds the same as 2's
otherwise, and the table the same once the file changed while it was
stopped. Crowded 40 at once on two processors, 0 failed. The tests:
`selfsynced`'s file written as its following begins (on 1, 2 failed of
80; on 2, 0 of 160) and written before it began (36 of 40 failed on 1; 0
of 80 on 2).

The race is no longer in the suite (card 1163): this is its record. It
took each part to be over once nothing had been said for 400 ms with no
run under way, a guess at the machine and nothing the factory says. It
failed once, with a journal for each project: 2's first part was read
with no round begun. It did not fail again in 168 runs crowded harder.
Nothing ships 1, and `selfsynced` holds 2 to each part, waiting on what
the factory says: written before it is followed, once it is followed,
while its pipeline is paused, and while the factory is stopped.

**What connects a file is under way as a round is (card 1282).**
`std/connect` writes the pipeline's row (`kept`) before it ends, and that
row starts `std/synced`, whose first look could come before the end. It
knew of nothing read, and began a round for nothing. `sync.begin` and Sync
now therefore count a connecting as under way, from the beginning of its
step `kept` and for the row it gave alone (`Connects::under_way`, crate
`sources`). No blueprint changed.

## As built: processes named for what they do, and keepers (card 901)

From the council's question on what a pipeline is (P5, the owner's
choice, with the owner's word of 2026-12-04 that a pipeline has no kind:
a row says what it does). A blueprint's meta may say what each of its
processes is called (`process_name`, a text with holes naming its
settings: `"${params.pipeline}"`), checked as it is loaded (`needs_of`)
and filled as a process is read (`Engine::process_name_of`): from the
version it runs, else from the one its name finds now, so a process begun
before its blueprint said one is named with nothing run again; none, and
it is its blueprint and key. The API's process rows say it as
`process_name`, `mw processes` first. What ships says one: `std/fill`,
`std/synced` (its pipeline's name), `std/connect` (its file: a pipeline is
named only once its contract is approved), `std/agent`, `std/council`
(`@name`), `std/table`, `std/pipeline-at` (`At 02:00 UTC`), the
conductors (by their place) and the keepers by their role.

A **keeper** keeps others going and does nothing a person acts on:
`std/fills` and `std/pipeline` are labelled `keeper` (the label `pipeline`
now means a process that is one pipeline's, and `std/pipeline` lost it).
`std/automations` and `std/flags` were looked at and are not keepers:
each does its table's work itself and starts nothing. The client leaves
keepers out of every view of Activity's Processes but All processes, what
they keep set under the project's conductor, unless one failed.

**Versions.** A name or a label changes nothing an instance does: the
texts that gained only those keep their versions (a change of words that
does what it did is the same version, `texts.rs`), and no race is owed.
`std/fills` 3 hands a `std/synced` its pipeline by its name and the row as
`row` (2 handed the row as `pipeline`), and `std/synced` 3 takes both,
acting on `row` where it is said and on `pipeline` where it is not: each
2 is answered by 3 (`behaviours::WAS`), and 3's cases hold an instance
begun under 2 to what 2 decided. **Not raced**: given the same row, 3
decides what 2 did, step for step, and only the words it is handed
differ; a 2 cannot be handed `row` (a setting it does not name is
refused), so there is no same work to race them on. The race of 2
against 1, while it was in the suite, handed 1 its row as 3's keeper
hands it, and held.

### A table kept to its last days (card 887)

`std/retain` 1 keeps a table to the rows of its last days, as a retention pipeline's contract says (`[retain]`,
`docs/working/projects.md`). It is labelled `pipeline` and called by its pipeline's name. It waits as `std/synced`
waits, on `std/later` or `std/pipeline-at`, and each round is one run that asks `retain.round` and ends `kept`
with what a filling round says: `added` and `changed` none, `removed`, and each window's Trash entry as its diff.

`std/fills` 4 keeps one going for each retention pipeline that is on (`retain-<row>`), handed the pipeline by
its name, its row and its `when`, and stops it when paused or removed. For every other pipeline it decides what
3 did, step for step: 3's cases are kept whole in 4. 3 is answered by 4 (`behaviours::WAS`).

**Not raced**: on every pipeline 3 can run, 4 decides what 3 decided, and a race would count the same outcome.
The one difference is a retention contract, which 3 cannot run at all (`fill.contracts` says it runs nothing),
so there is no same work on which the two could come out apart.

### Every council's sessions in one table (card 962)

`std/council` 3 keeps a council's sessions and its seats' answers in two
tables of its channel's project that every council of the project keeps
its own in, Review councils (`review-councils`) and Review council seats
(`review-council-seats`), each row saying its council (`council`) and
each table with a shared view of each council's rows (`@<name>`), saved
by `council.carried` (`agents::councilled`). It hears the daemon start
(`system.started`) as well as its channel: a council of 2, which kept
`<channel>-<name>-sessions` and `-seats` of its own, is answered by 3
(`behaviours::WAS`), and as the daemon starts, or as it is next asked,
has their rows carried into the project's tables once (one write a table,
each row its council and its next number there, a seat's `session` its
session's id now; `record.created` and `record.removed` with `carried`)
and the emptied tables put in the Trash, from where each is given back
as any table is. While one of its sessions is under way it carries
nothing and keeps writing where that session began, and carries the next
time. `std/council-session` 3 writes the row's council, and counts its
rounds among its council's alone, where its council's tables are the
project's; a session begun under 2 writes as 2 did.

**Not raced**: what a session is asked, what its seats say and what it
comes to are the same, step for step; only the table each row is written
to and one cell of it differ, which a race would count as the same
outcome and could not tell apart. What changes is where rows are kept,
which the API suite holds (`sat.rs`, `councilsone.rs`) and the upgrade
play takes up on a factory whose councils ran under 2.

### Agents a council lets ask it (card 1193)

`std/council` 4 takes `askers`, each `agent:<name>` that may ask it beside
people, none by default. It is read with the seats as it is applied
(`council.seated`'s `askers`, `blocks::council::asking`: each `agent:<name>`,
and none that sits on it, whose answers in a session's thread would ask it
again; anything else refused in a sentence) and kept with them; an ask
whose author is an agent it keeps is held as a person's, that agent named as
who asked (`asker`, the session's row's `asked_by`). `std/council-session`
is unchanged: it never asked what kind its asker is, and its telling an
agent in its inbox is passed where the agent has none. 3 is answered by 4
(`behaviours::WAS`). **Not raced**: with no askers said, 4 decides what 3
decided, step for step (`askers` is said to `council.seated` and kept only
where some are, or were); what differs is an ask from a listed agent, which
3 cannot be given (a setting it does not name is refused), so there is no
same work to race them on. The API suite's `sat.rs` holds a listed agent
heard and an unlisted one not.

### A council asked for a person under a grant (card 1192)

`std/council` 5 (decision 0029) hears a message an agent said for a person
under a grant: one whose event says `for` and whose `naming` is the
council's own name (the message route held it to naming that member and
nobody else, by the rule `mentions` is said by), from an agent that sits on
none of its seats. The session is asked by the person (`asker` is `for`,
the row's `asked_by`), named "Ada · through helper" (`asker_name`), and
what it comes to is told to them; `std/council-session` is unchanged. 4 is
answered by 5 (`behaviours::WAS`). **Not raced**: with no `for` on what it
hears, 5 decides what 4 decided, step for step; what differs is a message
said under a grant, which 4 never heard and no program before could say,
so there is no same work to race them on. The API suite's
`councilgranted.rs` holds the three cases, and the name read by one rule.

### A council is one member, its seats in its room (card 1076, P1)

`std/council` 6 makes sure of its room as it is applied (an open channel
`<channel>-<name>-room`, kept as `kept.room`) and hands it to each session;
`std/council-session` 4, handed one, hands each seat a ballot there and asks
it in that ballot's thread, so the asking thread holds only the council's
two lines (`docs/working/channels.md`, *Its room*; decision 0031). 5 is
answered by 6 and 3 by 4 (`behaviours::WAS`), each as it decided: a council
kept with no room hands its sessions none, and a session handed none asks
in the asking thread as 3 did, so a session under way when the program is
upgraded finishes as it began and a council not applied again since asks as
before. **Raced** on the same work (`sat.rs`, the session handed no room
against one handed its room, the same seats answering the same): the same
outcome and figures and two rounds of one branch in the sessions' table,
the seats' words in the asking thread in one and in the room in the other.
Not through a comparison: what tells the two apart is a param of the
session, not its version, which both share. Stopped at each step that
hands, asks or says something and as each seat's turn is queued, the
simulation's `roomed.rs` comes to the same: no ballot handed twice, no seat
asked twice, nothing said twice, each row written once.

### A council's ballots, kept private (card 1076, P2)

`std/council` 7, applied for a channel of a project, keeps its sessions and
ballots in `council-sessions` and `council-ballots`, declared with `reads:
private:councils`, and hands its sessions `ballots: true`;
`std/council-session` 5, handed it, writes each seat's ballot as a row
before the seat is asked, asks an agent whose answer fits no option once
more in the same thread, and ends saying `came`, `says` and `figures` only
(`docs/working/channels.md`, *Its ballots, kept private*). 6 is answered by 7
and 4 by 5 (`behaviours::WAS`), each as it decided: a council kept with no
`ballots` hands its sessions none and its tables of before, and a session
handed none does as 4 did, so one under way at an upgrade finishes as it
began and writes where it began, and a council not applied again since
goes on writing `review-councils`. **Raced** on the same work
(`balloted.rs`, a session of a council of 7 against one handed what a
council of 6 hands, the same seats answering the same): the same outcome
and figures, ballots kept by the one and not the other, the seats' words
in what 4 ends with and not in what 5 does. Not through a comparison, as
P1's: what tells the two apart is a param of the session. The upgrade is
played by `upgraded.rs` (two councils of one project, one left on 6 and
stopped mid-session, each writing its own tables), and the simulation's
`balloted.rs` stops at every place (88): nothing written, handed or asked
twice, the miss asked again once.

### Blind seats (card 1076, P3)

`std/council` 8 takes `blind` and keeps `kept.blind` where its seats can be
kept apart; `std/council-session` 6, handed `blind: true`, asks each agent
seat in a channel of its own (`docs/working/channels.md`, *Blind seats*). 7
is answered by 8 and 5 by 6 (`behaviours::WAS`), each as it decided: a
council kept with no `blind` hands its sessions none, and a session handed
none does as 5 did. **Raced** on the same work (`blind.rs`, the same seats
answering the same, one session blind and one open): the same outcome and
figures, each seat's answers in its own channel in the one and in the room
in the other. Not through a comparison: what tells them apart is a param.
The upgrade is played by `upgraded.rs` (walls held, a council left on 7
asks in its room; taken onto 8 and applied again whole, `take` with
`force`, it is blind: a take alone, with nothing changed, runs nothing again
and leaves it open), and the simulation's `balloted.rs` plays the blind
council at every place: no seat channel made twice, nobody brought in twice.

### Procedure and formats (card 1076, P4)

`std/council` 9 starts its `procedure` and hands `memory`, `pass` and `least`
where it keeps `procedured`; `std/council-session` 7 asks `questions`, each
counted, with memory and a score's bar (`docs/working/channels.md`, *Its
procedure and formats*). 8 is answered by 9 and 6 by 7 (`behaviours::WAS`): a
council kept with no `procedured` starts `std/council-session` and hands none
of them, and a session handed none asks one question with no memory and no
bar under the keys 6 used, so one under way at an upgrade finishes as it
began. Not raced through a comparison: a session handed nothing new decides
as 6 did, step for step (its cases, and every earlier council test, run
unchanged); what is new is reached only through a param. The simulation's
`balloted.rs` plays the procedure of two questions at every place.

### Talking it over (card 1076, P5)

`std/council` 10 hands `discussion` where said; `std/council-session` 8 asks
whether to talk it over (`asked`) and talks it over per question, the votes of
a blind council each a ballot carrying the room's thread (`channels.md`,
*Talking it over*). 9 is answered by 10 and 7 by 8 (`behaviours::WAS`): a
council that says no `discussion` hands none, and a session handed none reads
`mode` as 7 did, its talk under the keys 7 used (only its place among the
steps moves, after the round before is read). Not raced through a comparison:
what is new is reached only through a param. The simulation's `balloted.rs`
plays a council that talks it over first, two turns, at every place.

### A captain (card 1076, P6)

`std/council` 11 hands `reporter`, `captain_sees` and `report` where they are
not their usual; `std/council-session` 9 asks a captain once its last question
has closed and says its words under the count (`channels.md`, *A captain*). 10
is answered by 11 and 8 by 9 (`behaviours::WAS`): handed none of these, a
session reports as 8 did, step for step. The simulation's `balloted.rs` plays a
council with a captain at every place.

### Seats that rotate (card 1076, P7)

`std/council` 12 hands `pick` where a seat is of a role or a list;
`std/council-session` 10 draws such seats as it begins (`agent.draw`;
`channels.md`, *Seats that rotate*). 11 is answered by 12 and 9 by 10
(`behaviours::WAS`): a session of named seats alone draws nothing and decides
as 9 did. The simulation's `balloted.rs` plays drawn seats at every place.

How the session talks it over and its captain are files of their own too
(`behaviours/std/parts/council-session-talk.js`, `-captain.js`), joined after
its text, as its cases are before it.

The two scripts' cases are files of their own (`behaviours/std/cases/`), a
function `cases()` the meta calls, joined before each text by `concat!` in
`behaviours::SCRIPTS`: one text as it ships, as a factory keeps it.

## As built: a guided process (`std/guided`, card 1419)

A long piece of agent work is a guided process: steps that are rows of a
table of the project, worked one at a time by an agent, checked, and gated
as the project's mode says (decision 0044, spec @-topics-1377). It is two
small blueprints in JavaScript, proved there before any Rust, under the
names a later Rust one would keep.

- **`std/guided` 2** reads its steps from a table (`steps` unless `table`
  says another), made with its fields where there is none: `title`,
  `order`, `learn`, `who`, `checks`, `file`, `gate`, `asks`, `optional`,
  `rounds`, `judges_words`. A person edits the rows in the client, with `mw record` or
  from an application; the next step reads them as they stand then.
- **`std/guided-step` 2** works one step to its end, and is called once
  for each step the process comes to (`step-<n>`). So the process decides
  two things a step (the rows read, and the call), and twenty steps are
  some forty decisions of the 256 one run may make. Past a hundred steps
  a process hands the rest on to a call of itself (`rest`), with what was
  approved; a step near 200 decisions ends `again`, and is called anew.
- **It ends with its last step** (card 1488): its table is declared with
  `collection.ensure`'s `holds` off, so the process is not kept running
  for it, and one another blueprint calls ends with its call.
- **A step is pinned by its row's id**, never its place. The next is the
  one after it as the rows stand once it ends; where its row was taken
  away, the first after it of those read before that are left.

**A step's rounds.** Each round the step's agent is asked in the words of
`guided.md` (`guided/file.md`, `guided/reasons.md`, `guided/changes.md`),
in a conversation of the step's own (`guided:<instance>`), with what the
last round's checks found and what a person asked for. Its checks are
then run; one that fails goes back with its sentence, up to the row's
`rounds` (the process's, 3, where it says none). When they run out, a
person is asked in every mode: Try again (their words are the next
round's), Skip where the step is optional, Back to an earlier step, or
Stop. A process never fails for a step's checks.

**What a person said is judged before the gate** (card 1487). Once a
step's checks pass, what people wrote in the process's channel since the
step began (`channel.said`, read after the message read last) is handed
to its agent in the words of `guided/heard.md`, and the gate waits for
its answer, under Autopilot as under Guided. An answer that begins
`AGAIN` works the step again with their words as its changes; `ANSWERED`
or `ON` goes on to the gate. The rest of the answer is said in the
channel, and the step's `said` lists each verdict (`judged`). A row's
`judges_words` set off reads nothing; unset, it is on.

**External agents and steps that end on something made** (card 1421). A
round's turn is `agent.task` with `external`, so an agent outside the
factory may take it, told in its box what step it is asked to work
(`work`), waited for as long as `waits` says (a day) and reminded once
before that runs out. A row that `ends` on `page:<id>` or `file:<path>`
tells its agent with `inbox.tell` and waits for `topic.revised` or
`project.file.changed`, the wait decided before the telling, as
`std/connect` waits on an answer; the change is the round's end.

**Checks** (card 1420). What each means is Rust with a table of cases in
`deciding::checked` (the deciding suite's `checked.rs`), asked as an action
that only decides; a step's row names which hold it, with what they need.

| Check | What it holds the step to | Asked as |
|---|---|---|
| `file` | The row's `file` is there, and was changed since the step was given to be worked | `fs.read`, as it is (`was-<round>` before, `file-<round>` after) |
| `sections` | The file has each section the row's `sections` lists, each saying something | `sections.checked` |
| `tickets` | Its tickets hold together: none waits on itself or on none, no ring, `part_of` known, a `milestone` among the row's `milestones` | `tickets.checked` (`work::tickets::checked`) |
| `team` | The project's `agents` and `stages` cover its work: every stage's role has an agent, and somebody reviews | `team.checked` |

There is no check of a project's setting up: what an action may do is
held by its blueprint's `does`, `holds` and its scopes. The lists a check
is given are the row's, never kept in `std`, so an application's package
names its own.

**Gates.** A press is a choice of a `decide` block in the process's
channel, named `g-<instance>-<n>`, for people only: no agent approves its
own work. The wait on `channel.decided` is decided with the post that asks,
before it, so a press cannot come between them.

**What opens one** (card 1550, decision 0047) is Approve, by a person, on the
message the step posted itself. The gate is one piece of script (`Gate`), the
same in `std/guided-step`, `std/simulate` and `std/milestone`, the only
blueprints that wait on `channel.decided`; the behaviours suite's `gates.rs`
holds the three to be the same. What it hears that is no answer is passed
over, and waited past from just after it (`wait-<n>-<m>`, `after`).

Words with no choice leave it standing. In a step they are handed to its agent
in the words of `guided/asked.md`: `AGAIN` works the step again with them, and
anything else is said and the gate still waits. A release's gate and a
simulation's say once, under the gate, that words alone choose nothing.

A file that was there before passes no check: every check that reads the
step's file holds it to have been written since the step was given to its
agent, or since a person asked for changes. A round given for another check's
sake need not write it again.

Versions 1 of `std/guided`, `std/guided-step`, `std/simulate` and
`std/milestone` are answered by 2 (`behaviours::WAS`): whatever waited at a
gate of 1's goes on waiting there, and is heard as 2 hears it.

| Mode | A step whose checks pass |
|---|---|
| `guided` | Waits for a press, unless its row says `gate` false |
| `autopilot` (the default) | Goes on at once, unless its row `asks` to spend, publish or delete |
| `agent`, `direct` | No guided process works a step: `std/guided` ends `stopped` with `unguided` as it begins, and a step stops at its gate |

**The mode is the project's** (card 1426): the one row of its table
`run-mode` (`typed::run_mode`), read as a process begins and again at
each gate (`mode-<round>`), so a mode changed while a step is worked holds
from its next gate. A process applied with `mode` of its own has more people
asked than its project's, and never fewer: under `guided` it is guided. `projects.md` says how a person changes it.

A press says where the process goes: Approve, the next step; Changes
asked, another round in the person's words; Skip; Back to a step, which
withdraws the approval of that step and of every one after it; or Stop.
The process ends `done` with `approved` and `skipped` (rows' ids), or
`stopped`.

**A table with no steps** is given the rows its caller hands it
(`defaults`), once; and a process begun at a step (`from`) may hand that
step a person's words (`changes`): what `std/simulate` builds on.

**Tested** by the API suite's `guided.rs`: three steps under autopilot with
no press, a step that publishes waiting under autopilot, each gate pressed
under guided with changes asked reaching the agent, an agent refused a
press, rows reordered and taken away while a step waits, going back and
skipping, rounds run out asking a person, and twenty steps well under the
ceiling. `guidedplayed.rs` plays three steps under guided stopped at each
place it is asked to try. `guidedchecked.rs` has a failed check's sentence
reach the agent's next round and then the person, and the team check fail
a project with no team and a team with nobody to review.

## As built: a simulation as a guided process (`std/simulate`, card 1424)

A page of a project asked for a simulation of a section has it made by
`std/simulate` 2, which took over `std/visualise`'s `kind: simulation`
(spec @-topics-1377, choice 12). `std/visualise` keeps passage explainers,
a page of no project's simulation, and a simulation of a project run as
`agent` or `direct`, made in one turn (`topics::visuals::maker`).

- **Its steps are `std/guided`'s**, over a table of its own
  (`<name>-steps`), given three rows where it has none (`defaults`): the
  brief (`file`, `sections`: *What it simulates*, *Parameters*, *Measures*),
  the model (`file`, `sim`) and the view (`file`). Their words are files
  (`simulate/brief.md`, `model.md`, `view.md`), put together at once.
- **`sim`** is a check a step's row names (`std/guided-step`): its file
  read, and held to the simulation contract by `sim.check` (`visuals.md`),
  each call held to the `fuel` the simulation was given, as its sweep is
  (card 1489: `std/guided`'s and `std/guided-step`'s `fuel`).
- **The run** is `sim.sweep` over `seeds` (1, 2 and 3) and each value of
  `sweep`, `steps` each, at most `most` runs: a row a run in `<name>-runs`,
  its seed, its parameters and its measures at its last step. A model
  that plays much of its world in a step is given more `fuel` a call; a
  sweep that cannot run is said in the channel and on the page, and ends it.
- **Review** is a gate under the project's `guided`: Approve, Changes asked
  (back to the model with their words, through `std/guided`'s `from` and
  `changes`, and swept again) or Stop. Under `autopilot` none is asked.
- **Publishing is one action**: the page told it is made (`topic.visual`),
  a page of its findings made under it (each set's mean over its seeds),
  and made a web page (`page_web`) only where `public` asked, after a
  person presses Publish whatever the mode.

**Tested** by the API suite's `simulating.rs`; the tests of a one-turn
simulation (`visualasked.rs`, `docvisual.rs`, `visualunder.rs`,
`topicvisuals.rs`, the CLI suite's `visualised.rs` and `visualunder.rs`,
the `visualise` walk) run their project as `agent`.

## As built: a gate for each release (`std/milestone`, card 1425)

`std/milestone` 2 is started once for a release of a board (a row of its
`releases`), and starts the next: a build of many cards is a dozen gates a
person sees, not every card (spec @-topics-1377).

- **It waits** until every card of its release is done: the board read and
  the cards asked of `items.passed`, then `board.item.moved` of the project
  waited for, or `every` (an hour), and read again. Past forty reads in a
  run it hands the rest on to a call of itself.
- **Its check** is the application's command (`command`, a program and its
  arguments, run by `shell` with no shell between), where it has one.
- **Its gate** asks a person on a short demo (`demo`) under the project's
  `guided`, and under any mode where the check did not pass. Changes asked
  are cards of the release, a line each, with the words as their reason,
  and it waits for them too. Under `autopilot` a passed release goes on.
- **Passed**, the release is said `released`, the next planned release (by
  `target`, or `next`) has its free cards made ready (`build.start` with
  its `release`), and its milestone is started (`milestone-<release>`).
  Under `agent` and `direct` it ends `stopped` and does nothing.

What a release's row adds to the check is not in it yet: the release has no
field for a command, and giving it one is a new version of `std/board`.

**Tested** by the API suite's `milestoned.rs`.

## As built: workers the factory does not start, watched (`std/watch-workers`, card 1633)

The factory keeps no turn of an outside agent, so nothing else notices one
that sits idle. `std/watch-workers` 1 looks at the boards it watches and
tells whoever `tell` names, once, by `inbox.tell`. It moves nothing.

- **Ready**: a watched worker has a card in a `waiting` column it can begin
  and none in a `working` one, on any board watched, for `ready_for`. A card
  whose `after` is not done (`board.after`) is no work waiting.
- **Idle**: a worker in `on_duty` has nothing begun and nothing it can
  begin, for `idle_for`. A held card it has is named in the line.
- **An episode** is one a worker and a rule, kept with the instance
  (`episodes`: when it began, whether it was told). Its while is waited
  out by a `std/later` child (`due-<episode>`), stopped as it ends.
- **It looks** as it is turned on (its own `instance.active`), as the daemon
  starts (`system.started`), as a timer ends, and as a card of a watched
  board is given, added, removed or moves into a column it reads.
- **Its time** is the `ts` of what it heard: a while is counted from when it
  was first seen, never from before it was turned on.
- **Once**: a line is told with `once` of the episode and when it began, so
  a restart, a read or another look tells nothing more. A telling that
  failed is not kept as told, and the next look tries it again.

`board.list` hands each card's `assignee` for it. Quiet (no word on a card
in Doing) and Review (a hand-back waiting) are the next entries of its
`RULES`, keyed by project, card and move. **Tested** by its cases and the
API suite's `outsideworkers.rs`.

## A hand-back left in Review (`std/handbacks`, card 1648)

Apply this once to a project whose hand-backs a named owner takes up.
Give each recipient as `agent:<name>`, `user:<id>` or `applier`.
A handle can name two inboxes, so the watcher only accepts single actors.
A default worker is passed over unless its slot grants `inbox:read`.

```sh
mw apply std/handbacks --project shop --key handbacks \
    --param project=shop --param owner=agent:lead --param fallback=applier --param after=15m
```

Each move into `column` (default `review`) starts the same timer a chain rung uses, `std/later`.
The fleet's waits for a person stay with `std/told` and the chain.
A review turn ends the wait when it starts, provided it was queued during this visit.
A move out, removal or hold for the same move count also ends the wait.

At the deadline the watcher checks the card still stands at that move.
It tells the owner once and tries the fallback only if delivery passed over the owner.
Neither telling asks an agent for a turn.
An unknown actor fails the telling. If both actors lack access, both appear in `passed` and `told` stays empty.

The project's `handbacks` table keeps one row per overdue visit.
`passed` lists actors without an inbox they can read.
`told` records whose inbox received the line, without claiming they read it.
When the wait ends, `elapsed_ms` measures from the move into Review, including the time before delivery.

If a later visit arrives without a departure, the watcher cancels the old timer or marks its row `superseded`.
The old pickup time remains unknown. The new visit gets its own timer, and duplicate or older moves are ignored.

## Questions the design left open, answered

Each may be answered otherwise later:

1. **The engine and `wasmtime` may come into the application**: the
   WebAssembly design and its budget (`packages` to 474) were accepted.
2. **The shape of a factory in use** is the counts by blueprint and
   version in section 6, and the upgrade play takes up each kind
   mid-flight.
3. **JavaScript first, TypeScript after.** The stripper (section 1) is
   work of its own after the race; the host loads `Kind::Script` and
   `Kind::Module` only, and refuses `Kind::TypeScript` with a sentence
   saying it is not yet read.
4. **A race run with a Rust behaviour stays within one release.** A
   comparison whose way is a Rust behaviour is ended when the program is
   upgraded, with its counts kept and a sentence saying why
   (`compare.ended`, `why: upgraded`); one of scripts only goes on.
5. **Bad settings are refused at the write, with a sentence naming the
   line** (section 4, *The files*): a row written through the API or the
   client is refused the same way, naming the cell.
6. **The packages' blueprints are converted before the language is
   removed**: after step 14 comes the packages' (`github`, `jira`,
   `notion-pages`: their blueprints as behaviours and settings, their
   manifests' expressions as fixed blanks and tables), and only then
   `reader` and `blueprint`'s reading of texts.

## Keeping work moving (`std/keep-moving`)

The watcher is off by default. Enabling it can spend paid agent usage.
Replace `<application>` with the application project ID and run this once:

```sh
mw record add <application> reminders title=Watcher find=watcher on=true
```

Keep the returned record ID. Use `mw record set <id> on=false` to stop wakes and
`mw record set <id> on=true` to resume. The watcher needs exactly one `find=watcher`
row with its switch on. Missing or duplicate switches leave it off.

The switch's own `asks` is the most it asks in a day, over every rule and project: add `asks=20`
to the command above, or set it later. A day begins at midnight UTC. With none, there is no limit.
Once it is reached the owner is told once that day, and what still waits is asked about the next.

The factory conductor keeps the timer running even while off, checking every 15 minutes.
The next round takes up the switch. While off, the watcher skips mentions, sends no
requests or notices and returns no cards. Existing cards retain their age.
Each queued turn or delivered outside request sends the factory owner a `wake` inbox
line naming the agent and the work. Escalations remain separate.

Use the owner's full session to edit the application project's `reminders` rows or apply its
`keep-moving` settings file. The next round reads the new rules. Automatic file following lacks
the authority to apply them.

Each row keeps who wrote it last (`written_by`), who is asked about at every round
(`Settings::rules`, `crates/settings/src/reminders.rs`). A row is used where it is one that ships,
unchanged, or where its writer may still direct the watcher. Any other is held back.
A rule also asks no agent that opens a project its writer does not. The same holds for whoever
turned the watcher on, and for whoever wrote the prompt. What such an agent owes is told to a
person once, without naming the agent.

An upgrade guards a table from before: its switch goes off, and rows changed before have no
writer, so they are held. The owner's inbox says so once, names them and gives the command that
turns the watcher on. Turned on with rows still held, the next round names them again.
Read each, then run `mw settings apply <application> keep-moving` as the owner, or save one row
as it is. Whoever saves a row stands for it from then.

Save `prompts/keep-moving.md` through the application project's file editor. Only the exact text
saved by an authorized writer replaces the shipped prompt. Load a replacement blueprint by hand
with the same authority. It can queue and return only the steps the shipped planner permits.

Each enabled work rule (`on`) names a column or `mention` in `find`. Set `ask` to `assignee`, `named`,
a project role or an explicit `agent:name`. The prompt uses `work` for what is asked.
The first ask waits `minutes` (60), the next waits `every` (15). After `asks` (two), the next
round returns a stalled Doing card or tells `tell` once.

A card is put back to Ready as often as its rule's `returns` says: once, as it ships. After that
`tell` is told and the card stays where it is. With 0 it is never put back. The count is the card's,
kept over its visits, and begins anew once a person moves the card by hand (a key counts as its maker).
A card put back is begun again by a worker. That is a new piece of paid work, which the limit for
a day does not count.

An agent is asked only about what is the agent's to do. `activity.read` asks each card's path
(`Agents::waits`) and gives the blueprint one word of it, `waits`, or nothing. A card that waits is
not asked about or put back, and no time is counted: left for a person, waiting for an answer, a press
or a place, behind another card, or of a project whose work is stopped. A card whose path cannot be
asked is `unknown`, and counts as waiting. A mention waits while its agent's project is stopped.
The hour begins with the first round that finds the wait over, so up to 15 minutes after it was.
Otherwise it begins with the card's last edit (`Item::edited`). What the factory keeps on a card for
itself, such as `taken`, is written too and is no edit.
`turn.queue` and `board.return` ask the same again, and refuse a card that has come to wait since.

The default recipient is the project's creator where that was a person, otherwise the factory owner.
An outside agent receives its request in its inbox. If the assignee of a Doing card has no inbox
access, the watcher records the attempt as `undelivered`. It counts toward the limit for returning
the card to Ready. Read `stalls` by agent and place for each attempt and its outcome.
Decision 0058 describes the grant and its limits.
