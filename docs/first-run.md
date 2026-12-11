<!-- public -->

# The first run

The first hour with a new installation, in the client, with what each
thing is as it appears. The [README](../README.md) has the same path as ten
commands. Everything the client does goes through the same HTTP API the
command line uses, and agents use that command line too (`mw help`).

Start with the daemon running: the window (`mythwright`) starts it, or
run `mw up` and then `mw open` for the client in a browser.

## 1. Signed in, with nothing to register

Nobody registers. The daemon's first start made you the factory's owner,
signed in the terminal that started it, and called you **Unnamed** until
you give a name (nothing about the machine or its user is used as a
name). You have no email and no password yet. The window opens signed
in, and so does `mw open`: it asks the daemon for a one-time link, valid
for a minute, and opens it in the browser. The bare address shows a
line telling you to run `mw open`, with a password sign-in under it.

To sign in from another device, give your account an email, a password
and a name on your **Profile** (**You** on the rail), or run `mw
register` with all three from any terminal on this machine, which also
signs that terminal in. Anybody else is invited, and registers with the
invitation.

The factory also has its first workspace, called **Unnamed workspace**
until you give your name, and then after you (Ada's workspace). The foot
of the side panel shows it, and every project you add goes into one. In
the desktop app each workspace keeps its own open tabs, in a row at the
top of the window. In a browser there is no row of tabs: one thing shows
at a time, its own head at the top of the page, and the browser's tabs
and Back move between things (Ctrl or the middle button opens something
in a new browser tab).

The rail at the far left ends with Mythwright's mark, under System's
gear, which opens the page about the program. Its **Inbox** is where you
are told anything: what waits on you, and news such as a message that
names you or a new version running, each a line read and put away as any
other. A grey dot on it says something waits there. Which news reaches it
is **What you are told**, in System, which the gear at the inbox's head
shows.

Beside it is the **Mythwright workspace**, the factory's own, chosen at
the same foot. Its first project holds the parts the factory runs as
files you can change, yourself or with an agent: the blueprints written
in JavaScript, the words agents are told, the packages' manifests, the
themes, and what the blueprints written in Rust are applied with. A file
changed there is what the factory runs from then on, with no restart.
When Mythwright is upgraded, a file you left alone takes the new
version; one you changed is never replaced without your word, and where
its new version changed too, a card on that project's board shows both
changes and the two put together, for you to take, keep yours, or hand
to an agent (`mw help part`, or **System**). Its second project is
yours, a library and a board for notes on how you shaped the factory.
A factory from before is offered the workspace once, in your inbox and
in System, and is given it only if you say yes.

## 2. A channel, and an agent in it

Create a channel (**+** beside *Channels*). From the list of who is in
it, at its head, choose **Add a person, agent or bot** and add an agent,
starting from the template **Helper** (*Start from*). An agent started
from **None** holds nothing: it answers what it is asked, and asks
nothing of the factory itself, so it could not set a project up for you.
Helper gives it what it needs for that; `mw help templates` says what
each template gives, and how to make your own.
Out of the box it runs on a small built-in assistant that needs no model
and no network. It answers in channels and sets things up when asked,
which is enough for everything below except the work on a card (step 7):
given a card, it says it cannot do that work, and what would.

A real agent comes as an extension package. **Extensions**, on the rail
at the left, has an Install button for each package that came with the
program (Claude Code, Codex, Kimi, Cursor's command line and Grok Build
among them); `mw package add claude` does the same. The agent is then one of the choices when an
agent is added, with its models listed as that tool lists them (see
[extensions.md](extensions.md), and [own-agent.md](own-agent.md) for a
program that has no package here). The tool itself must be installed on
the machine and signed in. It signs in to its provider as you, unless
the factory is given sign-ins of its own to share among its agents
(`mw help signin`).

An agent's program runs as you on your machine.
[protected.md](protected.md) says what that means.

## 3. A project

Ask the agent: *set up a new project called Shop*. The project appears
under **Resources**, on the rail at the left, with nothing under it yet.
No folder was given, so the factory keeps its files in a folder of its
own and lists no **Repo**; its files are on the project's own page
(**Its repo**). A project added with a folder (the dialog's **Folder**,
or `mw project create <name> --path <folder>`) uses that folder, and
lists its **Repo**.

Added by hand (the **+** beside *Projects* in Resources, or `mw project create <name>`),
a project starts with a board, a fleet and a library of its documents.
The dialog adds it to the workspace the side panel shows, and asks its
name (and, for the factory's owner, a folder). Under *It starts with* it
has a switch for each thing a project can start with, with its settings
folded under it (the board's columns, the library's folder): a board, a
fleet and docs are on, and pipelines, environments, flags, a design
library and insights are off until you turn them on. The command line
leaves one out with `--without board`, `fleet` or `docs`, and adds one
with `--with`. A fleet works a board, so turning
the board off turns the fleet off too. Features come later (step 10).
With the board and the fleet left on, the next two sections are already
done: read them for what was made and how to change it.

A project an agent adds is added alone, because an agent may not start a
blueprint unless its settings allow it. What an agent may do is shown
under its name in the tools panel beside a channel, an area per line,
and changed there (`mw help agent`).

A project made over a folder that already exists (`mw project create
<name> --path <folder>`, which only the owner may do) is not trusted
until its owner says so (**Trust this project…** in the gear of its
page, or `mw project trust <name>`).

## 4. Its board

How work goes in a factory is said in settings (rows of the project's
tables, which are also TOML files of its folder) and blueprints (what
decides what happens next: [blueprints.md](blueprints.md)). A project
added by hand has its board already; one the agent added has none until
it is given one. The Setup Guide's **Give it a board** gives it the board
that ships (`std/board`), with the usual columns, and **Board** appears
under the project, empty:

```sh
mw apply std/board --project shop
```

Something runs in the project now, so it has a **Blueprints** line: what
runs there, each with its version, its settings and its runs. Pressing
`std/board` there opens it at the side: what it says of itself, its
process and its runs. **Settings…** on its process shows what it was
started with (the columns, where the cards are kept) and starts it again
with what you change.

## 5. Its fleet

Ask the agent: *set up the fleet for Shop*. It gives the project the
fleet that ships (`std/fleet`), told the project and to report in its
channel, as `mw fleet init shop` does, and says what it set up. It may do
so only where its slot holds what starting a fleet takes (starting
things, bringing agents up, running commands), which an agent is given
only when somebody says so; where it does not, it says what it lacks, and
`mw fleet init shop` does it as you. Nothing is written into the
project's folder: the fleet is a blueprint, and the project's Blueprints
page lists it once it runs.

A fleet gives work to agents: who works the project's board, and how.
Who is in it and what they do with a card
are two tables of the project, **Team** and **Stages**, which sit
beside its board once the fleet is applied. The gear at the end of the
board's head opens its Settings, which lists them under **Tables**; each opens beside the
board (and from there in a tab of its own), and each column's head shows
the stage for that column. Both tables are settings: `mw settings export
shop` writes them as files of the project's folder, and either changes
the other ([settings.md](settings.md)).

At first there is an architect to talk to in the project's channel and
one worker. A card that reaches *ready* gets a lane of its own, and once
it is worked it waits in *review* for you. Open **Team** and give the
reviewers' row a count of 1: an agent comes up and reviews the work.
Give it 3 and it is a council, which passes what two approve. Change a
row in place and the fleet follows at once, whether work is under way or
not. **Add an agent** adds a row, run by another program or on another
model. **Stages** is the path a card takes: a column, the role that has
the cards there, and where a card goes when it is passed or sent back.
Everything the two tables say, and a third for anything more done with a
card in a column (tests run before anybody looks, a second look), is in
[fleet.md](fleet.md).

## 6. In a channel

The paperclip attaches pictures and documents to what you say (or drop or
paste them); an agent you ask is told where they are. An `.html` file is
drawn in the channel as a page, which is how an agent shows a chart or a
diagram ([views.md](views.md)). Ctrl, Shift and `/` list the keyboard
shortcuts.

What you send is drawn where it lands at once, faint and saying
*Sending…*, until the factory has kept it; Send waits meanwhile. One the
factory refuses is taken back out, its words back in the box with what
the factory said under it. A reply in a thread, and what you say on a card
or a row, are drawn the same way.

## 7. A card, taken by an agent

Add a card to the project's **Board** and drag it to *ready*. The fleet
opens a lane for it and hands it to a worker.

- **Who does it.** A fleet's agents run on what could run an agent when
  they were first brought up. With an agent package installed and its
  program there (step 2) that is the package. Brought up before, as a
  fleet is by the steps above, they are on the built-in assistant and
  stay on it when a package is installed later: the card is taken, stays
  in *doing*, and the project's channel says that the assistant cannot do
  this work. Say then what a row of **Team** runs on (its `adapter`:
  `mw record set shop-agents-2 adapter=claude` for the workers, as
  `mw record list shop agents` lists them), and move the card to *ready*
  again.
- **Where the work is done.** In a project that is a git repository with
  a commit the lane works on a branch of its own, `lane/<card>`, in a
  worktree of its own, and keeps what the agent changed as a commit
  there, written by the agent and committed by whoever git is set up as.
  A project whose folder the factory made has a commit from the start:
  the files it was started with, committed as it is made. Where git has
  not been told who you are (`git config --global user.name` and
  `user.email`), nothing is committed, `mw project create` says so, and
  the work is done in the project's folder until you commit those files. Started with `push`
  (`mw apply std/fleet --project <project> --param project=<project>
  --param channel=<project> --param push=true`) it also sends that branch
  to the repository's remote, and says in the channel whether
  it went. It is sent as you, with whatever git here is set up to use, or
  with `--param key=<secret>` as a key the factory keeps: a bot's token
  (`mw help secret`).
- **Review.** The card is then in *review*. If it is not right, open it,
  say what is wrong and press **Send back** (or `mw board move <card> doing
  --note "..."`; the button sends it where the fleet's `stages` says a
  card that did not pass goes, which is `doing` unless you change it):
  it is taken up again, with the same agent in the
  same conversation and on the same branch, told what you said, as often
  as you send it back.
- **Questions.** An agent that cannot tell what is wanted asks instead of
  guessing: the card stays in *doing* with the question on it, at the top
  when it is opened, and goes round again when you answer there (or `mw
  record comment <card> <words...>`).
- **Done.** Moved from *review* to *done*, the card's branch is merged
  into the project's own, as one a reviewer approves is, and its history
  says you passed it; you merge nothing yourself. A branch that no longer
  merges goes back to its agent, with the project's branch being merged
  into it and the files that conflict named, and waits in *review* for
  you again once put right. Then the lane's worktree is removed, and its
  branch when the work is on the remote or in the project's own branch.
- **Pull requests.** To have one opened for each branch that is sent,
  install the package for the service that hosts the repository and start
  its blueprint for the project once (`mw package add github`, then `mw
  apply github/pull-requests --project <project>`;
  [extensions.md](extensions.md)).

**Columns** on the board adds, removes or reorders its columns (`mw board
columns shop backlog ready doing review done`). The board's columns are a
setting: `mw settings export
shop board` writes them, with the stages and steps, into
`mythwright/boards/shop.toml` of the project's folder, and a change to
that file is applied with `mw settings apply shop board`
([settings.md](settings.md)).

## 8. What is running

**Activity**, under **Factory**, lists every process (a blueprint that
was started) and every run. A process opens on what the blueprint says
of itself (what it takes, what it is begun for, what it may do and end
with) and on what its runs decided, a step a decision. Like
**Measurements** beside it, and the agents on the **Agents** tab of
**Members**, it shows the workspace the side panel shows; the choice in
its head narrows it to one project, or widens it to **All workspaces**,
which adds what was started for no project and the factory's own log. A
project's **Blueprints** page lists what runs in that project alone.
`mw processes` says the same.

## 9. An experiment: two ways of asking

An agent is told words, and whether other words would do better is
something to try, not to argue about. The program comes with an example
that is not code work, `research` (`mw example list`): two blueprints
written as JavaScript. `research` puts some questions to an agent of a
project, one after another, and `research-answer` asks one question and
keeps the answer as a document of the project's library. How the agent
is asked is one of `research-answer`'s settings, `words`: `brief` asks
for five lines from what it already knows, and `careful` asks it to say
first what it would need to check, and to mark what it is unsure of. The
first command below loads the two into the factory, as `mw blueprint
load` loads one of yours; `mw blueprint show research-answer` says what
it takes, and in the repository they are `examples/research`. They are
short.

With a project called Shop that has its fleet and its library (step 3;
one the agent added there has no library until it is given one, `mw apply
std/docs --project shop`), from wherever the program is, a package you
unpacked included:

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
came of them, and what its agent chose. With four questions that
part of it is laid out like this (the times are an example: yours are
what your agent took):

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

Above it is a line for each way with how many questions went that way,
and below it what was measured under each (its runs and steps, and where
the agent's program says it, what its turns cost and the tokens they read
and wrote). Nothing in it says which way is better: whether an answer
that is longer and less sure of itself is worth what it costs is what you
were trying to find out, and reading the two kinds of document side by
side is the other half of it. The same screen is in the client: the
comparison's panel under **Measurements**.

What you see depends on what the project's agents run on.

- **On the built-in assistant**, which needs no model, everything runs and
  nothing is answered: each question is given its way, `show` counts
  `question unanswered` under both, and the channel says for each that the
  assistant cannot do this work and what would. That is the whole path
  with no answers in it, and it takes a minute.
- **With an agent package installed** (step 2) the questions are answered,
  each in the words of its way, and the two columns are the experiment.
  Four questions take as long as four turns of that agent.

To try words of your own, copy `examples/research/answer.js` (or `mw
blueprint show research-answer --json` has its text), change the words
in it, load it (`mw blueprint load answer.js`, a version of its own) and
start another comparison, under a name of its own, between the version
before and yours (`--way before=research-answer@<v1> --way mine=research-answer@<v2>`,
as `mw blueprint show research-answer` lists them): what
was measured under a name is kept, so a name is used once. To ask
something else, change the questions. Nothing is rebuilt and nothing is
restarted for either.

### Two ways of working a card

What works a card is a blueprint (`std/lane-round`, which a stage starts
for each card that is made ready: what it decided for each card is kept,
`mw processes`, then `mw process <id>`), and who works it
is a row, so two ways of working the board's own cards are set side by
side the same way, on the cards you would have added anyway. A way may
also name a blueprint of your own that takes what the round takes
([blueprints.md](blueprints.md), *Racing two ways on real work*). Here the two ways differ
in who is given a card: the row of workers the project started with, or a
second row that is told something more. That second row is where another
model would be said (the row's `model`), or another agent package (its
`adapter`).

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
mw board add shop "Sweep the floor" --status ready
mw board add shop "Count the till" --status ready

# 4. Side by side: how many cards each way was given, where each went and
#    how long after, and what its agents' turns came to.
mw compare show workers
mw board shop

# 5. Yours to say: from now on every card goes to the careful row.
mw compare end workers --goes careful
```

Each way has a column, as before: the cards it was given, and under *came
of them* each move a card made by where from and where to (`moved
ready>doing`, then `moved doing>review` once it was worked, and whatever
you do with it after), with what a review came to and a question asked
where there was one. With an agent that can do the work, the two columns
are the experiment, and a card is in *review* for you when its way has
done with it.

On the built-in assistant there is this much to see and no more: each
card is given its way and taken (`moved ready>doing` is 1 under both),
each way's one turn is counted as failed, and both cards stay in *doing*
while the project's channel says, of each agent by name, the command that
gives its row a program that can work (step 7). The comparison is real
all the same: give the rows their `adapter`, put the cards back in
*ready*, and they are worked under the ways they were given.

## 10. Cards that are part of another

Some cards are single pieces of work. Others belong together: a feature
that takes several cards, a bug found while building it. Any card can be
part of another (its **Part of**, chosen in its form by the other card's
title), and a card others are part of says how far they have come ("1 of
2 done", by the board's last column). What a card is, is its **kind**,
one of the board's own, which the client calls its **card types**: a
new board has Feature, Task, Bug and Issue, each with a line saying what
it is for, and the board's **Settings** (on its gear) lists them, makes
others (**New type**), and edits or deletes one from its **⋯**. Nothing
is done differently for any kind.

Here a card of kind Feature, three cards that are part of it, and the
last waiting on the other two:

```sh
mw board add shop "Open the shop" --field kind=Feature
mw board add shop "The till" --field part_of=shop-1
mw board add shop "The shelves" --field part_of=shop-1
mw board add shop "The opening day" --field part_of=shop-1 --field after=shop-2,shop-3
mw board parts shop-1                           # its parts, and how many are done
mw board kinds shop                             # the board's kinds
```

On the board's page the cards can be held to a kind or to what they are
part of, and gathered into a band for each card others are part of
(**Layout**, *Group by* Part of); the Order view lays them out by what
waits on what.

A card can also be planned into cards by asking an agent on it: say on
the card `@shop-architect-1 plan this into cards`, and the agent may add
cards that are part of it and wait on one another, each said in its
history as the agent's. On the built-in assistant, which needs no model,
nothing is planned: that takes an agent package (step 2).

## 11. Releases

A board's cards can be gathered into the releases they go out in, as
GitHub's projects and Linear keep them. A board starts with none, and
nothing on it changes until somebody makes one: they are rows of
**Releases**, a table beside the board (in the board's Settings, its gear's list,
under *Tables*), each with a name ("0.3.0"), a target date and where
it stands (planned, in staging, released). Once there is one, every
card's form has a **Release**, chosen by its name, at most one a card and
its own whatever the card it is part of goes out in, and a card's face
says the release it goes out in. A release's own page lists its cards by
the column each is in ("1 of 2 done") and marks it released: the day it
went out, and the git tag it went out as, if any.

```sh
mw record add shop releases title=0.3.0 target=2026-12-20
mw board set shop-2 release=0.3.0             # by the release's name, or its id
mw board set shop-3 release=0.3.0
mw board move shop-2 done
mw record list shop releases                  # the board's releases
mw record set shop-releases-1 state=released released=2026-12-19 tag=v0.3.0
```

On the board's page the cards can be held to a release (**Filter**) and
gathered into a band for each (**Group by** Release).

## Things to try next

Search everything: Ctrl-K, or Ctrl-Shift-F as an editor searches its
files (⌘ on a Mac), opens one search over the page. It finds what is
written in files, the library's documents (opened at the heading nearest
what matched), every table's rows, pages and their replies (a reply
opens the page's comments at it), messages and cards, and projects,
channels, people, agents and runs by what they are called: each with
what it is and where, and only what you may read. The pills under the
box narrow it to one kind; the arrows and Enter open one. `mw search
<words> [--kind topic]` is the same from the command line.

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
