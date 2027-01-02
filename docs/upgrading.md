# Moving between builds

What to do when you take another build, and what an earlier program left
behind becomes. [install.md](install.md#which-build) says which builds
there are.

**Taking a signed release.** For the first one, [check it by hand](checking-a-release.md).
After that, use the installed `mw` on Linux, Windows or macOS. Download the
archive, the matching `.list`, every numbered keys list and both signatures
(`.ed25519` and `.ml-dsa-65`) for each list into one folder.

Stop the daemon with `mw down`, close the window and back up the data folder
while stopped. On Linux the default is `~/.local/share/mythwright`.
Replace the example filename with your archive's name.

```sh
mw install --check mythwright-0.7.0-linux-x86_64.tar.gz
mw install mythwright-0.7.0-linux-x86_64.tar.gz
mw up
```

The first command names the signing key and checks the file without unpacking.
The second checks again and lets the new program install itself. Neither fetches
anything. An older version needs `--older`. That option cannot restore old data.

**Nightlies** are unsigned. For a nightly or a build with no public keys,
`mw install <file> --sha256 <hex>` checks a digest you supply independently.
This says nothing about who made the file. Never use it to resolve a signature failure.

**Moving back** is not the same move the other way. The first start of a
newer program on a factory changes how its journal is kept, and an
earlier program refuses a journal whose tables are newer than it knows.
A nightly is usually ahead of every pinned release, and so is anything it
has started. So going from a nightly back to a pinned version, or from
one version back to an earlier one, needs the copy of the data folder
you made *before* the newer program first ran: stop the daemon, put that
copy back in place of the data folder, and start the earlier program.
What was done in the factory since that copy is not in it. Without such
a copy there is no going back; keep one each time you move forward.

**A factory an earlier program made** is taken up by this one as it
starts, and that is one way: how its journal is kept changes, and the
earlier program refuses it afterwards. To be able to go back, take a copy
first: the data folder copied while the factory is stopped, or
`mw apply std/snapshot --param to=<folder>`, which writes what a new
factory is started from, with nobody signed in and nothing running
([docs/profiles.md](profiles.md)). Its projects go on as they were, all kept in the
factory's one file. Each can be moved to a journal of its own, whole
(what is run for it and what was said of it, its cards and their
history, what its agents were asked), which is what lets one project
with a great deal to do not hold up another:
stop the factory (`mw down`), `mw apart --look` to read what would be
moved and what is in the way, `mw apart`, and start it again
(`mw help apart`). A project a program between moved, or made with a
journal that keeps less, is taken the rest of the way by the same. That
cannot be gone back on either.

**A package an earlier program installed** goes on as the copy it was
installed as: what a newer program's package says (what its program
needs behind a wall, which of what it keeps is its sign-in) is not said
here until you take the one that came. After an upgrade
`mw package list` says which installed packages are not the ones that
came with this program and where each differs, and so does each
package's line under **Extensions** in the client;
`mw package update <name>` (or `--all`, or **Update** there) takes the
one that came in place of the copy, whatever was changed in the copy,
and keeps the copy beside it (`mw help packages`). Nothing takes it
unasked, since the copy may be one you changed, and nothing tells such a
copy from an earlier one (`agents`: `came.rs`; `api`: `updated.rs`;
`cli`: `updated.rs`).

**The parts of the factory's own workspace** (`mw help part`): what
each file of its application project was as the earlier program shipped
it is kept beside the project, and as the daemon starts each file left
as it was is written again as this program ships it, quietly. A file
you changed is left as it is; where this program ships it changed too, a
card on the application project's board shows what the new version
changes against what you changed and the two put together a line at a
time, and you take the merge (a place both changed is marked in the file,
which is read as it ships until the marks are put right), keep yours,
keep yours and be offered no more of that file, or hand it to the
project's fleet (`mw part take|keep|leave|hand <path>`, or System).
A factory an earlier program made without the workspace is offered it
once, in its owner's inbox and in System (`mw part set-up` or
`decline`), and given nothing unasked.

**A project's fleet and board tables an earlier program made** are
given, as the daemon starts, the fields this program declares of them
and they lack (such as how a stage merges: `merges`, `size`, `gates`, …),
with nothing in them; every row, value and view, and every column you
added, is as it was. It is said once in the project's channel, and
nothing is to be applied for it.

