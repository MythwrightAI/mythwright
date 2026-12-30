<!-- public -->

# Blueprints and settings

In short:

- How work goes is said in **settings** (rows, each kind also a TOML file)
  and **blueprints** (what decides what happens next).
- A blueprint is one JavaScript function, `next(view)`, run in a sandbox and
  loaded while the factory runs ([Writing your own](#writing-your-own)).
- `mw processes`, `mw run <id>` and a project's **Blueprints** page show
  what one did ([Seeing what one does](#seeing-what-one-does)).
- Any blueprint that ships can be replaced in one project by your own
  ([Making one that ships your own](#making-one-that-ships-your-own)), and
  raced against it ([Racing two ways on real work](#racing-two-ways-on-real-work)).
- A blueprint does only what it declares, as whoever started it
  ([What a blueprint may do, and as whom](#what-a-blueprint-may-do-and-as-whom)).

How work goes in a factory is said in two kinds of thing:

- **Settings**: rows of a project's tables, for what exists and who does
  what. Who is on the team, what is done with a card in each column, what
  runs a pipeline, which flags there are. Each kind is also a plain TOML
  file in the project's folder ([settings.md](settings.md)).
- **Blueprints**: what decides what happens next. How a card's round
  goes, what a review comes to, when a pipeline runs, what a bot says.

A setting names a blueprint where one is chosen (a stage's review, a step
laid into a column), and a blueprint reads its settings. Neither is a
program you build. A setting is a row, and a blueprint of your own is a
JavaScript file the factory loads while it runs.

Blueprints are JavaScript, run in a sandbox with nothing to build or
install. Those at the core everyone uses (the card's round, merging,
reviews, the stages) are written in Rust to the same interface. They are
read, listed, raced and stood in for as any other.

## What a blueprint is

A blueprint is one function, `next(view)`, and a little it says of
itself (its *meta*). The factory asks it what is to be done next and does
what it answers. It records each thing it did, and asks again when
anything it was waiting for has come back.

- **The view** is everything it is shown:
  - `about`: the settings it was started with;
  - `heard`: the event it was begun for, if any;
  - `kept`: what its instance keeps;
  - `done`: every decision of this run so far, each with its key, its
    action, and how it went (`in hand`, `ended` with what it gave, or
    `failed` with why).
- **The answer** is one of three: decisions (`{ do: [ … ] }`, each an
  action with its arguments under a key of its own), nothing new while
  something is in hand, or the end (`{ end: "on", said: { … } }`).
- **It keeps nothing of its own and reaches nothing.** No clock, no
  random number, no file, no network. So the same view always gives the
  same answer. A factory stopped mid-run simply asks again when it starts:
  what was done is in the view, and is not done twice.

What ships:

- **In Rust, built into the program**: a card's review (`std/review`),
  and a card's round with what it does in turn (`std/lane-round`,
  `std/work`, `std/turn`, `std/keep`, `std/send`, `std/run`).
- **In JavaScript, built into the program as text**: the pipelines, flags,
  hosting, bots, discussions, watches, A/B tests and their judges, told
  lines, chains, plans, proposals and features, a project's tables and
  documents.

A blueprint of your own is JavaScript, held to its fuel, memory and time
([The sandbox](#the-sandbox)).

Who is in a project's fleet, what is done with a card in each column and
anything more done with it there are rows ([fleet.md](fleet.md)). What a
project starts with, its board's columns, its pipelines and its flags are
rows too ([settings.md](settings.md)).

## Seeing what one does

What runs is listed as instances. An instance is named by its blueprint
and version (`std/review@12`). One started for a piece of work, such as a
card's review, is keyed by that card.

```sh
mw processes                           # what runs, each by its blueprint
mw process <id>                       # what the blueprint says of itself: what it takes, hears, may do and ends with
mw runs --process <id>                # each of its runs
mw run <run>                           # what that run decided, a step a decision, with the action each was
mw logs <run>                          # what each decision printed and gave
mw blueprint show std/review           # its versions, and what the current one says of itself
```

In the client, **Activity** under **Factory** lists the same. An instance
opens on a page with what its blueprint says of itself, what its newest
run decided, and its runs. Each run opens with all its steps.

Under each project where something runs, **Blueprints** lists what runs
there. Each row is a blueprint, with its version, its settings as the
project has them and its latest runs. Pressing a name opens it at the
side: what it is written in (Rust, JavaScript), where it is from (the
program, a package, the factory's own), what it says of itself, its
instances and its runs. There:

- **Settings…** on an instance shows what it was started with, as a form
  drawn from what the blueprint takes. It starts it again by its name
  with what the form says: the same instance, told otherwise, as
  `mw apply <name> --key <key> --param ...` does. A project's own tables
  (its team, its board's stages and steps) are changed where tables are
  changed, or in its settings files (below).
- **Compare…** on a blueprint starts a comparison with another way, as
  `mw compare start` does. The other way is another version, another
  blueprint that takes what it takes, or the same with one setting
  changed ([Racing two ways on real work](#racing-two-ways-on-real-work)).

To ask one of your own what it would do with nothing done, write a view
as JSON and try it. `mw blueprint try <name> --view view.json` prints its
answer, or why the answer is refused.

## Writing your own

A blueprint of your own is a `.js` file defining `var meta = { … }` and
`function next(view)`. Nothing is installed or built. This one gives a
card a second look by one reviewer, and passes it or sends it back with
what the reviewer said:

```js
var meta = {
  name: "second-look",
  takes: [
    { name: "project", kind: "text", sentence: "The project it works in." },
    { name: "item", kind: "text", sentence: "The card." },
    { name: "asking", kind: "text", default: "", sentence: "The word of this asking." },
  ],
  does: ["board.get", "agent.task"],
  ends: ["on", "back", "left"],
};

function found(view, key) {
  return (view.done || []).filter(function (one) { return one.key === key; })[0];
}

function waiting(one) {
  return !one || one.status === "in hand";
}

function next(view) {
  var item = view.about.item;
  var decided = [{ key: "card", do: "board.get", with: { id: item } }];
  var card = found(view, "card");
  if (waiting(card)) return { do: decided };
  if (card.status === "failed") return { end: "left", said: { came: "left", says: card.why } };
  decided.push({ key: "look", do: "agent.task", with: {
    role: "reviewer",
    thread: "second-look:" + item,
    options: ["approve", "send_back"],
    asking: view.about.asking + "-look",
    prompt: "Look at the card " + item + ", " + card.output.title + ", and the work done on it. " +
      "Approve it, or send it back saying what is to be put right.",
  } });
  var look = found(view, "look");
  if (waiting(look)) return { do: decided };
  if (look.status === "failed") return { end: "left", said: { came: "left", says: look.why } };
  var came = look.output.decision === "approve" ? "on" : "back";
  return { end: came, said: { came: came, says: look.output.reply } };
}
```

Each answer names everything decided so far. Only what is new is begun;
a decision already done is in the view with what it gave. That is what
lets the factory stop at any moment and take up where it was.

A run decides at most 256 things, and has at most 16 in hand at once.
What is done for each of a list, however long, is one decision:

```js
{ key: "due", do: "emit", with: { topic: "shop.due" }, each: [{ card: "shop-1" }, { card: "shop-2" }] }
{ key: "hear", do: "each", each: [
  [{ key: "said", do: "record.comment", with: { id: "shop-1", body: "…" } }, { key: "kept", do: "record.update", with: { … } }],
  [{ key: "said", do: "record.comment", with: { id: "shop-1", body: "…" } }],
] }
```

- **The first** does `emit` once for each item, one after another, with
  what each says laid over `with`. It gives the list of what each gave.
- **The second** does each item's decisions one after another, passing
  over a key the item leaves out. It gives, for each item, what each of
  its decisions gave.
- Items are recorded as they are done, so a factory stopped mid-list goes
  on at the item it was at.
- What is done for an item is an action, or `emit`, `set`, `keep`, `drop`,
  `measure` or `log`. It is never `start`, `call`, `wait`, `stop` or
  `fail`. One decision does at most 100,000 things.

A `start` or a `call` is the run's own, never one of a list.

To start more than sixteen things, decide a new one only while fewer than
sixteen of the run's decisions are in hand, and leave the rest undecided.
The run is asked again as each one in hand ends, and the next is decided
then. `std/pipeline` begins what goes by the clock for each of its rows so.

A `cases` list in the meta (views, and the answer each must give) is run
every time the file is loaded. A load whose cases do not hold is refused,
saying which.

### What a meta says

| Field | What it says |
|---|---|
| `name` | What it is called: a word with no `/`, or the name of one that ships (`std/lane-round`), which it then stands in for ([below](#making-one-that-ships-your-own)). |
| `version` | Which meaning this is; the hash of its text where it says none. |
| `description` | What it is for, in a sentence: `mw blueprint show` says it first. |
| `takes` | Its settings, each `{ name, kind, default, sentence }`, read as `view.about` (below); a `label` says what its Settings ask it as, in words. |
| `hears` | For one that stands and waits: the events, time of day or `poll` it is begun for (below). |
| `does` | The actions it may decide, by name (`mw actions` lists them; below). |
| `holds` | What it may use beyond what its actions take, at the most (`board`, `agents`, `shell`): each step is refused, as it is decided, where whoever started it lacks what that step takes. |
| `requires` | What whoever applies it must hold before anything starts (`requires: ["fleet:write"]`), by every way of applying; never a scope held only while elevated (below). |
| `says`, `starts` | The events it says itself, and the blueprints it starts whose own events are then theirs to say. They count for what ships with the program alone: in a copy of yours they change nothing, and each event takes `emit:<topic>` of whoever applied it. |
| `ends` | The words it may end with (`on`, `back`, `left`, `done`). |
| `uses` | What is attached to its instance and started beside it, each `{ key, blueprint, with }`: a log feed beside a service (`examples/kv-cache/logged-service.js`). |
| `env` | What every program it runs is handed: a secret named by a setting (`{ secret: "${params.key}" }`). |
| `stops` | What is done as its instance is stopped, each an action of `does`. |
| `held`, `goes_on` | What is done as its project's work is stopped, and as it goes on again (`project stop`), written as `stops` is. |
| `carried` | `true`: applied again with other settings, it takes them where it stands, keeps what it keeps and its runs, and is not begun again. |
| `asked_as_carried` | `true`, beside `carried`: it is asked as it takes them, with `view.by` as `on_update` and what it had as `view.was` (its `params`, `state` and `version`). |
| `labels` | What each of its processes is labelled, to be found by (`mw processes --label`; below). |
| `process_name` | What each of its processes is called where a person sees it (below). |
| `cases` | Views and the answer each must give, run as it is loaded. |
| `words` | Words files it reads, by name (`["ask.md"]`; below). |

**`takes`.** `kind` is `text`, `number`, `flag`, `list`, `table`, `any`,
`int` or `duration`. One with no `default` must be given, unless it says
`optional: true`. `choices` lists the values it may be. What it was
started with is `view.about`.

**`hears`.** Each entry is `{ name, on, where }`: the event's topic, and
plain equalities on its fields (`where: { project: "shop" }`). An entry
may say `at` a time of day, or a `poll`, instead. It may also say `scope`
(`project`, `fleet`, `own`, `target`, `tree`), `turn` and `outside`. The
event is `view.heard`, and which entry it was is `view.by`.

**A word between the parts of one thing.** A topic says only that whoever
said it may say that topic (`emit:<topic>`). Where one part acts on what
another part tells it, say `scope: tree` on what it hears, or on its
`wait`. It then hears the topic only from what was started under the same
root as itself, never from outside or from a step of something applied apart.

**`does`.** The runner's own actions need no listing: `emit`, `set`,
`keep`, `drop`, `wait`, `start`, `call`, `stop`, `measure`, `log`, `fail`,
`each`. One written with a `?` after it (`"code.run?"`) is used only
where it is here ([An action it uses only where it is](#an-action-it-uses-only-where-it-is)).

**`labels`.** `pipeline` is for a process that is one pipeline's.
`keeper` is for one that only keeps others going: a list of processes
leaves those out unless asked. The third is `conductor`. A person may add
and take labels of one process.

**`process_name`.** Its Name in Processes and in `mw processes`, made
from what it was started with: `"${params.pipeline}"`, `"At ${params.at}"`.
It is read as the process is shown, so a process already running is
called what its blueprint says now. With none, a process is called by its
blueprint and its key.

**`words`.** The `.md` files of `prompts/` beside its file, handed with it
by `mw blueprint load` and kept with its version. A package's are in its
`blueprints/prompts/`. Each is `view.words["ask.md"]`, and `text.put`
fills one: `{ from: "ask.md", with: { item: … } }`.

### What a decision says

A decision is `{ key, do, with }`. Its key is a word unique in the run.
It may also say:

- `must: true`: the run fails if it does. Otherwise a failed one is in
  the next view with `why`.
- `timeout`: how long it may take (`2m`).
- `env`: what a program it runs is handed.
- `device`: another device of the factory's, to do it there.
- `labels`: what everything measured under it says (`{ variant: "a" }`),
  so that two ways are told apart in Measurements.
- `each`: a list to do it for (above).

To start another blueprint and wait for what it ends with:
`{ key: "ask", do: "call", with: { blueprint: "research-answer", with: { … } } }`.
`start` begins one and does not wait.

### An action it uses only where it is

An action another package brings, or a setting turns on, is not there in
every factory (`code.run` is there while running blocks of code is on). A
blueprint whose `does` names one is refused wherever it is not, unless it
names it with a `?` after it:

```js
var meta = {
  name: "practice",
  does: ["fs.write", "code.run?"],
  holds: ["extensions"],
  // …
};
```

Then it loads and starts wherever it is. Deciding `code.run` where it is
not here fails that decision (one that does not say `must: true`). Its
`why` begins `` `code.run` is not here, and this blueprint uses it only
where it is: `` and says what would bring it.

The blueprint answers it as any failed decision, from `status` and `why`
in its next view. A case of its meta can hold it to that:

```js
{ name: "with no code run here, the challenge is kept unchecked",
  view: { about: { … }, done: [{ key: "check", do: "code.run", status: "failed",
    why: "`code.run` is not here, and this blueprint uses it only where it is: …" }] },
  answer: { … } }
```

`mw blueprint show <name>` says which of these are here now (`may do only
where it is here code.run (not here)`). Over the API, the meta says
`here` beside `optional`. What such an action takes is held by what the
blueprint holds ([What it may decide](#what-it-may-decide)).

The mark is on the name, not a mapping (`{ action, optional: true }`), so
that `does` stays a list of names wherever it is read and written: the
interface `--source` writes, `mw process`, the API.

### Who may start one

Applying a blueprint takes `blueprints:run`, which is every blueprint's,
or `run:<name>`, which is that one's alone (`run:std/agent`): a key, a
person or an agent may be given the second without the first
(`mw key deploy --scope run:deploy`). It is asked wherever a blueprint is
applied: `mw apply`, applying a process again, a step that calls or
starts one (as whoever applied the blueprint the step is of), what a
fleet's rows and an agent's slot start, and what is started again after
a restart. What the blueprint's steps take is held on top, step by step,
and so is what its meta `requires`, before anything is started: refused, it
names each scope lacking and the command that gives it. One that
calls another needs that one's too.

### Starting one by hand

Something started for one piece of work, rather than standing and
waiting, is started by its name, with its settings:

```sh
mw apply research --project shop --param project=shop --param 'questions=["Which shelf sells most?"]'
```

Started again under the same key (`--key`), it is the same instance told
otherwise: a service in a slot rolled out to its next version, say.

### Examples

The repository's `examples/` holds blueprints of the kind people write,
each with its cases:

| Example | What it does |
|---|---|
| `research/` | Questions put to a project's agent, each answer kept as a document, with two ways of asking (`words`) to compare. |
| `compare-agents/` | The same work given to two agents, each on a card of its own, and measured side by side by variant. |
| `kv-cache/` | A small cache built, hosted behind a stable address and rolled out to each version as a canary (`kv-cache.js`); a service with a log feed (`logged-service.js`). |
| `period-notes/` | A person's notes by year, quarter, month, week and day: five tables, each naming the one it is in, the days kept private. |
| `insights/` | Builds, deployments, merge trains and each card's cost and times, kept as tables nobody writes by hand (below). |
| `councils/` | Ways of reviewing a card by several agents (a debate, a critic, a relay, a moderated panel), each a segment of the review column. |

`research` is built into the program: `mw example add research` loads it,
and `mw help example` walks through comparing the two ways. `insights` is
five pipelines (contracts, and a shape blueprint) that fill its tables
from what build wrappers, CI jobs, deploy scripts and pipelines say
happened (`mw emit`). [recording.md](recording.md) says why.

### A table whose rows name pages

A field that names records names rows of a table of its own project
(`of: sprints`). One that says `of: '@pages'` names pages instead: a page
of a wiki (`@-topics-12`) or a document of a project's library
(`learn-docs:practice:rates`). The page may be anywhere, as long as
whoever writes the row may read it:

```js
{ key: "quiz", do: "collection.ensure", with: { name: "quiz", fields: {
  title: { type: "text", required: true },
  page: { type: "record", of: "@pages" },
  also: { type: "records", of: "@pages" },
} } }
```

- `@pages` is no table's name: a table's name is a slug, which holds no
  `@`. So a project's own table called `pages` is still named by
  `of: pages`.
- A row is written with a page's id, as `mw page list` prints it. One the
  writer may not read, or that is not there, is refused in the same
  sentence.
- The client shows each by its title and icon, as a link. A page the
  reader may not read is shown as a hidden page, never by its title.
- A wiki's pages are named anywhere, not only in the table's workspace.
  Pages are the factory's own, and the page a row comes from (a quiz's
  question, a card's reading) is often in another workspace.

### Running a page's block, and its hidden tests

While running blocks is on, `code.run` runs a page's block behind the
wall. It takes `page` (`topic:<id>` or `file:<project>:<path>`) and
`block`, counted from nought among the blocks that name their language.

- **Given `code`**, it runs that in place of the block as the page keeps
  it, with the block's hidden tests.
- **Hidden tests** check that a challenge's solution passes and its
  starter fails, without writing either into a page. A block's fence names
  them (```` ```python tests=rate ````).
- **`code.tests`** keeps them beside the page (`page`, `name`, `tests`;
  empty tests take them away). It takes being able to change the page.
- `code.run` then outputs `tests`: `passed`, `total` and what each that
  failed said ([Pages](pages.md), *Blocks of code and hidden tests*).

```js
{ key: "tests", do: "code.tests", with: { page: "file:learn:docs/practice/rates.md", name: "rate", tests: tests } }
{ key: "right", do: "code.run", with: { page: "file:learn:docs/practice/rates.md", block: 0, code: solution } }
{ key: "wrong", do: "code.run", with: { page: "file:learn:docs/practice/rates.md", block: 0 } }
```

### Loading it

```sh
mw blueprint load second-look.js       # checked, its cases run, kept as a version and made current
mw blueprint list                      # what the factory keeps, each at its current version
mw blueprint show second-look          # its versions, and what the current one says of itself
mw blueprint current second-look <version>   # another kept version, for what begins from now on
```

Its version is what its meta says, or the hash of its text. Loading other
text under a version that is kept is refused. What is already running
keeps the version it began with; what begins after a load uses the new
one. Nothing is restarted.

**Which version is found.** A blueprint somebody loaded finds what its own
project has, what the factory keeps and what ships. Another project's
version is refused as one there is none of, whoever it runs as. Load that
version in the project that uses it: `mw blueprint load <name> <file>
--project <project>`.

- **What stops for that** is listed by `mw blueprint list --stopped`, as it
  is now: each blueprint, process, row and setting that names such a
  version, with whose the version is and the commands that put it right.
- **Its commands** need no file. `mw blueprint current recipe 2 --project
  shop` has the version found in `shop`. The one after it gives the name
  alone back what it found: `mw blueprint current recipe 5 --project shop`,
  or `mw blueprint remove recipe --project shop` where the shop had none of
  its own. The version stays found there by its number.
- **Or change the row or the text**, so that it names a version its own
  project has.
- **A process in no project** finds only what the factory keeps. Its commands
  name no project, and let everybody read that text.
- **Only the factory's owner** reads it, signed in as themselves. Their inbox
  says once, after an update, that there is such a list. Turn that off with
  `mw inbox off update.left`.
- **It finds what is written out.** A name put together as a blueprint runs
  (`"recipe@" + version`) is not on it. A blueprint that cannot be read, as a
  WebAssembly module, is named as one not looked through.
- A blueprint of the factory's is looked at for the projects it runs in, and
  not for when somebody starts it by hand in no project.
- A line that says **may begin** is a name written where nothing says what
  is done with it.

**Saved in a project's folder.** Where a project's files are followed
(`mw settings follow <project>`, as for its settings files), a blueprint
saved there loads with no command:

- A file saved as `mythwright/blueprints/<name>.js` is loaded as
  `mw blueprint load <name> <file> --project <project>` loads it, as
  whoever follows the files ([As whom it runs](#as-whom-it-runs)).
- One under a name with a `/` is in a folder of that name
  (`mythwright/blueprints/std/lane-round.js`). The words it reads are in
  `prompts/` beside it.
- A file saved so that it does not load changes nothing: what ran there
  runs still. Why is said in the project's channel, or in the inbox of
  whoever follows the files where the project has none (`blueprint.refused`).
- A file is loaded once for each text it is saved with. So a version made
  current by hand stays current until the file is saved again.
- A file taken away takes nothing away; `mw blueprint remove` does.

### Naming it where it is used

A setting names it. To give every card in `review` this look in place of
the usual review, add a step to that column:

```sh
mw record add shop segments title=Second stage=review order=10 does=second-look
```

Or write the same row in the board's file (`[[steps]]` in
`mythwright/boards/shop.toml`) and apply it. A row at another `order`
lays it before or after what the column usually does. [fleet.md](fleet.md),
*Something more done with a card where it is*, says what each order
means, and what a segment of your own is handed and ends with.

## What a blueprint may do, and as whom

### The sandbox

A blueprint of your own runs in a sandbox. It reaches no clock, random
number, file or network, and keeps nothing of its own. Each run is held
to its fuel, memory and time. A run decides at most 256 things, with at
most 16 in hand at once, and one decision does at most 100,000 things.

### What it may decide

- It may decide only the actions its `does` lists, and the runner's own.
  Each is checked as it is loaded.
- `holds` says what whoever starts it must hold. It is refused to
  somebody who does not.
- An action it uses only where it is (`code.run?`) may come after whoever
  loaded the blueprint vouched for what it takes. So what it takes is held
  by what the blueprint holds.
- Where such an action is here as the blueprint is loaded or started,
  what it takes must be among the blueprint's `holds` (`extensions` for a
  package's action) or what its other actions take. Otherwise it is
  refused, saying so.
- One that comes later and takes more is refused as it is decided.

### As whom it runs

- A blueprint runs as whoever started what it is used in: for a stage's
  step, the person who applied the fleet. So loading one needs what it may
  use, besides `blueprints:run`.
- What it makes is made as whoever it runs as, with what the command
  takes: `page.make` takes `records:write`, as `page make` does.
- A file saved in a followed project folder loads as whoever follows the
  files. It is never applied with what a file heard to change is not
  applied with: `shell`, secrets, managing the factory.

### What an agent may take

An agent takes a new version at once only for what it applied itself.
For what somebody else applied, the take is asked of them. Once approved,
it takes the version and still runs as them ([approvals.md](approvals.md),
*A take an agent asks for*).

## Making one that ships your own

Any blueprint that ships can be replaced in one project by one of your
own of the same name, while the factory runs. That covers the card's
round (`std/lane-round`), its review (`std/review`), a stage
(`std/working`, `std/reviewing`, `std/planning`), the fleet, the board,
and every one that ships as JavaScript. Other projects go on with what
ships.

```sh
mw blueprint show std/lane-round --source > round.js   # what to begin from
mw blueprint load std/lane-round round.js --project shop
mw blueprint list --project shop                        # what runs there: its own, or as it ships
mw blueprint take std/reviewing --project shop          # what stands takes it now
mw blueprint remove std/lane-round --project shop       # what ships, again
```

- **What is in hand** as yours is loaded finishes on the version it began
  with: a card being worked, a review in session, a stop of the daemon in
  the middle of either.
- **What begins after** runs yours: the next card's round, the next review.
- **What stands** (a stage, a pool, the fleet) goes on with the version it
  runs until it is applied again by hand. `mw blueprint take <name>
  --project <project>` applies again each of that name there that runs
  another version; `mw apply --process <id> --take` applies one. Nothing
  else moves it, not even a change of the project's rows. An agent's take
  is limited ([What an agent may take](#what-an-agent-may-take)).
- **Taken away** (`mw blueprint remove`), what begins in the project finds
  what ships again. What stands keeps yours until it is taken.
- **Loaded with no `--project`**, it is the factory's, for every project
  that has none of its own of the name.

The project's **Blueprints** page says of each whether it is the
project's own or as it ships, with its version, and what new work there
runs. Loading one needs what it may use ([As whom it runs](#as-whom-it-runs)).

### What to begin from

- **One that ships as JavaScript**: `--source` is its text. Copy it,
  change it, and take its `version` line out (or say another), since a
  version is one text.
- **One that ships in Rust** (the round and what it calls, the review,
  the stages, the merges, the pool, the fleet and the board) has no
  JavaScript to copy. You write one in JavaScript from its interface and
  its cases, as `mw blueprint show <name>` says of it.
- For those, `--source` gives the interface exactly as the program says
  it: what it takes, hears, may decide and hold, and ends with. It is the
  start of a file whose `next` is yours to write. `mw blueprint cases
  <name>` says how to hold yours to it. Written so, yours is started,
  heard and called as the one that ships is.
- **For a model**, read one that ships as JavaScript. `std/told` stands
  and hears, as a stage does. `std/proposal-round` is started for a piece
  of work and asks an agent, as a round or a review does
  (`mw blueprint show std/told --source`).
- **Keep each decision's key and each agent's asking word** as the one
  that ships has them, where work in hand must be found again after a stop.

To set the two side by side, `mw blueprint try std/lane-round --view
view.json` asks the one that ships with any view, and `--project shop`
asks yours. `mw run <id>` shows what a run of the one that ships decided,
step by step.

A blueprint of yours may also do what ships and something more. A round
of your own can say something in the channel, then call
`std/lane-round@18` with what it was given, and end with what that said.
The version is the one `mw blueprint show std/lane-round` says.

## Racing two ways on real work

Whether a change does better is something to try on real work, not to
argue. A comparison gives each card one of the ways and counts what each
came to, side by side. Here are two versions of the blueprint above: the
one loaded first, and one whose words were changed and loaded after it.
Each is named by its version (`<v1>` and `<v2>`, as `mw blueprint show
second-look` lists them):

```sh
mw compare start looks --project shop --of second-look --per item \
    --way first=second-look@<v1> \
    --way careful=second-look@<v2>
mw compare show looks                  # how many cards each way had, and what came of them
mw compare end looks --goes careful    # from now on every card goes the way you chose
mw compare end looks                   # or as the setting names it
```

A blueprint of your own races one that ships the same way, where it can
stand in for it. It must take what the shipped one takes and end with
what it ends with (`mw blueprint show std/review` says both). Then
`--of std/review --way usual --way mine=my-review` gives half the cards
to each. Nothing is scored: which way is better is yours to say.
[first-run.md](first-run.md), *Two ways of working a card*, walks one
through.

## The settings files

```sh
mw settings export shop                # each of the project's settings written as a TOML file
mw settings show shop board            # one, as the rows say it now
mw settings apply shop board           # the file applied to the rows, as one write, or nothing with why
mw settings versions shop board        # what changed at each version, and who changed it
mw settings follow shop                # each file applied as it is saved
```

The rows are what the factory goes by; the file says them, and changing
either changes the other. [settings.md](settings.md) has the files, what
is checked as one is applied, and what following them may and may not do.

## Pages, and their visuals

A blueprint makes a page as a person does (`page make`, New page), with
`page.make`. It does so as whoever it runs as, and needs what the command
needs (`records:write`):

```js
{ key: "page", do: "page.make", with: {
  title: "Write-back caches",
  body: "# Write-back caches\n\nA write lands in the cache first…",
  under: "Caching",            // a page by its id or title; or a library's page, or a folder of one
  discussion: true,            // replies under it; none where not said
  icon: "flask:blue",          // one emoji, or an icon of the client's set and a colour
} }
```

- It gives the page's `id`, its `title`, and for a document its `file`,
  with the page whole as `page`.
- Under a project's library (`learn-docs`), or a folder of one
  (`learn-docs:practice`), it is a document of the library: a Markdown
  file of the project, as `page make --under` makes one.
- Under nothing, it is a wiki of its own, of the `project` or `workspace`
  it says, or of the usual workspace.
- It is said as a person's page is (`record.created`).
- `record.add` on `topics` refuses `parent`, which only a page's own
  doors write.

It asks for a visual of a page as Visualise and Simulate do, with
`topic.visualise`. That is a moving picture of a passage or, with
`simulation: true`, a simulation of a section's ideas at work. The
project's tutor (or the `agent` named) makes it in one turn, through
`std/visualise`. It is kept with the page and marked beside its words or
its heading:

```js
{ key: "lab", do: "topic.visualise", with: {
  topic: view.about.page,      // by its id or its title
  simulation: true,
  heading: "Write-back caches", // the section, whatever its capitals; refused, naming those there are, where none is so
  shows: "Dirty lines pile up until the cache evicts them.",
} }
```

- **Of words**, it says `passage` (the words as the page says them), or
  `on` (the words as a comment on words keeps them, where the same words
  are said twice).
- **Of a section**, it says `heading`. Its words are what the visual is
  of, where no words are said.
- It gives the page's `visual`, being made (`status: making`, its `file`).
  The page says how it came out (`topic.visual`).
- Asked so, it is held to all a person's asking is held to: who may ask,
  one turn, the page's limits.

## What an action reads of its arguments

### What is written inside an argument

An argument is often a mapping with words of its own: the `fields` of a
table, each by a name with its `type` and whether it is `quiet`; a
service's `health`, which is `tcp`, `http` or `cmd`. The action reads
those words, so it says what it reads there: each key with a sentence,
the few words a key may be, and what a key holds in turn.

It is said once, where the action is declared, and everything that shows
it is made from that. `mw actions <name>` lists it under the action's
arguments, `/api/actions` hands it out, and a test holds the tables below
to it, a row at a time, as the action says it.

It describes and never decides. A key that is not here is one its action
says nothing of. Whether it is taken is the action's to say when the
decision is done.

How to read the tables:

- **Written** is a path from the argument down, its parts joined by
  dots: a key by its name, and `*` for a thing known by a name of your
  own choosing (a field, a view, a cell).
- **Is** is the kind of value a key takes, or one of two words. `each`
  is of a path that ends in `*`; its sentence says what each such thing
  is. `word` is one of the few words the key before it may be
  (`fields.*.type.list`), or that each thing of the `*` before it is
  (`views.*.figures.*.sum`).
- A list of mappings is described as one of its mappings is.

#### `wait`

| Action | Written | Is | What it is |
|---|---|---|---|
| `wait` | `say.topic` | string | where it is published; whatever else is written is what the event carries |

#### `inbox.tell`

| Action | Written | Is | What it is |
|---|---|---|---|
| `inbox.tell` | `parts.kind` | string | what the part is |
| `inbox.tell` | `parts.kind.links` | word | addresses, each shown as a link |
| `inbox.tell` | `parts.kind.cards` | word | the cards of a board in one column as it is told, each listed where it is when it is read, or the cards holding one label; each to be passed or failed where it is read while it is where the part says |
| `inbox.tell` | `parts.kind.message` | word | one message of a channel, opened where it was said: in its thread where it is in one |
| `inbox.tell` | `parts.kind.rows` | word | rows of a table of a project's, by their ids or by what a cell says, with the columns named, each drawn as its table draws it, as whoever reads the line may read the table |
| `inbox.tell` | `parts.kind.runs` | word | the runs of an instance, of what ran under a key, or of what ran under an environment: what each is a run of, how it went, when and how long, each opening its run's page |
| `inbox.tell` | `parts.kind.measures` | word | measurements by their names and labels, each its latest value beside the median of its last few |
| `inbox.tell` | `parts.tab` | string | the tab of the line's page it is in, by its name; the parts that say none are on a first tab with no name |
| `inbox.tell` | `parts.links` | list | of `links`: the addresses, each a page on the web (http or https) |
| `inbox.tell` | `parts.channel` | string | of `message`: the channel's id |
| `inbox.tell` | `parts.message` | string | of `message`: the message's id |
| `inbox.tell` | `parts.project` | string | of `cards`, `rows` and `runs`: whose board, table or runs; the project the blueprint is applied for where it says none |
| `inbox.tell` | `parts.table` | string | of `rows`: the table, by its name |
| `inbox.tell` | `parts.ids` | list | of `rows`: the rows, each by its id, in the order listed; or say `saying` |
| `inbox.tell` | `parts.saying` | object | of `rows`: what a row is to say, by cell, to be listed, as `rows.read`'s `saying` is written; or say `ids` |
| `inbox.tell` | `parts.columns` | list | of `rows`: the columns shown, in order, each by its name (default: the table's own) |
| `inbox.tell` | `parts.instance` | string | of `runs`: the instance whose runs are listed, by its id; or say `key` or `environment` |
| `inbox.tell` | `parts.key` | string | of `runs`: the key whose instances' runs are listed, of the project: a pipeline's, applied again and again |
| `inbox.tell` | `parts.environment` | string | of `runs`: the environment of the project whose runs are listed |
| `inbox.tell` | `parts.most` | int | of `runs`: how many of the latest are listed (default 10, at most 50) |
| `inbox.tell` | `parts.measures` | list | of `measures`: the measurements, each by its name |
| `inbox.tell` | `parts.labels` | object | of `measures`: the labels each is to be measured by, each with its value as a word |
| `inbox.tell` | `parts.last` | int | of `measures`: how many of each's latest values its median is of (default 10, at most 100) |
| `inbox.tell` | `parts.column` | string | of `cards`: the column whose cards are listed; or say `label` |
| `inbox.tell` | `parts.label` | string | of `cards`: the label the cards listed hold; or say `column` |
| `inbox.tell` | `parts.fail_to` | string | of `cards`: the column a card that fails is moved to, with why (default `ready`) |
| `inbox.tell` | `parts.pass_to` | string | of `cards`: the column a card that passes is moved to, once it is approved; or say `pass_press`, or neither, and it stays |
| `inbox.tell` | `parts.pass_press` | string | of `cards`: what its column offers to be pressed that is pressed on a card that passes, once it is approved |
| `inbox.tell` | `parts.reason` | bool | of `cards`: a card is failed only with why (default true) |

#### `service.start`

| Action | Written | Is | What it is |
|---|---|---|---|
| `service.start` | `health.tcp` | bool | `true`: it is healthy while its port takes a connection |
| `service.start` | `health.http` | string | a path, such as `/health`: it is healthy while asking for that on its port is answered well |
| `service.start` | `health.cmd` | string | a command your shell reads: it is healthy while the command ends well |
| `service.start` | `health.interval` | duration | how often it is asked (default 2s, and never more often than every 100ms) |
| `service.start` | `health.timeout` | duration | how long an answer is waited for before the asking counts as failed (default 2s) |
| `service.start` | `health.unhealthy_after` | int | how many askings in a row fail before a healthy service is said to be unhealthy (default 3) |

#### `rows.read`

| Action | Written | Is | What it is |
|---|---|---|---|
| `rows.read` | `fill.*` | each | a cell, with what it is given: a value, or a form that says how the value is come by |
| `rows.read` | `fill.*.like` | string | another cell of the row: what that one says |
| `rows.read` | `fill.*.else` | any | with `like`, what is given where that cell says nothing, or a number not above nothing: a value or a form |
| `rows.read` | `fill.*.slug_of` | string | another cell of the row: what that one says, as a name is written |
| `rows.read` | `fill.*.by` | string | another cell of the row: the form written beside what that one says is taken, as in `{ by: does, review: 3, otherwise: 1 }` |
| `rows.read` | `fill.*.otherwise` | any | with `by`, the form taken where nothing is written beside what the cell says |
| `rows.read` | `fill.*.share` | any | with `each`, how many times the one goes into the other, never fewer than one: what is shared out, a value or a form |
| `rows.read` | `fill.*.each` | any | with `share`, what each is given of it: a value or a form |
| `rows.read` | `fill.*.least` | list | forms, the least of whose numbers is given: one that says nothing, or a number not above nothing, is passed over |
| `rows.read` | `counting.*` | each | a figure over the rows of another list, by the name each row is given it under |
| `rows.read` | `counting.*.of` | list | the rows it is worked out over |
| `rows.read` | `counting.*.by` | string | the cell in which those rows say what the row says: it is worked out over those that say the same there |
| `rows.read` | `counting.*.sum` | string | the cell of those rows whose numbers are added up; how many of them there are, where it is not said |
| `rows.read` | `counting.*.unless` | string | a cell of those rows: one in which it is so is left out |
| `rows.read` | `counting.*.for` | string | a cell: one of those rows that says something in it is counted only for a row that says the same there |
| `rows.read` | `giving.*` | each | a cell, with what it is given: a value, or a form that says how the value is come by |
| `rows.read` | `giving.*.like` | string | another cell of the row: what that one says |
| `rows.read` | `giving.*.else` | any | with `like`, what is given where that cell says nothing, or a number not above nothing: a value or a form |
| `rows.read` | `giving.*.slug_of` | string | another cell of the row: what that one says, as a name is written |
| `rows.read` | `giving.*.by` | string | another cell of the row: the form written beside what that one says is taken, as in `{ by: does, review: 3, otherwise: 1 }` |
| `rows.read` | `giving.*.otherwise` | any | with `by`, the form taken where nothing is written beside what the cell says |
| `rows.read` | `giving.*.share` | any | with `each`, how many times the one goes into the other, never fewer than one: what is shared out, a value or a form |
| `rows.read` | `giving.*.each` | any | with `share`, what each is given of it: a value or a form |
| `rows.read` | `giving.*.least` | list | forms, the least of whose numbers is given: one that says nothing, or a number not above nothing, is passed over |
| `rows.read` | `gathering.*` | each | a list of what one cell says, by the name it is given out under |
| `rows.read` | `gathering.*.of` | string | the cell |
| `rows.read` | `gathering.*.saying` | object | what a row is to say to be in it, by cell, as `saying` is written; every row, where it is not said |
| `rows.read` | `saying.*` | each | a cell, with what a row is to say in it: a value for exactly that, or a form |
| `rows.read` | `saying.*.not` | any | anything but this value |
| `rows.read` | `saying.*.in` | list | any one of these values |
| `rows.read` | `saying.*.starts` | string | text that begins with this |
| `rows.read` | `saying.*.said` | bool | `true` for something, `false` for nothing |

#### `collection.ensure`

| Action | Written | Is | What it is |
|---|---|---|---|
| `collection.ensure` | `fields.*` | each | a field of the collection, by its name |
| `collection.ensure` | `fields.*.type` | string | what it holds: `text` where it is not said |
| `collection.ensure` | `fields.*.type.text` | word | words |
| `collection.ensure` | `fields.*.type.choice` | word | one of the words `of` says can be chosen |
| `collection.ensure` | `fields.*.type.actor` | word | somebody: a person or an agent, as in `agent:builder` |
| `collection.ensure` | `fields.*.type.list` | word | several words |
| `collection.ensure` | `fields.*.type.number` | word | a number |
| `collection.ensure` | `fields.*.type.flag` | word | true or false |
| `collection.ensure` | `fields.*.type.date` | word | a day, written `2026-11-30`, or with its time, `2026-11-30T18:17+01:00` |
| `collection.ensure` | `fields.*.type.record` | word | a record of the collection `of` names, by its id |
| `collection.ensure` | `fields.*.type.records` | word | several records of the one collection `of` names, by their ids |
| `collection.ensure` | `fields.*.type.document` | word | a document: its Markdown, kept in the row, as a topic's body is |
| `collection.ensure` | `fields.*.type.button` | word | nothing: a button pressed from each row, which opens something or does something as whoever presses it |
| `collection.ensure` | `fields.*.required` | bool | a record cannot be without it |
| `collection.ensure` | `fields.*.of` | any | for a choice what can be chosen, in order; for a record or records the collection whose records it names, or `@pages` for pages: a wiki's or a library's documents, any its writer may read |
| `collection.ensure` | `fields.*.quiet` | bool | its changes are not news: no line of a record's history is written for a change to it alone |
| `collection.ensure` | `fields.*.hidden` | bool | it is left out of a view of the collection until somebody shows it there |
| `collection.ensure` | `fields.*.said` | bool | every event about a record of the collection carries what it holds, under `fields` of the event's data, so that a handler is chosen by it with nothing run: a text longer than a kilobyte cut there, and anything else that long left out. Not of a field that is quiet or says what giving it a value takes |
| `collection.ensure` | `fields.*.indexed` | bool | its column is kept in order by an index from the first row, so that a table of many rows is sorted and held by it at once: any column of a large table is indexed when it is first sorted by, and this says it of one before anybody asks. Not of a field that holds several things |
| `collection.ensure` | `fields.*.suggests` | list | for a text that takes any word, the usual ones, which are offered to whoever fills it |
| `collection.ensure` | `fields.*.least` | number | for a number, the least it may be: a write of less is refused, saying so |
| `collection.ensure` | `fields.*.most` | number | for a number, the most it may be: a write of more is refused, saying so |
| `collection.ensure` | `fields.*.beyond` | string | with `most`, what to do for more, in words said after the refusal of more: `add another row of the same role` |
| `collection.ensure` | `fields.*.zoned` | bool | for words that are a time of day with the zone it is in after it (`02:00 Europe/Zagreb`): whoever writes one with no zone is given their own |
| `collection.ensure` | `fields.*.file` | bool | for words that say where a file is: each cell has Open beside it, which opens the file in a tab of its own, until somebody who looks at the table says otherwise |
| `collection.ensure` | `fields.*.calls` | number | where it is among the fields a record is called by, from 1, wherever the record is named: an attempt called by its card and its contender, where its title is what something else knows it by |
| `collection.ensure` | `fields.*.writer_of` | string | another field of the table, whose writer it keeps: the factory writes into it who wrote that field each time it is written, and nobody writes it themselves |
| `collection.ensure` | `fields.*.icon` | string | the name of the icon its column is drawn with, until somebody who looks at the table chooses another |
| `collection.ensure` | `fields.*.colours` | object | for a choice the colour each option is drawn in, by the option (`failed: red`): default, grey, brown, orange, yellow, green, blue, purple, pink or red, until somebody who may change its columns chooses another |
| `collection.ensure` | `fields.*.description` | string | what the column is for, in a sentence: shown on hovering its head and under its name in a form, until somebody who may change its columns says another |
| `collection.ensure` | `fields.*.descriptions` | object | for a choice what each option means, by the option (`c: "processors 16-23"`), shown wherever the option is read (a cell, a filter, a group, a chart's legend, a form); the row keeps the option's word |
| `collection.ensure` | `fields.*.labels` | object | for a choice a longer name of each option than its word, by the option (`c: "Lane C"`), shown beside the word where there is room; the row keeps the word |
| `collection.ensure` | `fields.*.label` | string | what its column is headed by, in words, where its name is a word a person does not say (`label: Runs` for `on`); a record, a view and a blueprint go on calling it by its name |
| `collection.ensure` | `fields.*.shown_if` | object | where it is shown in a row's form: only where each field named holds one of the words given (`shown_if: { on: [every] }`); a field that says something is shown still, and nothing is held to it |
| `collection.ensure` | `fields.*.offers` | string | what whoever fills it is offered beside the words it suggests: `blueprints`, those of the table's project |
| `collection.ensure` | `fields.*.takes` | any | what giving it a value takes beside what changing the record does: a scope, or a list of scopes every one of which is asked, or for a choice or a flag the scopes of each value that takes any, or `each` for a list of scopes that the record gives somebody, where adding the record or changing anything of it takes holding each scope it then says |
| `collection.ensure` | `fields.*.unsaid` | any | with `takes: each`, the scopes such a list stands for where a record leaves it empty; of a choice, the one word of `of` nothing chosen stands for, which is where nothing ranks and what a number written before the field was a choice is counted from |
| `collection.ensure` | `fields.*.stands` | bool | with `takes`, what giving it its value took is asked again of whoever adds the record or changes any cell of it, for as long as it says that value: for a cell that lets something with more authority do more, beside cells that say what that does |
| `collection.ensure` | `fields.*.eases` | object | for a choice or a flag whose value has a person asked, which way it goes that has fewer asked, and what that takes: `from`, the values that have one asked, left for any that is none of them; `to`, those that have nobody asked, come to from any other; and `takes`, a scope or a list of them (`eases: { to: [false], takes: gates:write }`). Having more people asked takes what changing the record does |
| `collection.ensure` | `fields.*.button` | any | of a button, what a press does: it opens (`open`) or it does (`do`), nothing said being the row opened in the drawer; a list of them for several buttons side by side in each cell, each with its own words |
| `collection.ensure` | `fields.*.takes.*` | each | a value of the field as it is written, with the scope, or the list of scopes, giving the field that value takes |
| `collection.ensure` | `fields.*.button.label` | string | the words on it: its column's heading where none |
| `collection.ensure` | `fields.*.button.open` | string | what it opens: `file` (the file the column `field` says), `record` (the row or page the column `field` names), `link` (the web address `link` makes) or `row` (the row itself) |
| `collection.ensure` | `fields.*.button.field` | string | for `file` and `record`, the column of the row that says what it opens |
| `collection.ensure` | `fields.*.button.link` | string | for `link`, a web address beginning `https://` or `http://`, the row's columns put in it by their headings in braces: `https://ci.example/runs/{Run}` |
| `collection.ensure` | `fields.*.button.in` | string | where it opens: `drawer` (the usual), `same` (in place of the page, in the same tab) or `new` (a new tab); a web address opens in a tab, `new` where nothing is said |
| `collection.ensure` | `fields.*.button.do` | object | in place of `open`, one of the things an automation does (`{do: set, field: state, to: done}`, `tell`, `ring`, `say`, `ask`), done for the row as whoever presses it and with what they may do |
| `collection.ensure` | `fields.*.button.icon` | string | the icon it is drawn with, by its name, as in `refresh-cw` |
| `collection.ensure` | `fields.*.button.shows` | string | how it is drawn: `words` (the usual), `icon` (its icon alone, its words its tip and its name to whoever hears it read out) or `both` |
| `collection.ensure` | `fields.*.button.face` | object | its other face, on a row whose column `field` says one of `is`: other words (`label`) and another icon (`icon`), as a Pause that reads Resume on a row that is paused; a press does the same |
| `collection.ensure` | `views.*` | each | a way of looking at the collection, by its name |
| `collection.ensure` | `views.*.kind` | string | how its records are laid out: `table` where it is not said |
| `collection.ensure` | `views.*.kind.table` | word | rows and columns |
| `collection.ensure` | `views.*.kind.board` | word | a column for each thing the choice `by` names can be |
| `collection.ensure` | `views.*.kind.list` | word | a line for each record |
| `collection.ensure` | `views.*.kind.gallery` | word | a tile for each record |
| `collection.ensure` | `views.*.kind.study` | word | a record at a time, asked by its title, answered by the text `by` names |
| `collection.ensure` | `views.*.kind.calendar` | word | each record on its day: the date field `by` names, or `created` or `updated`, and when it was made where none is said |
| `collection.ensure` | `views.*.kind.order` | word | its records by what comes first: what can be begun now, what waits only on those, and so on |
| `collection.ensure` | `views.*.kind.chart` | word | its records drawn as bars, lines or points, as `chart` says |
| `collection.ensure` | `views.*.kind.graph` | word | its records as nodes, and what their record fields name as the lines between them |
| `collection.ensure` | `views.*.kind.form` | word | questions others answer, each send a record: made by somebody who may change the table, never declared |
| `collection.ensure` | `views.*.by` | string | what it goes by: for a board the choice field its columns come from, for a calendar the date its records are put on the days of, for an order the field in which a record says which others come before it, for a study the text that answers |
| `collection.ensure` | `views.*.hides` | list | the fields it leaves out |
| `collection.ensure` | `views.*.done` | string | for an order, the choice whose last value says a record is done: the collection's first choice where none is said |
| `collection.ensure` | `views.*.group` | string | for a board, an order or a table, the field its records are gathered by |
| `collection.ensure` | `views.*.only` | object | what it is held to: a map from a field to the things a record has to hold one of there to be shown |
| `collection.ensure` | `views.*.filter` | list | what it is filtered by: conditions a record is to meet, all of them, each a column (`field`), what it is to be (`is`, as `crates/windowed/shipped/filtering.json` offers for its kind) and what it is given (`value`), as in `filter: [{ field: due, is: on_or_before, value: today }]`; a group of them holds where any one does (`{ any: [...] }`) or all do (`{ all: [...] }`), three deep at most |
| `collection.ensure` | `views.*.sorts` | list | what its records are sorted by, one column after another: each a column (`field`) and, greatest first, `down: true` |
| `collection.ensure` | `views.*.columns` | list | its columns in the order they stand |
| `collection.ensure` | `views.*.freezes` | string | for a table, the column it is frozen up to |
| `collection.ensure` | `views.*.figures` | object | for a table, a map from a column to the figure at its foot |
| `collection.ensure` | `views.*.widths` | object | for a table, a map from a column to how wide it is |
| `collection.ensure` | `views.*.unheaded` | list | for a table, the columns whose heading is not shown, as a column of buttons may stand: each keeps its width, and its name is still said to whoever hears its cells read out |
| `collection.ensure` | `views.*.stamps` | list | which of what every row has it shows (`created`, `created_by`, `edited`, `edited_by`): a table as columns, a board on its cards; one that says nothing is offered them, one that says none was |
| `collection.ensure` | `views.*.pages` | number | how many of its rows a page shows, read a page at a time with the way to the next (1 to 200), or 0 for no pages, read as they are scrolled; nothing said, a table shows as many as each reader's own setting says (50 as it usually is) and a board's columns are read as they are scrolled |
| `collection.ensure` | `views.*.chart` | object | what it draws laid out as a chart, kept however it is laid out |
| `collection.ensure` | `views.*.colours` | list | what colours its rows and cells, in order, the first a row meets colouring it: each a condition as a filter has (`field`, `is`, `value`), a `colour` (grey, amber, green, blue, red, purple, rose or olive) and, to colour one cell and not the row, the column of that cell (`cell`), as in `colours: [{ field: result, is: any, value: [failed], colour: red }]` |
| `collection.ensure` | `views.*.only.*` | each | a field, with the things a record has to hold one of there: a list, or one alone |
| `collection.ensure` | `views.*.figures.*` | each | a column, with the figure at its foot |
| `collection.ensure` | `views.*.figures.*.filled` | word | how many rows say something there |
| `collection.ensure` | `views.*.figures.*.empty` | word | how many rows say nothing there |
| `collection.ensure` | `views.*.figures.*.sum` | word | what a number's rows add up to |
| `collection.ensure` | `views.*.figures.*.mean` | word | what a number's rows come to on average |
| `collection.ensure` | `views.*.figures.*.least` | word | the least a number's rows say |
| `collection.ensure` | `views.*.figures.*.greatest` | word | the greatest a number's rows say |
| `collection.ensure` | `views.*.figures.*.ticked` | word | how many rows a flag is ticked in |
| `collection.ensure` | `views.*.figures.*.different` | word | how many different things are said, of what is neither a number nor a flag |
| `collection.ensure` | `views.*.widths.*` | each | a column, with how wide it is: whole pixels at the usual size of text, from 60 to 2000 |
| `collection.ensure` | `views.*.chart.kind` | string | `bars`, `lines`, `scatter` or `stacked`; a first guess where none is said |
| `collection.ensure` | `views.*.chart.x` | string | the column along the x axis: a date or `created` is drawn as time, its ticks hours, days, weeks or months as the span asks |
| `collection.ensure` | `views.*.chart.time` | string | where `x` is a date, the text column that says the time of day on it (`6:05 PM`, `18:05:12`), the two read as one time |
| `collection.ensure` | `views.*.chart.y` | list | the columns of numbers drawn up the y axis, at most eight |
| `collection.ensure` | `views.*.chart.colour` | string | the column whose values colour its points: a choice, a text, somebody or a flag, a line of the legend for each |
| `collection.ensure` | `views.*.chart.count` | bool | its rows counted by the value of the x axis, a bar for each |
| `collection.ensure` | `views.*.chart.log` | bool | its y axis by powers of ten |
| `collection.ensure` | `views.*.chart.y_from` | number | where its y axis is held from, so that it opens zoomed; left out, where its rows reach |
| `collection.ensure` | `views.*.chart.y_to` | number | where its y axis is held to, so that it opens zoomed; left out, where its rows reach |
| `collection.ensure` | `views.*.chart.x_from` | any | where its x axis is held from: a number, or along a time a day (`2026-11-22`) with the time of day or not (`2026-11-22T09:30`) |
| `collection.ensure` | `views.*.chart.x_to` | any | where its x axis is held to: a number, or along a time a day with the time of day or not |

#### `record.add`

| Action | Written | Is | What it is |
|---|---|---|---|
| `record.add` | `declaring.*` | each | a field of the collection, by its name |
| `record.add` | `declaring.*.type` | string | what it holds: `text` where it is not said |
| `record.add` | `declaring.*.type.text` | word | words |
| `record.add` | `declaring.*.type.choice` | word | one of the words `of` says can be chosen |
| `record.add` | `declaring.*.type.actor` | word | somebody: a person or an agent, as in `agent:builder` |
| `record.add` | `declaring.*.type.list` | word | several words |
| `record.add` | `declaring.*.type.number` | word | a number |
| `record.add` | `declaring.*.type.flag` | word | true or false |
| `record.add` | `declaring.*.type.date` | word | a day, written `2026-11-30`, or with its time, `2026-11-30T18:17+01:00` |
| `record.add` | `declaring.*.type.record` | word | a record of the collection `of` names, by its id |
| `record.add` | `declaring.*.type.records` | word | several records of the one collection `of` names, by their ids |
| `record.add` | `declaring.*.type.document` | word | a document: its Markdown, kept in the row, as a topic's body is |
| `record.add` | `declaring.*.type.button` | word | nothing: a button pressed from each row, which opens something or does something as whoever presses it |
| `record.add` | `declaring.*.required` | bool | a record cannot be without it |
| `record.add` | `declaring.*.of` | any | for a choice what can be chosen, in order; for a record or records the collection whose records it names, or `@pages` for pages: a wiki's or a library's documents, any its writer may read |
| `record.add` | `declaring.*.quiet` | bool | its changes are not news: no line of a record's history is written for a change to it alone |
| `record.add` | `declaring.*.hidden` | bool | it is left out of a view of the collection until somebody shows it there |
| `record.add` | `declaring.*.said` | bool | every event about a record of the collection carries what it holds, under `fields` of the event's data, so that a handler is chosen by it with nothing run: a text longer than a kilobyte cut there, and anything else that long left out. Not of a field that is quiet or says what giving it a value takes |
| `record.add` | `declaring.*.indexed` | bool | its column is kept in order by an index from the first row, so that a table of many rows is sorted and held by it at once: any column of a large table is indexed when it is first sorted by, and this says it of one before anybody asks. Not of a field that holds several things |
| `record.add` | `declaring.*.suggests` | list | for a text that takes any word, the usual ones, which are offered to whoever fills it |
| `record.add` | `declaring.*.least` | number | for a number, the least it may be: a write of less is refused, saying so |
| `record.add` | `declaring.*.most` | number | for a number, the most it may be: a write of more is refused, saying so |
| `record.add` | `declaring.*.beyond` | string | with `most`, what to do for more, in words said after the refusal of more: `add another row of the same role` |
| `record.add` | `declaring.*.zoned` | bool | for words that are a time of day with the zone it is in after it (`02:00 Europe/Zagreb`): whoever writes one with no zone is given their own |
| `record.add` | `declaring.*.file` | bool | for words that say where a file is: each cell has Open beside it, which opens the file in a tab of its own, until somebody who looks at the table says otherwise |
| `record.add` | `declaring.*.calls` | number | where it is among the fields a record is called by, from 1, wherever the record is named: an attempt called by its card and its contender, where its title is what something else knows it by |
| `record.add` | `declaring.*.writer_of` | string | another field of the table, whose writer it keeps: the factory writes into it who wrote that field each time it is written, and nobody writes it themselves |
| `record.add` | `declaring.*.icon` | string | the name of the icon its column is drawn with, until somebody who looks at the table chooses another |
| `record.add` | `declaring.*.colours` | object | for a choice the colour each option is drawn in, by the option (`failed: red`): default, grey, brown, orange, yellow, green, blue, purple, pink or red, until somebody who may change its columns chooses another |
| `record.add` | `declaring.*.description` | string | what the column is for, in a sentence: shown on hovering its head and under its name in a form, until somebody who may change its columns says another |
| `record.add` | `declaring.*.descriptions` | object | for a choice what each option means, by the option (`c: "processors 16-23"`), shown wherever the option is read (a cell, a filter, a group, a chart's legend, a form); the row keeps the option's word |
| `record.add` | `declaring.*.labels` | object | for a choice a longer name of each option than its word, by the option (`c: "Lane C"`), shown beside the word where there is room; the row keeps the word |
| `record.add` | `declaring.*.label` | string | what its column is headed by, in words, where its name is a word a person does not say (`label: Runs` for `on`); a record, a view and a blueprint go on calling it by its name |
| `record.add` | `declaring.*.shown_if` | object | where it is shown in a row's form: only where each field named holds one of the words given (`shown_if: { on: [every] }`); a field that says something is shown still, and nothing is held to it |
| `record.add` | `declaring.*.offers` | string | what whoever fills it is offered beside the words it suggests: `blueprints`, those of the table's project |
| `record.add` | `declaring.*.takes` | any | what giving it a value takes beside what changing the record does: a scope, or a list of scopes every one of which is asked, or for a choice or a flag the scopes of each value that takes any, or `each` for a list of scopes that the record gives somebody, where adding the record or changing anything of it takes holding each scope it then says |
| `record.add` | `declaring.*.unsaid` | any | with `takes: each`, the scopes such a list stands for where a record leaves it empty; of a choice, the one word of `of` nothing chosen stands for, which is where nothing ranks and what a number written before the field was a choice is counted from |
| `record.add` | `declaring.*.stands` | bool | with `takes`, what giving it its value took is asked again of whoever adds the record or changes any cell of it, for as long as it says that value: for a cell that lets something with more authority do more, beside cells that say what that does |
| `record.add` | `declaring.*.eases` | object | for a choice or a flag whose value has a person asked, which way it goes that has fewer asked, and what that takes: `from`, the values that have one asked, left for any that is none of them; `to`, those that have nobody asked, come to from any other; and `takes`, a scope or a list of them (`eases: { to: [false], takes: gates:write }`). Having more people asked takes what changing the record does |
| `record.add` | `declaring.*.button` | any | of a button, what a press does: it opens (`open`) or it does (`do`), nothing said being the row opened in the drawer; a list of them for several buttons side by side in each cell, each with its own words |
| `record.add` | `declaring.*.takes.*` | each | a value of the field as it is written, with the scope, or the list of scopes, giving the field that value takes |
| `record.add` | `declaring.*.button.label` | string | the words on it: its column's heading where none |
| `record.add` | `declaring.*.button.open` | string | what it opens: `file` (the file the column `field` says), `record` (the row or page the column `field` names), `link` (the web address `link` makes) or `row` (the row itself) |
| `record.add` | `declaring.*.button.field` | string | for `file` and `record`, the column of the row that says what it opens |
| `record.add` | `declaring.*.button.link` | string | for `link`, a web address beginning `https://` or `http://`, the row's columns put in it by their headings in braces: `https://ci.example/runs/{Run}` |
| `record.add` | `declaring.*.button.in` | string | where it opens: `drawer` (the usual), `same` (in place of the page, in the same tab) or `new` (a new tab); a web address opens in a tab, `new` where nothing is said |
| `record.add` | `declaring.*.button.do` | object | in place of `open`, one of the things an automation does (`{do: set, field: state, to: done}`, `tell`, `ring`, `say`, `ask`), done for the row as whoever presses it and with what they may do |
| `record.add` | `declaring.*.button.icon` | string | the icon it is drawn with, by its name, as in `refresh-cw` |
| `record.add` | `declaring.*.button.shows` | string | how it is drawn: `words` (the usual), `icon` (its icon alone, its words its tip and its name to whoever hears it read out) or `both` |
| `record.add` | `declaring.*.button.face` | object | its other face, on a row whose column `field` says one of `is`: other words (`label`) and another icon (`icon`), as a Pause that reads Resume on a row that is paused; a press does the same |

#### `compare.start`

| Action | Written | Is | What it is |
|---|---|---|---|
| `compare.start` | `ways.name` | string | what the way is called: a word, such as `otter`, which a start names as its `way` |
| `compare.start` | `ways.share` | int | its part of the things where they are shared out; a start that names its way is given it whatever the shares (default 1) |
| `compare.start` | `ways.blueprint` | string | a blueprint started in place of the one compared |
| `compare.start` | `ways.version` | string | the version of what it starts that it is held to |
| `compare.start` | `ways.with` | object | what it hands, over what the start hands |
| `compare.start` | `ways.prompts` | object | for a file a step links, by its name in the library, the file it reads instead |
| `compare.start` | `counts.name` | string | what the count is called: a lowercase word, such as `judged` |
| `compare.start` | `counts.topic` | string | the event's topic, whole |
| `compare.start` | `counts.thing` | string | the field of the event that says which thing it is about; a dotted path reads within it |
| `compare.start` | `counts.by` | list | the fields whose values say what it came to, each read as `thing` is; the last word of the topic where none |
| `compare.start` | `counts.accepts` | list | what it came to that says the thing was accepted (the last of several fields where several say); a thing is counted as accepted once |

#### `record.comment`

| Action | Written | Is | What it is |
|---|---|---|---|
| `record.comment` | `anchor.quote` | string | the words commented on, as they read in the document: on one line within a block, or a passage over several blocks, a line for each |
| `record.comment` | `anchor.before` | string | a few words just before them in the same block, so that the same words said twice are told apart |
| `record.comment` | `anchor.after` | string | a few words just after them in the same block (of a passage, in its last) |
| `record.comment` | `anchor.under` | list | the headings the block stands under, outermost first, so that words that moved are looked for there first |
| `record.comment` | `anchor.part` | string | the part of a page the words are in where it is not its text (`references`, `summary`, `table`, `infobox`, `diagram`, with `:` and a few small words or numbers after it to say which; `article:` and the key of an article the page links to, read beside it): left out, its text |

#### `topic.visualise`

| Action | Written | Is | What it is |
|---|---|---|---|
| `topic.visualise` | `on.quote` | string | the words commented on, as they read in the document: on one line within a block, or a passage over several blocks, a line for each |
| `topic.visualise` | `on.before` | string | a few words just before them in the same block, so that the same words said twice are told apart |
| `topic.visualise` | `on.after` | string | a few words just after them in the same block (of a passage, in its last) |
| `topic.visualise` | `on.under` | list | the headings the block stands under, outermost first, so that words that moved are looked for there first |
| `topic.visualise` | `on.part` | string | the part of a page the words are in where it is not its text (`references`, `summary`, `table`, `infobox`, `diagram`, with `:` and a few small words or numbers after it to say which; `article:` and the key of an article the page links to, read beside it): left out, its text |
