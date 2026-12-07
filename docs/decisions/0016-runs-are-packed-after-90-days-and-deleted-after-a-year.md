# 0016: A run is packed after 90 days and deleted after a year, through the Trash

## Status

proposed

## Date

2026-12-07

## Context

A factory kept every run of every blueprint for ever, so a busy factory's journal grew without end: round 1 of the
runs-kept design measured about 27 MB on disk for 1,000 events, three quarters of it the steps of runs that had
ended. OpenTelemetry's rounds (O3) write a run for each event an exporter sends, and were held until runs are
bounded. The owner asked for an archive that can be read, packing after 90 days, and deleting after a year, on by
default. The design (`docs/design/runs-kept.md`, card 1031, approved by @design 9 of 10 in round 5) was built in
cards K0 to K3 (1039 to 1042). K1 measured gzip at 9.9 times smaller for insights' trains and 20.7 for a telemetry
round.

## Decision

A run is kept whole for 90 days; then its steps and its event's data are packed into its project's archive and
still read wherever a run is read, its row where it was. After a year it is deleted for good, unless something
live still needs it (the latest run of each process's main flow, the latest that ended well, the runs of a process
called by one under way), and kept a while in the Trash for the owner alone, from where it is given back with its
logs. Each span is the owner's to change, and a project's to lengthen; a shorter one counts for a project only
where its owner said it. Nothing is deleted at the daemon's start, nor before the day the first night that found
runs due told the owner, fourteen days on.

## Reasons

- The runner and the pipelines decide from a run's row, and read its steps only while it is under way and for a
  page: packing the steps loses nothing anything reads.
- Rows kept for ever grow at about 165 MB a day at one event a second, which leaves a stream unbounded.
- "Something new that deletes goes through the Trash" (`AGENTS.md`); what a run kept may be anything a blueprint
  was handed, and deleting it was the owner's setting, so the owner alone sees it there.
- A removal of a comment's words must reach every copy however old: it carries the words it erases, and finds a
  packed or deleted run by the numbers it named (`run_named`), never by an event housekeeping may have pruned.

## Alternatives considered

- **Letting ended runs go after 30 days** (round 1's R1). Lost: it deleted what the runner reads, and soon.
- **Cutting an ended step's output** (round 1's R2). Lost: it changed what `sync.contract` and removals read, for a
  saving the archive makes without losing anything.
- **Packing with deleting off** (round 2). Lost: rows kept for ever leave a stream unbounded.
- **A part's old file into the project's Trash** (round 3). Lost: not a project's file, swept when given back, and
  out of a removal's reach.
- **No Trash for deleted runs, the 14 days' notice the only safeguard.** Lost: against the rule that what deletes
  goes through the Trash, for a saving of 30 days' deleted runs.
- **A removal that inflates every member since the comment was said.** Lost: its cost grows with the stream it is
  meant to bound.
- **A removal that learns the words from the event as it is now** (as before K0). Lost: it clears nothing once
  housekeeping has pruned the event, which is always so of a packed run in a busy journal.
- **A removal that reaches runs for 14 days only.** Lost: words a person asked to have erased would stay in every
  older run.
- **A removal that keeps only a hash of the words.** Lost: clearing looks for the words inside longer texts, which
  a hash of the whole cannot find, and a short comment's hash is as easily guessed as its words.
- **Keeping only the event's number in a run under way, and one round for every event waiting** (round 1). Lost
  as round 1 says.

## Consequences

A run older than 90 days opens a little slower (one member of at most a mebibyte inflated). A removal keeps the
words it is to erase in its owed row until it is settled, and clears by them, so it reaches every run that holds
them, in the journal, in a part, or in a deletions file; it clears a run under its project's archive lock. A part
or a deletions file is rewritten under one lock and is on the disk before the old one goes, and the write that
names it checks what it read. A run older than a year is gone unless held, after the Trash's days. Runs are bounded
in time, not in number a second, which a stream's own limit must bound (O3's). The journal stops growing at about
the days kept and gives room back only when repacked (`mw repack`). It amends, without superseding, the texts that
promised every run was kept (`mw help logs`), the doc of `comments.owed`, and security.md's
exception for removed words.

## Where it lives

`docs/design/runs-kept.md`; `crates/runs/src/archive/` (packing, reading, rewriting, and `deleted/`);
`crates/conducting/src/kept.rs` and `deleting.rs` (`runs.pack`, `runs.delete`); `behaviours/std/runs-kept.js`;
`crates/trash/src/deleted.rs`; `crates/served/src/holding.rs` and `cleared.rs`; `mw help logs`.
