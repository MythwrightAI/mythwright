<!-- public -->

# Blueprints in the app

The blueprint language is being retired in favour of settings and
behaviours ([behaviours.md](behaviours.md)), and these pages go with it.
Until then a board, a fleet of agents and the pipelines a project writes
are still set going by blueprints, and what is a behaviour already (a bot,
a card's round and review, the pipelines' runner) opens on a page of its
own that says what it says of itself and what its runs decided.
[blueprints.md](blueprints.md) is the language itself. This guide is the other half: every button the app has
for blueprints, where it is, what pressing it does, what it never does,
and who may press it, each with a short example to try.

The examples use a project called `shop` and the board that ships,
`std/board`. Where a terminal does the same, the command is given beside
it. Two things hold everywhere:

- **Reading never changes what runs.** The Summary, Text, Node and
  `mw explain` start nothing in your factory. Only Apply (and Run, and a
  comparison started on real work) does.
- **A button you may not use is not there**, or is there and closed with a
  sentence that says why. What you may do is what your role, and what you
  were given beyond it, holds: reading blueprints (`blueprints:read`),
  applying them (`blueprints:run`), writing a project's files
  (`projects:write`), managing the factory (`admin`).

## Where blueprints are

Open **Resources** on the rail at the left.

- Under each project in which something runs, **Behaviours** opens what
  runs there: a row a behaviour, with its version, what it is written in
  (Rust, JavaScript), its settings as the project has them and its latest
  run. Pressing a name opens it at the side, with what it says of itself,
  its instances and its runs, each opening its own page. A blueprint
  applied as its text is no behaviour, and the page says how many run so.
- Under a project that has any, **Pipelines** opens its pipelines (below).
- A blueprint's page is opened from wherever it is named: a board's page,
  a project's page, a pipeline, a run, or its address
  (`/blueprint/std/board`, and `/shop/blueprints/<name>` for a project's
  own).

*Try it.* Unfold Shop and press **Behaviours**.

```sh
mw explain std/fleet
```

## A blueprint's page

Pressing a blueprint anywhere opens its page as a tab. Its head says, left
to right:

- its name, and whether its text **checks** (a green word), has problems
  (**1 problem**, **3 problems**, in red: Text shows each with its line), or
  is still **checking**;
- for something running, how it stands; for a text you have changed and not
  saved, **unsaved**;
- for one that ships, a line saying so (*ships with the product; applies to
  Shop*); for a project's own, where its file is, with **Save**;
- then the buttons: **Stop**, **Fork**, **Compare…** and **Apply** (or
  **Apply changes**), each only where it can do something.

Under the head, the **views** of the page: **Summary**, **Text**, **Node**
and **Runs**, and once it has been applied, **History**.

### Summary

The blueprint in plain words, made by the daemon from the text: what it is
and what you may tell it; what it makes (a table, with its fields folded
under it; a channel; an agent); what it does when it is applied; what it
hears and then does; what it may do; and what it does as it ends, fails or
takes a new text. Once it has run, what its runs have cost is said under
it.

- A line about a step or a handler is pressed to show where it is written
  (**See where this is written**).
- A blueprint that ships ends with **How to change what it does**, each way
  in the order to reach for it: tell it something else (applies it again
  with other params; nothing is copied), change the rows of a table it
  makes, and fork it. Each line that leads somewhere is pressed to go
  there.
- A fork starts with what it was forked from, where it differs, whether the
  default has moved since, and **Going back to the default** (below).
- A text that does not check has no Summary: **See them in the text** shows
  its problems.

A blueprint that ships opens on its Summary. A project's own opens on its
Text for whoever may change it, and on its Summary for anybody else.

*Try it.* Open `std/board` from the factory's list. Its Summary says it
makes a table called `board` with the fields of a card, and lists the
columns it is told (`backlog`, `ready`, `doing`, `review`, `done`) under
what you may tell it.

```sh
mw explain std/board
mw explain std/board --json
```

### Text

The text itself, in the editor: coloured, with what can be written next
offered as you type, and a word explained where the pointer rests on it
(with an example of it). A blueprint that ships is only read here.

- **Save** (or Ctrl and S) writes a project's own blueprint. It is laid out
  first, the one way every blueprint is laid out: the same indentation and
  spacing, with nothing it means changed. Shift, Alt and F lays it out
  without saving.
- Ctrl and F finds in the text, and a line under the editor for each
  problem takes you to it.
- A file you save that has the name of one that ships is said, as it is
  saved, to be in use, or why not.

```sh
mw check blueprints/greet.bp
mw fmt --check blueprints
mw fmt blueprints
```

### Node

The graph of the text: each step a tile, saying what it says it is for
with its key under it, joined to what it waits on; each handler with the
event it hears. **Zoom in**, **Zoom out** and **Fit** are under it. A tile
pressed opens what is known of that step in the drawer at the right.

### Runs

Every run of it, the newest first, each with how it went, when and how
long. A run pressed shows its steps beside the list: what each gave, why
one failed, and its log under it. The run's id is a link to its own page
(below).

