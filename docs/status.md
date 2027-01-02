# Status

What this preview holds, and what each claim rests on. The README says
the shortest of it. Version 0.6.0: it is early, and this page says what
that means.

The long form of every row and limit, with each test file named claim by
claim, is kept in [the archive](archive/status-history.md).

## What you can do with it today

- Start it and it is yours: the first start makes you its owner and signs your terminal in. With a client beside it, `mw open` opens it in a browser, signed in.
- Have agents work your board: each card is taken, worked on a branch of its own, reviewed (by you, an agent or a council) and merged.
- Arrange the agents by editing rows in two tables (who is in the fleet, and what is done in each column), even while work is under way.
- Try two ways of working on real work, and compare the counts side by side ([one real run, two models on five of our own cards](ab-run-opus-sol.md)).
- Change how work goes while it runs: a setting, or a blueprint of your own loaded live ([blueprints.md](blueprints.md)).
- Talk in channels, threads, private channels, conversations and pages with a discussion; anything that mentions you waits in your inbox.
- Keep a project's tables, documents and mockups, with comments, attachments, history and a Trash.
- Run a project's own pipelines by hand, or when a branch moves, a card reaches a column or a set time comes, under environments with feature flags and approvals.
- Read a project's repository (`mw project git <project>`, or a client's Git page); with the GitHub package, open pull requests and keep issues in sync with cards (tried against one GitHub repository so far).
- Keep a board's cards in sync with a Jira project's issues or a Notion database's pages, or with a tracker of your own written from [an example](../examples/tracker).
- Use it from a terminal, or with a client beside it in a browser or a window of its own, with a theme of your own.

## Known limitations

