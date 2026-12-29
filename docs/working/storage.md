# Storage: what each project takes on disk

What the crate `storage` counts, who reads it, and what is held (card
mythwright-1629). The structural choices are decisions
[0053](../decisions/0053-storage-is-counted-when-asked-and-freeing-is-held.md) and
[0054](../decisions/0054-storage-figures-by-project-from-a-try-that-was-not-whole.md), both proposed.
How it came to be so is in [the archive](../archive/storage-history.md).

A project opens to five parts in plain words: your files, media, versions,
what can likely be made again, and the Trash. Mythwright owns the figures;
apps only draw them.

## What is built, and what is held

- **Built:** the figures. `GET /api/storage`, `POST /api/storage/count`,
  `GET` and `PUT /api/storage/settings`, and `mw storage`, `mw storage
  count`, `mw storage counting`.
- **Held:** Free up space, in every form. No route frees, no command frees,
  and the Trash is shown with its size and emptied where it always was
  (`mw trash`). *Freeing, held* below says what must be written first.

## 1. What is counted, and where each byte lives

One whole count walks every project's folder, the factory's place for it
(`<data>/blueprints/projects/<id>`) and the data folder, each once
(`storage::walked`). Each file is counted once, a file linked twice at its
first link, and sorted into one line by where it is (`kernel::storage`).

| Where it is | Line | Part |
|---|---|---|
| A project's folder, outside every folder below | in its folder | Your files |
| `<data>/blueprints/projects/<id>/` | kept by the factory for it | Your files |
| `.lanes/<card>/`, outside a build's folders | cards' own copies, in lanes | Your files |
| A picture, video, sound or model in its folder | pictures, video and sound | Media |
| `<data>/attachments/` of its records and pages | attached to its cards, records and pages | Media |
| `<data>/attachments/` of its channels | posted in its channels | Media |
| `.git/` of its folder | earlier versions of its files | Versions |
| `<data>/journals/<file>` and its log, `<data>/archive/runs/<id>/` | records, pages and what happened | Versions |
| A folder named in `built` (`target`, `node_modules`, ...) | possible build output, by its folders' names | Can likely be made again |
| The same inside a lane | possible build output in lanes | Can likely be made again |
| `<data>/trash/<entry>/` of its entries | deleted, kept until its days are out | The Trash |

A project with no journal of its own (a factory from before, or one that
keeps every project in its own journal) has its records in the factory's
journal. Its share of that file cannot be told apart, so it is counted with
the factory's own part, and the project says so (`records`).

Whose a thing of the data folder is, and whether it is kept from some
readers, is said in bulk before the walk by the crate that keeps it, by
its own rules: `talk::attachments::whose`, `studio::attaching::whose`,
`studio::trash::whose`, `Journal::project_files` and
`Projects::kept_folders`. Nothing asks a database while the walk runs,
and no row gives a size. What is attached to a record in the Trash is
still the record's project's, and kept from the readers it was kept from.

"Can likely be made again" is a guess by a folder's name, at any depth, tracked
by git or not. Its lines say so: possible build output, by its folders'
names. Nothing is freed by it.

The factory's own part, of no project: its journal, the search index,
logs and run output, agents' folders and sign-ins, packages and the
program, and anything else in the data folder (a forgotten project's
folder among it). Attachments and Trash entries of no project are there.

The listed-files rows (`project_files`) are not used. They skip build
folders by fixed names, stop at 20,000 entries and keep lengths, and
they already include the factory's place: summed, they counted it twice.

Two things worth saying of what is counted:

- A card's lane is a whole copy of the project's files. In the scratch
  factory one lane held 33.4 MB, the project's media copied whole. Lanes
  are a named line of Your files, not a part of their own (*Still open*).
- A file deleted into the Trash is still in `.git` where it was committed.
  In the scratch factory a 4 MB sound file was in both.

## 2. Counting without looking

Nothing is counted on a timer or by watching: no row is added to *Being
told, not looking* in `docs/architecture.md`.

- **Asked.** `POST /api/storage/count`, `mw storage count`, and `mw storage`
  where the last count is older than `fresh_minutes` (60).
- **Asking and walking are two things.** An ask begins a walk, which is a
  task of its own and goes on to its end whether or not anybody stays for
  it (`Storage::begin`). Every ask while it walks waits for it and is
  answered by it; only the ask that began it says `walked`.