```sh
mw runs --instance in_1m7gm1c0h511x8qr
mw run run_1m7gm1c4e2bd9x7f
mw logs run_1m7gm1c4e2bd9x7f
```

### History

On the page of something running: each time it was applied, newest first,
said as which time it was (with the blueprint's own version where its text
says one), what it was applied with, in words and folded until you open it,
and the text it ran then. **Apply it like this again** applies that text
with those params again; it is offered only for what somebody applied
themselves, since what a blueprint started is its own to start.

## Compare…

*Splits real work between ways in this factory, and counts what each comes
to.* This changes what runs. The drawer
asks what the comparison is **Called**, what **A thing is** (a card, an
item), what is **Counted of each thing**, and each way: a name, its share,
and what it starts in place of the blueprint (another blueprint, a version
of this one, or **Start it as it is written instead**). **Another way** adds
one. **Start comparing** starts it; **Not now** leaves the drawer with
nothing started.

From then, wherever the project starts this blueprint, it is started one of
the ways, and what comes of each is counted. The comparison is shown on
**Measurements**, under Factory: each way in a column with what came of its
things, how many were accepted and what each cost. There **Give it a rule…**
has the shares follow what is counted, and **End it** ends it, saying which
way goes on from then (or none).

Who may: whoever may apply. The button is closed until the text checks.

```sh
mw compare start trial --project shop --of std/lane-round --per item --way one --way two
mw compare show trial
mw compare end trial --goes one
```

## Apply

**Apply** starts the blueprint, or updates what is already running under its
name to this text; on a page of something running it says **Apply
changes**. It is closed until the text has been checked, since what it takes
is not known before then. A project's own is saved first.

Where the blueprint takes params, or the project has environments, or it was
opened from the factory's list and is no project's yet, the drawer asks
first: the **Project**, the **Environment** it runs under (a project with
environments always asks), and each param, as a field with what it means
under it. **Apply** in the drawer applies; **Not now** leaves it. What you
wrote is kept if you go to another tab and back.

When what ships with this program has moved on from what is running, the
page says so under its head, with what moved by version first, and two
buttons: **Take what ships now** moves what is running to it (refused,
saying why, where your text does not fit it), and **Leave it** goes on with
what it has.

Who may: whoever may apply (`blueprints:run`). It runs as you, with what you
hold.

*Try it.* On Shop's page press **Make one with a blueprint**, which opens `std/board`, and press Apply. The
drawer asks for the columns; leave them as they are and press Apply.

```sh
mw apply std/board --project shop
mw apply std/board --project shop --param 'columns=["todo","doing","done"]'
mw apply std/board --project shop --take
```

## Fork, and going back

A blueprint that ships is the same for every project. To change what it does
for one project only, fork it: its text is copied into the project, and
from then that copy is what runs there under the name. The default stays as
it is, and the fork remembers what it was forked from.

- **Fork** in the head of one that ships, for whoever may write a project's
  files, while the project has no fork of it. On a page of a project the
  fork is made for that project and opened in the editor at once; from the
  factory's list a dialog asks **For which project**, then **Fork it** (or
  **Cancel**). It is not offered where the project keeps no blueprints of
  its own.
- The default's Summary then says that the project runs its own fork, and
  that line opens it.
- The fork's Summary says where it differs from what it was forked from, and
  whether the default has moved since, by version first. Nothing is ever
  merged into a fork: its text is the project's to change.
- **Going back to the default**, the last part of a fork's Summary, opens a
  question, **Go back to the default?**, that says what goes, what runs then
  and what is lost. **Go back to the default** (or **Remove the fork**, where
  the fork says what ships does not) takes the fork away; **Keep the fork**
  leaves it.

Before you fork, look at the ways above it under How to change what it does:
telling it something else, or changing a row of a table it makes, is often
enough.

```sh
mw own std/board --project shop
mw own std/board --project shop --say
mw own std/board --project shop --back
mw explain std/board --project shop
```

## Stop

**Stop**, in the head of a page of something running, stops it and what it
started. Its tables and records stay. It is not undone: apply it again to
start it again.

Who may: whoever may apply.

```sh
mw instances
mw stop in_1m7gm1c0h511x8qr
```

## Something running, and behind

Everything running is listed under **Activity** (under Factory). A line
pressed opens its page: the same page as a blueprint's, of the text it runs,
with its key, how many things it started and the environment it runs under
in its head, and **Details**, which opens the whole of what it says of
itself in the drawer.

Something marked **behind**, on its line under Activity and in the head of
its page, runs an older text than the one there now for its blueprint
(somebody changed the file, or a new version of the program shipped
another). The mark in its head, pressed, says in the drawer which text it
runs, which it is behind, what moved between them by version first, and
what leaving it comes to, with the one button that brings it up to date,
saying what that does:

- **Apply it again (its steps run again)**;
- **Apply it again (it is carried over: its steps do not run again)**, where
  the new text says how something running takes it;
