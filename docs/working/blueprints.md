# Blueprints: a short history

A *blueprint* was a text in a YAML-like language of the product's own: a
graph of steps that ran once when an instance started, and handlers that
ran each time what they heard happened while it lived, with expressions
in `${ … }` holes, a formatter, a schema, a summary in plain words, a
library of shipped texts (`blueprints/std/`, 76 of them, 14,061 lines),
projects' own texts, forks of shipped ones, vouching for who wrote a
project's file, pins that held a running tree to the texts it reached,
and following of files as they changed. The runner (then the crate `conductor`, now `runner`) read a
text through the crates `reader`, `blueprint` and `texts`.

From 27 November 2026 the language was replaced, one shipped text at a
time, by **behaviours** (a pure `next(view)`, in Rust or JavaScript) and
**settings** (rows, mirrored by TOML files), each raced against the text
it replaced on the same work before it took the text's name. The design
and what each step built are in [behaviours.md](behaviours.md). Then one
change took the language out of the daemon: the three crates, the shipped texts,
the routes and commands that read, checked, laid out or applied a text,
the gates that held shipped texts to plain words and portable commands,
the lines, versions and contract kept of them, and the races.

What is left of it:

- **A package's manifest** (`extension.yaml`) is written in the same
  syntax, and its agent and declared actions with the same expressions
  and templates. They are read by `extensions::reading`, which holds the
  reader that came out of the language for that alone.
- **A factory from before** may hold instances of texts, old runs whose
  rows say a text's steps, and projects' own `.bp` files. As a conductor
  starts, an instance of a text a behaviour stands in for is carried to it
  from what its rows hold; a project's own fleet text hands up and ends;
  any other text is over (`crates/runner/src/upgraded.rs`). Old runs
  are shown from their rows. A project's own text under a behaviour's name
  is said once, as the daemon starts, to be run no longer; its file is
  left where it is (`setup::retired`).
- **Names.** An instance is still called by what it runs in the field
  `blueprint`, and the scopes are `blueprints:read` and `blueprints:run`:
  these are the API's words, kept so that nothing that asks them changes.
  The actions that start, find and stop behaviours by name are
  `instance.start`, `.live` and `.stop` (once `blueprint.apply`, `.live`
  and `.stop`, rewritten in old rows by a step).