- **Following a walk.** With `progress: true`, a waiting ask follows the
  current project of that walk over one response. Only a project the
  reader opens is named. The command shows the last figures at once,
  reports progress after one second on standard error and prints the new
  figures when ready. With `--json` it asks only for the final answer.
- **The floor.** An ask within `floor_seconds` (60) of the last count's
  end, under the same names of build output, is answered by the last and
  begins nothing. `wait: false` answers `202` with `counting` only where a
  walk is under way; answered by the last, it says so at once.
- **Its time.** A count began before what it read and ended after what it
  walked: `took_ms` is the one taken from the other, and the floor counts
  from that end.
- **Kept.** The last whole count is a `kv` value of the factory's journal
  (`storage-counted`), written in the write that says `storage.counted`.
  A copy of the factory leaves it out and counts again there.
- **Known for what it is.** A count keeps the names it took as build
  output, and each project when it was made and the folder walked. Where
  the names changed since, no figure is served and the next ask walks
  whatever the floor; a project made again under its id, once the one
  before is deleted for good, or whose folder moved, is "not counted yet".
- **Whole or nothing.** A project's folder that is not there, a folder
  that cannot be listed, an entry of one that cannot be looked at, or a
  root that cannot be looked at makes the try incomplete: every look that
  fails is caught, and nothing unread is ever counted as nothing. Nothing of it is kept; the last count stays with its age,
  the try is kept as `tried` with what it could not read, and
  `storage.failed` says so. A folder that went while it was walked (a
  build cleaning its output) is not missed: it is no longer there.
- **Said as tried.** Where the last try came to no count, the answer says
  a count was tried, when, and why in words that name no folder, never
  that nothing was counted. Whoever manages the factory is told which
  folders (`tried.unread`); everybody else that the figures wait on
  something only they can mend. A try that failed inside, not for the
  disk (a database, a task), is said to everybody in one plain sentence
  (`storage::INSIDE`), in `storage.failed`, the last try and the refusal
  kept for the floor; its own words only to `admin` (`tried.detail`).
- **Until then.** While any folder a count must read cannot be read, no
  project has figures, other than the last whole count's with its age.
  Figures by project from a try that was not whole are a decision of their
  own, still open ([decision 0054](../decisions/0054-storage-figures-by-project-from-a-try-that-was-not-whole.md)).
- **The floor holds for a failed try too.** A try that came to no count
  within `floor_seconds` answers again with its reason, and walks nothing.
- **Cut.** A count under way when the daemon stops ends where it is and
  keeps nothing (`Storage::cut`); the last stays with its age. One that
  panicked is over too: whoever waited is told that it stopped before its
  end, and the next ask walks.
- **Changed since.** A run that ends costs nothing here: `follow_runs`
  keeps in memory which instance it was of and when, reading and writing
  nothing: 100,000 of them at most, past which every project is said to
  have changed (`kernel::storage::Heard`). Which project each was of is asked as figures are read
  (`Storage::settle`), once per instance, and marks it changed since. A
  count kept from before the daemon started says `changed: null`: whether
  work ran meanwhile is not known. What a card costs the factory is held
  to its budget with this listening (`costed.rs`).
- **The disk.** Each part is what the disk holds (`st_blocks`), each file
  once by device and inode; on Windows a file's length. A folder on
  another disk than its root is left alone.
- **Links, two cases.** A link inside a project is counted as a link and
  never followed, so nothing it points to comes in. A root reached by a
  link or another spelling is one folder: each root is walked once, as the
  folder it is, and no walk goes into a folder that is another root (by
  device and inode; elsewhere by its whole path, as each root is entered
  and as each folder is passed).

What a count of a large project costs, measured on this machine (WSL2,
ext4; first walk, then again; how, in
[the archive](../archive/storage-history.md)):

| What was walked | Files | Size | First | Again |
|---|---|---|---|---|
| The scratch project `shop`, whole | 19,314 | 518 MB | 0.06 s | 0.06 s |
| The scratch factory whole, by `mw storage` (debug build) | 20,100 | 554 MB | 0.95 s | 0.08 s |
| A Rust build's `target/` of this workspace | 33,166 | 21 GB | 1.11 s | 0.14 s |
| A `node_modules/` of a web client | 19,092 | 0.4 GB | 0.06 s | 0.06 s |
| This repository's working checkout, its lanes and builds | 331,644 | 148 GB | 8.06 s | 1.22 s |

Of that checkout's 148 GB, 83 GB is build output in its folder and 63 GB
build output in 16 lanes; its own files are 0.04 GB and its history
0.1 GB. Counted naively, a Rust `target/` said 20.95 GB; once each, 19.75.

