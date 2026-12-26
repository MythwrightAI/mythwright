<!-- public -->

# The first run

The first hour with a new installation, in the client, with what each
thing is as it appears. The [README](../README.md) has the shortest path
to a first card, and [the first ten minutes](first-ten-minutes.md) has
this one as commands. The client goes through the same HTTP API as the command line,
and agents use that command line too (`mw help`).

Start with the daemon running: the window (`mythwright`) starts it, or
run `mw up` and then `mw open` for the client in a browser.

## 1. Signed in, with nothing to register

Nobody registers. The daemon's first start made you the factory's owner,
signed in the terminal that started it, and called you **Unnamed** until
you give a name. Nothing about the machine or its user is used as a name.

You have no email and no password yet. The window opens signed in, and
so does `mw open`: it asks the daemon for a one-time link, valid for a
minute, and opens it. The bare address tells you to run `mw open`, with a
password sign-in under it.

To sign in from another device, give your account an email, a password
and a name on your **Profile** (**You** on the rail). Or run `mw register`
with all three from any terminal on this machine, which also signs that
terminal in. Anybody else is invited, and registers with the invitation.

### Workspaces and tabs

The factory also has its first workspace, called **Unnamed workspace**
until you give your name, then after you (Ada's workspace). The foot of the
side panel shows it, and every project you add goes into one.

In the desktop app each workspace keeps its own open tabs, in a row at the
top. In a browser there is no row of tabs: one thing shows at a time, and
the browser's tabs and Back move between things. Ctrl or the middle button
opens something in a new browser tab.

### The rail and the inbox

The rail at the far left ends with Mythwright's mark, under System's gear.
The mark opens the page about the program. The **Inbox** is where you are
told anything: what waits on you, and news such as a message that names
you or a new version running.

Each line is read and put away like any other, and a grey dot says
something waits. Which news reaches it is **What you are told**, in System,
which the gear at the inbox's head shows.

### The Mythwright workspace

Beside yours is the **Mythwright workspace**, the factory's own, chosen at
the same foot. Its first project holds the parts the factory runs as files
you can change, yourself or with an agent. They are the JavaScript
blueprints, the words agents are told, the packages' manifests, the
themes, and the settings of the Rust blueprints.

A file changed there is what the factory runs from then on, with no
restart. An upgrade never replaces a file you changed without your word
([upgrading.md](upgrading.md), *The parts of the factory's own workspace*;
`mw help part`). Its second project is yours: a library and a board for
notes on how you shaped the factory.

## 2. A channel, and an agent in it

Create a channel (**+** beside *Channels*). From the list of who is in it,
at its head, choose **Add a person, agent or bot**. Add an agent starting
from the template **Helper** (*Start from*).

An agent started from **None** holds nothing. It answers what it is asked,
but asks nothing of the factory, so it could not set a project up for you.
Helper gives it what that takes. `mw help templates` says what each
template gives, and how to make your own.

Out of the box it runs on a small built-in assistant that needs no model
and no network. It answers in channels and sets things up when asked. That
is enough for everything below but the work on a card (step 7): given a
card, it says it cannot do that work, and what would.

### A real agent

A real agent comes as an extension package. **Extensions**, on the rail,
has an Install button for each package that came with the program (Claude
Code, Codex, Kimi, Cursor's command line and Grok Build among them).
`mw package add claude` does the same.

The agent is then a choice when an agent is added, with its models listed
as that tool lists them ([extensions.md](extensions.md);
[own-agent.md](own-agent.md) for a program with no package here). The tool
must be installed on the machine and signed in.

Use `mw package models NAME` to see the choices, then
`mw agent add helper --adapter NAME --model ID --permission edit`.
Without a model the factory saves the named default or asks you to choose.
Check both settings with `mw agent list`.

It signs in to its provider as you, unless the factory is given sign-ins
of its own to share among its agents (`mw help signin`). An agent's program
runs as you on your machine: [protected.md](protected.md) says what that means.

## 3. A project

Ask the agent: *set up a new project called Shop*. The project appears
under **Resources**, on the rail, with nothing under it yet.

No folder was given, so the factory keeps its files in a folder of its own
and lists no **Repo**; its files are on the project's own page (**Its
repo**). A project added with a folder (the dialog's **Folder**, or `mw
project create <name> --path <folder>`) uses that folder, and lists its **Repo**.

### Added by hand

Added by hand (the **+** beside *Projects* in Resources, or `mw project
create <name>`), a project starts with a board, a fleet and a library of
its documents. The dialog adds it to the workspace the side panel shows,
and asks its name (and, for the owner, a folder).

Under *It starts with* is a switch for each thing a project can start
with, its settings folded under it. A board, a fleet and docs are on.
Pipelines, environments, flags, a design library and insights are off
until you turn them on.

The command line leaves one out with `--without board`, `fleet` or `docs`,
and adds one with `--with`. A fleet works a board, so turning the board
off turns the fleet off too. Features come later (step 10). With the board
and the fleet left on, the next two sections are already done: read them
for what was made and how to change it.

### Who may add what

- **An agent adds a project alone**, because an agent may not start a
  blueprint unless its settings allow it. What an agent may do is shown
  under its name in the tools panel beside a channel, an area a line, and
  changed there (`mw help agent`).
- **A project made over an existing folder** (`mw project create <name>
  --path <folder>`, which only the owner may do) is not trusted until its
  owner says so: **Trust this project…** in its page's gear, or `mw
  project trust <name>`.

## 4. Its board

How work goes is said in settings and blueprints ([blueprints.md](blueprints.md)).
A project added by hand has its board already; one the agent added has
none until it is given one. The Setup Guide's **Give it a board** gives it
the board that ships (`std/board`), with the usual columns:

```sh
mw apply std/board --project shop
```

**Board** appears under the project, empty. Something runs in the project
now, so it has a **Blueprints** line: what runs there, each with its
version, its settings and its runs.

Pressing `std/board` there opens it at the side: what it says of itself,
its process and its runs. **Settings…** on its process shows what it was
started with (the columns, where the cards are kept), and starts it again
with what you change.

## 5. Its fleet

Ask the agent: *set up the fleet for Shop*. It gives the project the fleet
that ships (`std/fleet`), told to report in the project's channel, as `mw
fleet init shop` does. It then says what it set up.

It may do so only where its slot holds what starting a fleet takes:
starting things, bringing agents up, running commands. An agent is given
that only when somebody says so. Where it is not, it says what it lacks,
and `mw fleet init shop` does it as you.

Nothing is written into the project's folder: the fleet is a blueprint,
and the project's Blueprints page lists it once it runs.

### Team and Stages

A fleet gives work to agents. Who is in it and what they do with a card
are two tables of the project, **Team** and **Stages**, beside its board.
The gear at the end of the board's head opens its Settings, which lists
them under **Tables**. Each column's head shows the stage for that column.

Both tables are settings: `mw settings export shop` writes them as files
of the project's folder, and either changes the other ([settings.md](settings.md)).

At first there is an architect to talk to in the project's channel, and
one worker. A card that reaches *ready* gets a lane of its own, and once
worked it waits in *review* for you.

- **A reviewer**: open **Team** and give the reviewers' row a count of 1.
  An agent comes up and reviews the work.
- **A council**: give it 3, and it passes what two approve.
- **Changed in place**: the fleet follows at once, whether work is under
  way or not.
- **Add an agent** adds a row, run by another program or on another model.
- **Stages** is the path a card takes: a column, the role that has its
  cards, and where a card goes when passed or sent back.

Everything the two tables say, and a third for anything more done with a
card in a column, is in [fleet.md](fleet.md).

## 6. In a channel

The paperclip attaches pictures and documents to what you say, or drop or
paste them. An agent you ask is told where they are. An `.html` file is
drawn in the channel as a page, which is how an agent shows a chart or a
diagram ([views.md](views.md)). Ctrl, Shift and `/` list the shortcuts.

What you send is drawn at once, faint and saying *Sending…*, until the
factory has kept it; Send waits meanwhile. One the factory refuses is
taken back out, its words back in the box with the reason under it. A
reply in a thread, and what you say on a card or a row, work the same way.

## 7. A card, taken by an agent

Add a card to the project's **Board**, say in its details what is to be
done, and drag it to *ready*. A card with no details is not let in there.
The fleet opens a lane for it and hands it to a worker.

### Who does it

A fleet's agents run on what could run an agent when they were first
brought up. With an agent package installed and its program there (step
2), that is the package.

Agents brought up before, as by the steps above, are on the built-in
assistant, and stay on it when a package comes later. The card is taken
and stays in *doing*, and the channel says the assistant cannot do this
work.

Then say what a row of **Team** runs on, its `adapter` (`mw record set
shop-agents-2 adapter=claude` for the workers, as `mw record list shop
agents` lists them). Move the card to *ready* again.

### Where the work is done

In a project that is a git repository with a commit, the lane works on a
branch of its own, `lane/<card>`, in a worktree of its own. What the agent
changed is kept as a commit there, written by the agent and committed by
whoever git is set up as.

A project whose folder the factory made has a commit from the start: the
files it began with. Where git does not know who you are (`git config
--global user.name` and `user.email`), nothing is committed and `mw project
create` says so. The work is then done in the project's folder until you
commit those files.

Started with `push` (`mw apply std/fleet --project <project> --param
project=<project> --param channel=<project> --param push=true`), it also
sends that branch to the repository's remote, and says whether it went. It
is sent as you, with whatever git here uses, or with `--param key=<secret>`,
a key the factory keeps such as a bot's token (`mw help secret`).

### Review, questions and done

- **Review.** The card is then in *review*. If it is not right, open it,
  say what is wrong and press **Send back** (or `mw board move <card> doing
  --note "..."`). It goes where the fleet's `stages` says a card that did
  not pass goes, `doing` unless you change it.
- **Sent back**, it is taken up again by the same agent, in the same
  conversation and on the same branch, told what you said, as often as you
  send it back.
- **Questions.** An agent that cannot tell what is wanted asks instead of
  guessing. The card stays in *doing* with the question at its top, and
  goes round again when you answer there (or `mw record comment <card>
  <words...>`).
- **Done.** Moved from *review* to *done*, the card's branch is merged
  into the project's own, as an approved one is, and its history says you
  passed it. You merge nothing yourself.
- **A branch that no longer merges** goes back to its agent, with the
  project's branch merged into it and the conflicting files named. It
  waits in *review* again once put right.
- **Afterwards** the lane's worktree is removed, and its branch once the
  work is on the remote or in the project's own branch.
- **Pull requests.** To open one for each branch sent, install the package
  for the service that hosts the repository and start its blueprint once
  (`mw package add github`, then `mw apply github/pull-requests --project
  <project>`; [extensions.md](extensions.md)).

### The board's columns

**Columns** on the board adds, removes or reorders its columns (`mw board
columns shop backlog ready doing review done`). The columns are a setting:
`mw settings export shop board` writes them, with the stages and steps,
into `mythwright/boards/shop.toml`. A change to that file is applied with
`mw settings apply shop board` ([settings.md](settings.md)).

## 8. What is running

**Activity**, under **Factory**, lists every process (a blueprint that was
started) and every run. A process opens on what the blueprint says of
itself (what it takes, is begun for, may do and ends with), and on what
its runs decided, a step a decision.

Like **Measurements** beside it, and the **Agents** tab of **Members**, it
shows the workspace the side panel shows. The choice in its head narrows it
to one project, or widens it to **All workspaces**, which adds what was
started for no project and the factory's own log.

A project's **Blueprints** page lists what runs in that project alone.
`mw processes` says the same.

## 9. An experiment: two ways of asking

An agent is told words, and whether other words would do better is
something to try, not to argue about. The program comes with an example
that is not code work, `research` (`mw example list`): two blueprints
written as JavaScript.

- `research` puts some questions to an agent of a project, one after
  another.
- `research-answer` asks one question, and keeps the answer as a document
  of the project's library.
- How the agent is asked is a setting of `research-answer`, `words`.
  `brief` asks for five lines from what it already knows. `careful` asks it
  first to say what it would need to check, and to mark what it is unsure of.

The first command below loads the two into the factory, as `mw blueprint
load` loads one of yours. `mw blueprint show research-answer` says what it
takes; in the repository they are `examples/research`, and they are short.

You need a project called Shop with its fleet and its library (step 3). One
the agent added has no library until given one (`mw apply std/docs
--project shop`). Run these from wherever the program is, an unpacked
package included:

```sh
# 1. The example's blueprints are loaded into the factory. Nothing is
#    copied by hand.
mw example add research

# 2. From now each question goes one of two ways, which differ in nothing
#    but the words: `brief` as the setting is, and `careful` told
#    `words=careful`. What comes of each question is counted.
mw compare start prompts --project shop --of research-answer --per question \
    --count question=research.answered:question:came \
    --way brief \
    --way careful --with careful.words=careful

# 3. Ask. Each answer is said in the project's channel by the agent that
#    gave it, and is a document of the project's library.
mw apply research --project shop --param project=shop --param channel=shop \
    --param 'questions=["What should a small shop measure first?","When is a queue too long?","Which shelf sells most?","How many tills does a shop need?"]'

# 4. Side by side.
mw compare show prompts
mw read shop                     # the answers, and where each was kept
mw record list shop docs         # the documents

# 5. Yours to say. From now on every question is asked the careful way...
mw compare end prompts --goes careful
#    ...or as the setting says again.
mw compare end prompts
```

`show` has a column for each way: how many questions it was given, what
came of them, and what its agent chose. With four questions that part is
laid out like this (the times are an example; yours are what your agent took):

```text
                            brief               careful
things given                2                   2

came of them                how many  after     how many  after
question answered           2         12.0s     -
question unsure             -                   2         31.4s

chosen                      how many  average   how many  average
agent.turn answered         2         11.2s     -
agent.turn unsure           -                   2         30.6s
```

Above it is a line for each way with how many questions went that way.
Below it is what was measured under each: its runs and steps, and, where
the agent's program says it, what its turns cost and the tokens they read
and wrote.

Nothing in it says which way is better. Whether a longer, less sure answer
is worth its cost is what you were trying to find out. Reading the two
kinds of document side by side is the other half. The same screen is the
comparison's panel under **Measurements**.

What you see depends on what the project's agents run on:

- **On the built-in assistant**, which needs no model, everything runs and
  nothing is answered. `show` counts `question unanswered` under both, and
  the channel says for each that the assistant cannot do this work, and
  what would. That is the whole path with no answers in it, in a minute.
- **With an agent package installed** (step 2), the questions are
  answered, each in the words of its way, and the two columns are the
  experiment. Four questions take as long as four turns of that agent.

### Words of your own

To try words of your own, copy `examples/research/answer.js` (or take its
text from `mw blueprint show research-answer --json`) and change the words.
Load it (`mw blueprint load answer.js`, a version of its own).

Then start another comparison, under a new name, between the version
before and yours (`--way before=research-answer@<v1> --way
mine=research-answer@<v2>`, as `mw blueprint show research-answer` lists
them). What was measured under a name is kept, so a name is used once.

To ask something else, change the questions. Nothing is rebuilt or
restarted for either.

### Two ways of working a card

What works a card is a blueprint, `std/lane-round`, which a stage starts
for each card made ready. What it decided for each card is kept (`mw
processes`, then `mw process <id>`). Who works it is a row.

So two ways of working the board's own cards are set side by side the
same way, on cards you would have added anyway. A way may also name a
blueprint of your own that takes what the round takes ([blueprints.md](blueprints.md),
*Racing two ways on real work*).

Here the two ways differ in who is given a card: the row of workers the
project started with, or a second row told something more. That second row
is where another model would be said (its `model`), or another agent
package (its `adapter`).

```sh
# 1. A second row of those who work, under a role of its own. The fleet
#    brings its agent up at once: `mw agent list` shows shop-careful-1.
mw record add shop agents title=careful role=careful count=1 \
    told="Work the card, then read what you changed once more before you say that you are done."

# 2. From now each card that is made ready goes one of two ways and keeps
#    to it: to the workers there were, as the fleet is written, or to the
#    row just added. What becomes of each card is counted.
mw compare start workers --project shop --of std/lane-round --per item \
    --way usual \
    --way careful --with careful.role=careful

# 3. Cards, as you would add them anyway.
mw board add shop "Sweep the floor" --status ready --body "Before the shop opens."
mw board add shop "Count the till" --status ready --body "After the shop closes."

# 4. Side by side: how many cards each way was given, where each went and
#    how long after, and what its agents' turns came to.
mw compare show workers
mw board shop

# 5. Yours to say: from now on every card goes to the careful row.
mw compare end workers --goes careful
```

Each way has a column, as before: the cards it was given, and under *came
of them* each move a card made. A move is named by where from and where to
(`moved ready>doing`, then `moved doing>review` once worked, and whatever
you do after), with what a review came to and any question asked.

With an agent that can do the work, the two columns are the experiment.
A card is in *review* for you when its way has done with it.

On the built-in assistant there is this much to see. Each card is given its
way and taken (`moved ready>doing` is 1 under both), and each way's one
turn is counted as failed. Both cards stay in *doing*, while the channel
names, for each agent, the command that gives its row a program that can
work (step 7).

The comparison is real all the same. Give the rows their `adapter`, put
the cards back in *ready*, and they are worked under the ways they were given.

## 10. Cards that are part of another

Some cards are single pieces of work. Others belong together: a feature
that takes several cards, a bug found while building it.

- **Part of**: any card can be part of another, chosen in its form by the
  other card's title. A card others are part of says how far they have
  come ("1 of 2 done", by the board's last column).
- **Kind**: what a card is, one of the board's own, which the client calls
  its **card types**. A new board has Feature, Task, Bug and Issue, each
  with a line saying what it is for.
- **Managing kinds**: the board's **Settings** (on its gear) lists them,
  makes others (**New type**), and edits or deletes one from its **⋯**.

If you add a type called Epic, a new project's **Finish epics** row in
`segments` moves an epic from Backlog to Done when its last part finishes.
The bot leaves an epic alone if you moved it yourself or it has no parts.
Adding a part or sending one back leaves the epic in Done.

Clear `finish_parts` on that row to turn it off, or name another type to
finish that way. The board counts a part as done in its last column.

Here a card of kind Feature, three cards that are part of it, and the
last waiting on the other two:

```sh
mw board add shop "Open the shop" --field kind=Feature
mw board add shop "The till" --body "Takes cash and cards." --field part_of=shop-1
mw board add shop "The shelves" --body "Along the back wall." --field part_of=shop-1
mw board add shop "The opening day" --field part_of=shop-1 --field after=shop-2,shop-3
mw board parts shop-1                           # its parts, and how many are done
mw board kinds shop                             # the board's kinds
```

On the board's page the cards can be held to a kind or to what they are
part of. They can be gathered into a band for each card others are part
of (**Layout**, *Group by* Part of). The Order view lays them out by what
waits on what.

A card can also be planned into cards by an agent. Say on the card
`@shop-architect-1 plan this into cards`, and the agent may add cards that
are part of it and wait on one another, each said in its history as the
agent's. The built-in assistant plans nothing: that takes an agent package
(step 2).

## 11. Releases

A board's cards can be gathered into the releases they go out in, as
GitHub's projects and Linear keep them. A board starts with none, and
nothing on it changes until somebody makes one.

- **Releases** is a table beside the board (the board's Settings, under
  *Tables*). Each row has a name ("0.3.0"), a target date and where it
  stands (planned, in staging, released).
- **On a card**: once there is a release, every card's form has a
  **Release**, chosen by name. A card has at most one, its own whatever
  the card it is part of goes out in, and its face shows it.
- **A release's own page** lists its cards by column ("1 of 2 done"), and
  marks it released: the day it went out, and its git tag, if any.

```sh
mw record add shop releases title=0.3.0 target=2026-12-20
mw board set shop-2 release=0.3.0             # by the release's name, or its id
mw board set shop-3 release=0.3.0
mw board move shop-2 done
mw record list shop releases                  # the board's releases
mw record set shop-releases-1 state=released released=2026-12-19 tag=v0.3.0
```

On the board's page the cards can be held to a release (**Filter**), and
gathered into a band for each (**Group by** Release).

## Things to try next

**Search everything**: Ctrl-K, or Ctrl-Shift-F as an editor searches its
files (⌘ on a Mac), opens one search over the page. `mw search <words>
[--kind topic]` is the same from the command line. It finds:

- what is written in files, and the library's documents, opened at the
  heading nearest what matched;
- every table's rows, pages and their replies, messages and cards;
- projects, channels, people, agents and runs by what they are called.

Each result says what it is and where, and only what you may read is
found. The pills under the box narrow it to one kind; the arrows and Enter
open one.

```sh
# A page with a discussion beside the channels: one question, asked once,
# answered in replies and marked answered, found again by its title (pages.md).
mw page make "Which database for the shop" --project shop --status open

# A project's folder of documents as a library: listed under Docs, spoken
# on, and served as pages to whoever is signed in (library.md).
mw apply std/docs --project shop

# Say in a channel what happens on a board, as a bot called `watch`.
mw apply std/watch --project shop --param collection=board --param channel=general

# Several projects that are one piece of work, under one name: a workspace.
# It is where they are listed, and a channel may be the workspace's own;
# nothing of who may read anything (`mw help workspace`). The factory has
# one from its first start, called after you, where a project is
# unless you say another: a project is always in exactly one, and a
# channel is a project's or a workspace's own.
mw workspace create "Shop front"
mw workspace put shop-front shop
mw channel create plans --workspace shop-front

# A service hosted behind a stable address, then a canary rollout of a new
# version: 10%, 50%, 100% of traffic, watched at each stage, rolled back if
# it misbehaves. Watch it in the client's Activity, with All workspaces
# chosen in its head: it is started for no project, so it is no
# workspace's. (From a checkout: the example program and its blueprint are
# there, `examples/kv-cache/`.) A
# version is judged by what it was sent: rolled out with nothing
# connecting, it is promoted and the slot says nothing was learnt of it
# (`slot.unwatched`).
cargo build -p kv-cache
mw blueprint load examples/kv-cache/kv-cache.js
mw apply kv-cache --key kv-cache --param build=false --param binary=$PWD/target/debug/kv-cache
mw apply kv-cache --key kv-cache --param build=false --param binary=$PWD/target/debug/kv-cache --param version=v2
mw apply kv-cache --key kv-cache --param build=false --param binary=$PWD/target/debug/kv-cache --param version=v3 --param fault=refuse   # rolls back

# What was measured while that happened: every decision, and every connection
# the router carried once something has connected to the cache.
mw metrics step --by blueprint,step
mw metrics router.connection --by backend

# A database of the project's own, made and hosted by a blueprint, and a
# board whose cards are kept in it instead of in the installation
# (stores.md).
mw apply std/store --project shop      # its outputs say the url it answers at
mw apply std/board --project shop --param store=service --param database=<that url>

# A second factory beside the first, as development beside production. Each
# has a profile (a name), and they share nothing: its own data, accounts
# and address. The page of a named factory says which it is at all times
# (profiles.md).
mw up --profile dev1             # data in ~/.local/share/mythwright-dev1, a port of its own
mw --profile dev1 open           # signing in is to one factory: its first start made its owner
mw profiles                      # the factories here that have a profile
# What differs between them is said once, of each, by its owner, for what
# runs there to read (profiles.md). Not for secrets.
mw --profile dev1 apply std/profile --param 'vars={"api":"http://127.0.0.1:8080","replicas":1}'
# A new factory that starts with what another holds: nothing signed in,
# nothing running, and no way back into the one it was copied from.
mw apply std/snapshot --param to=/somewhere/copy    # asked of the factory to copy, by its owner
mw up --profile dev2 --from /somewhere/copy

# A second device, wherever it can reach this one. It is a factory of its
# own first: the package unpacked there and its daemon started, which makes
# its owner and signs that terminal in (`mw up`), since joining is asked by
# whoever is signed in there. The hub is reached at the address it listens on,
# which is this machine alone unless it was started saying another (`mw up
# --listen <address>:7700`, an address the other device can see). On the hub:
mw device invite builder-1       # prints an invitation, and the command to run on the other machine
# From then on a decision marked `device: builder-1` runs there (`mw help
# device`). What crosses between the two is sealed; `mw device list` on each shows the other's key.

# Kill the daemon outright; `mw up` restarts it and it finds its services
# where it left them.
```
