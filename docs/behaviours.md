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
being retired. What each of the shipped ones did is moving into settings
and behaviours, one at a time, each only after it has been raced against
the blueprint it replaces on the same work and come out the same. Most
already have: what runs under their names now is a behaviour.
[blueprints.md](blueprints.md) still describes the language for what is
written in it until it goes.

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

Still blueprints, being replaced in this order: the stages that look
after each column, how approved work is merged, and what sets up a
project's board and fleet (which become settings).

## Seeing what one does

What runs is listed as instances. An instance of a behaviour is named by
the behaviour and its version (`std/review@12`); one started for a piece
of work, as a card's review, is keyed by that card.

```sh
mw instances                           # what runs, each by its behaviour or blueprint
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
refused, saying which. The council arrangements in `examples/councils/`
of the repository are longer examples.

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
([blueprints.md](blueprints.md), *Something more done with a card where
it is*, has what each order means).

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
