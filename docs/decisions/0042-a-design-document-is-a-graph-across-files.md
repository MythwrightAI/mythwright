# 0042: A design document is a graph across files

## Status

proposed

## Date

2026-12-13

## Context

A project's design library is kept today as a file per thing (`design/tokens.json`, `components/<name>.json`,
`screens/<name>.json`, `canvas.json`), each naming the others by name ([design.md](../working/design.md)). Nothing
knows who names a token or a component, so a rename touches every file that names it, and a blueprint cannot ask
what a change leaves to draw again.

The owner, 2026-12-13, asked how a design document should be stored so that people, agents and blueprints can
all work on it. They leant to a graph across files and wanted the difference observed: "being able to observe the
difference will be helpful", with the experiment "available in mythwright for other users to see" and an entry
here. The experiment is [examples/design-storage](../../examples/design-storage/README.md); one run's figures are
its [RESULTS.md](../../examples/design-storage/RESULTS.md).

## Decision

Proposed, to be accepted or rewritten once the figures are read:

- **A design document is a graph whose nodes are kept across files.** Each file holds one thing (a component,
  a screen, the tokens) and the subgraph under it.
- **What one file names in another, it names by stable id.** Those references are the graph's edges. A thing's
  name is a field inside its file, so a rename changes one file.
- **The graph is put together in memory as the document is opened,** with who names each thing beside it, so a
  change marks its own file's nodes changed and only their dependents are drawn again.
- **A file per component or screen** (C1). Not a file per layer group, nor a file per page.
- **A change that spans files lands whole,** and the graph says which changes span files before anything is
  written.

## Reasons

From one run of the experiment (generated documents of about 60, 450 and 4,700 nodes; figures exact unless timed):

- **A rename is one file.** Under C a component renamed is a one-file change of four diff lines; under B it was 9
  files at the app size and 21 at the large, after reading every file to find them.
- **Merges keep meaning.** A rename on one branch beside a new use on another merged cleanly in every layout, and
  under B left a dangling name every time (12 of 12 failed the check). Two branches each adding a screen merged
  cleanly under C1 and C2, and conflicted every time under A, B and C3.
- **What depends on a change is asked, not searched.** Finding a token's dependents walked 239 graph entries under
  A and C at the large size, and every one of 4,983 nodes under B.
- **An edit writes what it changed.** A token's new value wrote 10 KB under C1 and the whole 944 KB document under
  A; 500 edits wrote 2.7 MB under C1 and 480 MB under A.
- **Opening one screen reads that screen.** 13 files and 38 KB under C1; the whole document under A, about thirty
  times as long; 350 KB under C3.
- **Paths say what changed.** Every diff of C1 names the thing it changed in its path; no diff of A does, and B's
  renames spread over every file that names the thing.

## Alternatives considered

- **A, one graph in one file**, as the owner's earlier editor kept it. It packs smallest in git (324 KB against C1's
  460 KB after 500 edits at the large size) and its diffs are shortest, one line a node. It lost because every
  edit rewrites the whole document, opening one screen reads all of it, two branches that each add anything
  conflict at its end, and a file put back undoes everybody's work since.
- **B, a file per thing with no graph**, the library today. It reads and writes as little as C1 for most edits. It
  lost on what names do: a rename is many files and needs binding, a merge leaves dangling names, and a question
  about dependents reads the whole document.
- **C2, a file per layer group.** It had the fewest undo collisions between two editors (10 against 12 of 28 at
  the large size). It lost on cost: three times the files, the slowest open, and a node moved between groups or a
  screen added writes several files.
- **C3, a file per page.** Fewest files. It lost because a page's file is shared by everyone working on that page:
  two new screens on one page conflicted every time, and opening one screen read a whole page.

## Consequences

- The library's files change form: references by id where they are by name now, and an id in each file. The
  program's checks (`design::library`), its renderer and the Design page read the new form, and a library of the
  form of today is carried to it once.
- A change of several files needs binding: `design.land` and the file routes land such a change whole, each file
  still kept in the history. The experiment's stand-in for this is an intent file a reader honours.
- Undo is node by node, in every layout: putting back a file undid another person's edit in 10 to 28 of 28 rounds,
  and node by node in none. The program's undo of a design file (`design::merged::undone`) is already so; a run's
  change of several files needs the same across its files.
- Two things on two branches may take one name and merge cleanly: under C the files do not collide, and the check
  refuses the merged library instead (every time in session 3). Names stay unique by that check.
- An agent edits ids it does not choose. The experiment's session 7 measures whether agents manage the form; one
  run with the built-in assistant measured only the plumbing.

## Where it lives

- `examples/design-storage/`: the experiment, its blueprints (`design-storage-land.js`, `design-storage-redraw.js`,
  `design-storage-check.js`), its pipeline (`design-storage.toml`) and its programs (`bench/`); RESULTS.md.
- `crates/api/tests/suite/designstored.rs`: the experiment's blueprints held to what its README says.
- Once accepted: `crates/design` (`library`, `tree`, `instance`, `merged`, `history`), `ui/src/design*.ts`, and
  [design.md](../working/design.md).