- **Apply it again (it takes the text where it is: nothing runs again)**,
  where only what it does later changed.

```sh
mw instances
mw apply --instance in_1m7gm1c0h511x8qr
```

## A blueprint of your own

A project's own blueprints are kept by the factory, not in the project's
repository, unless the project says otherwise.

- A new one is a file where the factory keeps them for the project
  (`@blueprints/<name>.bp`), written by an agent or from a terminal
  (`mw file write shop @blueprints/greet.bp < greet.bp`), and opened by its
  address (`/shop/blueprints/greet`).
- Write it in Text and **Save**. Its page then has everything a blueprint
  that ships has, but Fork.

*Try it.* Write one called `greet` for Shop:

```yaml
blueprint: greet
description: Say hello in a channel of its own.
permissions: [channels:write]

params:
  who: { type: string, default: everybody, description: "Whom to say hello to." }

steps:
  room:
    description: Make sure the channel is there.
    do: channel.ensure
    with: { name: greetings }

  hello:
    description: Say hello to whoever was named.
    needs: [room]
    do: channel.post
    with: { channel: greetings, body: "hello, ${params.who}" }
```

Open it, read its Summary, and Apply it: `#greetings` is in the side
panel's Channels, with the message in it.

```sh
mw example list
mw example add research --project shop
```

### Where a project keeps them

The gear at the right of a project's page (and the head of its own page)
says where its own blueprints are, and, for whoever manages the factory,
offers:

- **Kept by the factory**, the usual: in the factory's data folder, never in
  the project's repository.
- **Also a repo folder…**: blueprints kept with the project's code as well,
  in a folder of its repository you name, then **Read it**. Those are read
  first, and one name in both is refused.
- **None of its own**: no blueprints of its own and no fork.
- **Move them in**, where a folder is said: each blueprint there is copied
  into the factory's place, and the repository's files are left for you to
  take away.

Changing it runs nothing again: what is running goes on as it was applied.

```sh
mw project blueprints shop
mw project blueprints shop --usual
mw project blueprints shop tools/blueprints
mw project blueprints shop --move-in
```

## What the language offers

Pointing at a word in a blueprint's text says what it is, with an example.
From a terminal, every action and event there is:

```sh
mw actions
mw actions channel.post
mw schema
```

## Pipelines

A pipeline is a project's own blueprint kept under `pipelines/`. Its
**Pipelines** page (a line under the project once it has one, and a line of
the project page's gear before then) lists each with what it says it is
for, a mark for each of its latest runs (each opening that run's page), and
**Run**. Under them, folded, is **Everything else that runs here**.

- **New pipeline…** asks a **Name** and makes it with **Make the
  pipeline**: one stage to begin from, opened to be written in.
- **Run** runs it as you, its steps run again whatever changed. Where it
  is handed something, or the project has environments, the drawer asks
  first. Where the project keeps triggers, they are asked, and the run they
  begin opens as a tab; one they refuse says why on the page and in your
  inbox.

Who may: Run is for whoever may apply.

```sh
mw apply pipelines/check --project shop --force
mw runs
```

## A run's page

Every run of every blueprint has a page of its own, opened from its id
anywhere one is named, from Runs, and from Activity. It says what ran, under
which environment and with which branch, what set it off, how it stands and
how long it took, and its stages: each step at the top of the run, a task
with the steps inside it, something it called unfolded into its own run.

- **Stages** and **Graph** are its two views. A run opens on the one the
  last run was looked at in.
- On **Graph**, each step's tile says how it went, by a mark, and how long it
  took or has gone on so far. Clicking a step opens what it wrote beside the
  graph. In a long run, each straight chain of steps is one tile that says
  how many steps it holds; click it to open it in place, and click
  **− 5 steps** (its count) on the band round them to close it again. One
  holding a step that failed opens by itself.
- A notification that lists runs (a deployment's, for one) shows the latest
  of them as its graph above the list.
- **Copy link** copies an address that opens the run for whoever is signed
  in here.
- A step's output is drawn from its end; **Show 500 lines earlier** (and the
  like) reads what came before.
- A run that waits for somebody to let it go on has **Approve** and
  **Decline** under its head, for whoever may decide it.

```sh
mw run run_1m7gm1c4e2bd9x7f
mw logs run_1m7gm1c4e2bd9x7f build
```

## How what is running comes by a changed blueprint

In **Settings**, for whoever manages the factory, **Blueprints that are
running** says how something running comes by a blueprint that changed:
**Blueprints are** *As usual here*, *Held until somebody takes them*, or
*Followed as they change*, and **One that is taken lands** in place or
again. Following asks first what it gives up, with **Have them followed**
and **Not now**.

```sh
mw texts
mw texts held
```

## Where to read more

- [blueprints.md](blueprints.md): the language, every action and event.
- [first-run.md](first-run.md): a board and a fleet set up step by step.
- [environments.md](environments.md): what runs under `dev` and `prod`.
- `mw help own`, `mw help compare`, `mw help explain`, `mw help behaviour`.
