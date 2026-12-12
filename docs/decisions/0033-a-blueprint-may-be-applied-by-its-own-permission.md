# 0033: A blueprint may be applied by its own permission, and may require more of whoever applies it

## Status

accepted

## Date

2026-12-12

## Context

Applying any blueprint took one scope, `blueprints:run`. On 2026-11-22 the owner asked for more: "some
blueprints need more authorization than others, so each blueprint should be able to have its own
permission, not only the global blueprints:run" (card 282). Their standing word (2026-12-04) is that
permissions are as granular as possible and never lowered for convenience.

What a blueprint's steps take was already held step by step, as each was decided, of whoever applied it, and
of whoever applied it over a running instance as somebody else. Nothing was asked as a blueprint was first
applied beyond `blueprints:run`, so a blueprint whose risk is not in any one step (one that starts what costs
money, or acts on another's behalf) had no way to say so.

## Decision

- **`run:<name>` lets its holder apply that one blueprint, and apply it again, and no other.** It is given to
  a key, a person or an agent as any scope is, without `blueprints:run`. It names the blueprint without its
  version, and holds no pattern.
- **`blueprints:run` holds every `run:<name>`.** Whoever may apply any blueprint may apply each, give each and
  make a key of each. It is the one scope that is a part of another beside its own area.
- **It is asked where every apply is asked, once.** The route `mw apply` asks, applying a process again, a
  step that calls or starts one, what a slot activates and a fleet's rows start, and what a start applies
  again are all held by the same check, as whoever applies.
- **A blueprint may say what whoever applies it must hold (`requires` in its meta).** That is asked of whoever
  applies it, by every way, before anything is started or changed, beside what its steps take. Each is a scope
  the factory checks and never one held only while elevated, checked as the blueprint is loaded.

## Reasons

- Permissions as granular as possible: a script that deploys needs to start one blueprint, not every one.
- One place asks it, so no way to apply is left out, now or when a new way is added.
- Letting `blueprints:run` hold each name keeps what people hold today meaning what it meant, and keeps a key
  from holding more than its maker.
- `requires` says in the blueprint what its author knows it needs, where it is seen and changed with it
  (philosophy 0001), rather than in a list kept somewhere else.

## Alternatives considered

- **Check every declared permission as a blueprint is first applied.** It would refuse at once what is
  refused today step by step, and would ask a fleet's applier for everything an optional step might take. A
  blueprint's own `requires` says what is asked up front, and nothing else changes.
- **Reuse `holds` for it.** `holds` is the most what a blueprint calls or starts may use, which a person
  applying it need not hold all of; giving it a second meaning would refuse fleets their usual appliers.
- **Patterns (`run:std/*`).** A pattern would grow with every blueprint loaded under it, which is a grant
  nobody saw made. Left out until asked for.
- **Make the actions that apply on a blueprint's behalf ask by name too** (`project.set_up` and the rest).
  They keep `blueprints:run` as their capability for now: lowering it is a change of its own.

## Consequences

- A blueprint that calls or starts another needs that one's scope too, from whoever applies it. A fleet starts
  many (its roles, each agent's slot, what each activates, its stages), so `run:` scopes suit a blueprint that
  starts few, and a fleet is applied with `blueprints:run`.
- Routes that apply what they choose (setting a project up, setups, conductors, examples) still take
  `blueprints:run`.

## Where it lives

- `kernel::principal` (`RUN`, `APPLIES`, `run_scope`, `PART_OF` in `covers`, `may_apply`, `require_apply`).
- `runner::Engine::apply_once`, `runner::current` (`again`), `runs::ran::permit_applying` and `may_apply_over`,
  `runner::asked::required` and `needs_of`.
- `behaviour::Meta::requires`, `behaviour::requires_well`, `modules::said`.
- `crates/api/tests/suite/runnamed.rs`, `crates/cli/tests/suite/runnamed.rs`, `crates/kernel/tests/suite/scopes.rs`.
- `docs/working/security.md`, `docs/blueprints.md`, `mw help key`.
