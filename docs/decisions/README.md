# Architectural decisions

This is the ledger of the decisions that shape Mythwright: each one with
the reasons it was made, the alternatives that lost and why, and what it
costs. It is here so that when a part of the design is questioned again
("what about this component?"), the conversation already had is read
first, and a change of mind is made in the open.

[../architecture.md](../architecture.md) describes how the program is
built. This ledger records the choices behind it, one per file, each
dated and never rewritten.

## Reading it

- Read the entries that touch an area before you propose new structure
  there.
- An **accepted** decision holds. A proposal that goes against one says
  so, names the entry, and argues for a new entry that supersedes it. A
  change that quietly undoes an accepted decision is a fault even when
  every test passes.
- A **proposed** decision is still being designed or reviewed. Nothing
  may rely on it yet.
- A **superseded** decision no longer holds. It stays, so the reasons it
  lost are still on record, and it links to the entry that replaced it.

## Adding one

1. Copy [template.md](template.md) to `NNNN-short-name.md`. Use the next
   unused number, four digits, and a name of lowercase letters, digits
   and dashes.
2. Fill in every section. Keep it short: most entries fit on a screen.
   Write the reasons the decision was made for, as they were given. A
   reason found later belongs in a new entry, not in an old one.
3. Add a row for it to the index below with the same status and date.

## Superseding one

A decision is never rewritten to say something it did not say, and its
file is never deleted.

1. Write the new decision as a new entry. Say in its Context which entry
   it replaces and why.
2. In the old entry, change only the Status, to
   `superseded by [NNNN](NNNN-short-name.md)`, linking the new entry.
3. Change the old entry's status in the index too.

## The format

Each entry has these sections, in this order:

| Section | What it says |
|---|---|
| Status | `accepted`, `proposed`, or `superseded by [NNNN](NNNN-short-name.md)` |
| Date | when it was decided, as `YYYY-MM-DD` |
| Context | what was true, and what was asked, when it was decided |
| Decision | what was decided, in a few plain sentences |
| Reasons | why |
| Alternatives considered | each alternative that was weighed, and why it lost |
| Consequences | what follows from it: what it costs, what it rules out, what has to hold |
| Where it lives | the files, crates, gates and docs that carry it out or enforce it |

The `decisions` gate (`xtask/src/decisions.rs`, run by `cargo xtask
check --fast`) checks that every entry has these sections and a valid
status, that a superseded entry links an entry that exists, and that the
index lists every entry with its status and date.

## Index