## 3. The routes, the command, and who reads what

| Route | Who | What it does |
|---|---|---|
| `GET /api/storage` | `projects:read` | The projects whoever asks opens, each in its five parts and their lines, with `changed`; `counted` says when; `project` narrows it. To `admin`, `factory` and `disks`. |
| `POST /api/storage/count` | `projects:read` | Counts whole and answers as `GET` does, with `walked`; within the floor, or while one walks, that one; `409` where the try could not read everything. `wait: false` answers `202` only where a walk is under way. |
| `GET /api/storage/settings` | `projects:read`: any reader of projects reads them | `built`, `fresh_minutes`, `floor_seconds`, and the `usual` of each. |
| `PUT /api/storage/settings` | `admin` | Changes any of them, said as `storage.set`. |

```
mw storage [<project>] [--json]
mw storage count [<project>]
mw storage counting [--built NAME,NAME] [--fresh MINUTES] [--floor SECONDS]
```

Who reads what:

- **A project's figures** go to whoever opens it and reads projects
  (decision 0012). A project not opened is not listed, and asked by name
  is not there.
- **What is kept from some readers** is in a folder a table keeps private,
  attached to a row of a private table, or posted in a channel kept to its
  members or a conversation. To anybody who does not hold `admin`, it is
  taken out of its line and said once as "kept from some readers": that is
  what it is, whether or not they could read it. A line with nothing left
  in it is not listed, and no empty line is. The whole is the same either
  way.
- **Kept since the count.** A count keeps, for each project, one number of
  what was kept from some readers then (`kernel::storage::restrictions`:
  its private folders, and what of it is kept, attached, posted or in the
  Trash, as the owning crates say). Where it is otherwise now, a reader
  who does not manage the factory is shown the project's whole and no
  line, `held` saying the detail waits for the next count.
- **The answer to a count is that count.** `POST /api/storage/count`
  answers with the count it was answered by, never one another ask kept
  since.
- **The factory's own part and the disks** go to `admin` alone; whether
  a member may see the disk's room left is open (*Still open*).
- **`storage.counted`** says when the count began and ended, how long it
  took and who asked: nothing of what it found, not even how many projects
  there are. `storage.failed` says when and why in a sentence, never where.
  Both are heard by `projects:read`; `storage.set` by `admin`.
