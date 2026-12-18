# 0050: Mythwright ships no client: the command line and the API are its doors

## Status

accepted

## Date

2026-12-17

## Context

Until now Mythwright served a web client of its own (`ui/`), shown in a browser or in a desktop window
(`desktop/`), and kept it in the same repository. Its checks, its build and its words were held by the same
gates as the daemon. Mythwright's client is being made again, view by view, as an application of its own drawn
by moonglass (`mythwright-client`), speaking to Mythwright only through the API and its events.

The owner, 2026-12-17 (card mythwright-1621), decided that Mythwright becomes fully headless and that its client
leaves the repository, while the owner keeps the same client in daily use. That narrows one bullet of
[0041](0041-mythwright-is-a-runtime-for-software-factories.md), which said a person may run Mythwright "with its
own client and `mw`": it still holds that Mythwright is a whole product on its own, now through `mw` and the
API. It replaces [0007](0007-the-windows-last-tabs-stay-drawn-while-away.md), a rule of the desktop window,
which leaves with the client.

## Decision

- **Mythwright ships no client.** The daemon, the API and `mw` are the product. Everything the API serves is
  sent by a named command, or listed with why in `docs/api/headless.md`.
- **The client that was in it is a repository of its own**, the classic client, kept beside Mythwright's
  repository as `<id>-classic-client`, with its history, its checks and the desktop window. It speaks to
  Mythwright only through the API and the events, as any client does.
- **A client is served when one is put beside the factory.** `cargo xtask install` builds the classic client
  where it is beside the repository and copies it into the installed copy's `ui`; the daemon serves the folder
  it is told, else `ui` beside its program, else the classic client built beside its checkout. With none, its
  address says so, and so does `mw status`.
- **What the daemon needs of what the client had stays in Mythwright as its own files**: the layout blocks,
  what a filter offers, a page's stylesheet, the shipped emoji and the script a site draws a page with.

## Reasons

- The owner's word: Mythwright is the runtime, and moonglass draws everything people see. A client kept in
  the runtime's repository holds every change of the runtime to the client's checks, and the other way round.
- A headless product says its promise in one place: what `mw` does is what the API does. The gate held the
  client's routes to commands; it now holds every route the API serves.
- Kept whole, with its history, the classic client goes on working for the owner every day while the client on
  moonglass replaces it view by view.

## Alternatives considered

- **Keep the client in the repository until the new one covers it.** That was the plan in the spec for the
  new client; the owner chose to take it out now, with the same client kept in use.
- **Copy into Mythwright the client's renderer of a page for a site (29 files) and build it there.** It would
  keep Node in Mythwright's gate and two copies of the same files that drift apart; the built script is kept
  instead, and the classic client writes it where a Mythwright checkout is beside it.
- **Keep the desktop window in Mythwright.** It is a window onto a client and nothing else, so it went with it.

## Consequences

- A free installation from Mythwright's repository alone has no client: it is used through `mw`, the API and
  whatever client is put beside it. A release package carries a client only where one was built beside it.
- The routes the API serves that no command sends and that no client's working explains are listed as still to
  close (15 when this was decided), and the list only shrinks.
- The tables of cases the client and the daemon shared are now two copies, one in each repository; a change of
  meaning is made in both.
- The browser checks of the client, `cargo xtask walks` and the `ui` gate are the classic client's.
- three and the model viewer a page's frame imports (`_app/three/`, `_app/model/`, card 910) are still the
  ones the client's build copies into its folder, served from the client put beside the factory: with none, a
  page that imports three is answered that it is not there. Mythwright keeping them as files of its own is
  the next step of this decision, and [0005](0005-three-is-the-one-library-the-app-ships-to-pages.md) is to be
  read with it.
- From 2026-12-18 (card mythwright-1644, the owner's word), the client beside the repository is Mythwright client,
  drawn by moonglass, in a folder called `<id>-client`. `cargo xtask install` and `package` build and take it
  there, `--desktop` builds the window there, and a daemon run from its checkout serves its `dist`. The classic
  client is installed only by naming it (`--client ../<id>-classic-client`) while the owner still uses it. Where
  this decision's bullets say the classic client, read the client beside the repository.
- The notices a package carries still read what the client bundles from the classic client's build
  (`node build.mjs --notices`), which Mythwright client's build does not yet say: until it does, a package made
  with it is made with the classic client's notices.

## Where it lives

- `crates/served/src/client.rs` (where a client is found and what is said where there is none), `crates/api`
  (`serves_client` in `/api/meta`), `crates/cli/src/work.rs` and `crates/manual/src/help_desktop.rs`
  (`mw status`, `mw help client`).
- `xtask/src/install.rs` and `xtask/src/packing.rs` (`--client`), `xtask/src/headless.rs` and
  `docs/api/headless.md` (the `headless` gate), `xtask/src/glossary.rs` (the `glossary` gate).
- `crates/design/shipped`, `crates/windowed/shipped`, `crates/pages/shipped`, `crates/emojis/shipped` and
  `crates/design/drawn/topic.js`.
