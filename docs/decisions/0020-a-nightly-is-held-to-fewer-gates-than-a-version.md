# 0020: A nightly is held to fewer gates than a version

## Status

accepted

## Date

2026-12-07

## Context

Every train was held to everything a version is: the whole gate, the
gate again on four processors, `cargo xtask ways`, the size and budget
ceilings as hard stops, every test that fails now and then fixed before
anything lands, and the hosted gate's suites played every way on the
pull request to `main`. On 2026-12-07 a train carrying OpenTelemetry's
rows, its switch and its nightly trim (O3 to O5) waited a day behind two
crates a few dozen lines over their ceiling and two tests that failed one
time in five, while the trains ahead of it were mostly small fixes to the
client. The owner: "we should lower some gates for nightly version but
maintain current gates for actual version updates", and get features
such as the telemetry in as soon as possible.

## Decision

There are two bars.

- **A nightly** (a train landing on `release`, and the night's pull
  request from `release` to `main`) passes `cargo xtask check --nightly`:
  every gate, but `size` and `budget` are said and do not fail it. The
  hosted gate on that pull request runs the same, and does not play the
  suites every way nor build the desktop program. A test that fails and
  then passes when run once again is carded and does not hold the
  nightly. The gate on four processors and `cargo xtask ways` are not run
  for it, unless the train changes where anything is kept or how the
  journal commits.
- **A version** (a tag `v<version>`) is held to all of it, as before:
  `cargo xtask check` with nothing held, on four processors; `cargo xtask
  ways`; the hosted gate with its every-way plays and the desktop build,
  asked for on the commit to be tagged; and no card open for a test that
  fails now and then.

What never moves for either: the gates that keep a person's data, their
privacy and the product sound (`offline`, `test`, `ui`, `clippy`, `fmt`,
the static gates, the written contract and the migration steps), and the
upgrade played on a copy before an installed factory takes a train.

## Reasons

- A feature waiting on a line count or a flake helps nobody: the code is
  put in shape, and the flake fixed, before the version that people pin.
- Size and budget keep the code workable; they do not keep anybody's
  data. Their failures are still said every night, so they do not grow
  unseen.
- The four-processor gate, the every-way plays and the desktop build
  are each a machine's half hour or more, and find what they find rarely;
  once a version is enough to keep what is pinned sound.

## Alternatives considered

- **Raise the ceilings.** Moves the line; the next train meets it again,
  and the version would carry the raise.
- **Lower everything for a nightly, `offline` and the suites included.**
  A nightly is what the owner's own factory runs; what keeps their data
  and their privacy holds there as anywhere.
- **No `--nightly`: the landing scripts ignore `size` and `budget`.**
  Then the hosted gate on the pull request to `main` would still fail on
  them, and the exception would live in scripts nobody else reads.

## Consequences

- `main` may hold a crate or file over its ceiling, or a build over its
  budget, between versions. Each is said by every night's check, and is
  put right before a version is tagged.
- Before a version: the whole gate with nothing held, on four
  processors, `ways`, the hosted gate asked for by hand on the commit, and
  every flake card closed.

## Where it lives

- `xtask/src/gates.rs` (`HELD_FOR_VERSION`) and `xtask/src/main.rs`
  (`check --nightly`).
- `.github/workflows/gate.yml`: `--nightly` and no every-way plays or
  desktop build for a pull request from `release`.
- `CONTRIBUTING.md`, *Branches* and *Releases*.