| Number | Title | Status | Date |
|---|---|---|---|
| [0001](0001-a-form-is-a-view-of-a-table.md) | A form is a view of a table | accepted | 2026-12-05 |
| [0002](0002-who-may-send-a-form-is-kept-on-the-view.md) | Who may send a form is kept on the view, and on a private table it opens writing only | accepted | 2026-12-05 |
| [0003](0003-a-guest-is-an-account-of-the-applications-own.md) | A guest is an account of the application's own, reached through the owner's own way in | accepted | 2026-12-05 |
| [0004](0004-a-published-site-is-read-as-whoever-will-read-it.md) | A published site is read as whoever will read it | proposed | 2026-12-05 |
| [0005](0005-three-is-the-one-library-the-app-ships-to-pages.md) | three.js is the one library the app ships to pages | proposed | 2026-12-05 |
| [0006](0006-sub-pages-as-blocks.md) | A page's sub-pages are blocks of its body, kept in step after the write | accepted | 2026-12-05 |
| [0007](0007-the-windows-last-tabs-stay-drawn-while-away.md) | The desktop window's last few tabs stay drawn while away | superseded by [0050](0050-mythwright-ships-no-client.md) | 2026-12-05 |
| [0008](0008-permissions-come-with-the-type.md) | Permissions come with the type | accepted | 2026-12-05 |
| [0009](0009-otlp-decoded-here-from-a-pinned-release.md) | OpenTelemetry is received over HTTP and decoded here from a pinned release, with no gRPC and no protobuf library | proposed | 2026-12-05 |
| [0010](0010-the-link-is-hybrid-its-kem-from-aws-lc-rs.md) | The link between installations is hybrid, its KEM from aws-lc-rs | accepted | 2026-12-05 |
| [0011](0011-a-live-query-is-one-table-through-a-view.md) | A live query is one table through a view: a snapshot, row diffs, read-again; nothing stored per subscriber | proposed | 2026-12-05 |
| [0012](0012-who-may-open-a-project.md) | Who may open a project is said by membership, of a workspace and of a project | accepted | 2026-12-05 |
| [0013](0013-the-code-keeps-its-own-words-behind-peoples.md) | The code keeps its own words behind people's | superseded by [0014](0014-one-language-the-code-says-what-people-read.md) | 2026-11-28 |
| [0014](0014-one-language-the-code-says-what-people-read.md) | One language: the code says what people read | accepted | 2026-12-05 |
| [0015](0015-a-stored-or-heard-name-stays-readable-under-it.md) | What a factory has stored or heard under a name stays readable under it | accepted | 2026-12-05 |
| [0016](0016-an-agent-of-no-project-works-where-it-is-asked.md) | An agent of no project works where it is asked, and its turn is that project's | accepted | 2026-12-07 |
| [0017](0017-runs-are-packed-after-90-days-and-deleted-after-a-year.md) | A run is packed after 90 days and deleted after a year, through the Trash | proposed | 2026-12-07 |
| [0019](0019-settings-list-what-is-the-current-workspaces.md) | Settings list what is the current workspace's | proposed | 2026-12-07 |
| [0020](0020-a-nightly-is-held-to-fewer-gates-than-a-version.md) | A nightly is held to fewer gates than a version | accepted | 2026-12-07 |
| [0021](0021-what-telemetry-receives-is-redacted-before-it-is-kept.md) | What telemetry receives is redacted before it is kept | proposed | 2026-12-07 |
| [0022](0022-a-rows-page-is-a-field-of-the-row.md) | A row's page is a field of the row, kept in the journal beside its other fields | proposed | 2026-12-08 |
| [0023](0023-an-external-agent-is-told-through-its-box-and-connected-while-it-follows-it.md) | An external agent is told through its own box, and is connected while it follows it | accepted | 2026-12-08 |
| [0024](0024-what-is-asked-through-the-conductor-is-the-askers-what-runs-unasked-is-the-conductors.md) | What is asked through the conductor is the asker's; what runs unasked is the conductor's | accepted | 2026-12-08 |
| [0025](0025-a-blueprint-says-its-licence-and-ours-may-be-taken-changed-and-shared.md) | A blueprint says its licence, and ours may be taken, changed and passed on | accepted | 2026-12-08 |
| [0026](0026-an-agents-behaviour-is-blueprints-its-slot-activates.md) | An agent's behaviour is blueprints its slot activates; the daemon keeps only the hard rules | accepted | 2026-12-08 |
| [0027](0027-everything-the-factory-starts-gets-only-what-it-was-granted.md) | Everything the factory starts gets only what it was granted, nothing of the daemon's own process | accepted | 2026-12-08 |
| [0028](0028-a-reaction-is-kept-beside-what-it-is-on-and-heard-as-that-is.md) | A reaction is kept beside what it is on, and heard as that is | proposed | 2026-12-09 |
| [0029](0029-an-agent-may-say-something-for-a-person-under-a-grant.md) | An agent may say something for a person, under a grant they give; it is the agent's act, shown as for them | accepted | 2026-12-09 |
| [0030](0030-the-factorys-own-emoji-are-rows-of-its-own-with-their-pictures.md) | The factory's own emoji are rows of its own, with their pictures, and are written by name | proposed | 2026-12-09 |
| [0031](0031-a-council-is-one-member-whose-seats-answer-ballots-apart.md) | A council is one member whose seats answer ballots apart, each in a channel kept to it | accepted | 2026-12-11 |
| [0032](0032-the-inbox-is-the-one-place-anybody-is-told-anything.md) | The inbox is the one place anybody is told anything | accepted | 2026-12-11 |
| [0033](0033-a-blueprint-may-be-applied-by-its-own-permission.md) | A blueprint may be applied by its own permission, and may require more of whoever applies it | accepted | 2026-12-12 |
| [0034](0034-applying-on-someones-behalf-asks-each-blueprints-own-permission.md) | Applying on someone's behalf asks each blueprint's own permission | accepted | 2026-12-12 |
| [0035](0035-a-channel-says-whether-somebody-added-is-asked-first.md) | A channel says whether somebody added is asked first | proposed | 2026-12-12 |
| [0036](0036-a-project-added-through-the-api-starts-as-the-command-line-starts-one.md) | A project added through the API starts as the command line starts one | proposed | 2026-12-12 |
| [0037](0037-a-factory-that-runs-nothing-is-told-so-as-it-starts.md) | A factory that runs nothing is told so as it starts, and keeps it | proposed | 2026-12-12 |
| [0038](0038-an-issuers-statement-is-checked-by-a-key-the-owner-gave.md) | Somebody vouched for from outside signs in with a short statement checked by a key the owner gave, not by asking the issuer | accepted | 2026-12-12 |
| [0039](0039-an-external-agent-may-be-talked-to-and-stays-connected-for-a-grace.md) | An external agent may be the one talked to in a channel, and stays connected for a grace | proposed | 2026-12-12 |
| [0040](0040-a-projects-files-may-be-written-by-a-scope-of-their-own.md) | A project's files may be written by a scope of their own, which reaches nothing else of it | proposed | 2026-12-13 |
| [0041](0041-mythwright-is-a-runtime-for-software-factories.md) | Mythwright is a runtime for software factories | accepted | 2026-12-13 |
| [0042](0042-a-design-document-is-a-graph-across-files.md) | A design document is a graph across files | proposed | 2026-12-13 |
| [0043](0043-mythwright-is-the-only-authority-every-other-layer-acts-with-a-key-it-grants.md) | Mythwright is the only authority; every other layer acts with a key it grants | accepted | 2026-12-13 |
| [0044](0044-a-process-is-a-blueprint-and-small-ones-are-composed.md) | A process is a blueprint, and small blueprints are composed | accepted | 2026-12-13 |
| [0045](0045-an-external-agent-is-there-by-an-open-stream-or-by-work.md) | An external agent is there by an open stream, or by work | accepted | 2026-12-14 |
| [0046](0046-what-an-installation-does-on-its-own-machine-is-held-back-by-no-plan.md) | What an installation does on its own machine is held back by no plan | accepted | 2026-12-15 |
| [0047](0047-who-has-fewer-people-asked-is-a-persons-to-say.md) | Who has fewer people asked is a person's to say, and a gate opens only by a person's choice | accepted | 2026-12-15 |
| [0048](0048-a-projects-work-is-stopped-by-the-runner-cut-or-let-finish-as-the-person-chooses.md) | A project's work is stopped by the runner, cut or let finish as the person chooses | accepted | 2026-12-16 |
| [0049](0049-nothing-rests-on-a-write-the-journal-refused.md) | Nothing rests on a write the journal refused: it is asked again until it is kept, or said not to be | accepted | 2026-12-15 |
| [0050](0050-mythwright-ships-no-client.md) | Mythwright ships no client: the command line and the API are its doors | accepted | 2026-12-17 |
| [0051](0051-a-command-is-defined-once-and-said-in-a-channel-only-where-marked.md) | A command is defined once for both doors, and said in a channel only where it is marked | accepted | 2026-12-17 |
| [0052](0052-a-word-between-the-parts-of-a-fleet-is-taken-from-its-own-tree.md) | A word between the parts of a fleet is taken from its own tree, not from whoever may say its topic | proposed | 2026-12-17 |
| [0053](0053-storage-is-counted-when-asked-and-freeing-is-held.md) | Storage is counted when asked, and freeing space is held | proposed | 2026-12-18 |
| [0054](0054-storage-figures-by-project-from-a-try-that-was-not-whole.md) | Storage's figures by project, from a try that could not read everything | proposed | 2026-12-18 |
| [0055](0055-one-terminal-stream-per-page.md) | The daemon runs login shells and sends one terminal stream per page | proposed | 2026-12-19 |
| [0056](0056-the-work-watcher-has-its-own-grant.md) | The work watcher has its own grant | superseded by [0058](0058-the-work-watcher-has-its-own-grant.md) | 2026-12-21 |
| [0058](0058-the-work-watcher-has-its-own-grant.md) | The work watcher has its own grant | accepted | 2026-12-30 |
| [0059](0059-signed-releases.md) | A release is one list signed offline with two algorithms | proposed | 2026-12-16 |
| [0060](0060-a-part-that-ships-says-the-events-it-declares-of-its-own-project.md) | A part that ships says the events it declares, of its own project, where another that ships started it | accepted | 2026-12-29 |
