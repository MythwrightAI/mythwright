# 0052: Storage is counted when asked, and Free up space frees only what can be made again

## Status

proposed

## Date

2026-12-18

## Context

The owner asked, on 2026-12-15 (card mythwright-1629), for a Storage section: the disk's room left, each project's
size in plain words, and one button, Free up space, with nothing of the person's own ticked. Mythwright owns the
figures and the freeing; apps only draw them. The design, with its measurements, is
[storage.md](../working/storage.md).

Measured on this repository's own working checkout, 146 GB of its 148 GB was build output: 83 GB in its folder and
63 GB in 16 lanes. Its own files were 0.04 GB. Walking it took 8 s the first time and 1.2 s after.

## Decision

- **What rows already say is read as it is asked**: a project's listed files, attachments, the Trash's rows, each
  database's size. **What only a walk says is counted when somebody asks**, kept with when it was counted. Nothing is
  counted on a timer or by watching; a run that ends marks its project's walked figures as changed since.
- **Free up space offers only what can be made again, and the Trash.** Build output git ignores, named by the
  project's `storage` settings, and lanes of finished work are offered; those quiet for the setting's days are
  ticked. The Trash is listed, never ticked, and freed only entry by entry.
- **Nothing of the person's own is offered**: no file git tracks, no record, no page, no lane with work in it.
- **What is made again does not go through the Trash**, which would keep its bytes. It is deleted, and the line
  says how it comes back: the next build, or the lane's branch, which stays.
- **Each offer is checked again as it is freed**, holding the turn of what it frees, and refused while something
  uses it.
- **A reader sees only the projects they open.** What is kept from them inside one is counted but never named; the
  factory's own part is `admin`'s.
- The counting and freeing are a crate of their own, `weighed`, beside `folders`, with actions any blueprint may call.

## Reasons

- Being told, not looking (`docs/architecture.md`): a walk of a large project is seconds of disk, and a factory at
  rest must cost nothing.
- Build output is nearly all of what a busy factory takes, and it can be made again; offering anything else would
  risk the person's own work for little room.
- A setting, not a list in the code, says what a build makes (philosophy 0004): projects differ.
- The Trash keeps bytes in the data folder, so sending build output there would free nothing.

## Alternatives considered

- **Count on a timer, or follow every project's files.** Lost: a steady load at rest, and the system's watches are
  the user's, shared by every program.
- **Count at each run's end.** Lost: a build's folder of 33,000 files walked after every step's run.
- **Send what is freed through the Trash.** Lost: it frees nothing until emptied.
- **Offer the person's largest files, unticked.** Lost for now: the usual delete does it, into the Trash.

## Consequences

- A figure may be old; every figure says when it was counted and whether work ran since.
- A new table in the factory's database (`storage_counts`), left out of a copy.
- A new settings kind, `storage`, written into every project with its defaults.
- Windows says a file's length, not what it holds on the disk.

## Where it lives

Proposed: `docs/working/storage.md`; `kernel::storage`, the crate `weighed`, `settings` (`storage`),
`api::routes::storage`, `catalogue::storage`, `commanded::storage`, `manual::help_storage`.
