# Design storage: how a design document is kept

This experiment asks how a design document should be stored so that people, agents and blueprints can all work
on it. It keeps one generated document five ways, runs the same scripted sessions on each, and measures them.
Anyone running Mythwright can run it again and read the figures as a table of their own factory.

The decision it informs is [0042](../../docs/decisions/0042-a-design-document-is-a-graph-across-files.md), proposed
until the figures settle it. What one run on one machine found is in [RESULTS.md](RESULTS.md).

## The entrants

| Entrant | How the document is kept |
|---|---|
| **A**, one graph in one file | Every node in `document.json`, the typed edges between them listed, and a registry of what each kind holds. Every edit writes the one file. |
| **B**, a file per thing, no graph | The design library as Mythwright keeps it today: `design/tokens.json`, `components/<name>.json`, `screens/<name>.json`, `canvas.json`. A token or component is named by its name, and nothing knows who names it. |
| **C1**, a graph across files | Each file is one component or screen and its subgraph. What one file names in another, it names by stable id, so those references are the graph's edges, put together in memory on open. |
| **C2**, as C1, a file per layer group | A screen is a folder: `screen.json` lists its layer groups by id, and each group is a file of its own. |
| **C3**, as C1, a file per page | Every screen or component laid out on one page of the canvas is held in that page's file. |

Under A and C a file's name is the stable id its thing was given when made, which keeps its first name as a slug.
A rename changes the name inside the file and nothing else. Under B a rename moves the file and changes every file
that names it.

## The documents

Each is made from a seed, the same for every entrant, so a run can be repeated exactly. `page` is about 60 nodes
counting tokens, one screen and three components. `app` is about 450 nodes: 48 tokens in light and dark, 40
components, 12 screens on 7 pages. `large` is about 4,700 nodes: 150 components and 140 screens, with images named
by a content hash, so no pixels are in any file.

## The sessions

| Session | What it does | Needs |
|---|---|---|
| 1 | Edits each document: a token's value, a token renamed, a node moved, a component restyled, a screen added, a component renamed. Times opening, opening one screen, and each edit with what it leaves to draw again. | Node and git |
| 2 | A person and an agent edit in turn; the person undoes and redoes their own edit. Counts wrong undos three ways: files put back, `git revert`, and node by node. | Node and git |
| 3 | Two branches edit the same document and are merged by git: different things, the same screen, both adding a screen, the same field, a rename beside a new use. Counts conflicts, and whether a clean merge checks and holds both edits. | Node and git |
| 4 | The diff each edit of session 1 makes, and the repository after 500 edits, each a commit (`git count-objects`, loose and packed). | Node and git |
| 5 | A change of several files landed by a blueprint, a file a step, with the daemon stopped and started part way: a component renamed, a component swapped in four screens, and a sweep restyling 40 components. | A factory |
| 6 | A token changes; a blueprint asks what depends on it, then draws and exports only that. B has nothing to ask: it draws every unit, or reads every file to find them. | A factory |
| 7 | Four tasks given as cards to whatever agents the factory's fleet has, for each layout: change a token, add a screen, restyle a component, rename a component. | A factory, and agents |

## What is in this folder

| File | What it is |
|---|---|
| `design-storage.toml` | The pipeline that hears `design-storage.measured` and fills the project's `design-storage` table, a row for each measure. |
| `design-storage-land.js` | The blueprint of session 5: puts staged files in place a file a step, through `design.land` for the library's files and `fs.write` for any other. |
| `design-storage-redraw.js` | The blueprint of session 6: asks what depends on a token, then draws and exports each unit as a step. |
| `design-storage-check.js` | The blueprint session 7 checks a result with: the program's own `design.check` over a document said as library files. |
| `bench/` | The experiment's programs, in JavaScript for Node with nothing to install: the document and its edits (`model.mjs`, `edits.mjs`), the five layouts (`layouts.mjs`), the graph (`graph.mjs`), the sessions (`local.mjs`, `daemon.mjs`, `cards.mjs`), and `run.mjs` and `report.mjs`. |

## Run it

Sessions 1 to 4 need Node 22 or newer and git, and nothing of a factory. From the top of the repository:

```sh
node examples/design-storage/bench/run.mjs --sessions 1,2,3,4 --out /tmp/design-storage
node examples/design-storage/bench/report.mjs /tmp/design-storage/results.json
```

`--sizes page,app` leaves out the large document, which takes the longest. `--repeats N` times each timing N
times (9 for page and app, 5 for large); `--edits N` makes the git session N edits long (500).

### Into a table of your factory

Make a project for it whose folder is the experiment's own, set the pipeline, load the blueprints, and make a key
that may say the one topic and nothing else:

