# 0026: An agent's behaviour is blueprints its slot activates; the daemon keeps only the hard rules

## Status

accepted

## Date

2026-12-08

## Context

On 2026-11-22 the owner decided that an agent's slot is set up by a blueprint. One shipped blueprint,
`std/agent`, is applied by every way an agent is added, its params are the slot's settings, and a
person may fork it to offer other options. That covered how a slot is made, not what an agent does
once it works.

On 2026-12-08 the owner asked for an agent to mark a message it is working on with a ⏳ reaction and
take it off when done, in place of the line "X is on it", and to put a 👍 on a request it takes up.
They then said: "which, because it's behavior, should be expressable through blueprints. we should
set it up as autoregistered base blueprints for agent slots (the slot then activates the blueprint
which wires up the behavior for reacting to emojis)". Asked whether to record that agent behaviours
are driven by blueprints, they agreed.

Some of what agents do today is written into the daemon in Rust: the "is on it" line, and parts of
how a turn is told and handed back. A change to any of it takes a release.

## Decision

- **What an agent does beyond the hard rules is a blueprint its slot activates.** That covers:
  - how it acknowledges and shows it is at work (reactions);
  - what it does as a turn starts, ends, fails or is taken up after a restart;
  - how it chooses whether to answer what it was not named in (card 1170);
  - how it hands work back.
- **Base blueprints ship with the program and are registered for every slot, on by default.** Which
  blueprints a slot activates is a setting of the slot, a param of `std/agent`. A person may turn
  one off, put their own in its place, or add another, while the factory runs (philosophy 0001 and
  0003).
- **The daemon keeps only the hard rules, as actions:**
  - who may do what;
  - that nobody gives what they do not hold;
  - that an agent never raises or changes its own permissions;
  - walls and credentials;
  - who an act is credited to (decision 0024);
  - one write per change, with its event.

  A blueprint calls the actions; it cannot step around them.
- **What an agent's behaviour blueprint does is seen** (philosophy 0002). Each run is in the
  history, credited as 0024 says.

## Reasons

- Behaviour is what people will want to change most, per agent and per place. A change to Rust
  waits for a release; a blueprint is changed while the factory runs.
- It is the same rule that already holds for a slot's setup (2026-11-22) and for everything else
  that decides what happens next: deciding is a blueprint, and doing is an action.
- Base blueprints on by default keep a new factory working well with nothing set up, and a person
  who wants otherwise changes a setting, not the program.

## Alternatives considered

- **Behaviour written into the daemon, with settings to turn parts on and off.** Every new kind of
  behaviour would wait for a release, and the settings would only switch what Rust already does.
- **Behaviour per project rather than per slot.** Two agents of one project often want different
  behaviour, for example a reviewer and a worker. A project can still set what its slots activate
  by default.
- **Leaving it to each agent's prompt.** What an agent is told is not a guarantee, and it does not
  show in the history as an act.

## Consequences

- Card 1177 builds the reactions as a shipped JavaScript blueprint each slot activates, on the
  actions of card 1168, and retires the "is on it" line.
- Card 1170 (soft attention) is designed as a slot blueprint.
- Agent behaviour now written in Rust is moved to blueprints over time, as cards. The bar is the
  2026-11-16 one (no deciding in Rust beyond the hard rules), and a moved behaviour is raced against
  the one before where it changes what a running agent does (`docs/working/behaviours.md`).
- `std/agent` gains a param listing what the slot activates. A factory from before is given the
  base list as it starts.

## Where it lives

- `std/agent` and the shipped behaviours (`behaviours/std/`, `behaviours::SCRIPTS`).
- The actions of `agents`, `talk` and the reactions (card 1168).
- `docs/working/agents.md` and `docs/working/behaviours.md`.
- Philosophy 0001 to 0003, and decision 0024.
