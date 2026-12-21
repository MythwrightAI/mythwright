# An agent with root-like access

Most agents should hold little: the areas their work needs, and nothing else. Sometimes a person wants one agent to do
nearly everything they could do themselves, so that it can set up projects, start fleets and look after the factory
without asking at every step. This page says which scopes give an agent that reach, what it still cannot do, and how
to watch it and take it back.

Give this to one agent you trust as you would trust a person with your machine. It is not a setting for every agent.

## The set of scopes

An agent's scopes are given whole: `--scope`, once for each, is everything it holds afterwards, so a change says the
full list again. These together are as close to the owner's reach as an agent can come:

```sh
mw agent add helper \
  --scope admin --scope projects --scope channels --scope inbox --scope board --scope records \
  --scope columns --scope search --scope agents --scope fleet --scope blueprints --scope shell --scope emit
```

| Scope | What it adds |
|---|---|
| `admin` | The factory's own settings, members, packages, devices and processes. |
| `projects`, `channels`, `inbox`, `board`, `records`, `columns`, `search` | Reading and changing every project's work. |
| `agents` | Adding agents and changing what their rows say. |
| `fleet`, `blueprints` | Starting and applying a project's fleet and any blueprint. |
| `shell` | Commands run on this machine, as the person who runs the daemon: a fleet's steps run them. |
| `emit` | Saying events of the factory's own kind, as a fleet's stages do. |

Somebody can give an agent only what they hold themselves. `http`, for one, is not the owner's by their role, so it is
given only by whoever holds it, and the set above leaves it out.

## Why a fleet needs all of it

A blueprint acts with the authority of whoever applied it. A fleet started by an agent runs its stages as that agent:
taking a card says one event, working it runs commands, handing it on says another. Where the agent lacks one of them,
the stage fails and says which scope it needed. With the set above, a fleet an agent starts works as one a person
starts would.

## What it still cannot do

Some acts are a person's alone, done while elevated, and no agent or key ever holds them
([security](working/security.md), *Elevated access*):

- Giving or taking anybody's scopes, including its own, and changing groups.
- Trusting a project's own files to stand in for what ships, and letting an agent's program past its wall.
- Reading a kept channel it is not in.
- Deleting anything for good, or starting a profile over.

Nothing reads a secret back, whoever asks. A table kept private stays readable by the owner alone.

Approvals stay a person's act too. An agent may say the events a fleet says when a card is approved, but a person's
yes is what a review waits for; give no agent work that asks it to approve its own.

## Watching it, and taking it back

- Every act is an event that names who did it (`event.source.actor`): `mw events` shows them, and a card's or a
  record's history says who changed what.
- `mw agent list` says what each agent holds.
- Give a narrower set with `mw agent add <name> --scope …`, or take everything with `--no-scopes`. What it holds changes
  from the next thing it asks.
- A fleet the agent started keeps running as it until somebody applies it again; stop it with `mw stop <process>`
  and start it again with `mw fleet init <project>` as yourself.
