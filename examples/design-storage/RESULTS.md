# Design storage: what one run found

These are the figures of one run of the experiment ([README.md](README.md)), and what they recommend for
[decision 0042](../../docs/decisions/0042-a-design-document-is-a-graph-across-files.md). Every table below is
`bench/report.mjs` over the run's `results.json`, shortened; the whole of it is at the end.

## The run

| | |
|---|---|
| When | 2026-12-13, from commit `fb9943005` on the `designgraph` branch |
| Where | One Linux machine (WSL2), 32 processors, shared with other work: a load average of 16 to 40 throughout |
| Factory | A factory of its own, built from `release` at `13d37cf6b` (the branch changes no program code), with a scratch home and data, on a port of its own |
| Documents | Seed 1 at every size: page (64 nodes), app (442), large (4,744). Seed 2 at the app size, sessions 1 to 4 |
| Timings | Each the middle of 9 (page, app) or 5 (large) repeats; `±` is half the spread of the slowest and fastest |
| Agents | None but the built-in assistant, so session 7 measured the plumbing and nothing of an agent's work |

**How sure each figure is.** Counts (files, nodes, lines, conflicts, wrong undos) are exact for a seed, and seed 2
gave the same picture: every count that decides anything below moved by at most a few, and none changed sides.
Times are not. At the page and app sizes every edit takes under 5 ms, and a figure moved by half or more between
seeds: those are noise and are not read here. At the large size the gaps are several times the spread.

## 1. Edits, opening and drawing again

The large document (4,744 nodes):

| | A | B | C1 | C2 | C3 |
|---|---:|---:|---:|---:|---:|
| Files, and their size | 1, 944 KB | 292, 1,442 KB | 341, 1,469 KB | 973, 1,227 KB | 51, 1,721 KB |
| Open the whole document | 17 ms (±21%) | 13 ms (±21%) | 17 ms (±36%) | 31 ms (±13%) | 14 ms (±76%) |
| Open one screen: files, read, time | 1, 944 KB, 9.5 ms | 13, 35 KB, 0.30 ms | 13, 38 KB, 0.30 ms | 18, 36 KB, 0.29 ms | 17, 350 KB, 1.7 ms |
| A token's value: written | 944 KB | 9 KB | 10 KB | 10 KB | 10 KB |
| A token's value: nodes looked at to know what to draw | 239 | 4,983 | 239 | 239 | 239 |
| A token renamed: files written | 1 | 45 | 1 | 1 | 1 |
| A component renamed: files written | 1 | 21, after reading 290 | 1 | 1 | 1 |
| A node moved to another group: files written | 1 | 1 | 1 | 2 | 1 |
| A screen added: files written | 1 | 2 | 1 | 5 | 1 |
| A token's value, whole edit | 37 ms (±7%) | 18 ms (±74%) | 16 ms (±31%) | 25 ms (±20%) | 17 ms (±20%) |

What depends on a change is the same everywhere (126 units, 11,682 nodes drawn for the token), since it is one
document. What differs is finding it out: the graph walks 239 entries, and B reads all 4,983 nodes. On this
machine that walk is a millisecond or two of an edit's 16 to 37 ms, most of which is drawing again. A, the
slowest, is the one that writes the whole 944 KB for every edit.

## 2. Undo and redo, a person and an agent in turn

Each round a person edits, an agent edits (half the time in the same screen or component), and the person undoes
then redoes their own edit. A round where both changed the same field is left out. Wrong undos, of the rounds:

| | A | B | C1 | C2 | C3 |
|---|---:|---:|---:|---:|---:|
| App: files put back | 56 of 56 | 22 of 56 | 22 of 56 | 19 of 56 | 22 of 56 |
| App: `git revert` of the person's commit | 0, 2 not revertable | 0, 1 not | 0, 1 not | 0, 1 not | 0, 1 not |
| App: node by node | 0 | 0 | 0 | 0 | 0 |
| Large: files put back | 28 of 28 | 12 of 28 | 12 of 28 | 10 of 28 | 12 of 28 |
| Large: node by node | 0 | 0 | 0 | 0 | 0 |

