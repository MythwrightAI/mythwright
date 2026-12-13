# 0036: A factory that runs nothing is told so as it starts, and keeps it

## Status

proposed

## Date

2026-12-12

## Context

A factory somebody hosts for another person must not run that person's
programs on the host's machine. Their programs run on machines they link to
it as devices. Card 1363 asked for such a factory as the same program as
every other, told apart only by how it is started, and asked which way to
tell it: a flag like `--walls`, or a setting kept like a profile's name.

## Decision

`--runs nothing` (or the variable `MW_RUNS`) starts a factory that
starts no program on its own machine: a step's command, a service, a page's
block of code, a package's program or an agent's. It is given as `--walls`
is, and passed by `up` to each daemon it starts. Unlike `--walls`, what it
said is kept in the factory's journal: a start that says nothing keeps it,
and `--runs here` undoes it. A copy of the factory does not carry it.

Each refusal is one sentence saying where the work should go. A step whose
action could run on a linked device from what its step hands it
(`ActionSpec::sendable`: `shell`, a package's actions) goes to the device its
owner named (`mw device programs <name>`), where its step names none, as
`device:` would send it. Nothing else is sent anywhere.

## Reasons

- A host restarts factories with tools of its own. A flag forgotten once
  would run a customer's programs on the host's machine, so the safe state
  is the one kept.
- Given like `--walls`, it needs no other build and no setting a person
  inside the factory could change: whoever starts the program decides.
- Routing by a rule asks only where a step goes, so the runner learns no
  process. The gateway, which owns devices, answers (`Remote::placed`).

## Alternatives considered

- **A flag only, kept nowhere, as `--walls` is.** Simple, but one missed
  flag on a restart runs everything on the host.
- **A setting a person changes inside the factory.** Its owner could then
  run programs on the host's machine, which is the host's to decide.
- **Sending services to the device too.** A service is kept by an instance
  where it runs, which a step sent alone does not have; it is refused with
  the way to do it (`instance.start` with `device`).

## Consequences

- Agents' turns are refused until they can run on a linked device (card
  1364). The built-in assistant and external agents work as before.
- The factory's own git work (worktrees, merges, history) still runs on its
  machine: it is the factory's own tool, not a person's program.
- A step sent by the rule asks no more of whoever applied it than running it
  here would; the device holds it to what its own owner allows.

## Where it lives

`hosting::elsewhere` (the mode, its sentences, what is kept), the checks in
`hosting` (`shell`, `service.start`, a service's launch), `ran`, `extensions`
(a package's program and the `Adapter` trait), `agents` (turns and `agent
try`); `gateway::programs` and `runner::Remote::placed` for sending; the API
suite's `runsnothing.rs`.
