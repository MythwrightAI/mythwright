# The documents

Every document of the repository, by what it is for. A guide marked
*in the program* is built into it: `mw about guide <name>` says it, a
client's page about the program shows it, and `mw docs export` writes it
out.

Mythwright ships no client ([decision 0050](decisions/0050-mythwright-ships-no-client.md)).
Where a guide says *the client*, it means Mythwright client, a
repository of its own put beside this one; its own documents are there.

## Getting started

| Document | What it says |
|---|---|
| [../README.md](../README.md) | What Mythwright is and is not, its status, what it needs, and one route from source to a first card. |
| [install.md](install.md) | Release packages, Windows and macOS, building from source, where a client comes from, and which build to take. |
| [first-ten-minutes.md](first-ten-minutes.md) | A real agent on a card, what a project starts with, the fleet's tables, and two ways compared, as commands. |
| [blueprints-by-example.md](blueprints-by-example.md) | Four short blueprints to copy: a board in your own columns, an event of your own, the bot, a rule that keeps time. |
| [first-run.md](first-run.md) | The first hour in the client, step by step, and what to try next (*in the program*). |
| [about.md](about.md) | What it is for and what it is not; `mw about` says it, and so does a client's page about the program (*in the program*). |
| [protected.md](protected.md) | What is protected, and what is not. Read it before running it anywhere that matters. |
| [root-agent.md](root-agent.md) | One agent given root-like access: the scopes that do it, what stays a person's alone, and taking it back. |
| [upgrading.md](upgrading.md) | Moving to another build and back, and what an earlier program left behind becomes. |
| [checking-a-release.md](checking-a-release.md) | Check a first signed release before unpacking it. |
| [../AGENTS.md](../AGENTS.md) | For an agent asked to install it, or to change its code. |

## User guides

| Document | What it says |
|---|---|
| [projects.md](projects.md) | A project's folder: where it is, and moving it (*in the program*). |
| [fleet.md](fleet.md) | A project's fleet: who is in it, and what is done with each card in each column (*in the program*). |
| [blueprints.md](blueprints.md) | What decides what happens next, writing your own and racing it against the one that ships (*in the program*). |
| [settings.md](settings.md) | A project's settings as TOML files of its folder, kept with its rows (*in the program*). |
| [extensions.md](extensions.md) | Adding an agent, and writing a package for one or for another product (*in the program*). |
| [own-agent.md](own-agent.md) | An agent whose program has no package here (*in the program*). |
| [pages.md](pages.md) | Pages beside the channels, in wikis, each with a discussion or without (*in the program*). |
| [library.md](library.md) | A project's Markdown files as a library: written in, commented on, published as pages (*in the program*). |
| [following.md](following.md) | Being told in your inbox when a page, a board, a table, a channel or a project changes (*in the program*). |
| [mockups.md](mockups.md) | Pages to try an idea with, each a folder of plain web files (*in the program*). |
| [views.md](views.md) | Showing a chart or a page in a channel (*in the program*). |
| [environments.md](environments.md) | A project's own environments, their variables and feature flags (*in the program*). |
| [profiles.md](profiles.md) | `prod` and `dev1` as factories that share nothing, and one started from a copy of another (*in the program*). |
| [stores.md](stores.md) | Keeping a table in a database a blueprint makes and hosts (*in the program*). |
| [recording.md](recording.md) | Recording builds, deploys and other outside work as tables, from what scripts say (*in the program*). |
| [automations.md](automations.md) | What is done by itself when a row is added, changes or comes to match. |
| [ab-testing.md](ab-testing.md) | One card worked several ways at once, and judged. |
| [approvals.md](approvals.md) | Asking for a change you may not make yourself. |
| [chain.md](chain.md) | Who is next when a card waits on somebody. |
| [connect.md](connect.md) | A CSV or JSON file of a project made a table, once or kept in sync. |
| [councils.md](councils.md) | A channel member that several seats sit on. |
| [discussions.md](discussions.md) | A channel's agents talking something over in a thread. |
| [places.md](places.md) | Where commands run today, how an agent's program is walled, and places planned beyond the device. |

## Examples

| Document | What it follows |
|---|---|
| [example-ab-service.md](example-ab-service.md) | A/B testing a change to a service, from the change to the decision (*in the program*). |
| [example-choosing-models.md](example-choosing-models.md) | Two models or two prompts compared on the project's own cards (*in the program*). |
| [example-self-maintaining.md](example-self-maintaining.md) | A nightly check turned into cards that agents work and a council reviews (*in the program*). |
| [example-team-wiki.md](example-team-wiki.md) | A wiki an agent brings up to date after each merge (*in the program*). |
| [example-preview-pipeline.md](example-preview-pipeline.md) | A branch built and served by an environment, tried and passed from the inbox (*in the program*). |
| [ab-run-opus-sol.md](ab-run-opus-sol.md) | A real A/B run, Claude Opus 5.5 against GPT-5.6 Sol, on five of the project's own cards. |

The repository's `examples/` folder holds the blueprints and packages
these use.

## Reference

| Document | What it says |
|---|---|
| [api.md](api.md) | The daemon's HTTP API: keys and scopes, errors, events, a worked example (*in the program*). |
| [api/routes.md](api/routes.md) | Every route, with the scope it takes. |
| [api/headless.md](api/headless.md) | The routes no `mw` command sends, each under why not, and those still to be given one. |
| [releases.md](releases.md) | What each release is, newest first (*in the program*). |
| [status.md](status.md) | What you can do with it today, its known limitations, what is tested, and what is known not to hold. |
| [glossary.md](glossary.md) | Each word people read beside the code's word, and what it means. |

`mw help` lists every command, and `mw help <command>` says one in full.

## Internal

How the program is built, and why. These are for whoever works on it.

| Document | What it says |
|---|---|
| [philosophy/](philosophy/README.md) | The ideas every design is held to. |
| [decisions/](decisions/README.md) | The ledger of architectural decisions, with their reasons. |
| [architecture.md](architecture.md) | How it is put together, and why. |
| [working/](working/) | A file for each area of the code: read the one you change. |
| [design/](design/) | Design records of parts being built. |
| [vision.md](vision.md) | Where the product is going, what will be paid, and what stays free to run yourself. |
| [roadmap.md](roadmap.md) | What is planned, and what is being designed. |
| [build-times.md](build-times.md) | Why the build is arranged as it is, and what it costs. |
| [archive/](archive/) | What a document once said and no longer needs to; nothing is deleted. |

The `.csv` files beside these are the build's and the tests' measured
history, written by `cargo xtask` commands.