- **The last try,** where it came to no count, is said as `tried`; what it
  could not read (the machine's folders) only to `admin`.
- Neither route is said in a channel (decision 0051): none is marked.

## Freeing, held

Free up space is not built. The analysts' answer holds it until these are
written down and agreed:

1. **What may be freed.** A name, and git ignoring a folder, do not show
   that it can be made again: an ignored `dist/` may hold the only copy of
   a release. Only what a producer is known to have made, with nothing
   added since, may be offered; whatever is unclear, mixed, linked out, a
   mount or a repository inside is refused and counted as unclear.
2. **Who gives the word.** The rules may not be a settings file an agent or
   a merge can write. Deleting for good is elevated where it is done now
   (`elevated:erase`, `trash/src/lib.rs`), and plain `files:write` is not
   enough. A preview names exactly what it would free, and a free frees
   that list and never a larger one. No freeing from a blueprint yet.
3. **Lanes.** "Nothing uncommitted" does not see ignored files, and
   `places`' own clear may drop a merged branch: a lane needs a way of its
   own that keeps its branch and tip. A card that is gone proves nothing.
4. **Not while in use.** Freeing is alone in the place through the check
   and the move: `projects::using` is shared, and a writer may come between.
5. **A stop half way.** What is about to go is written down before it is
   moved; a start finishes only what is shown to be that very thing. A
   link is taken away and nothing beyond it, nothing across a mount.
6. **What is said of a free** tells nobody more than the list told them.
7. **The Trash.** Shown with its size, each entry pointing to
   `mw trash forget`, with its own checks. A second way to erase for good
   is not decided here.

## 4. Where each piece is

| Piece | Where |
|---|---|
| Parts, lines, sorting a path, the settings and their defaults, bytes and ages in words | `kernel::storage` |
| The walk, the count kept, the settings kept, changed since, the events | the crate `storage`, beside `folders` |
| The disk each folder is on, its size and room left | `hosting::rooms` |
| The routes | `api::routes::storage` |
| Each form's words and the request it makes (decision 0051) | `catalogue::storage` |
| `mw storage`: what it prints | `commanded::storage`, `manual::help_storage` |

`storage` reads through `projects` (folders, places, private folders),
`journal` (rows, `kv`, events), `runner` (whose a run was) and `hosting`.
The settings' `kv` goes with a copy (`folders::studio_copy::KEPT`).

## 5. The tests

API suite, `storage.rs`:

- `nothing_is_counted_until_somebody_asks_and_the_answer_says_so`
- `a_count_walks_every_project_once_and_says_each_part_in_plain_words_each_byte_once`
- `a_file_linked_twice_is_counted_once`
- `which_folders_count_as_build_output_is_a_setting_the_owner_changes`
- `a_count_asked_within_the_floor_of_the_last_is_answered_by_it_and_walks_nothing`
- `a_run_that_ends_marks_its_project_changed_since_its_count_and_walks_nothing`
- `a_member_sees_only_the_projects_they_open_and_neither_the_factorys_own_nor_the_disks`
- `what_is_kept_from_some_readers_is_said_once_as_kept_and_never_in_its_line`
- `a_count_cut_as_the_factory_stops_keeps_nothing_and_the_last_stays_with_its_age`
- `a_project_made_again_under_its_id_is_not_shown_the_figures_of_the_one_before`
  (and one whose folder moved)
- `a_count_sorted_by_other_names_of_build_output_is_not_shown_and_the_next_ask_walks`
- `a_try_that_could_not_read_everything_keeps_the_last_count_and_says_it_was_incomplete`
  (a folder that cannot be read, and a project's folder gone)
- `a_link_inside_a_project_brings_in_nothing_of_what_it_points_to`
- `a_projects_folder_reached_by_a_link_is_walked_once_under_its_project`
- `two_counts_asked_at_once_at_floor_zero_are_answered_by_one_walk_each_or_by_its_own`
- `a_count_asked_without_waiting_says_counting_only_where_it_walks`
- `a_count_is_stamped_when_it_ended_after_what_it_read_and_walked`
- `a_folder_whose_files_cannot_be_looked_at_makes_the_try_incomplete_and_never_a_count_of_nothing`
- `a_try_that_failed_says_it_was_tried_and_why_and_never_that_nothing_was_counted`
  (the first refusal, the event, a reader's answer and the refusal kept for the floor name no folder)
- `a_try_that_failed_inside_tells_a_reader_so_in_plain_words_and_the_owner_what_failed`
- `what_was_kept_from_some_readers_since_the_count_is_held_back_until_it_is_counted_again`
- `what_is_deleted_of_a_project_is_in_the_trash_and_no_longer_in_its_line_while_it_is_kept`
  (a file; a deleted card is rows, counted with its project's records)
- `what_is_attached_to_a_card_is_in_its_line_and_in_the_trash_once_it_is_taken_away`
- `what_is_attached_to_a_row_of_a_private_table_is_said_to_a_member_as_kept_also_once_the_row_is_deleted`
- `what_a_project_commits_is_in_the_history_of_its_files`
- `a_walk_that_panicked_is_over_and_the_next_count_asked_walks`

Command line, `storage.rs`:

- `storage_counts_first_where_nothing_was_counted_and_says_each_part_in_plain_words`
- `storage_json_is_what_the_route_answers`
- `storage_counting_says_its_settings_defaults_and_changes_the_names_counted_as_build_output`
- `storage_says_a_try_that_could_not_read_everything_and_never_that_nothing_was_counted`

`kernel`, `storage.rs`: sorting a path into its line, the parts, what is
kept, the settings' checks, bytes and ages, what is media, and how many
runs that ended are kept in memory.

## 6. What it leaves out

- **Freeing,** as above.
- **Run output by project.** `<data>/logs/` is named by run, not project,
  and is counted under the factory's own part.
- **A library document's privacy.** A library's documents are files; one
  of a private library is counted in its folder's line unless its folder
  is kept private.
- **Shrinking history.** Nothing rewrites `.git` or packs a journal; each
  journal's log may hold up to 64 MB before it is brought back.
- **Disks the factory is not on.** Only the disks under the data folder and
  the projects' folders are said.
- **Anything sent elsewhere.** No figure leaves the machine (`offline`).

## Still open

1. **Figures by project.** While one folder cannot be read, no project has
   new figures ([decision 0054](../decisions/0054-storage-figures-by-project-from-a-try-that-was-not-whole.md)).
2. **Lanes as a sixth part.** They are a named line under Your files now.
3. **A member and the disk.** The machine's totals go to `admin` alone now.