Putting back the files an edit wrote is wrong whenever the other editor wrote one of them since: always under A,
and in a third to two fifths of rounds otherwise. A merge of three versions (git's, or node by node as the
program's own undo of a design file does) was right in every layout. The layout decides how often the simple undo
is wrong; it does not make a right undo possible or impossible.

## 3. Two branches merged

The app document, 12 trials each; how many merges conflicted, and of the clean ones how many check:

| | A | B | C1 | C2 | C3 |
|---|---:|---:|---:|---:|---:|
| Different things | 0 conflicted | 0 | 0 | 0 | 0 |
| The same screen, other nodes | 2 conflicted | 0 | 0 | 0 | 0 |
| Both add a screen | 12 conflicted | 12 | 0, 12 check | 0, 12 check | 12 |
| Both add a screen of one name | 12 conflicted | 12 | 0, none check | 0, none check | 12 |
| The same node, the same field | 12 conflicted | 12 | 12 | 12 | 12 |
| A rename beside a new use | 0, 12 check | 0, **none check** | 0, 12 check | 0, 12 check | 0, 12 check |

Under B a rename on one branch and a new instance on the other merge with no conflict and leave the instance
naming a component that is gone. Under C two screens added on two branches merge cleanly; given one name they
still merge, and the check refuses the result, so the conflict moves from git to the check. The large document
gave the same in 6 trials each.

## 4. What git keeps

The large document. Diff lines of each edit, and whether every path it changes names what changed:

| | A | B | C1 | C2 | C3 |
|---|---:|---:|---:|---:|---:|
| A token's value | 2, no | 2, yes | 2, yes | 2, yes | 2, yes |
| A token renamed | 2, no | 102, no | 2, yes | 2, yes | 2, yes |
| A node moved | 6, no | 24, yes | 24, yes | 24, yes | 24, no |
| A component renamed | 2, no | 42, no | 4, yes | 4, yes | 4, no |
| A screen added | 75, no | 316, yes | 317, yes | 329, yes | 317, yes |

After 500 edits, each a commit:

| | A | B | C1 | C2 | C3 |
|---|---:|---:|---:|---:|---:|
| App: written | 55 MB | 1.6 MB | 1.5 MB | 1.1 MB | 12 MB |
| App: repository, loose, then packed | 14.5 MB, 191 KB | 10.3 MB, 267 KB | 8.0 MB, 275 KB | 9.1 MB, 306 KB | 8.1 MB, 233 KB |
| Large: written | 480 MB | 3.8 MB | 2.7 MB | 1.4 MB | 14.6 MB |
| Large: repository, loose, then packed | 90 MB, 324 KB | 11.6 MB, 427 KB | 10.9 MB, 460 KB | 14.9 MB, 610 KB | 9.0 MB, 365 KB |

A writes the most and packs the smallest, since git packs a whole file against its last version well. Its lines
are one node each, which also keeps its diffs short. Its paths never say what changed.

## 5. A change of several files, the daemon stopped and started part way

The app document, through the factory: each file a step of `design-storage-land`, the daemon stopped with `mw down`
and started again after half the files, then told to go on.

| | A | B | C1 | C2 | C3 |
|---|---:|---:|---:|---:|---:|
| A component renamed: files it spans | 1 | 9 (8 written, 1 removed) | 1 | 1 | 1 |
| Known from the graph which files, or files read to know | graph | 52 read | graph | graph | graph |
| Its four screens' instances swapped: files | 1 | 4, 12 read | 4 | 5 | 2 |
| A sweep restyling 40 components: files | 1 | 40 | 40 | 40 | 4 |
| A reader part way, files as they are: some of each | | yes | yes | yes | yes |
| A reader part way, honouring the intent: some of each | | no | no | no | no |
| Whole at the end, every run | yes | yes | yes | yes | yes |
| Steps run again after the restart | 0 | 0 | 0 | 0 | 0 |
| Each file's change recorded as an event of its own | 1 of 1 | all | all | all | all |

Every run was taken up where it stopped, no step done twice, and each file's change recorded on its own: under B
also in the design's history through the run (8, 4 and 40 changes). Every multi-file change was seen half done by
a reader of the files as they are, and none by a reader that honours the stand-in's intent file. The graph told
which files each change spans without reading any; B read 52 files to find a rename's and 12 to find a swap's.

## 6. A token changed, a blueprint draws again what depends on it

The app document; one step asks, then one step draws and exports each unit (`design-storage-redraw`):

| | A, C1, C2, C3 | B, drawing every unit | B, reading every file to find |
|---|---:|---:|---:|
| Units drawn and exported | 26 | 52 | 26 |
| Steps | 27 | 53 | 27 |
| Files written, each recorded as an event | 26 | 52 | 26 |
| Time of the run | 633 to 716 ms | 1,210 ms | 757 ms |

A step is a process of its own, so the times are mostly starting Node and opening the document in each; read them
as steps, not as how fast anything draws. Under B with nothing to ask, the blueprint draws twice what it needs.

## 7. Agents given the tasks as cards

The four tasks went as cards to the factory's fleet for each layout, 20 cards. The factory had no agent but the
built-in assistant, which left every card for a person in one turn of about 2 seconds (the session looks every 2
seconds). So no task was done in any layout, every document still passed the program's `design.check` unchanged,
and every task's own test failed. This measured that the cards are set, waited for, judged and recorded; it says
nothing of how an agent manages each layout. A factory with a real agent gives the figures this session is for.

## Recommendation

**C1: a graph across files, a file per component or screen, references by stable id.** It is the only entrant
that has no column it loses badly in:

- A rename is one file, four diff lines, with no binding needed and nothing to search; under B it is 9 to 21
  files, read the whole document to find, and a merge beside it leaves a dangling name every time.
- What depends on a change comes from the graph (239 entries against 4,983), so a blueprint draws only the 26
  units a token touches, where B draws all 52 or reads every file.
- Each edit writes its own file (10 KB for a token's value against A's 944 KB), opening one screen reads that
  screen (38 KB against A's 944 KB and C3's 350 KB), and every path in a diff names what changed.
- Two branches adding screens merge cleanly, where A, B and C3 conflict every time.

C2 cut the undo collisions a little (19 of 56 against 22) for three times the files, the slowest open and several
files for ordinary edits; that is not worth it. C3 shares a page's file among everyone on that page, with A's merge
conflicts and a heavy open. A packs best in git, which is its one clear win.

Three things hold whichever layout is chosen, and are cards rather than reasons to choose:

- Changes of several files remain (a swap, a sweep), and a reader saw each half done. They need binding: the
  graph says which changes span files, and `design.land` should land those whole.
- Undo has to be a merge (node by node, or of three versions), never putting back a file.
- With ids, names stop colliding in git, so the check is what keeps them unique.

What is not known yet: how agents manage ids they did not choose. Session 7 on a factory with real agents is the
figure to get before 0042 is accepted.

## Every figure of the run

The whole of `bench/report.mjs` over the run, a table per session and size.

### 1. Edits, opening and drawing again (page)

| Measure | Unit | A | B | C1 | C2 | C3 |
|---|---|---:|---:|---:|---:|---:|
| document files | files | 1 | 6 | 7 | 10 | 3 |
| document size | KB | 11 | 13 | 15 | 13 | 17 |
| load | ms | 0.76 (±162%) | 0.60 (±172%) | 0.79 (±64%) | 0.81 (±96%) | 0.20 (±112%) |
| open one screen | ms | 0.07 (±131%) | 0.09 (±296%) | 0.10 (±330%) | 0.18 (±117%) | 0.14 (±187%) |
| open one screen: files read | files | 1 | 4 | 4 | 7 | 3 |
| open one screen: read | KB | 11 | 11 | 12 | 11 | 17 |
| token-value: time | ms | 0.78 (±101%) | 0.59 (±102%) | 0.41 (±109%) | 0.71 (±323%) | 0.42 (±71%) |
| token-value: files written | files | 1 | 1 | 1 | 1 | 1 |
| token-value: written | KB | 11 | 2.90 | 3.70 | 3.70 | 3.70 |
| token-value: units drawn again | units | 3 | 3 | 3 | 3 | 3 |
| token-value: nodes drawn again | nodes | 65 | 65 | 65 | 65 | 65 |
| token-value: nodes looked at to know | nodes | 8 | 72 | 8 | 8 | 8 |
| token-rename: time | ms | 0.64 (±90%) | 1.24 (±56%) | 0.38 (±41%) | 0.38 (±70%) | 0.60 (±68%) |
| token-rename: files written | files | 1 | 4 | 1 | 1 | 1 |
| token-rename: written | KB | 11 | 12 | 3.70 | 3.70 | 3.70 |
| token-rename: units drawn again | units | 3 | 3 | 3 | 3 | 3 |
| token-rename: nodes drawn again | nodes | 65 | 65 | 65 | 65 | 65 |
| token-rename: nodes looked at to know | nodes | 8 | 72 | 8 | 8 | 8 |
| node-move: time | ms | 1.12 (±94%) | 0.78 (±34%) | 0.63 (±139%) | 0.53 (±100%) | 0.48 (±80%) |
| node-move: files written | files | 1 | 1 | 1 | 2 | 1 |
| node-move: written | KB | 11 | 5.60 | 5.80 | 3 | 6.90 |
| node-move: units drawn again | units | 1 | 1 | 1 | 1 | 1 |
| node-move: nodes drawn again | nodes | 43 | 43 | 43 | 43 | 43 |
| node-move: nodes looked at to know | nodes | 0 | 64 | 0 | 0 | 0 |
| component-edit: time | ms | 0.90 (±112%) | 0.63 (±88%) | 0.79 (±62%) | 0.47 (±61%) | 0.57 (±97%) |
| component-edit: files written | files | 1 | 1 | 1 | 1 | 1 |
| component-edit: written | KB | 11 | 1.60 | 1.70 | 1.70 | 6 |
| component-edit: units drawn again | units | 3 | 3 | 3 | 3 | 3 |
| component-edit: nodes drawn again | nodes | 65 | 65 | 65 | 65 | 65 |
| component-edit: nodes looked at to know | nodes | 4 | 68 | 4 | 4 | 4 |
| add-screen: time | ms | 2.02 (±61%) | 1.03 (±43%) | 0.58 (±78%) | 0.67 (±112%) | 0.82 (±84%) |
| add-screen: files written | files | 1 | 2 | 1 | 5 | 1 |
| add-screen: written | KB | 15 | 7.50 | 7.10 | 5.60 | 15 |
| add-screen: units drawn again | units | 1 | 1 | 1 | 1 | 1 |
| add-screen: nodes drawn again | nodes | 119 | 119 | 119 | 119 | 119 |
| add-screen: nodes looked at to know | nodes | 0 | 89 | 0 | 0 | 0 |
| component-rename: time | ms | 0.86 (±78%) | 0.46 (±240%) | 0.45 (±64%) | 0.40 (±95%) | 0.51 (±68%) |
| component-rename: files written | files | 1 | 5 | 1 | 1 | 1 |
| component-rename: written | KB | 11 | 9.60 | 1.70 | 1.70 | 6 |
| component-rename: units drawn again | units | 3 | 3 | 3 | 3 | 3 |
| component-rename: nodes drawn again | nodes | 65 | 65 | 65 | 65 | 65 |
| component-rename: nodes looked at to know | nodes | 4 | 68 | 4 | 4 | 4 |
| token-rename: files read to find who names it | files |  | 4 |  |  |  |
| component-rename: files read to find who names it | files |  | 4 |  |  |  |

### 1. Edits, opening and drawing again (app)

| Measure | Unit | A | B | C1 | C2 | C3 |
|---|---|---:|---:|---:|---:|---:|
| document files | files | 1 | 54 | 60 | 100 | 8 |
| document size | KB | 95 | 131 | 136 | 123 | 160 |
| load | ms | 2.18 (±62%) | 2.53 (±84%) | 2.82 (±25%) | 3.11 (±40%) | 1.39 (±74%) |
| open one screen | ms | 0.93 (±47%) | 0.20 (±79%) | 0.21 (±173%) | 0.16 (±82%) | 0.46 (±47%) |
| open one screen: files read | files | 1 | 10 | 10 | 13 | 6 |
| open one screen: read | KB | 95 | 20 | 23 | 22 | 108 |
| token-value: time | ms | 3.68 (±105%) | 2.70 (±54%) | 1.57 (±74%) | 1.68 (±81%) | 1.24 (±41%) |
| token-value: files written | files | 1 | 1 | 1 | 1 | 1 |
| token-value: written | KB | 95 | 4.90 | 5.90 | 5.90 | 5.90 |
| token-value: units drawn again | units | 26 | 26 | 26 | 26 | 26 |
| token-value: nodes drawn again | nodes | 786 | 786 | 786 | 786 | 786 |
| token-value: nodes looked at to know | nodes | 47 | 489 | 47 | 47 | 47 |
| token-rename: time | ms | 4.63 (±55%) | 3.49 (±51%) | 1.68 (±44%) | 1.60 (±38%) | 1.05 (±99%) |
| token-rename: files written | files | 1 | 18 | 1 | 1 | 1 |
| token-rename: written | KB | 95 | 52 | 5.90 | 5.90 | 5.90 |
| token-rename: units drawn again | units | 26 | 26 | 26 | 26 | 26 |
| token-rename: nodes drawn again | nodes | 786 | 786 | 786 | 786 | 786 |
| token-rename: nodes looked at to know | nodes | 47 | 489 | 47 | 47 | 47 |
| node-move: time | ms | 3.19 (±51%) | 1.01 (±31%) | 0.58 (±44%) | 1.12 (±48%) | 0.75 (±47%) |
| node-move: files written | files | 1 | 1 | 1 | 2 | 1 |
| node-move: written | KB | 95 | 4.40 | 4.60 | 2.30 | 25 |
| node-move: units drawn again | units | 1 | 1 | 1 | 1 | 1 |
| node-move: nodes drawn again | nodes | 56 | 56 | 56 | 56 | 56 |
| node-move: nodes looked at to know | nodes | 0 | 442 | 0 | 0 | 0 |
| component-edit: time | ms | 3.35 (±39%) | 1.41 (±84%) | 1.01 (±44%) | 1.37 (±78%) | 1.20 (±142%) |
| component-edit: files written | files | 1 | 1 | 1 | 1 | 1 |
| component-edit: written | KB | 95 | 1.60 | 1.70 | 1.70 | 20 |
| component-edit: units drawn again | units | 7 | 7 | 7 | 7 | 7 |
| component-edit: nodes drawn again | nodes | 373 | 373 | 373 | 373 | 373 |
| component-edit: nodes looked at to know | nodes | 7 | 449 | 7 | 7 | 7 |
| add-screen: time | ms | 1.69 (±84%) | 1.06 (±28%) | 0.67 (±221%) | 0.92 (±23%) | 0.85 (±35%) |
| add-screen: files written | files | 1 | 2 | 1 | 5 | 1 |
| add-screen: written | KB | 99 | 12 | 7.10 | 5.60 | 34 |
| add-screen: units drawn again | units | 1 | 1 | 1 | 1 | 1 |
| add-screen: nodes drawn again | nodes | 99 | 99 | 99 | 99 | 99 |
| add-screen: nodes looked at to know | nodes | 0 | 467 | 0 | 0 | 0 |
| component-rename: time | ms | 2.81 (±90%) | 2.69 (±43%) | 0.94 (±86%) | 1.06 (±55%) | 1.15 (±87%) |
| component-rename: files written | files | 1 | 9 | 1 | 1 | 1 |
| component-rename: written | KB | 95 | 40 | 1.70 | 1.70 | 20 |
| component-rename: units drawn again | units | 7 | 7 | 7 | 7 | 7 |
| component-rename: nodes drawn again | nodes | 373 | 373 | 373 | 373 | 373 |
| component-rename: nodes looked at to know | nodes | 7 | 449 | 7 | 7 | 7 |
| token-rename: files read to find who names it | files |  | 52 |  |  |  |
| component-rename: files read to find who names it | files |  | 52 |  |  |  |

### 1. Edits, opening and drawing again (large)

| Measure | Unit | A | B | C1 | C2 | C3 |
|---|---|---:|---:|---:|---:|---:|
| document files | files | 1 | 292 | 341 | 973 | 51 |
| document size | KB | 944 | 1442 | 1469 | 1227 | 1721 |
| load | ms | 17 (±21%) | 13 (±21%) | 17 (±36%) | 31 (±13%) | 14 (±76%) |
| open one screen | ms | 9.54 (±47%) | 0.30 (±48%) | 0.30 (±62%) | 0.29 (±38%) | 1.68 (±91%) |
| open one screen: files read | files | 1 | 13 | 13 | 18 | 17 |
| open one screen: read | KB | 944 | 35 | 38 | 36 | 350 |
| token-value: time | ms | 37 (±7%) | 18 (±74%) | 16 (±31%) | 25 (±20%) | 17 (±20%) |
| token-value: files written | files | 1 | 1 | 1 | 1 | 1 |
| token-value: written | KB | 944 | 9.20 | 10 | 10 | 10 |
| token-value: units drawn again | units | 126 | 126 | 126 | 126 | 126 |
| token-value: nodes drawn again | nodes | 11682 | 11682 | 11682 | 11682 | 11682 |
| token-value: nodes looked at to know | nodes | 239 | 4983 | 239 | 239 | 239 |
| token-rename: time | ms | 42 (±17%) | 22 (±8%) | 14 (±31%) | 22 (±18%) | 16 (±18%) |
| token-rename: files written | files | 1 | 45 | 1 | 1 | 1 |
| token-rename: written | KB | 944 | 287 | 10 | 10 | 10 |
| token-rename: units drawn again | units | 126 | 126 | 126 | 126 | 126 |
| token-rename: nodes drawn again | nodes | 11682 | 11682 | 11682 | 11682 | 11682 |
| token-rename: nodes looked at to know | nodes | 239 | 4983 | 239 | 239 | 239 |
| node-move: time | ms | 22 (±42%) | 5.30 (±30%) | 3.66 (±23%) | 11 (±26%) | 4.87 (±24%) |
| node-move: files written | files | 1 | 1 | 1 | 2 | 1 |
| node-move: written | KB | 944 | 9.80 | 10 | 2.80 | 42 |
| node-move: units drawn again | units | 1 | 1 | 1 | 1 | 1 |
| node-move: nodes drawn again | nodes | 116 | 116 | 116 | 116 | 116 |
| node-move: nodes looked at to know | nodes | 0 | 4744 | 0 | 0 | 0 |
| component-edit: time | ms | 32 (±19%) | 16 (±31%) | 16 (±35%) | 22 (±26%) | 23 (±24%) |
| component-edit: files written | files | 1 | 1 | 1 | 1 | 1 |
| component-edit: written | KB | 944 | 1.60 | 1.70 | 1.70 | 19 |
| component-edit: units drawn again | units | 80 | 80 | 80 | 80 | 80 |
| component-edit: nodes drawn again | nodes | 8373 | 8373 | 8373 | 8373 | 8373 |
| component-edit: nodes looked at to know | nodes | 105 | 4849 | 105 | 105 | 105 |
| add-screen: time | ms | 27 (±12%) | 7.21 (±50%) | 4.39 (±33%) | 13 (±33%) | 5.03 (±48%) |
| add-screen: files written | files | 1 | 2 | 1 | 5 | 1 |
| add-screen: written | KB | 949 | 38 | 7.10 | 5.60 | 52 |
| add-screen: units drawn again | units | 1 | 1 | 1 | 1 | 1 |
| add-screen: nodes drawn again | nodes | 107 | 107 | 107 | 107 | 107 |
| add-screen: nodes looked at to know | nodes | 0 | 4769 | 0 | 0 | 0 |
| component-rename: time | ms | 24 (±9%) | 19 (±20%) | 15 (±555%) | 20 (±25%) | 13 (±42%) |
| component-rename: files written | files | 1 | 21 | 1 | 1 | 1 |
| component-rename: written | KB | 944 | 175 | 1.70 | 1.70 | 19 |
| component-rename: units drawn again | units | 80 | 80 | 80 | 80 | 80 |
| component-rename: nodes drawn again | nodes | 8373 | 8373 | 8373 | 8373 | 8373 |
| component-rename: nodes looked at to know | nodes | 105 | 4849 | 105 | 105 | 105 |
| token-rename: files read to find who names it | files |  | 290 |  |  |  |
| component-rename: files read to find who names it | files |  | 290 |  |  |  |

### 2. Undo and redo, a person and an agent in turn (page)

| Measure | Unit | A | B | C1 | C2 | C3 |
|---|---|---:|---:|---:|---:|---:|
| rounds | rounds | 55 | 55 | 55 | 55 | 55 |
| rounds where both wrote one file | rounds | 55 | 24 | 24 | 22 | 29 |
| wrong undos, files put back | undos | 53 | 24 | 24 | 22 | 29 |
| wrong redos, files put back | redos | 53 | 24 | 24 | 22 | 29 |
| undos git could not revert | undos | 2 | 0 | 0 | 0 | 0 |
| wrong undos, git revert | undos | 0 | 0 | 0 | 0 | 0 |
| wrong undos, node by node | undos | 0 | 0 | 0 | 0 | 0 |
| wrong redos, node by node | redos | 0 | 0 | 0 | 0 | 0 |
| rounds left out (same field) | rounds | 5 | 5 | 5 | 5 | 5 |

### 2. Undo and redo, a person and an agent in turn (app)

| Measure | Unit | A | B | C1 | C2 | C3 |
|---|---|---:|---:|---:|---:|---:|
| rounds | rounds | 56 | 56 | 56 | 56 | 56 |
| rounds where both wrote one file | rounds | 56 | 22 | 22 | 19 | 22 |
| wrong undos, files put back | undos | 56 | 22 | 22 | 19 | 22 |
| wrong redos, files put back | redos | 56 | 22 | 22 | 19 | 22 |
| undos git could not revert | undos | 2 | 1 | 1 | 1 | 1 |
| wrong undos, git revert | undos | 0 | 0 | 0 | 0 | 0 |
| wrong undos, node by node | undos | 0 | 0 | 0 | 0 | 0 |
| wrong redos, node by node | redos | 0 | 0 | 0 | 0 | 0 |
| rounds left out (same field) | rounds | 4 | 4 | 4 | 4 | 4 |

### 2. Undo and redo, a person and an agent in turn (large)

| Measure | Unit | A | B | C1 | C2 | C3 |
|---|---|---:|---:|---:|---:|---:|
| rounds | rounds | 28 | 28 | 28 | 28 | 28 |
| rounds where both wrote one file | rounds | 28 | 12 | 12 | 10 | 12 |
| wrong undos, files put back | undos | 28 | 12 | 12 | 10 | 12 |
| wrong redos, files put back | redos | 28 | 12 | 12 | 10 | 12 |
| undos git could not revert | undos | 1 | 0 | 0 | 0 | 0 |
| wrong undos, git revert | undos | 0 | 0 | 0 | 0 | 0 |
| wrong undos, node by node | undos | 0 | 0 | 0 | 0 | 0 |
| wrong redos, node by node | redos | 0 | 0 | 0 | 0 | 0 |
| rounds left out (same field) | rounds | 2 | 2 | 2 | 2 | 2 |

### 3. Two branches merged (page)

| Measure | Unit | A | B | C1 | C2 | C3 |
|---|---|---:|---:|---:|---:|---:|
| different things: merges that conflicted | of trials | 0 of 12 | 0 of 12 | 0 of 12 | 0 of 12 | 0 of 12 |
| different things: files in conflict | files | 0 | 0 | 0 | 0 | 0 |
| different things: clean merges that check | of trials | 12 of 12 | 12 of 12 | 12 of 12 | 12 of 12 | 12 of 12 |
| different things: clean merges that are both edits | of trials | 12 of 12 | 12 of 12 | 12 of 12 | 12 of 12 | 12 of 12 |
| same screen, other nodes: merges that conflicted | of trials | 0 of 12 | 0 of 12 | 0 of 12 | 0 of 12 | 0 of 12 |
| same screen, other nodes: files in conflict | files | 0 | 0 | 0 | 0 | 0 |
| same screen, other nodes: clean merges that check | of trials | 12 of 12 | 12 of 12 | 12 of 12 | 12 of 12 | 12 of 12 |
| same screen, other nodes: clean merges that are both edits | of trials | 12 of 12 | 12 of 12 | 12 of 12 | 12 of 12 | 12 of 12 |
| both add a screen: merges that conflicted | of trials | 12 of 12 | 12 of 12 | 0 of 12 | 0 of 12 | 12 of 12 |
| both add a screen: files in conflict | files | 12 | 12 | 0 | 0 | 12 |
| both add a screen: clean merges that check | of trials | 0 of 0 | 0 of 0 | 12 of 12 | 12 of 12 | 0 of 0 |
| both add a screen: clean merges that are both edits | of trials | 0 of 0 | 0 of 0 | 12 of 12 | 12 of 12 | 0 of 0 |
| both add a screen of one name: merges that conflicted | of trials | 12 of 12 | 12 of 12 | 0 of 12 | 0 of 12 | 12 of 12 |
| both add a screen of one name: files in conflict | files | 12 | 24 | 0 | 0 | 12 |
| both add a screen of one name: clean merges that check | of trials | 0 of 0 | 0 of 0 | 0 of 12 | 0 of 12 | 0 of 0 |
| both add a screen of one name: clean merges that are both edits | of trials | 0 of 0 | 0 of 0 | 0 of 12 | 0 of 12 | 0 of 0 |
| same node, same field: merges that conflicted | of trials | 12 of 12 | 12 of 12 | 12 of 12 | 12 of 12 | 12 of 12 |
| same node, same field: files in conflict | files | 12 | 12 | 12 | 12 | 12 |
| same node, same field: clean merges that check | of trials | 0 of 0 | 0 of 0 | 0 of 0 | 0 of 0 | 0 of 0 |
| same node, same field: clean merges that are both edits | of trials | 0 of 0 | 0 of 0 | 0 of 0 | 0 of 0 | 0 of 0 |
| rename beside a new use: merges that conflicted | of trials | 0 of 12 | 0 of 12 | 0 of 12 | 0 of 12 | 0 of 12 |
| rename beside a new use: files in conflict | files | 0 | 0 | 0 | 0 | 0 |
| rename beside a new use: clean merges that check | of trials | 12 of 12 | 0 of 12 | 12 of 12 | 12 of 12 | 12 of 12 |
| rename beside a new use: clean merges that are both edits | of trials | 12 of 12 | 0 of 12 | 12 of 12 | 12 of 12 | 12 of 12 |

### 3. Two branches merged (app)

| Measure | Unit | A | B | C1 | C2 | C3 |
|---|---|---:|---:|---:|---:|---:|
| different things: merges that conflicted | of trials | 0 of 12 | 0 of 12 | 0 of 12 | 0 of 12 | 0 of 12 |
| different things: files in conflict | files | 0 | 0 | 0 | 0 | 0 |
| different things: clean merges that check | of trials | 12 of 12 | 12 of 12 | 12 of 12 | 12 of 12 | 12 of 12 |
| different things: clean merges that are both edits | of trials | 12 of 12 | 12 of 12 | 12 of 12 | 12 of 12 | 12 of 12 |
| same screen, other nodes: merges that conflicted | of trials | 2 of 12 | 0 of 12 | 0 of 12 | 0 of 12 | 0 of 12 |
| same screen, other nodes: files in conflict | files | 2 | 0 | 0 | 0 | 0 |
| same screen, other nodes: clean merges that check | of trials | 10 of 10 | 12 of 12 | 12 of 12 | 12 of 12 | 12 of 12 |
| same screen, other nodes: clean merges that are both edits | of trials | 10 of 10 | 12 of 12 | 12 of 12 | 12 of 12 | 12 of 12 |
| both add a screen: merges that conflicted | of trials | 12 of 12 | 12 of 12 | 0 of 12 | 0 of 12 | 12 of 12 |
| both add a screen: files in conflict | files | 12 | 12 | 0 | 0 | 12 |
| both add a screen: clean merges that check | of trials | 0 of 0 | 0 of 0 | 12 of 12 | 12 of 12 | 0 of 0 |
| both add a screen: clean merges that are both edits | of trials | 0 of 0 | 0 of 0 | 12 of 12 | 12 of 12 | 0 of 0 |
| both add a screen of one name: merges that conflicted | of trials | 12 of 12 | 12 of 12 | 0 of 12 | 0 of 12 | 12 of 12 |
| both add a screen of one name: files in conflict | files | 12 | 24 | 0 | 0 | 12 |
| both add a screen of one name: clean merges that check | of trials | 0 of 0 | 0 of 0 | 0 of 12 | 0 of 12 | 0 of 0 |
| both add a screen of one name: clean merges that are both edits | of trials | 0 of 0 | 0 of 0 | 0 of 12 | 0 of 12 | 0 of 0 |
| same node, same field: merges that conflicted | of trials | 12 of 12 | 12 of 12 | 12 of 12 | 12 of 12 | 12 of 12 |
| same node, same field: files in conflict | files | 12 | 12 | 12 | 12 | 12 |
| same node, same field: clean merges that check | of trials | 0 of 0 | 0 of 0 | 0 of 0 | 0 of 0 | 0 of 0 |
| same node, same field: clean merges that are both edits | of trials | 0 of 0 | 0 of 0 | 0 of 0 | 0 of 0 | 0 of 0 |
| rename beside a new use: merges that conflicted | of trials | 0 of 12 | 0 of 12 | 0 of 12 | 0 of 12 | 0 of 12 |
| rename beside a new use: files in conflict | files | 0 | 0 | 0 | 0 | 0 |
| rename beside a new use: clean merges that check | of trials | 12 of 12 | 0 of 12 | 12 of 12 | 12 of 12 | 12 of 12 |
| rename beside a new use: clean merges that are both edits | of trials | 12 of 12 | 0 of 12 | 12 of 12 | 12 of 12 | 12 of 12 |

### 3. Two branches merged (large)

| Measure | Unit | A | B | C1 | C2 | C3 |
|---|---|---:|---:|---:|---:|---:|
| different things: merges that conflicted | of trials | 0 of 6 | 0 of 6 | 0 of 6 | 0 of 6 | 0 of 6 |
| different things: files in conflict | files | 0 | 0 | 0 | 0 | 0 |
| different things: clean merges that check | of trials | 6 of 6 | 6 of 6 | 6 of 6 | 6 of 6 | 6 of 6 |
| different things: clean merges that are both edits | of trials | 6 of 6 | 6 of 6 | 6 of 6 | 6 of 6 | 6 of 6 |
| same screen, other nodes: merges that conflicted | of trials | 1 of 6 | 0 of 6 | 0 of 6 | 0 of 6 | 0 of 6 |
| same screen, other nodes: files in conflict | files | 1 | 0 | 0 | 0 | 0 |
| same screen, other nodes: clean merges that check | of trials | 5 of 5 | 6 of 6 | 6 of 6 | 6 of 6 | 6 of 6 |
| same screen, other nodes: clean merges that are both edits | of trials | 5 of 5 | 6 of 6 | 6 of 6 | 6 of 6 | 6 of 6 |
| both add a screen: merges that conflicted | of trials | 6 of 6 | 6 of 6 | 0 of 6 | 0 of 6 | 6 of 6 |
| both add a screen: files in conflict | files | 6 | 6 | 0 | 0 | 6 |
| both add a screen: clean merges that check | of trials | 0 of 0 | 0 of 0 | 6 of 6 | 6 of 6 | 0 of 0 |
| both add a screen: clean merges that are both edits | of trials | 0 of 0 | 0 of 0 | 6 of 6 | 6 of 6 | 0 of 0 |
| both add a screen of one name: merges that conflicted | of trials | 6 of 6 | 6 of 6 | 0 of 6 | 0 of 6 | 6 of 6 |
| both add a screen of one name: files in conflict | files | 6 | 12 | 0 | 0 | 6 |
| both add a screen of one name: clean merges that check | of trials | 0 of 0 | 0 of 0 | 0 of 6 | 0 of 6 | 0 of 0 |
| both add a screen of one name: clean merges that are both edits | of trials | 0 of 0 | 0 of 0 | 0 of 6 | 0 of 6 | 0 of 0 |
| same node, same field: merges that conflicted | of trials | 6 of 6 | 6 of 6 | 6 of 6 | 6 of 6 | 6 of 6 |
| same node, same field: files in conflict | files | 6 | 6 | 6 | 6 | 6 |
| same node, same field: clean merges that check | of trials | 0 of 0 | 0 of 0 | 0 of 0 | 0 of 0 | 0 of 0 |
| same node, same field: clean merges that are both edits | of trials | 0 of 0 | 0 of 0 | 0 of 0 | 0 of 0 | 0 of 0 |
| rename beside a new use: merges that conflicted | of trials | 0 of 6 | 0 of 6 | 0 of 6 | 0 of 6 | 0 of 6 |
| rename beside a new use: files in conflict | files | 0 | 0 | 0 | 0 | 0 |
| rename beside a new use: clean merges that check | of trials | 6 of 6 | 0 of 6 | 6 of 6 | 6 of 6 | 6 of 6 |
| rename beside a new use: clean merges that are both edits | of trials | 6 of 6 | 0 of 6 | 6 of 6 | 6 of 6 | 6 of 6 |

### 4. What git keeps (page)

| Measure | Unit | A | B | C1 | C2 | C3 |
|---|---|---:|---:|---:|---:|---:|
| token-value: diff lines | lines | 2 | 2 | 2 | 2 | 2 |
| token-value: diff hunks | hunks | 1 | 1 | 1 | 1 | 1 |
| token-value: paths name what changed | yes=1 | 0 | 1 | 1 | 1 | 1 |
| token-rename: diff lines | lines | 2 | 8 | 2 | 2 | 2 |
| token-rename: diff hunks | hunks | 1 | 4 | 1 | 1 | 1 |
| token-rename: paths name what changed | yes=1 | 0 | 0 | 1 | 1 | 1 |
| node-move: diff lines | lines | 6 | 24 | 24 | 24 | 24 |
| node-move: diff hunks | hunks | 2 | 2 | 2 | 2 | 2 |
| node-move: paths name what changed | yes=1 | 0 | 1 | 1 | 1 | 0 |
| component-edit: diff lines | lines | 2 | 2 | 2 | 2 | 2 |
| component-edit: diff hunks | hunks | 1 | 1 | 1 | 1 | 1 |
| component-edit: paths name what changed | yes=1 | 0 | 1 | 1 | 1 | 0 |
| add-screen: diff lines | lines | 75 | 316 | 317 | 329 | 317 |
| add-screen: diff hunks | hunks | 2 | 2 | 1 | 5 | 1 |
| add-screen: paths name what changed | yes=1 | 0 | 1 | 1 | 1 | 1 |
| component-rename: diff lines | lines | 2 | 14 | 4 | 4 | 4 |
| component-rename: diff hunks | hunks | 1 | 6 | 1 | 1 | 1 |
| component-rename: paths name what changed | yes=1 | 0 | 0 | 1 | 1 | 0 |
| 500 edits: written | KB | 13039 | 1670 | 1594 | 972 | 10862 |
| 500 edits: repository, loose | KB | 7328 | 9984 | 7704 | 8956 | 8140 |
| 500 edits: repository, packed | KB | 171 | 247 | 246 | 284 | 222 |
| 500 edits: document checks after | yes=1 | 1 | 1 | 1 | 1 | 1 |

### 4. What git keeps (app)

| Measure | Unit | A | B | C1 | C2 | C3 |
|---|---|---:|---:|---:|---:|---:|
| token-value: diff lines | lines | 2 | 2 | 2 | 2 | 2 |
| token-value: diff hunks | hunks | 1 | 1 | 1 | 1 | 1 |
| token-value: paths name what changed | yes=1 | 0 | 1 | 1 | 1 | 1 |
| token-rename: diff lines | lines | 2 | 40 | 2 | 2 | 2 |
| token-rename: diff hunks | hunks | 1 | 19 | 1 | 1 | 1 |
| token-rename: paths name what changed | yes=1 | 0 | 0 | 1 | 1 | 1 |
| node-move: diff lines | lines | 6 | 24 | 24 | 24 | 24 |
| node-move: diff hunks | hunks | 2 | 2 | 2 | 2 | 2 |
| node-move: paths name what changed | yes=1 | 0 | 1 | 1 | 1 | 0 |
| component-edit: diff lines | lines | 2 | 2 | 2 | 2 | 2 |
| component-edit: diff hunks | hunks | 1 | 1 | 1 | 1 | 1 |
| component-edit: paths name what changed | yes=1 | 0 | 1 | 1 | 1 | 0 |
| add-screen: diff lines | lines | 75 | 316 | 317 | 329 | 317 |
| add-screen: diff hunks | hunks | 2 | 2 | 1 | 5 | 1 |
| add-screen: paths name what changed | yes=1 | 0 | 1 | 1 | 1 | 1 |
| component-rename: diff lines | lines | 2 | 20 | 4 | 4 | 4 |
| component-rename: diff hunks | hunks | 1 | 9 | 1 | 1 | 1 |
| component-rename: paths name what changed | yes=1 | 0 | 0 | 1 | 1 | 0 |
| 500 edits: written | KB | 55230 | 1646 | 1532 | 1080 | 12344 |
| 500 edits: repository, loose | KB | 14540 | 10324 | 8032 | 9100 | 8136 |
| 500 edits: repository, packed | KB | 191 | 267 | 275 | 306 | 233 |
| 500 edits: document checks after | yes=1 | 1 | 1 | 1 | 1 | 1 |

### 4. What git keeps (large)

| Measure | Unit | A | B | C1 | C2 | C3 |
|---|---|---:|---:|---:|---:|---:|
| token-value: diff lines | lines | 2 | 2 | 2 | 2 | 2 |
| token-value: diff hunks | hunks | 1 | 1 | 1 | 1 | 1 |
| token-value: paths name what changed | yes=1 | 0 | 1 | 1 | 1 | 1 |
| token-rename: diff lines | lines | 2 | 102 | 2 | 2 | 2 |
| token-rename: diff hunks | hunks | 1 | 51 | 1 | 1 | 1 |
| token-rename: paths name what changed | yes=1 | 0 | 0 | 1 | 1 | 1 |
| node-move: diff lines | lines | 6 | 24 | 24 | 24 | 24 |
| node-move: diff hunks | hunks | 2 | 2 | 2 | 2 | 2 |
| node-move: paths name what changed | yes=1 | 0 | 1 | 1 | 1 | 0 |
| component-edit: diff lines | lines | 2 | 2 | 2 | 2 | 2 |
| component-edit: diff hunks | hunks | 1 | 1 | 1 | 1 | 1 |
| component-edit: paths name what changed | yes=1 | 0 | 1 | 1 | 1 | 0 |
| add-screen: diff lines | lines | 75 | 316 | 317 | 329 | 317 |
| add-screen: diff hunks | hunks | 2 | 2 | 1 | 5 | 1 |
| add-screen: paths name what changed | yes=1 | 0 | 1 | 1 | 1 | 1 |
| component-rename: diff lines | lines | 2 | 42 | 4 | 4 | 4 |
| component-rename: diff hunks | hunks | 1 | 20 | 1 | 1 | 1 |
| component-rename: paths name what changed | yes=1 | 0 | 0 | 1 | 1 | 0 |
| 500 edits: written | KB | 480113 | 3822 | 2692 | 1394 | 14624 |
| 500 edits: repository, loose | KB | 90148 | 11628 | 10896 | 14896 | 9040 |
| 500 edits: repository, packed | KB | 324 | 427 | 460 | 610 | 365 |
| 500 edits: document checks after | yes=1 | 1 | 1 | 1 | 1 | 1 |

### 5. A change of several files, the daemon stopped and started part way (app)

| Measure | Unit | A | B | C1 | C2 | C3 |
|---|---|---:|---:|---:|---:|---:|
| rename, one file: files the change spans | files | 1 |  | 1 | 1 | 1 |
| rename, one file: told from the graph which files | yes=1 | 1 |  | 1 | 1 | 1 |
| rename, one file: files read to know which | files | 0 |  | 0 | 0 | 0 |
| rename, one file: the run ended | ok=1 | 1 |  | 1 | 1 | 1 |
| rename, one file: whole at the end | yes=1 | 1 |  | 1 | 1 | 1 |
| rename, one file: file steps | steps | 1 |  | 1 | 1 | 1 |
| rename, one file: steps run again after the restart | steps | 0 |  | 0 | 0 | 0 |
| rename, one file: files whose change the factory recorded as its own event | of trials | 1 of 1 |  | 1 of 1 | 1 of 1 | 1 of 1 |
| rename, one file: file steps, time | ms | 5 |  | 3 | 3 | 2 |
| rename, one file: the daemon stopped and started again | ms | 0 |  | 0 | 0 | 0 |
| swap, one file: files the change spans | files | 1 |  |  |  |  |
| swap, one file: told from the graph which files | yes=1 | 1 |  |  |  |  |
| swap, one file: files read to know which | files | 0 |  |  |  |  |
| swap, one file: the run ended | ok=1 | 1 |  |  |  |  |
| swap, one file: whole at the end | yes=1 | 1 |  |  |  |  |
| swap, one file: file steps | steps | 1 |  |  |  |  |
| swap, one file: steps run again after the restart | steps | 0 |  |  |  |  |
| swap, one file: files whose change the factory recorded as its own event | of trials | 1 of 1 |  |  |  |  |
| swap, one file: file steps, time | ms | 5 |  |  |  |  |
| swap, one file: the daemon stopped and started again | ms | 0 |  |  |  |  |
| sweep of 40, each its own: files the change spans | files | 1 | 40 | 40 | 40 | 4 |
| sweep of 40, each its own: told from the graph which files | yes=1 | 1 | 0 | 1 | 1 | 1 |
| sweep of 40, each its own: files read to know which | files | 0 | 0 | 0 | 0 | 0 |
| sweep of 40, each its own: the run ended | ok=1 | 1 | 1 | 1 | 1 | 1 |
| sweep of 40, each its own: whole at the end | yes=1 | 1 | 1 | 1 | 1 | 1 |
| sweep of 40, each its own: file steps | steps | 1 | 40 | 40 | 40 | 4 |
| sweep of 40, each its own: steps run again after the restart | steps | 0 | 0 | 0 | 0 | 0 |
| sweep of 40, each its own: files whose change the factory recorded as its own event | of trials | 1 of 1 | 40 of 40 | 40 of 40 | 40 of 40 | 4 of 4 |
| sweep of 40, each its own: file steps, time | ms | 5 | 876 | 164 | 157 | 43 |
| sweep of 40, each its own: the daemon stopped and started again | ms | 0 | 712 | 739 | 722 | 705 |
| rename, unbound: files the change spans | files |  | 9 |  |  |  |
| rename, unbound: told from the graph which files | yes=1 |  | 0 |  |  |  |
| rename, unbound: files read to know which | files |  | 52 |  |  |  |
| rename, unbound: a reader part way, the files as they are | mixed=1 |  | 1 |  |  |  |
| rename, unbound: a reader part way, that checks | yes=1 |  | 1 |  |  |  |
| rename, unbound: the run ended | ok=1 |  | 1 |  |  |  |
| rename, unbound: whole at the end | yes=1 |  | 1 |  |  |  |
| rename, unbound: file steps | steps |  | 8 |  |  |  |
| rename, unbound: steps run again after the restart | steps |  | 0 |  |  |  |
| rename, unbound: files whose change the factory recorded as its own event | of trials |  | 8 of 8 |  |  |  |
| rename, unbound: changes kept in the design's history through the run | changes |  | 8 |  |  |  |
| rename, unbound: file steps, time | ms |  | 245 |  |  |  |
| rename, unbound: the daemon stopped and started again | ms |  | 873 |  |  |  |
| rename, bound: files the change spans | files |  | 9 |  |  |  |
| rename, bound: told from the graph which files | yes=1 |  | 0 |  |  |  |
| rename, bound: files read to know which | files |  | 52 |  |  |  |
| rename, bound: a reader part way, the files as they are | mixed=1 |  | 1 |  |  |  |
| rename, bound: a reader part way, that checks | yes=1 |  | 1 |  |  |  |
| rename, bound: a reader part way, honouring the intent | mixed=1 |  | 0 |  |  |  |
| rename, bound: the run ended | ok=1 |  | 1 |  |  |  |
| rename, bound: whole at the end | yes=1 |  | 1 |  |  |  |
| rename, bound: file steps | steps |  | 8 |  |  |  |
| rename, bound: steps run again after the restart | steps |  | 0 |  |  |  |
| rename, bound: files whose change the factory recorded as its own event | of trials |  | 8 of 8 |  |  |  |
| rename, bound: changes kept in the design's history through the run | changes |  | 8 |  |  |  |
| rename, bound: file steps, time | ms |  | 169 |  |  |  |
| rename, bound: the daemon stopped and started again | ms |  | 729 |  |  |  |
| swap, unbound: files the change spans | files |  | 4 | 4 | 5 | 2 |
| swap, unbound: told from the graph which files | yes=1 |  | 0 | 1 | 1 | 1 |
| swap, unbound: files read to know which | files |  | 12 | 0 | 0 | 0 |
| swap, unbound: a reader part way, the files as they are | mixed=1 |  | 1 | 1 | 1 | 1 |
| swap, unbound: a reader part way, that checks | yes=1 |  | 1 | 1 | 1 | 1 |
| swap, unbound: the run ended | ok=1 |  | 1 | 1 | 1 | 1 |
| swap, unbound: whole at the end | yes=1 |  | 1 | 1 | 1 | 1 |
| swap, unbound: file steps | steps |  | 4 | 4 | 5 | 2 |
| swap, unbound: steps run again after the restart | steps |  | 0 | 0 | 0 | 0 |
| swap, unbound: files whose change the factory recorded as its own event | of trials |  | 4 of 4 | 4 of 4 | 5 of 5 | 2 of 2 |
| swap, unbound: changes kept in the design's history through the run | changes |  | 4 |  |  |  |
| swap, unbound: file steps, time | ms |  | 114 | 55 | 42 | 22 |
| swap, unbound: the daemon stopped and started again | ms |  | 735 | 739 | 702 | 677 |
| swap, bound: files the change spans | files |  | 4 | 4 | 5 | 2 |
| swap, bound: told from the graph which files | yes=1 |  | 0 | 1 | 1 | 1 |
| swap, bound: files read to know which | files |  | 12 | 0 | 0 | 0 |
| swap, bound: a reader part way, the files as they are | mixed=1 |  | 1 | 1 | 1 | 1 |
| swap, bound: a reader part way, that checks | yes=1 |  | 1 | 1 | 1 | 1 |
| swap, bound: a reader part way, honouring the intent | mixed=1 |  | 0 | 0 | 0 | 0 |
| swap, bound: the run ended | ok=1 |  | 1 | 1 | 1 | 1 |
| swap, bound: whole at the end | yes=1 |  | 1 | 1 | 1 | 1 |
| swap, bound: file steps | steps |  | 4 | 4 | 5 | 2 |
| swap, bound: steps run again after the restart | steps |  | 0 | 0 | 0 | 0 |
| swap, bound: files whose change the factory recorded as its own event | of trials |  | 4 of 4 | 4 of 4 | 5 of 5 | 2 of 2 |
| swap, bound: changes kept in the design's history through the run | changes |  | 4 |  |  |  |
| swap, bound: file steps, time | ms |  | 75 | 31 | 30 | 20 |
| swap, bound: the daemon stopped and started again | ms |  | 685 | 748 | 729 | 652 |
| sweep of 40, each its own: a reader part way, the files as they are | mixed=1 |  | 1 | 1 | 1 | 1 |
| sweep of 40, each its own: a reader part way, that checks | yes=1 |  | 1 | 1 | 1 | 1 |
| sweep of 40, each its own: changes kept in the design's history through the run | changes |  | 40 |  |  |  |

### 6. A token changed, and a blueprint draws again what depends on it (app)

| Measure | Unit | A | B | C1 | C2 | C3 |
|---|---|---:|---:|---:|---:|---:|
| asks the graph: events recorded, the run's own | events | 2 |  | 2 | 2 | 2 |
| asks the graph: events recorded, files written | events | 26 |  | 26 | 26 | 26 |
| asks the graph: the run ended | ok=1 | 1 |  | 1 | 1 | 1 |
| asks the graph: units drawn and exported | units | 26 |  | 26 | 26 | 26 |
| asks the graph: steps | steps | 27 |  | 27 | 27 | 27 |
| asks the graph: time | ms | 696 |  | 633 | 716 | 666 |
| asks the graph: step time, all steps together | ms | 6332 |  | 5881 | 6730 | 6390 |
| asks the graph: files exported | files | 26 |  | 26 | 26 | 26 |
| draws every unit: events recorded, the run's own | events |  | 2 |  |  |  |
| draws every unit: events recorded, files written | events |  | 52 |  |  |  |
| draws every unit: the run ended | ok=1 |  | 1 |  |  |  |
| draws every unit: units drawn and exported | units |  | 52 |  |  |  |
| draws every unit: steps | steps |  | 53 |  |  |  |
| draws every unit: time | ms |  | 1210 |  |  |  |
| draws every unit: step time, all steps together | ms |  | 12558 |  |  |  |
| draws every unit: files exported | files |  | 52 |  |  |  |
| reads every file to find: events recorded, the run's own | events |  | 2 |  |  |  |
| reads every file to find: events recorded, files written | events |  | 26 |  |  |  |
| reads every file to find: the run ended | ok=1 |  | 1 |  |  |  |
| reads every file to find: units drawn and exported | units |  | 26 |  |  |  |
| reads every file to find: steps | steps |  | 27 |  |  |  |
| reads every file to find: time | ms |  | 757 |  |  |  |
| reads every file to find: step time, all steps together | ms |  | 7274 |  |  |  |
| reads every file to find: files exported | files |  | 26 |  |  |  |

### 7. Agents given the tasks as cards (app)

| Measure | Unit | A | B | C1 | C2 | C3 |
|---|---|---:|---:|---:|---:|---:|
| change a token: done (checks and the task holds) | yes=1 | 0 | 0 | 0 | 0 | 0 |
| change a token: the program's design check | yes=1 | 1 | 1 | 1 | 1 | 1 |
| change a token: the task's own test | yes=1 | 0 | 0 | 0 | 0 | 0 |
| change a token: turns | turns | 1 | 1 | 1 | 1 | 1 |
| change a token: time | ms | 2174 | 2173 | 2148 | 2164 | 2163 |
| change a token: rounds | rounds | 1 | 1 | 1 | 1 | 1 |
| add a screen: done (checks and the task holds) | yes=1 | 0 | 0 | 0 | 0 | 0 |
| add a screen: the program's design check | yes=1 | 1 | 1 | 1 | 1 | 1 |
| add a screen: the task's own test | yes=1 | 0 | 0 | 0 | 0 | 0 |
| add a screen: turns | turns | 1 | 1 | 1 | 1 | 1 |
| add a screen: time | ms | 2156 | 2161 | 2167 | 2162 | 2169 |
| add a screen: rounds | rounds | 1 | 1 | 1 | 1 | 1 |
| restyle a component: done (checks and the task holds) | yes=1 | 0 | 0 | 0 | 0 | 0 |
| restyle a component: the program's design check | yes=1 | 1 | 1 | 1 | 1 | 1 |
| restyle a component: the task's own test | yes=1 | 0 | 0 | 0 | 0 | 0 |
| restyle a component: turns | turns | 1 | 1 | 1 | 1 | 1 |
| restyle a component: time | ms | 2167 | 2169 | 2161 | 2146 | 2156 |
| restyle a component: rounds | rounds | 1 | 1 | 1 | 1 | 1 |
| rename a component: done (checks and the task holds) | yes=1 | 0 | 0 | 0 | 0 | 0 |
| rename a component: the program's design check | yes=1 | 1 | 1 | 1 | 1 | 1 |
| rename a component: the task's own test | yes=1 | 0 | 0 | 0 | 0 | 0 |
| rename a component: turns | turns | 1 | 1 | 1 | 1 | 1 |
| rename a component: time | ms | 2169 | 2164 | 2167 | 2155 | 2170 |
| rename a component: rounds | rounds | 1 | 1 | 1 | 1 | 1 |

