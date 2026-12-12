# 0034: Applying on someone's behalf asks each blueprint's own permission

## Status

accepted

## Date

2026-12-12

## Context

[0033](0033-a-blueprint-may-be-applied-by-its-own-permission.md) let `run:<name>` apply one blueprint, asked
where every apply is. It left the doors that apply on somebody's behalf asking `blueprints:run` whole, "for now:
lowering it is a change of its own": the actions a blueprint applies others with (`project.set_up`,
`instance.start`, `compare.*`), the routes that apply what they choose (adding a project and setting one up,
saving a setup, a conductor applied again, taking an offer, running an environment's builder, a comparison and a
flag's), adding an agent by hand, and an agent's row's `activates`, which the fleet applies as whoever applied
it. Card 1348 asked for each to ask the named blueprint's permission, `blueprints:run` still holding all, with
permissions as granular as possible and never lowered (the owner, 2026-12-04). 0033 holds; this takes up what
it left.

## Decision

- **Each door asks what it causes to be applied, each by its name.** Whoever runs it may apply some blueprint
  (`require_applying`) before anything is read, and each blueprint it then applies is asked by name
  (`require_apply`, the sentence 0033's refusal says) before anything is started, given or written.
- **What a door applies that the caller did not name is asked all the same.** Adding a project asks
  `std/project` and each row that is on; a setup asks each row it names; adding an agent by hand asks
  `std/agent` and what it activates (what ships for every agent where it says nothing); a conductor applied again
  asks `std/conductor`; a comparison asks what it is of, what each way starts in its place and what is started
  beside it, and a way whose text was sent asks `blueprints:run`, since no name the factory keeps is it.
- **An action says it applies by name** (`ActionSpec::applying`): its capability is `blueprints:run`, which
  holds every name, and the runner asks of whoever runs it only that it may apply some, the action asking each.
- **A list may say each word takes a scope of its own** (`takes: { each: run, usual: ... }` of a field). An
  agent's row's `activates` says so (std/fleet 36): writing `beta` takes `run:beta`, `usual` and `none` take what
  ships for every agent, which they start or stop, and what a row names stands while it names it.
- **What does not apply keeps `blueprints:run`.** Loading a blueprint (an example, a builder made), making a
  version current, removing one's own, stopping an instance (`instance.stop`, the route) and a fleet's own start:
  `run:<name>` is applying that one, never changing what it is or what runs.

## Reasons

- The caller should hold each blueprint it causes to be applied (philosophy 0001, decision 0033): a door that
  applied for whoever held `run:` of something else, or asked more than the blueprints it applies, would be no
  way to say what a script or an agent may do.
- Asking up front, before anything is given, keeps a project from being set up by halves and a change from being
  refused once it is made (security.md).
- A field's own declaration says what writing it takes, where it is seen and changed with the table, rather than
  a check kept somewhere else.

## Alternatives considered

- **Keep `blueprints:run` on the doors that apply what the factory chooses.** It would ask more than the
  blueprints applied, and leave `run:` keys unable to add a project with only what they may apply.
- **Ask a project's rows as each is given.** A row refused after others were given would leave half a project
  and a refusal after a change was made.
- **`takes: each` for `activates`.** Each word would be a scope written, not a blueprint, and `usual` and `none`
  would be scopes no one holds.

## Consequences

- A project's tables of a fleet made before 36 keep `activates` taking `blueprints:run` until the fleet is applied
  again, which declares it anew: stricter until then, never looser.
- A door added later that applies on somebody's behalf asks each blueprint by name, or says why not.

## Where it lives

- `behaviour::ActionSpec::applying`, `runs::ran::permit_action` and `may_use`.
- `setup::given::may_give`, `setup::usual::may_set_up`, `setup::setups`, `setup::byhand::may_apply`.
- `comparisons::shaped::may_apply`, `Comparison::may_apply`; `deployed::compared`, `flags`, `deploys`.
- `api::routes::conductors`, `offered`, `work`; `resources::used`.
- `typed::named`, `typed::stood::still_named`; `behaviours::tables` (`activates`), `behaviours::fleet` 36.
- `crates/api/tests/suite/behalfrun.rs`; `greeted.rs`, `flags.rs`, `deploys.rs`; `docs/working/security.md`.
