# 0053: Storage is counted when asked, and freeing space is held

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

Two analysts read the first design (round 1) against the code. They signed the figures once the accounting was put
right, and held everything that deletes until three things are written down: how a folder is known to be made
again, who gives the word, and what happens when a free is stopped half way.

## Decision

- **What a factory takes is counted when somebody asks**, as one whole count: every project's folder, what the
  factory keeps for it and its own data folder, each walked once, each file counted once (a file linked twice is one)
  and in one line of the owner's five parts. Rows say only whose a thing of the data folder is.
- **Nothing is counted on a timer or by watching.** A run that ends marks its project as changed since; a count asked
  within the floor the settings say, or while another walks, is answered by that one.
- **Asking and walking are two things.** An ask begins a walk that goes on to its end by itself; every ask while it
  walks is answered by it.
- **The last whole count is kept with when it began, before what it read, and ended, after what it walked.** A count
  knows what it counted: the names it took as build output, and each project by when it was made and its folder; none
  of it is served where they differ now. A try that could not read everything, or was cut, keeps nothing, and the last
  stays with its age.
- **Whose a thing is, and who reads it, is said in bulk by the crate that keeps it**, before the walk: nothing asks a
  database while it walks.
- **A reader sees only the projects they open.** What is kept from some readers inside one is said once as "kept from
  you" to anybody who does not manage the factory. The factory's own part and the machine's disks are said to
  `admin` alone, until the owner says otherwise.
- **The settings of the counts are the factory's**: which folder names count as build output, how long a count is
  fresh, the floor between two. Each default is said beside it.
- **Freeing is held.** Nothing in this round deletes or offers anything to delete: no route frees, and the Trash is
  only shown with its size, emptied where it always was (`mw trash`). Freeing waits for the three answers above.
- The counting is a crate of its own, `weighed`, beside `folders`; its plain values are `kernel::storage`.

## Reasons

- Being told, not looking (`docs/architecture.md`): a walk of a large project is seconds of disk, and a factory at
  rest must cost nothing.
- The listed-files rows skip build folders by fixed names, stop at 20,000 entries and keep lengths, so only a walk
  says what the disk holds; one walk of each root, each file once, makes the parts add up to the whole.
- A folder's name, or git ignoring it, does not show that everything in it can be made again: an ignored folder may
  hold the only copy of something. Deleting for good is elevated where it is done now, and a settings file an agent
  or a merge may write must never stand for the person's word.

## Alternatives considered

- **Count on a timer, or follow every project's files.** Lost: a steady load at rest, and the system's watches are
  the user's, shared by every program.
- **Count at each run's end.** Lost: a build's folder of 33,000 files walked after every step's run.
- **Sum the listed-files rows for Your files.** Lost: they skip and stop where the disk does not.
- **Free build output and finished lanes now, ticked after quiet days** (round 1). Held, as the analysts said.
- **Split a journal by table with `dbstat`.** Lost: a build flag and seconds of reading for a line the owner can read
  whole, as "records, pages and what happened".

## Consequences

- A figure may be old; every figure says when it was counted and whether work ran since, or that this is not known
  since the factory was started again.
- Two `kv` values in the factory's journal: the settings, which go with a copy, and the last count, which does not.
- Windows says a file's length, not what it holds on the disk.
- Free up space is a later round, with its own decision.

## Where it lives

`docs/working/storage.md`; `kernel::storage`; the crate `weighed`; `api::routes::weighing` (`/api/storage`,
`/api/storage/count`, `/api/storage/settings`); `commanded::weighing` (`mw storage`); `manual::help_storage`;
`catalogue::storage` (each form's request); `hosting::rooms`; the API suite's `weighed.rs`, the command line's `weighing.rs`, `kernel`'s `storage.rs`.