**A fleet an earlier program started** goes on as the project's own: as
the daemon starts, what ran on a text that shipped is carried to the
blueprint of its name, and a project's own fleet text (the
`fleet.bp` 0.1.0 wrote) hands the fleet it started up to the project and
ends. Nothing is to be applied again.

## From 0.5.3 to 0.6.0

A factory 0.5.3 made is taken up by 0.6.0 as it starts, with its work in hand.

- **Before anything, copy the data folder** with the daemon stopped. Once 0.6.0
  has started on it, 0.5.3 refuses it, and the copy is the way back.
- **Check the archive by hand** ([checking-a-release.md](checking-a-release.md)).
  0.5.3 knows no key. From 0.6.0 on, `mw install` checks the next one itself.
- **Read the notes, *Before you upgrade* first** ([releases.md](releases.md),
  *0.6.0*), and look at these of yours:
  - a command that changes a card's worktree from the project's folder, an
    `after` above all;
  - a step or a service that works in a folder outside its project;
  - a pipeline that hears events sent with no `project`.
- **On Linux, see that a wall can still be held**
  ([install.md](install.md#the-wall-on-linux)). On two kinds of system agents
  start only after a step of yours.
- The first start arranges each project's fleet again. One that could not be
  arranged says so in its project's channel, with the command that does it.
- Then take the packages that came with it: `mw package update --all`. It takes
  each in place of your copy, whatever you changed there, and keeps the copy
  beside it.

## From 0.5.2 to 0.5.3

A factory 0.5.0, 0.5.1 or 0.5.2 made is taken up by 0.5.3 as it starts,
with its work in hand. Before 0.5.3 is tagged, the upgrade is played on
factories 0.5.0 and 0.5.2 themselves made, with a fleet's cards in hand on
stand-ins for agents' programs: stopped, and started by 0.5.3 on their
data, each is to finish every card with none failed.

- **Before anything, copy the data folder** with the daemon stopped, or
  `mw apply std/snapshot --param to=<folder>`. Once 0.5.3 has started on
  it, 0.5.2 and before refuse it, saying its tables are at a version newer than
  that build understands, and the copy is the way back.
- Nothing is to be applied, and no blueprint is retired. An instance on a
  version a blueprint has moved past is answered by the new one as the
  daemon starts: `std/pipeline`, `std/pipeline-at`, `std/environments`,
  `std/proposal-round` and `std/council`. A merge train begun under
  `std/merge-train` 1 goes on as it was.
- **A fleet's rows before a review now run where nobody reviews.** A row of
  `segments` at the review stage, such as a project's tests, never ran on a
  fleet with no reviewer. It runs now, and a failing row sends the card
  back. Look at what such rows run before you start 0.5.3.
- **Memory is held.** On Linux with the user's service manager, what the
  factory starts is held to half the machine's memory, and each thing to
  half of that. `mw memory all none` and `mw memory each none` hold
  nothing, as 0.5 did (`mw help memory`).
- **The plan is gone, with no old name kept**: `mw tier`,
  `POST /api/tier`, the event `identity.tier`, and `tier` in what
  `/api/me` and `/api/accounts` answer. Inviting takes the right to manage
  the factory, whatever the plan was.
- **Removing a project whole takes `projects:remove`**, which only the
  owner holds until they give it. An agent that holds projects no longer
  removes one; Move to Trash… still forgets a project for whoever may
  change projects.
- What the blueprints that ship hold for secrets is `secrets:use`, and
  `std/pipeline` asks each topic it says by name and `inbox:write`. A key
  that applies pipelines and is refused is told the scope and the command
  that gives it.
- **An agent opens no more than whoever made it.** Agents made before are
  left as they are: `mw agent wider` lists those that open more than their
  maker, and `mw agent narrow <name>` narrows one.
- A new project whose name is another project's, in any capitals, is
  refused by every door, naming that project. `project.begin` with `anew`
  no longer numbers a taken name (`x 2`): it makes a new project or none.
- A caller from outside described with a `within` longer than a day is
  held to a day.
- A request that comes through a proxy on the same machine is no longer
  taken as coming from it: it is told no data folder and makes no first
  account.
- The release notes ([releases.md](releases.md), *0.5.3*) say what is new.

## From 0.5.1 to 0.5.2

A factory 0.5.1 made is taken up by 0.5.2 as it starts, with its work in
hand. Before 0.5.2 is tagged, the upgrade is played on a factory 0.5.1
itself made, with a fleet's cards in hand on stand-ins for agents'
programs: stopped, and started by 0.5.2 on its data, it is to finish
every card with none failed.

- **Before anything, copy the data folder** with the daemon stopped, or
  `mw apply std/snapshot --param to=<folder>`. The copy is the way back
  to 0.5.1 as it was: what 0.5.2 stops as it starts stays stopped.
- Nothing is to be applied, and no setting is to be changed.
- **Retired, with no old name kept**: `std/features`, `std/feature`,
  `std/feature-round`, `std/timed` and `std/timed-cards`. An instance of
  one that 0.5.1 left running is stopped as the daemon starts, with its
  runs, saying it was retired; a table it kept stays as it was.
- Features are cards of a board, as 0.5.1 carried them, and a card's
  times are the board's Analytics. A script that applies one of the five
  is told it was retired, and is to be changed.
- **A project's setup is owed with its row.** A project 0.5.2 adds owes
  its setting up in the same write, and a start sets it up once where a
  daemon stopped between. A project made before is not set up again.
- The release notes ([releases.md](releases.md), *0.5.2*) say what is new.

## From 0.5.0 to 0.5.1

A factory 0.5.0 made is taken up by 0.5.1 as it starts, with its work in
hand. It was played on a factory 0.5.0 itself made, with a fleet's cards
in hand on stand-ins for agents' programs: stopped, and started by 0.5.1
(160dbd01d) on its data, it finished every card and none failed.

- **Before anything, copy the data folder** with the daemon stopped, or
  `mw apply std/snapshot --param to=<folder>`. Once 0.5.1 has started on
  it, 0.5.0 refuses it, saying its tables are at a version newer than
  that build understands, and the copy is the way back.
- Nothing is to be applied, and no setting is to be changed, but for a
  council you want on 0.5.1's (below). What the notifications kept is
  carried into the Inbox, read or unread, and the search index is rebuilt
  from what it holds on the first start.
- **A council applied under 0.5.0** (`std/council` 5) goes on at that
  version, with its tables and room as they were. It takes up 0.5.1's
  council only when applied again with `mw apply --process <id> --take`
  (`mw processes --all` lists its id).
- **Gone, with no old name kept**: `mw notices` and its words, and
  `/api/notices`. A script that says the old words is to be changed:

  | 0.5.0 | 0.5.1 |
  |---|---|
  | `mw notices` | `mw inbox` |
  | `mw notices read` | `mw inbox read` |
  | `mw notices kinds`, `on`, `off`, `usual`, `kind` | `mw inbox kinds`, `on`, `off`, `usual`, `kind` |
  | `GET /api/notices` | `GET /api/inbox` |
  | `POST /api/notices/read` | `POST /api/inbox/read` |
  | `/api/notices/kinds`, `/api/notices/kinds/<kind>` | `/api/inbox/kinds`, `/api/inbox/kinds/<kind>` |
  | `PUT /api/notices/chosen/<kind>` | `PUT /api/inbox/chosen/<kind>` |

- **Runs are kept from whoever cannot read where they acted.** A run whose
  steps acted in a kept channel or a private table is whole only to its
  readers (card 1076). A blueprint's `channel.bring` now takes `agents:write`
  of whoever applied it, as the route that brings an agent in does.
- **A factory started with `--runs nothing`** keeps that for every later
  start that says nothing, said as `system.runs`, until it is started with
  `--runs here`.
- **A project added through the API** with nothing said of `set_up` is
  now set up as `mw project create` sets one up. A script that wants a
  bare project says `"set_up": false` (decision 0036).
- In a fleet made before, writing an agent's `activates` asks
  `blueprints:run` until the fleet is applied again, and each named
  blueprint's `run:<name>` after it (decision 0034).
- The release notes ([releases.md](releases.md), *0.5.1*) say what is new.

## From 0.4 to 0.5

A factory 0.4.0 or 0.4.1 made is taken up by 0.5.0 as it starts, with its
work in hand. It was played on a factory 0.4.1 itself made, with a
fleet's five cards in hand on stand-ins for agents' programs: stopped,
and started by 0.5.0 on its data, it finished every card and none
failed.

- **Before anything, copy the data folder** with the daemon stopped, or
  `mw apply std/snapshot --param to=<folder>`. Once 0.5.0 has started on
  it, 0.4.0 and 0.4.1 refuse it, saying its tables are at a version newer
  than that build understands, and the copy is the way back.
- Nothing is to be applied, and no setting is to be changed. An agent
  of no project from before keeps working in its own folder, as it did.
- **What the factory starts begins from a clean environment.** A step's
  command (a pipeline's, a fleet's, a deploy's, a builder's), a service
  and its health check no longer inherit the environment of the shell
  that started the factory, even with no wall. A command that read a
  variable from there is to be handed it by its project's environment, or
  a secret marked for it (`mw help environment`, `mw help secret`). A
  package's own program is given only the variables its manifest
  declares (decision 0027).
- The release notes ([releases.md](releases.md), *0.5.0*) say what is new.

## From 0.3 to 0.4

A factory 0.3.0 or 0.3.1 made is taken up by 0.4.0 as it starts, with its
work in hand. It was played on a factory 0.3.1 itself made, with a
fleet's five cards in hand: stopped, and started by 0.4.0 on its data, it
finished every card and none failed. It was also played on a factory a
build between 0.3.0 and 0.4.0 made, the last before the conductors: a project whose fleet had two
workers and a reviewer on stand-ins for agents' programs, a card being
worked and one in review with their turns in hand, automations with one
due, a table filled by a pipeline, a file kept in sync, a package's
blueprint, a blueprint of its own that had failed, a council, and a
second project with a journal of its own. Stopped with `mw down` and
started by 0.4.0 on the same data, every process that was running was
taken up by its project's conductor, or the factory's, with none started,
applied again or stopped; the turns went on, each card came to done, and
no conductor said anything.

- **Before anything, copy the data folder** with the daemon stopped, or
  `mw apply std/snapshot --param to=<folder>`. Once 0.4.0 has started on
  it, 0.3.0 and 0.3.1 refuse it, saying its tables are at a version newer
  than that build understands, and the copy is the way back.
- Nothing is to be applied, and no setting is to be changed. Each
  project is given its conductor, and the factory its own with its
  channel, `#conductor`, where it leaves a note; a board is given its
  Releases table, empty; every topic is a page with its discussion on;
  and the kinds of notice you had not changed are carried to the new
  ones, news of the work among them off until you choose it.
- What failed before the upgrade is not told by any conductor: `mw
  conductor <project>` lists it.
- **Words renamed, with no old one kept**: `mw instances`, `mw instance`
  and `--instance` are `mw processes`, `mw process` and `--process`; `mw
  topic` is `mw page`; `/api/instances` and `/api/topics` are
  `/api/processes` and `/api/pages`. A script that says the old ones is
  to be changed. An address of the client under `/topic/` still opens.
- **Your own commands are walled on Linux** (a fleet's `command`, `after`
  and `gates`, a pipeline's steps, a deploy's build, a service). A build
  that needs more of the machine than the wall shows it is given it by the
  project's `command-wall` setting (`mw help wall`). A key of an account
  that is not the owner's and was not given `shell` by name loses it.
- **A table a pipeline or a blueprint keeps** refuses a row a script
  writes into it. Have the script say what happened (`mw emit`) and let a
  pipeline write the row ([recording.md](recording.md)).
- The release notes ([releases.md](releases.md), *0.4.0*) say what is new.

## From 0.2 to 0.3

A factory 0.2.0 or 0.2.1 made is taken up by 0.3.0 as it starts, with its
work in hand. This was played: a factory 0.2.0 made, with a project whose
fleet had two workers and two reviewers on stand-ins for agents'
programs and five cards (one done, two being worked, one in review and
one waiting its turn), was stopped with `mw down` and started by 0.3.0 on
the same data, and all five cards came to done with nothing failed.

- **Before anything, copy the data folder** with the daemon stopped. Once
  0.3.0 has started on it, 0.2.0 refuses it, and the copy is the way back.
- Nothing is to be applied, and no setting is to be changed. What is new
  (prompts as files, the new settings of limits, merging and queues)
  starts at what 0.2.0 did until it is changed.
- The release notes ([releases.md](releases.md), *0.3.0*) say what is new.

## From 0.1.0 to 0.2.0

0.2.0 runs blueprints written in JavaScript, and no `.bp` text of
0.1.0's language. What carries was found by
playing it: a factory made by 0.1.0, with a project whose fleet had two
workers and two reviewers on stand-ins for agents' programs, five cards
(one done, two being worked, one in review and one waiting its turn), a
document of its library, a channel with something said in it, a stage's
row changed, a text of its own applied and a fork of one that ships
changed, was stopped with `mw down` and started by 0.2.0 on the same data.

- **Before anything, copy the data folder** with the daemon stopped. Once
  0.2.0 has started on it, 0.1.0 refuses it (`the conductor tables are at
  version 22, newer than this build understands (20)`), and the copy is
  the only way back.
- **What carries as it was**: the projects, the board and its columns,
  every card where it was with its history, the library's documents, the
  channels and what was said in them, people and their accounts, and the
  rows of the project's tables (the fleet's `agents` and `stages` with
  what had been changed in them).
- **Work in hand goes on.** Each instance of a text that shipped is
  carried to the blueprint of its name, where it was, and nothing failed.
  An agent's turn that 0.1.0 ended as it stopped (its `down` ends the
  agents' programs) is asked again once, and a review in session is
  taken up. All five cards came to done, each worked once and merged into
  the project's branch.
- **The fleet's tables are given the cells new in 0.2.0** as the daemon
  first starts (`merges`, `into`, `after`, `after_fail`, `routes`,
  `reroute`, `size`, `wait`, `gates`, `on_fail`, `fixer`, `next_after`,
  `seating`, `decides` on `stages`, and a card's own review on the
  board), with nothing in them; every row, value and view, and any column
  you added, is as it was, and the project's channel says which were
  given. Nothing is to be applied for it: in the play the review stage was
  then set to `merges=std/merge-train size=2 gates=true`, and two cards
  were gathered, gated and landed together. A cell 0.1.0 already had is
  left as it was, even where 0.2.0 declares it differently; `mw apply
  std/fleet --project <project> --force` declares the tables again whole.
- **A `.bp` text you wrote is not run.** An instance of a text of your own
  (`mw apply orders.bp` in 0.1.0) is ended as the daemon starts: `mw
  processes --all` lists it as stopped, the event it heard does nothing
  any more, and nothing says so in a channel. Its runs are still read
  (`mw runs --process <id>`, `mw run <id>`), and `mw apply <file>` is
  refused, saying to load a blueprint. Write the blueprint again in
  JavaScript: a `.js` file with a `meta` and a `next(view)`, loaded with `mw
  blueprint load <file>` and started with `mw apply <name> --project
  <project>` ([blueprints.md](blueprints.md), *Writing your own*; the
  README's examples are blueprints to begin from).
- **A fork of a text that shipped** (`mw own`) is not run: the
  blueprint of its name is. One changed from the text it was forked from
  is said once in the project's channel as the daemon starts (`shop`'s
  own `@blueprints/std/docs.bp` *is a blueprint text, and is no longer
  run*), and the file is left where it was. To change what one that ships
  does for a project, change a row of its settings, or load a blueprint
  of the project's own under the name ([blueprints.md](blueprints.md),
  *Making one that ships your own*).