```sh
node examples/design-storage/bench/run.mjs --prepare ~/design-storage
mw project create design-storage --path ~/design-storage
mw project trust design-storage
mw pipeline set design-storage examples/design-storage/design-storage.toml
for one in land redraw check; do mw blueprint load examples/design-storage/design-storage-$one.js; done
mw key design-storage --scope emit:design-storage.measured    # printed once
```

The programs speak to the factory only through `mw`; `MW` names another command where yours is not plain `mw`
(`MW="mw --profile try"`). Keep the key in a file only you can read (`chmod 600`), never in a repository or on a
command line. Name that file
in `DESIGN_STORAGE_KEY` and add `--emit`: each measure is then said as it is taken, and the pipeline makes it a row.

```sh
DESIGN_STORAGE_KEY=~/.config/design-storage.key node examples/design-storage/bench/run.mjs --emit --out /tmp/design-storage
```

### The sessions that need a factory

Session 5 stops the daemon part way and starts it again. Give it the command that starts your factory, which it
runs in the background once `mw down` has stopped it. Without `--restart` each change lands with no stop.

```sh
DESIGN_STORAGE_KEY=~/.config/design-storage.key node examples/design-storage/bench/run.mjs \
  --sessions 5,6,7 --project design-storage --folder ~/design-storage --emit --restart "mw up"
```

Every change is made through the daemon (`mw file write`, the blueprints), and what is judged is read from the
folder. Each file is put back as it was after each case. A step's command runs behind the project's wall, which
is shown the project's folder: `--prepare` copies the programs into `tools/design-storage/` there for that reason.
Where Node is not where the factory found it as it started, show it to the project's commands
(`mw record set <project>-command-wall-1 reads=<node's folder>`, `mw help wall`).

Session 7 adds 20 cards to the project's board and moves each to `ready`, one at a time. Whichever agent the fleet
gives a card works it on a branch, as any card is worked; a card is waited for 30 minutes at most
(`--card_minutes`). With no real agent, the built-in assistant leaves each card for a person, and the session
measures only that the tasks were set, judged and recorded.

## Reading the results

The `design-storage` table has a row for each measure: `entrant`, `size`, `session`, `measure`, `value` and
`unit`, with the `run` it came from. Its views gather the rows by session, by entrant and by measure. A timing is
the middle of several (`repeats`), and `spread` is the slowest less the fastest over that middle figure.

- A **time** on a busy machine moves by half or more between runs: read a difference smaller than the spread as
  none. Counts (files, nodes, conflicts, wrong undos) are exact and the same on every run of one seed.
- **Nodes drawn again** counts each node drawn, an instance's component drawn out where it is used. **Nodes looked
  at to know** is the work of finding out what to draw: a walk of the graph under A and C, the whole document
  under B.
- **Wrong undos** counts an undo after which the document is not the agent's edit alone. A round where both
  changed the same field is left out, since what is right there is not clear.
- **A reader part way** is the document as somebody reading the files finds it while a change is half landed.
  "Some of each" is a document that is neither as it was nor as it will be.

`node bench/report.mjs <results.json>` writes the same figures as Markdown tables, a table per session and size.

## What it stands in for

Where Mythwright has no piece the experiment needs, the experiment holds a stand-in. Each is a proposed card.

1. **A change of several files that lands whole.** `design.land` writes its files one after another, so a reader
   between two of them sees some of each. The stand-in is an intent file, written before the run and marked done
   last, which a reader honours by reading the staged files. Proposed: `design.land` binds its files as one
   change, each still kept in the history.
2. **"What depends on this", asked of a project's design.** Nothing in Mythwright answers which components and
   screens name a token or a component. The stand-in is `cli.mjs dependents`, run as a step. Proposed: an action
   and a route that answer it from the library, so a blueprint draws again only what changed.
3. **A blueprint that removes a file.** A run has `fs.write` and no way to take a file away, so B's rename leaves
   its old component file for the experiment to remove after the run. Proposed: an `fs.remove` action, into the
   Trash.
4. **`design.check` over the tokens too.** It checks screens, components and the canvas, against the project's
   own tokens, and refuses a tokens file. The stand-in checks tokens with the experiment's own rules. Proposed:
   `design.check` takes `design/tokens.json` among the files.
5. **An undo of a change of several files.** The program's undo of a design file is node by node within that file
   (`design::merged::undone`). Proposed: a run's changes undone together, node by node across its files.

## What it does not show

- The sessions in Node draw HTML strings, not pages in a browser. Drawing time is the experiment's renderer, the
  same for every entrant, so it says what each layout leaves to draw, not how fast Mythwright draws it.
- Session 5 stops the daemon at a known point between two files, while the run waits for a word to go on. A stop
  inside a write is not tried.
- The documents are generated, so each is regular in a way a person's is not. A real library's files vary more
  in size, and its edits gather where its people are working.
