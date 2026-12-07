# 0019: Settings list what is the current workspace's

## Status

proposed

## Date

2026-12-07

## Context

The owner, 2026-12-07, on Settings › Credentials in the Mythwright workspace, which listed the agents of another
workspace's project (card 1058): "I think having global settings is something I go back and forth on; for now can we
just ensure the settings are workspace specific? I shouldn't see the nephilim credentials here in the mythwright
workspace (only in the nephilim workspace)."

Settings was one list of the factory's whatever workspace the side panel was of. Decision 0012 says who may open a
project; it says nothing of what a list shows of the projects one does open.

## Decision

A list of Settings that shows things of projects shows those of the workspace the side panel is of, and what is of no
project, the factory's, beside them under a small Factory heading.

- Credentials: an agent by its project; a key for scripts by the workspace it was made in, which a key made from now
  on keeps; a key from before by the project its scopes say events of (`emit:build.ran.<project>`); one naming none,
  and a device's, the factory's.
- Secrets: by what names each (an agent, a service, a running instance) and that thing's project; one named by nothing
  of a project is the factory's.
- The Trash: by the project of what is in it; a project forgotten by the workspace it was in; a channel by its
  project's, or the workspace it was the own of.
- The record of elevated access: each request done by the project its path named; one that named none in every
  workspace.

The route behind each list takes the workspace (`?workspace=`) and answers only that; asked of a workspace whoever asks
is not shown, it answers as for one that is not there (decision 0012). Asked of none, a route answers as it always
did. A list is never held back in the client alone.

What is the person's (theme, appearance, keys, code blocks, time) and what is the factory's whole (Plan, Devices,
Files of this machine, how long logs and the Trash keep, the program's experiments) are as they were.

## Reasons

- It is what the owner asked for: a workspace's Settings is that workspace's.
- Answered by the daemon, the same holds at every door: the client, the command line, a script. A list filtered in the
  client alone would hand every workspace's things to anyone who asked the route.
- What is of no project belongs to no workspace and to all of them: listing it in each, under its own heading, keeps
  it findable wherever one is, and says why it is there.

## Alternatives considered

- **Global settings, as before.** The owner goes back and forth on them; for now they are what was asked away. If they
  come back, an entry superseding this one says how.
- **Filtering in the client.** Rejected: the daemon would still answer everything to whoever asked.
- **Factory things in no workspace's list.** Rejected: a key naming no project, or a device, would be listed nowhere.

## Consequences

- A key made from now on keeps its workspace (`credentials.workspace`, a step of `identity`), and a request done
  elevated keeps the project its path named (`elevated_did.project`), which the doors put on its answer.
- A key moved between workspaces' work stays listed where it was made; one from before goes by its scopes.
- The experiments and the logs' setting stay the factory's: they name no project, and the list of experiments is empty
  today.

## Where it lives

`crates/api/src/routes/spaced.rs`, the credentials route (`routes/fleet.rs`), the Trash's (`api/src/trash.rs`), the
record of elevated access (`routes/elevated.rs`, `doors.rs`), secrets (`deployed/src/secrets.rs`),
`workspaces::Workspaces::asked` and `Workspace::holds`; the client's `spaced.ts`, `views/credentials.tsx` and the
panels that read them; the API suite's `spacedsettings.rs` and the client check `spacedsettings.mjs`.
