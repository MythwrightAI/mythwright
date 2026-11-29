# Moving between builds

What to do when you take another build, and what an earlier program left
behind becomes. [The README](../README.md#which-build) says which builds
there are.

**Moving to another build**, by hand: stop the daemon (`mw down`), copy
its data folder somewhere while it is stopped (the package's `README.md`
says where it is: `~/.local/share/mythwright` on Linux, and the same with
`-<profile>` after it for a factory with a profile), unpack the other
package anywhere and start it (`./mw up`). The package's folder holds no
data, so the new program takes up the factory where it was, as an
install does (`cargo xtask install` from source is the same move). Then
`mw package list` says whether the packages you had installed differ
from the ones that came with it. To try a nightly without touching the
factory you use, give it a profile of its own (`./mw up --profile
nightly`): its data is apart, and the two run side by side.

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

<<<<<<< HEAD
**A project's fleet and board tables an earlier program made** are
given, as the daemon starts, the fields this program declares of them
and they lack (such as how a stage merges: `merges`, `size`, `gates`, …),
with nothing in them; every row, value and view, and every column you
added, is as it was. It is said once in the project's channel, and
nothing is to be applied for it.

**A fleet an earlier program started** goes on with the blueprints it
had until you say otherwise (`mw apply fleet --project <project>
--take`). One from before the fleet had a blueprint for each kind of
column (`std/working`, `std/reviewing`, `std/planning`) had one for
every column, `std/stage`, which was taken out before anything was
released: it is not brought to the new ones by taking them, and is
stopped and applied again.
=======
**A fleet an earlier program started** goes on as the project's own: as
the daemon starts, what ran on a blueprint that shipped is carried to the
behaviour of its name, and a project's own fleet blueprint (the
`fleet.bp` 0.1.0 wrote) hands the fleet it started up to the project and
ends. Nothing is to be applied again.

## From 0.1.0 to 0.2.0

0.2.0 runs behaviours and no blueprints. What carries was found by
playing it: a factory made by 0.1.0, with a project whose fleet had two
workers and two reviewers on stand-ins for agents' programs, five cards
(one done, two being worked, one in review and one waiting its turn), a
document of its library, a channel with something said in it, a stage's
row changed, a blueprint of its own applied and a fork of one that ships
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
- **Work in hand goes on.** Each instance of a blueprint that shipped is
  carried to the behaviour of its name, where it was, and nothing failed.
  An agent's turn that 0.1.0 ended as it stopped (its `down` ends the
  agents' programs) is asked again once, and a review in session is
  taken up. All five cards came to done, each worked once and merged into
  the project's branch.
- **The fleet's `stages` table keeps the cells 0.1.0 gave it.** Those new
  in 0.2.0 (`merges`, `into`, `after`, `after_fail`, `routes`, `reroute`,
  `size`, `wait`, `gates`, `on_fail`, `fixer`, `next_after`, `seating`,
  `decides`) are not there: `mw settings apply` of a board file that says
  one, and `mw record set` of one, are refused (*`stages` has no column
  `merges`*). `mw apply fleet --project <project> --force` declares the
  table again with them and leaves its rows as they were. In the play the
  review stage was then set to `merges=std/merge-train size=2
  gates=true`, and two cards were gathered, gated and landed together.
- **A blueprint you wrote is not run.** An instance of a text of your own
  (`mw apply orders.bp` in 0.1.0) is ended as the daemon starts: `mw
  instances --all` lists it as stopped, the event it heard does nothing
  any more, and nothing says so in a channel. Its runs are still read
  (`mw runs --instance <id>`, `mw run <id>`), and `mw apply <file>` is
  refused, saying to load a behaviour. Write what it did as a behaviour:
  a JavaScript file with a `meta` and a `next(view)`, loaded with `mw
  behaviour load <file>` and started with `mw apply <name> --project
  <project>` ([behaviours.md](behaviours.md), *Writing your own*; the
  README's examples are behaviours to begin from).
- **A fork of a blueprint that ships** (`mw own`) is not run: the
  behaviour of its name is. One changed from the text it was forked from
  is said once in the project's channel as the daemon starts (`shop`'s
  own `@blueprints/std/docs.bp` *is a blueprint text, and is no longer
  run*), and the file is left where it was. To change what one that ships
  does for a project, change a row of its settings, or load a behaviour
  of the project's own under the name ([behaviours.md](behaviours.md),
  *Making one that ships your own*).
- **A package installed by 0.1.0** stays the copy it was, as any
  installed package does. This was played too: 0.1.0 installed the GitHub
  package that came with it and a package of the play's own, each
  bringing blueprints, and started `github/pull-requests` and the other's
  one blueprint for the project. As 0.2.0 started:
  - Each instance started from a package's blueprint was ended (stopped,
    `why: restarted`), as a blueprint of your own is, and the event the
    package's own heard did nothing any more. That is so of
    `github/pull-requests` too, though the GitHub package that comes with
    0.2.0 has a behaviour of that name: the copy installed brings none.
  - What each manifest says under `blueprints:` was passed over, said once
    as `extension.retired` with the names it passed over. `mw package
    list` lists both packages as ready, names no blueprints of either, and
    says of the GitHub one *not the one that came with this*.
  - `mw package update github` took the one that came, keeping the copy
    beside it (`extension.was.yaml`), and said that it brings `behaviours`
    and no `blueprints`. The list then names its behaviours, and `mw apply
    github/pull-requests --project <project>` started the behaviour, a new
    instance beside the one that was ended. Do the same for each package
    that came with the program and that you had started something from.
  - A package of your own that brought blueprints loads, with nothing of
    them run, and `mw apply` of one of them is refused (*there is no
    behaviour called …*): write it again with behaviours
    (`behaviours:` in its manifest, [extensions.md](extensions.md)).

If something you rely on did not carry, keep 0.1.0 with the copy of the
data folder made before 0.2.0 first ran, or start 0.2.0 on a new data
folder (`mw up --profile <name>`) beside it.
>>>>>>> 1bcc9931 (The notes of 0.2.0 say what it is (behaviours in place of blueprints, settings as rows and files, a card's own review, how a stage merges, the trackers, what went with the language) and what carries from 0.1.0, as played on a factory 0.1.0 made; upgrading.md says it too)