This is a preview, and these limits are the most likely to matter first.
[The matrix](#the-matrix) below gives the evidence for each claim, and
[What is not held yet](#what-is-not-held-yet) has the full list.

- **Linux on x86_64 is the only system it is tested on**, on every change.
- **Windows** has been tried by hand on one machine. The product started,
  a fleet worked a card with stand-in agents, and its test suites ran.
  No gate runs anything on Windows, and no wall is held there.
- **macOS** is supported in the code but has never been run. A check from
  Linux shows it compiles, which says nothing of how it behaves.
- **It ships no client.** What is built from this repository alone is
  used through `mw` and the API. A browser or a window needs Mythwright
  client put beside it ([A client](install.md#a-client)). With none, a page that
  draws with the 3D library the client carries is told it is not there.
- **The desktop window** is Mythwright client's, built from its
  `desktop/` folder. It has not yet been tried on a real screen.
- **A release is signed with our own keys,** which the installer checks, and not
  with an operating system's. Windows and macOS still warn about the programs.
- **Real agents at volume are still being tested.** The suites play the
  whole loop end to end on every change, with stand-ins for the agents'
  programs and the daemon stopped and started at every step.
- **The project's own work goes through a factory every day**, with an
  outside agent working its board and a person reviewing. Not shown yet:
  real agents left to run many cards unattended for a long stretch, or
  many agents at once at volume.
- **The GitHub package is tested with a stand-in for its program.** Keeping
  issues in sync with cards has been tried against GitHub, but not tested
  extensively.
- **The Jira and Notion packages are tested with stand-ins only**, written
  from those services' documentation, and never run against them.
- **Walls are held on Linux only.** There an agent's program, and every
  command run for a project, runs behind one: it sees its project's folder
  and the toolchains, and nothing of your home or the data folder.
- **Where no wall can be held** (Windows, macOS, a Linux without
  bubblewrap), your own commands run as you, and anybody else's only under
  `mw up --walls off`. Whatever is walled can still reach the network
  ([protected.md](protected.md), `mw help wall`).
- **Ubuntu 24.04 needs one step of yours** before it lets a wall be held
  ([The wall, on Linux](install.md#the-wall-on-linux)); 22.04 needs none.
- **The daemon does not encrypt** what a client and the command line
  send it. On an address other machines can reach, put it behind
  something that does.
- **Whoever holds the machine holds the factory.** Whoever can read the
  data folder can read everything in it, and so can anything that runs as
  you. Encrypting what each person keeps private is for hosted teams, later.
- **What each person and agent may do is set for the whole factory.**
  Which projects each opens is set by project and workspace (`mw help
  member`), but within those projects a scope holds everywhere.
- **Nothing is promised yet about carrying data**, or blueprints you
  write, from one version to the next.
- **Pages, the newest part, will change the most**, with many updates soon.

**Reporting a problem.** Open an issue at
<https://github.com/mythwrightai/mythwright/issues>. Say what you did,
what happened, what you expected, the version (`mw version`) and your
operating system. Report a security problem privately, as
[SECURITY.md](../SECURITY.md) says.

**Sharing feedback.** Questions, ideas and things you made with it belong
in the project's discussions,
<https://github.com/mythwrightai/mythwright/discussions>. News is on X, at
[@MythwrightAI](https://x.com/MythwrightAI), which is happy to hear from
you too. If Mythwright is useful to you, you can support its work through
[GitHub Sponsors](https://github.com/sponsors/adamGrgic).

## The matrix

*Tested* means a test of the gate (`cargo xtask check`) holds it on every
change. *Played* means the suites play it with stand-ins for the agents'
programs. *By hand* means somebody tried it outside the gate, on the day
given. Test files are named by crate, under `crates/<crate>/tests/suite/`.

| Area | State | Held by |
|---|---|---|
| The daemon, `mw` and the client's logic, on Linux x86_64 | Tested | Every crate's suite; the client's `npm run check` |
| A card taken, worked on its branch, reviewed, sent back and merged | Tested, played | `api`: `lanes.rs`, `rounds.rs`, `fleets.rs`, `planned.rs`, `pooled.rs` |
| What a card cost, by round and by step | Tested | `api`: `costed.rs`, `spent.rs` |
| A daemon stopped while agents have cards, and started again | Tested at every place | `runner`: `anywhere.rs`; `agents`: `outlives.rs`; `api`: `simulated.rs`; `cli`: `restarted.rs` |
| A daemon stopped once what is in hand is done (`mw down --drain`) | Tested | `cli`: `drained.rs` |
| An agent's program behind a wall the system holds | Tested on Linux | `agents`: `walls.rs`; `api`: `walled.rs` |
| Every blueprint that ships, in Rust and in JavaScript | Tested, case by case | `behaviours`: `review.rs`, `stages.rs`; `behaviour`: `shipped.rs`; `api`: `shippedjs.rs` |
| A blueprint of your own, loaded while the factory runs | Tested | `api`: `ownscript.rs`; `modules`: `sandboxed.rs`, `modules_own.rs` |
| A factory that 0.1.0 left, carried to this program as it starts | Tested | `api`: `upgraded.rs` |
| A project's settings as rows and as files | Tested | `settings`: `file.rs`; `api`: `mirrored.rs` |
| One blueprint started several ways and counted side by side | Tested | `api`: `compared.rs`, `rolledout.rs` |
| Who may do what: scopes, keys, kept channels | Tested | `api`: `access.rs`, `kept.rs`, `kept_agents.rs`; `cli`: `keys.rs` |
| Environments, flags, pipelines and approvals | Tested | `api`: `environs.rs`, `flags.rs`, `pipelines.rs`, `approving.rs` |
| The inbox, conversations, discussions and the Trash | Tested | `api`: `inbox.rs`, `conversed.rs`, `discussed.rs`, `trashed.rs` |
| Logs kept for so many days, and where the owner says | Tested | `journal`: `letgo.rs`; `api`: `letgo.rs`; `cli`: `kept_logs.rs` |
| What a client looks like | In Mythwright client's own repository | Its `./check` and browser checks; the product ships no client |
| The project's own work, worked through a factory every day | In daily use | An outside agent works cards on its board; a person reviews |
| Claude Code, Codex and Kimi behind a wall | By hand | Each answered which models it offers (`mw agent try`); none has worked behind one |
| Codex and Kimi on cards | By hand | Each has answered in channels; neither has taken a card end to end |
| Cursor's command line and Grok Build | Written, never run | Their packages follow each program's documentation |
| GitHub, Jira and Notion packages | Played | Stand-ins written from each service's documentation (`cli`: `packages.rs`) |
| GitHub issues kept in step with cards | By hand, 2026-11-24 | One private repository; webhooks and pull requests not tried |
| The other ways the suites are played | By hand, and the hosted run | `cargo xtask ways`, before a change to where anything is kept |
| Windows: daemon, board, fleet, steps, services | By hand, once, on one machine | Stand-ins for agents' programs; no real agent and no wall |
| Windows: the suites | By hand, 2026-11-19 and 2026-11-20 | All 2,047 tests compiled there passed ([build-times.md](build-times.md), *Run on Windows*) |
| Windows: the desktop window | By hand, 2026-12-11 | Opened onto a factory in WSL and signed in |
| macOS | Written, never run | Compiles, checked from Linux ([build-times.md](build-times.md), *Checked for other systems, from this one*) |
| A package for each system | Tested on Linux | `xtask`: `systems.rs`, `package.rs`, `zip.rs`, `notices.rs` |

Some things are not built at all:

- Operating system signatures for Windows and macOS.
- An application bundle for macOS, and the icon in the Windows programs.
- Asking a program to stop on Windows, before it is ended.
- A wall on macOS or Windows. There an agent runs only with `--no-wall` or
  under `--walls off` ([protected.md](protected.md)).
- On Linux, the factory's own upkeep, its git and a package's own program
  still run as the person, with no wall.
- Hosting a library of documents on the web, and comparing two running
  services request by request. [roadmap.md](roadmap.md) has the rest.

## What carries from one version to the next

Nothing is promised yet about carrying data, or blueprints you write, from
one version to the next. A factory 0.1.0 made is carried to this one; what
does not carry is in [upgrading.md](upgrading.md).

Two things are held to what they were. The pages the program writes of
itself are held to [contract/docs.txt](../contract/docs.txt), and each one
taken away is recorded with its reason in
[contract/docs-broken.txt](../contract/docs-broken.txt).

The steps each database's tables are made by are held in
[contract/steps.txt](../contract/steps.txt). A step is only ever added
after the last. A factory handed a program whose steps differ from those
it ran is refused before anything changes (`api`: `steps.rs`).

## What is not held yet

Known, and said so that nobody finds out by relying on it. Each is a short
line here; the long form is in [the archive](archive/status-history.md#what-is-not-held-yet).
[architecture.md](architecture.md) has the reasons, under *Stopped
anywhere, and started again* and *Identity*.

**Restarts**

- No real agent's program has been through the restart scenarios. They are
  played with stand-ins.
- A discussion between a channel's agents takes no agent from outside the
  factory: such an agent has no turns, and turns are what a discussion is.
- While a new factory's first daemon runs, a second `mw up` is refused two
  seconds later, not at once. An older program's `mw up` knows none of this.
- A daemon draining to stop waits for every run under way, up to its bound.
  A signal stops it at once, with no drain.
- A factory keeps its tables' steps from the first time this program starts
  it. Before that, only the gate holds a program's steps.
- `mw apart` does not make the factory's file smaller; `mw repack` does.
- A rollout through a slot once came back with two services, on a hosted
  machine. It has not happened again in over a thousand plays.
- A daemon killed just after it starts a service, before it keeps that it
  did, leaves that program running unfound. It starts another when back.
- A port the system gave (`listen: 0`, or `--profile` with no `--listen`)
  is free for others while the daemon is stopped, and may be taken.
- A health check that connects is answered by whatever listens on the
  port, so a service told a port another program has looks healthy.
- Jira's and Notion's packages may make a second ticket for a card if the
  daemon stops in the instant after the service made the first.
- Two stops of one instance asked at once can both do what it does as it
  stops (`stops` of its meta).
- A rule watching a step can, after a stop at one exact place, take the
  step's own event for its own and lose its event.
- A step passed over in a run that was ended at a start can read as
  cancelled; a failed instance then may not say which call waited on it.
- A machine that loses power can lose the last moments written. The
  database comes back whole, a little in the past.

**Who may do what**

- A scope is for the whole factory, not one project. `mw agent narrow`
  keeps an agent to its own project.
- An agent the factory does not start keeps its credential in a file on
  its own machine. Whoever reads the file is that agent.
- A message naming such an agent starts nothing. It waits in the agent's
  inbox, written a moment after the message, not in the same write.
- An agent the factory starts has no inbox unless it is given the `inbox`
  scope. Keys and slots from before the inbox lack it until given it.
- A conversation is as closely held as a kept channel. The owner reads
  every one for now, and nothing caps how many an agent writes.
- A word after `@` names every account, agent and bot called so; two
  accounts called the same are both told.
- A round that fails is told twice: once as the fleet's failure and once as
  its card left for a person.
- Whoever a row of `tells` names is told a card's question even where they
  may not read its board. The line opens only what they may read.
- A step that told somebody, done again after a stop, can raise the same
  line once more.
- A reading of an inbox hands its latest five hundred lines. `inbox.*`
  events outlive the channel they were of, carrying ids and no words.
- A card given to an outside agent in a column a fleet works is taken into
  work in hand and left there for it.
- What an outside agent has in hand is read from the board of its one
  project. A card on another project's board is not shown in Settings.
- Cells of an agent's row other than its permissions can be changed by
  somebody who could not have granted those permissions.
- A stage moves and merges as whoever applied the fleet. Its row may be
  writable by somebody who may not move a card.
- A blueprint that hears something private hears it as its applier. That a
  run was set off, and from which channel id, is still read by whoever reads runs.
- A channel kept to its members after it was open: what was said while it
  was open stays everybody's in the journal, and agents keep what they kept.
- A kept channel is named by its id: a blueprint naming it by its old name
  finds nothing.
- A channel is not kept, or opened again, while one of its agents is
  being asked something there.
- Only that person takes a person out of a kept channel. Its last person
  cannot leave; the owner can add themselves, open it or remove it.
- Whether each shipped package's program starts signed in, in a kept
  channel's home, is still to be tried ([extensions.md](extensions.md), *`wall`*).
- A sign-in that is one file cannot be renewed by replacing the file from
  behind the wall, so turns there fail until it is renewed elsewhere.
- An agent whose package does not say what its sign-in is can change its
  program's settings, and the person's own program goes by them
  ([extensions.md](extensions.md), *`reads`*). `cursor-agent` is so, unless handed a key.
- What an agent writes where it works is the project's, whatever channel
  asked. Its sign-in is shared between homes, so a program could leave words there.
- Nobody outside a kept channel is told its agent has a turn there: the
  Agents page shows that agent as at rest.
- Nothing of a kept channel is sealed on the disk. Whoever has the machine,
  a copy of the factory or an unwalled agent can read it.
- A member can repeat what they read.
- A changed package is said to differ, not which copy is earlier. An
  update keeps only the one copy it replaced.
- A library's and a mockup's pages are answered for the browser's cookie
  alone, so something else served on the machine can read them.
- `mw key revoke` stops what the key applied on this device since keys were
  kept with what they applied; another device stops its own.
- An agent's program reaches the network from behind its wall. A command a
  blueprint runs, or a service it hosts, has no wall.
- An agent taken away is named as text, so a later agent of the same name
  inherits its cards, answers and measurements.

**Blueprints and their refusals**

- A run cut by its instance being applied again may still be ending while
  new runs start: for that while, two runs of one handler read as under way.
- An action that asks several things, looked at with its run cut, asks the
  next before it is cut.
- A `call` or `start` of a blueprint that is not there loads without a word
  and fails when it is done. So does a `segments` row naming none.
- A blueprint applied with a `where` naming another project is applied
  without a warning, and hears nothing.
- A name handed to a words file with no blank for it is taken silently; a
  blank handed nothing is refused.
- A handler applied again with a new `where` value hears what came for that
  value since it last heard anything.
- A stage that merges what a person passes, given another column, may still
  merge a card passed from that column before the row said so.
- Some functions and operators of `runs::expr`, `debounce` and
  `max_backoff` are used by nothing that ships. They may go after the preview.
- An apply asked while its target is stopping waits for the stop, then is
  refused. Two cases are not held (`runner`: `plays/meets.rs`).
- An agent stopped by itself under a card in hand fails the card's round.
  The card waits in `doing` to be put in `ready`.
- A card sent back from review to a column of another name, anywhere but
  `doing`, is not counted on the card. Its stage still counts it.
- How many runs were cancelled is counted nowhere, and a step cut short is
  in no count.
- A rollout's rule reads a thing once it is counted, whatever came of
  things still under way.
- A comparison's name is used once. What was spent shows only where an
  agent's package reports it.
- A project's `segments` have limits: a stage does six at most where cards
  are worked and five elsewhere, and a row typed wrong is found when a card reaches it.

**Logs**

- What a service prints is not let go by days: the newest eight megabytes
  and one file before them are kept. A run's rows are kept for ever.
- A step's file is old by the system's clock; what was said of a step, by
  the factory's. They agree where the clock is not put back.
- What was said of steps goes only once a handler's place is past it, and
  nothing goes while anything waits on it.
- The databases stay in the data folder, whatever folder logs are written to.

**Systems**

- More than a route takes is read up to four times its limit, then the
  connection is closed. On Windows that reads as aborted, with no reason.
- macOS has never run it. Windows was run by hand, and both are checked
  from Linux only for what would not compile.
- One test in ten rests on Unix and is not compiled for Windows. Each says
  beside its mark what it needs.
- Whether the Windows window moves, resizes and takes a pasted picture
  needs a person at a screen.
- On Windows nothing is asked to stop: a cancelled step, a stopped service
  and an agent called off are ended where they stand.
- On Windows nothing a program started outlives what holds its group. A
  daemon inside a job object loses everything when that job ends.
- On Windows a stop is word left in a file that the wrapper reads ten
  times a second. `up` cannot ask its daemon to stop by itself there.
- On Windows a user's `run:` goes on one `cmd` line as written, and one of
  several lines is refused. Output outside ASCII is in the code page.
- On Windows the daemon looks at what programs printed four times a
  second. On Linux and macOS it is told.
- On Windows a connection to a closed address is refused after about two
  seconds, where Linux refuses at once.
- On Windows the shell expands `%NAME%` before it reads a command's line:
  `echo %CARD_TITLE%` runs a card's title. Use a program that reads the variable.
- A Linux package needs its build system's C library or newer; the release
  is built on an older system for that reason.
- The Windows and macOS packages are unsigned folders. The Windows zip is
  stored uncompressed, and needs the Visual C++ runtime.
- `THIRD-PARTY-NOTICES.md` is held to the locked crates; each text in it is
  the tool's reading, checked by nobody.
- A factory from an earlier program with over twenty thousand runs still
  writes two unused indexes, until it is moved apart or repacked.

**The client**

- The Git page does not hear a file written but not staged by another
  program. What a package shows is read as whoever runs the daemon.
- GitHub's Git table is applied by hand (`github/work`), not by itself
  when the program is signed in later.
- What the client looks like is checked by hand, in a headless browser.
- The daemon writes no time in anybody's zone. Every time is written by
  the client, so nothing a blueprint says can show a reader's zone yet.
- An example is added from the terminal (`mw example add`) or the Setup
  Guide's *What next*, and from no other page.
- Which running things still hear every project's events is said by
  `mw processes`, and by no page of the client.
- When a table was last changed is worked out from what its page read, so
  a record taken away is not counted.
- A column is made another kind only where every row already fits it.
  An option is renamed in rows only for tables kept in the factory's database.
- A column added to a board's page goes when `std/board` is applied again
  without it. No column is added to a library or to mockups.
- A channel given back from the Trash has none of what its agents'
  programs remembered there.
- A table cannot be copied, moved to another project or locked. A CSV
  read into a table is written a record at a time.
- A file deleted other than from its own page stays in pinned and lately
  opened lists until its project goes.
- That copying and deleting a file are offered only to its writers is held
  by a check that has the daemon say less: everybody signed in holds that today.
