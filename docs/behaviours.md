<!-- public -->

# Behaviours and settings

How work goes in a factory is said in two kinds of thing:

- **Settings**: rows of a project's tables, for what exists and who does
  what. Who is on the team, what is done with a card in each column, what
  runs a pipeline, which flags there are. Each kind is also a plain TOML
  file in the project's folder ([settings.md](settings.md)).
- **Behaviours**: what decides what happens next. How a card's round
  goes, what a review comes to, when a pipeline runs, what a bot says.

A setting names a behaviour where one is chosen (a stage's review, a step
laid into a column), and a behaviour reads its settings. Neither is a
program you build: a setting is a row, and a behaviour of your own is a
JavaScript file the factory loads while it runs.

Blueprints, the files the factory used to be told all of this in, are
retired. What each of the shipped ones did is now settings and
behaviours, each landed only after it was raced against the blueprint it
replaced on the same work and came out the same. A new factory runs no
blueprint, and one from before carries what was running over to the
behaviours as it starts. Nothing new is written as a blueprint.

## What a behaviour is

A behaviour is one function, `next(view)`, and a little it says of
itself (its *meta*). The factory asks it what is to be done next, does
what it answers, records each thing it did, and asks again when anything
it was waiting for has come back.

- **The view** is everything it is shown: the settings it was started
  with (`about`), the event it was begun for, if any (`heard`), what its
  instance keeps (`kept`), and every decision of this run so far with
  how it went (`done`: each one's key, its action, and `in hand`,
  `ended` with what it gave, or `failed` with why).
- **The answer** is one of three: decisions (`{ do: [ … ] }`, each an
  action with its arguments under a key of its own), nothing new while
  something is in hand, or the end (`{ end: "on", said: { … } }`).
- **It keeps nothing of its own and reaches nothing.** No clock, no
  random number, no file, no network. So the same view always gives the
  same answer, and a factory stopped in the middle of a run simply asks
  again when it starts: what was done is in the view, and is not done
  twice.

The core that everyone uses ships as Rust, built into the program: a
card's review (`std/review`), and a card's round with what it does in
turn (`std/lane-round`, `std/work`, `std/turn`, `std/keep`, `std/send`,
`std/run`). The rest ships as JavaScript (`behaviours/std/` in the
repository, built into the program as text): the pipelines, flags,
hosting, bots, discussions, watches, A/B tests and their judges, told
lines, chains, plans, proposals and features, a project's tables and
documents. A behaviour of your own is JavaScript, run in a sandbox held
to its fuel, memory and time.

Who is in a project's fleet, what is done with a card in each column and
anything more done with one there are rows ([fleet.md](fleet.md)); what
a project starts with, its board's columns, its pipelines and its flags
are rows too ([settings.md](settings.md)).

## Seeing what one does

What runs is listed as instances. An instance of a behaviour is named by
the behaviour and its version (`std/review@12`); one started for a piece
of work, as a card's review, is keyed by that card.

```sh
mw instances                           # what runs, each by its behaviour
mw instance <id>                       # what the behaviour says of itself: what it takes, hears, may do and ends with
mw runs --instance <id>                # each of its runs
mw run <run>                           # what that run decided, a step a decision, with the action each was
mw logs <run>                          # what each decision printed and gave
mw explain std/review                  # what runs by a name, said by what it says of itself
mw behaviour show std/review           # its versions, and what the current one says of itself
```

In the client, **Activity** under **Factory** lists the same. An instance
of a behaviour opens on a page that says what the behaviour says of
itself, what its newest run decided, and its runs, each of which opens
with all its steps.

