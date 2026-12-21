# How Storage was designed and measured

What [docs/working/storage.md](../working/storage.md) once said and no longer
needs to, moved here on 2026-12-18 (card mythwright-1629). The quoted parts
are as they were written; git keeps the rest.

## The rounds

> Card mythwright-1629. Round 1 was a design; two analysts read it against
> the code. Round 2 builds the figures, with the accounting they asked for,
> and holds everything that deletes. The structural choices are
> [decision 0053](../decisions/0053-storage-is-counted-when-asked-and-freeing-is-held.md), proposed.

## What was asked

> A Storage section in Help and settings. It shows one bar
> of the whole disk with the room left, then each project with its size.
>
> A project opens to show what it is made of in plain words: your files,
> versions, media, things that can be made again, and the Trash. Sizes say
> when they were counted.
>
> One button, Free up space, lists what it would free and how much, with
> nothing of the person's own ticked. Mythwright owns the figures and the
> freeing; apps only draw them (ArgoFab's argofab-70, mythwright-client).

## Measurements: how they were got

> A scratch factory of this branch's build (`target/debug/factory serve
> --walls off`) ran with its own home and data in a scratch folder outside
> the repository, on its own port. No factory in use was touched.
>
> It was given two projects. `shop` had 40 notes, a source file, three media
> files (3 MB, 0.8 MB, 25 MB) committed twice, a real `cargo build` (4.4 MB),
> and a copy of a web client's `node_modules` (387 MB). A card moved to ready
> made a lane, and a `cargo build` ran in it.
>
> A picture was posted to `#shop`, two files attached to a card, two files
> and a card deleted. `notes` got six 6 MB photos through `mw file write`, a
> cover attached to a page and 30 cards.
>
> Everything was then walked by a Python script with `os.scandir` and
> `lstat`, as `kernel::walked` walks, sorting each file into its part.
> Sums over rows were read from the databases, read only. Walk times are the
> best of two; first walks of the large trees are the first after a build.
>
> | Part | `shop` | `notes` |
> |---|---|---|
> | Your files (folder, outside the rest) | 0.7 MB, 46 files | 0.01 MB, 3 files |
> | Media among its files | 28.8 MB, 3 files | 36.0 MB, 6 files |
> | Attached (cards, a page, a message) | 4.5 MB, 3 | 1.5 MB, 1 |
> | History (`.git`) | 36.5 MB | 0.1 MB |
> | Journal and its log | 0.7 MB + 6.4 MB | 0.5 MB + 5.7 MB |
> | A card's lane: copy of the files | 33.5 MB, 53 files | none |
> | Build output, folder | 409.6 MB, 19,105 files | none |
> | Build output, lane | 9.1 MB, 13 files | none |
> | The Trash (folder, rows) | 4.0 MB, 878 bytes | none |
> | Whole folder walked | 0.06 s | 0.0004 s |
> | Sums over rows | 0.3 to 0.9 ms each | the same |
>
> The factory's own part, with no project of the person's: 54 MB at its
> first start, 34 MB of it the search index's log. After the two projects:
> search 16.0 MB with a log of 65.9 MB, its journal 0.7 MB with 2.1 MB of
> log, the two shipped projects 4 MB, run output 3 KB. Git's own questions
> (`worktree list`, a lane's `status`, `branch --merged`, `check-ignore`)
> took 1.4 to 2.0 ms each.
>
> The large trees were walked read only, in place: a `target/` of this
> workspace's gate, a web client's `node_modules`, and this repository's
> working checkout with its 16 lanes.

## The open questions of round 2

> 1. **Lanes as a sixth part.** They are a named line under Your files now.
> 2. **A member and the disk.** The machine's totals go to `admin` alone now.
> 3. **The Trash in Free up space.** Shown with its size now; a second way to
>    erase for good is not added.

The first two are open still. The third is part of *Freeing, held*, which
says what must be written down before anything is freed.