- **A package installed by 0.1.0** stays the copy it was, as any
  installed package does. This was played too: 0.1.0 installed the GitHub
  package that came with it and a package of the play's own, each
  bringing texts, and started `github/pull-requests` and the other's
  one text for the project. As 0.2.0 started:
  - Each instance started from a package's text was ended (stopped,
    `why: restarted`), as a text of your own is, and the event the
    package's own heard did nothing any more. That is so of
    `github/pull-requests` too, though the GitHub package that comes with
    0.2.0 has a blueprint of that name: the copy installed brings none.
  - The texts each manifest says under `blueprints:` were passed over, said once
    as `package.retired` with the names it passed over. `mw package
    list` lists both packages as ready, names no blueprints of either, and
    says of the GitHub one *not the one that came with this*.
  - `mw package update github` took the one that came, keeping the copy
    beside it (`extension.was.yaml`), and said that it brings blueprints
    in JavaScript and no texts. The list then names its blueprints, and `mw apply
    github/pull-requests --project <project>` started the blueprint, a new
    instance beside the one that was ended. Do the same for each package
    that came with the program and that you had started something from.
  - A package of your own that brought texts loads, with nothing of
    them run, and `mw apply` of one of them is refused (*there is no
    blueprint called …*): write each again as a blueprint in JavaScript
    (`blueprints:` in its manifest naming a `.js` file of its
    `blueprints/` folder, [extensions.md](extensions.md)).

If something you rely on did not carry, keep 0.1.0 with the copy of the
data folder made before 0.2.0 first ran, or start 0.2.0 on a new data
folder (`mw up --profile <name>`) beside it.
