# 0044: A process is a blueprint, and small blueprints are composed

## Status

accepted

## Date

2026-12-13

## Context

Long pieces of agent work were being written outside the runner. An application built on the runtime walked an
interview's steps, a plan, a team and a set-up list in its own server, and only its agent kept their order. A
simulation and an editor built in about a thousand cards were to come next, each as long.

The owner, 2026-12-13: "we need to lean on mythwright as much as possible for these sorts of agentic workflows
because it gives us alot of nice tools out of the box." And: "really anything that involves an agent interaction in
argofab should use a blueprint. not all blueprints need to be agent initiated, some are just automations, but under
the hood they're like the base primitives for orchestrating argofab".

The spec *Guided processes as blueprints* (factory page @-topics-1377) asked three questions about that principle.
The owner chose the recommendation for each the same day, and the analyst's review of the spec was folded in first.

## Decision

- **A blueprint wherever there is a process.** Work of more than one step, any wait (on an agent, a person, a time or
  an event) or a decision is a blueprint, run by the runner. That covers every agent interaction and every automation.
- **A single immediate change stays a plain action or API call.** Renaming, editing a row, switching a setting or
  publishing a page carries no instance. A blueprint may still wrap one, where that helps.
- **Small blueprints, composed; never one giant one.** A journey is several instances, each started by name (`start`,
  `call`): an interview's gates, a fleet's setup, each milestone of a build, a simulation. Publishing is one action at
  the end of what publishes, not a blueprint of its own. Each top instance is looked after by its project's conductor.
- **Generic pieces are Mythwright's; opinionated ones are a package's.** A guided process (`std/guided`), a
  simulation's stages, a release's gate, the checks a step names and the new-project actions ship here. An
  application's own process (its interview, its fleet) ships in that application's package, built on them.

## Reasons

- The runner already gives a process what each application would write again: restarts at every place, every step
  recorded and emitted, versions raced before they are the default, and a supervisor (philosophy 0002 and 0003).
- A process outside the runner is kept in order only by an agent's judgment. Fixed checks and a person's press
  between steps make the outcome of the process deterministic, while the agent's judgment works inside a step.
- A rename as an instance would carry a run, its rows and its events for nothing.
- A small blueprint is changed, restarted, raced and observed alone. A giant one is versioned and raced whole, and
  one run of it would pass the runner's 256 decisions (`behaviour::MOST_DECIDED`).
- Mythwright's core never depends on an application built on it (decision 0041). A package already carries
  blueprints of its own (`behaviours.md`, *As built: the packages' blueprints*).

## Alternatives considered

- **Every change a blueprint, one-step ones too.** Lost: an instance for a rename costs a run and its rows and gains
  nothing a plain action's event does not already say.
- **Blueprints only for agent turns.** Lost: automations wait and decide too, and would lose restarts and history.
- **One blueprint for the whole journey.** Lost: it reaches the ceiling of decisions a run, and a change to one stage
  is a new version of everything.
- **All of it in `std`, an application's interview included.** Lost: what an application asks and in what order is
  that application's opinion, and Mythwright's `std` is for anyone.
- **All of it in the application's package.** Lost: a guided process, a simulation and a release's gate are wanted by
  projects that are no application of anybody's.

## Consequences

- A long agent workflow is written as `std/guided` with a table of steps, or as a small blueprint that starts it.
  Nothing outside the runner decides the order of its steps.
- A guided process stays under the runner's ceiling by working each step as a child of its own (`std/guided-step`).
- An application's server keeps no gate logic: it draws what the instance's events say.
- An application's package names its gates, checks and words; what each check means is Rust with a table of cases,
  in `crates/deciding`.

## Where it lives

- The spec: factory page @-topics-1377, *Guided processes as blueprints*, with the owner's fourteen choices.
- `behaviours/std/guided.js` and `behaviours/std/guided-step.js`, listed in `behaviours::SCRIPTS`.
- `docs/working/behaviours.md`, *As built: a guided process (`std/guided`)*.
- The checks a step names, in `crates/deciding`; the new-project actions, in `crates/setup` and `crates/settings`.
