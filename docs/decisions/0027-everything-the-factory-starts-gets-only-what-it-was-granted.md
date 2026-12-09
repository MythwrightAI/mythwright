# 0027: Everything the factory starts gets only what it was granted

## Status

accepted

## Date

2026-12-08

## Context

The factory starts programs on people's behalf in several ways: an agent's program for a turn, a project's
services and the steps of its pipelines and builders, a health check, a page's code block, and a package's
own program for its declared actions (`gh`, `curl`). What each was handed was decided one kind at a time.
Agents were held to what their environment marks for them from the start, behind the wall where there is
one. Services and steps were not: started without a wall (the wall turned off, Windows, macOS, the factory's
own steps), they had the daemon's whole environment, which was found on 2026-12-08 while filming a promotion,
when a session token from the shell that started the factory reached a sample shop (card 1182, fixed the same
day). A package's program still has it. Each gap was found by accident, one surface at a time.

The owner asked whether the decisions that led here were on the right path, and agreed (2026-12-08) to make
what a started program receives one rule rather than a choice made again for each kind.

## Decision

Whatever the factory starts receives only what it was granted, and nothing of the daemon's own process:

- **Variables:** a short list every program needs to run at all (`hosting::clean_env`: PATH, HOME, the
  locale, temporary folders, the toolchains, the platform's own on Windows), what the application sets
  itself, and exactly what is granted: an environment's variables and the secrets named for it, or, for a
  package's program, the variables its manifest declares.
- **Where it is declared:** by whoever asks for it to be started: an environment for a service or a step, an
  agent's slot for an agent, a package's manifest for its program. A grant is visible where it is made.
- **One way to start a program:** every place in the code that starts one is listed with whom it is for
  (`crates/hosting/tests/suite/spawned.rs`), and each that starts something on a project's behalf goes through
  the clean start or the wall. A new place to start a program is added to that list, or the test fails.
- **The wall is the boundary where there is one.** A clean environment keeps variables out; it does not keep
  an unwalled program from reading files of the person's home. Where a wall exists (Linux, bubblewrap) the
  aim is that everything started for a project runs behind it with the files it declares; where none exists
  (Windows, macOS) the clean environment is the most the factory can do, and it says so.

## Reasons

- Permissions as granular as possible (the owner, 2026-12-04): nothing should hold more than it was given,
  and a grant should be something a person can see and change (philosophy 0001).
- Blueprints and packages are to be shared and changed by others (decision 0025): a program from a package
  somebody else wrote must not quietly receive every secret of the person who installed it.
- Deciding it once ends finding the next gap by accident: the list of places a program is started makes a
  new one visible in review, and the rule says what it must do.

## Alternatives considered

- **Keep deciding per kind, fixing gaps as found.** Lost: it is how 1182 happened, and the next kind added
  (a new adapter, a new action family) would face the same choice with nothing to hold it to.
- **A deny list of variables known to be secret** (tokens, keys). Lost: nobody can list every secret's name,
  and a deny list fails open; a grant list fails closed.
- **Wall everything now, on every platform.** Not possible: Windows and macOS have no wall here. Walling
  package programs on Linux stays an aim, to be specified with evidence before it is built.

## Consequences

- A program that relied on a variable of the shell that started the factory (`DOCKER_HOST`,
  `SSH_AUTH_SOCK`, `LD_LIBRARY_PATH`, a token exported for a tool) no longer sees it unless it is granted:
  given as an environment's variable, or declared by a package's manifest. The guides say so.
- A package's manifest gains a list of the variables its program may take from the person's environment,
  shown when the package is installed (card filed 2026-12-08).
- The wall for package programs and whether API-only packages need a program at all (an action that makes
  the declared call itself, to the one host the package names) are open questions, to come to the owner as a
  spec with evidence.

## Where it lives

- `crates/hosting/src/proc.rs` (`clean`, `Launch::start`), `hosting::clean_env`, `hosting::fenced` (health
  checks), the wall (`Held::dress`, `wall::INHERITED`), `extensions::performed` (a package's program).
- `crates/hosting/tests/suite/spawned.rs` (every place a program is started), `crates/api/tests/suite/cleanstart.rs`
  (a variable planted in the daemon reaches no step, service, health check, pipeline or builder).
- `docs/working/security.md`, `docs/environments.md`, `docs/extensions.md`, `mw help environments`.