Under each project in which something runs, **Behaviours** lists what
runs there: a row a behaviour, with its version, what it is written in
(Rust, JavaScript) and where it is from (the program, a package, the
factory's own), its settings as the project has them and its latest
runs. Pressing a name opens it at the side, with what it says of itself,
its instances and its runs, each opening its own page. There:

- **Settings…** on an instance shows what it was started with, as a form
  drawn from what the behaviour takes, and starts it again by its name
  with what the form says: the same instance, told otherwise, as `mw
  apply <name> --key <key> --param ...` does. A project's own tables
  (its team, its board's stages and steps) are changed where tables are
  changed, or in its settings files (below).
- **Compare…** on a behaviour starts a comparison of it with another way
  (another version, another behaviour that takes what it takes, or the
  same with one setting changed), as `mw compare start` does (*Racing two
  ways on real work*, below).

To ask one of your own what it would do without anything being done,
write a view as JSON and try it: `mw behaviour try <name> --view
view.json` prints its answer, or why the answer is refused.

## Writing your own

A behaviour of your own is a `.js` file defining `var meta = { … }` and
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

Each answer names everything decided so far; only what is new is begun,
and a decision already done is in the view with what it gave. That is
what lets the factory stop at any moment and take up where it was.

A run decides at most 256 things, and has at most 16 in hand at once.
What is done for each of a list, however long it is, is one decision:

```js
{ key: "due", do: "emit", with: { topic: "shop.due" }, each: [{ card: "shop-1" }, { card: "shop-2" }] }
{ key: "hear", do: "each", each: [
  [{ key: "said", do: "record.comment", with: { id: "shop-1", body: "…" } }, { key: "kept", do: "record.update", with: { … } }],
  [{ key: "said", do: "record.comment", with: { id: "shop-1", body: "…" } }],
] }
```

The first does `emit` once for each, one after another, with what each
says said over `with`, and gives the list of what each gave. The second
does each item's decisions one after another, a key the item leaves out
passed over for it, and gives for each item what each of its decisions
gave. Its items are recorded as they are done, so a factory stopped in
the middle of the list goes on at the item it was at. What is done for
an item is an action (or `emit`, `set`, `keep`, `drop`, `measure`,
`log`), never `start`, `call`, `wait`, `stop` or `fail`; one decision
does at most 100,000 things.

A `start` or a `call` is the run's own, and never one of a list. To start
more than sixteen things, decide a new one only while fewer than sixteen
of the run's decisions are in hand, and leave the rest undecided: the run
is asked again as each in hand ends, and the next is decided then.
`std/pipeline` begins what goes by the clock for each of its rows so.

A `cases` list in the meta (views, and the answer each must give) is run
every time the file is loaded, and a load whose cases do not hold is
refused, saying which.

### What a meta says

| Field | What it says |
|---|---|
| `name` | What it is called, and named by: a word with no `/` (one with `/` is the program's own or a package's). |
| `version` | Which meaning this is; the hash of its text where it says none. |
| `takes` | Its settings, each `{ name, kind, default, sentence }`: `kind` is `text`, `number`, `flag`, `list` or `table`, and one with no `default` must be given. What it was started with is `view.about`. |
| `hears` | For one that stands and waits: what it is begun for, each `{ name, on, where }`, the event's topic and plain equalities on its fields (`where: { project: "shop" }`). The event is `view.heard`, and which of these it was `view.by`. |
| `does` | The actions it may decide, by name (`mw actions` lists them). The runner's own (`emit`, `set`, `keep`, `drop`, `wait`, `start`, `call`, `stop`, `measure`, `log`, `fail`, `each`) need no listing. |
| `holds` | What it needs whoever starts it to hold (`board`, `agents`, `shell`): it is refused to somebody who does not. |
| `ends` | The words it may end with (`on`, `back`, `left`, `done`). |
| `uses` | What is attached to its instance and started beside it, each `{ key, blueprint, with }`, as a log feed is attached to a service (`examples/kv-cache/logged-service.js`). |
| `env` | What every program it runs is handed, a secret named by a setting (`{ secret: "${params.key}" }`). |
| `stops` | What is done as its instance is stopped, each an action of `does`. |
| `cases` | Views and the answer each must give, run as it is loaded. |

A decision is `{ key, do, with }`, and may say besides: `must: true` (the
run fails if it does; otherwise a failed one is in the next view with
`why`), `timeout` (`2m`), `env`, `device` (another device of the
factory's), `labels` (what everything measured under it says, as
`{ variant: "a" }`, so that two ways are told apart in Measurements), and
`each` (above). Its key is a word unique in the run. To start another
behaviour and wait for what it ends with: `{ key: "ask", do: "call",
with: { blueprint: "research-answer", with: { … } } }`; `start` begins
one and does not wait.

### Starting one by hand

Something started for one piece of work, rather than standing and
waiting, is started by its name, with its settings:

```sh
mw apply research --project shop --param project=shop --param 'questions=["Which shelf sells most?"]'
```

Started again under the same key (`--key`), it is the same instance told
otherwise: a service in a slot rolled out to its next version, say.

### Examples

The repository's `examples/` holds behaviours of the kind people write,
each with its cases:

| Example | What it does |
|---|---|
| `research/` | Questions put to an agent of a project, each answer kept as a document, with two ways of asking (`words`) to compare. Built into the program: `mw example add research` loads it, and `mw help example` walks through comparing the two ways. |
| `compare-agents/` | The same work given to two agents, each on a card of its own, and measured side by side by variant. |
| `kv-cache/` | A small cache built, hosted behind a stable address and rolled out to each new version as a canary, by the slot that ships (`kv-cache.js`); and a service with a log feed attached (`logged-service.js`). |
| `period-notes/` | A person's notes by year, quarter, month, week and day, five tables each naming the one it is in, the days kept private. |
| `councils/` | Ways of reviewing a card by several agents (a debate, a critic, a relay, a moderated panel), each a segment of the review column. |

### Loading it

```sh
mw behaviour load second-look.js       # checked, its cases run, kept as a version and made current
mw behaviour list                      # what the factory keeps, each at its current version
mw behaviour show second-look          # its versions, and what the current one says of itself
mw behaviour current second-look <version>   # another kept version, for what begins from now on
```

Its version is what its meta says, or the hash of its text. Loading
other text under a version that is kept is refused. What is already
running keeps the version it began with; what begins after a load uses
the new one. Nothing is restarted.

### Naming it where it is used

A setting names it. To give every card in `review` this look in place of
the usual review, add a step to that column:

```sh
mw record add shop segments title=Second stage=review order=10 does=second-look
```

or write the same row in the board's file (`[[steps]]` in
`mythwright/boards/shop.toml`) and apply it. A row at another `order`
lays it before or after what the column usually does
([fleet.md](fleet.md), *Something more done with a card where it is*,
has what each order means, and what a segment of your own is handed and
ends with).

## Racing two ways on real work

Whether a change does better is something to try on real work, not to
argue. A comparison gives each card one of the ways and counts what each
came to, side by side. Here two versions of the behaviour above, the one
loaded first and one whose words were changed and loaded after it, each
named by its version (`<v1>` and `<v2>`, as `mw behaviour show
second-look` lists them):

```sh
mw compare start looks --project shop --of second-look --per item \
    --way first=second-look@<v1> \
    --way careful=second-look@<v2>
mw compare show looks                  # how many cards each way had, and what came of them
mw compare end looks --goes careful    # from now on every card goes the way you chose
mw compare end looks                   # or as the setting names it
```

A behaviour of your own races one that ships the same way, where it can
stand in for it: it takes what the shipped one takes and ends with what
it ends with (`mw behaviour show std/review` says both). Then
`--of std/review --way usual --way mine=my-review` gives half the cards
to each. Nothing is scored: which way is better is yours to say
([first-run.md](first-run.md), *Two ways of working a card*, walks one
through).

## The settings files

```sh
mw settings export shop                # the project's team, board, pipelines and hosting written as TOML files
mw settings show shop board            # one, as the rows say it now
mw settings apply shop board           # the file applied to the rows, as one write, or nothing with why
mw settings versions shop board        # what changed at each version, and who changed it
mw settings follow shop                # each file applied as it is saved
```

The rows are what the factory goes by; the file says them, and changing
either changes the other. [settings.md](settings.md) has the files, what
is checked as one is applied, and what following them may and may not do.
