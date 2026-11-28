<!-- public -->

# Blueprints

**The blueprint language has been removed.** How work goes is said in
settings (rows of a project's tables, and the TOML files that mirror
them: [settings.md](settings.md)) and behaviours (what decides what
happens next, in Rust for what ships and in JavaScript for anything of
your own: [behaviours.md](behaviours.md)).

A blueprint was a text in a language of the product's own: steps,
handlers, expressions and templates, read and checked by the daemon and
run by its conductor. Each one that shipped was replaced by a behaviour of
the same name, and then the language went, with what was made for it: the
checker and its schema, the formatter, summaries, pins, vouching,
following, forks, `mw fmt` and applying a file.

What it means for a factory:

- **What ran on a text goes on.** As a factory from before starts, each
  instance that ran a text that shipped is carried to the behaviour of its
  name, and goes on where it was.
- **A project's own text is retired.** It is not run, and the factory says
  so once, with what to do: load a behaviour of your own (`mw behaviour
  load`), or change a row of settings.
- **Applying is by name.** `mw apply <name>` starts a behaviour (`mw
  behaviour list` says which there are); a file is refused, saying so.
- **Old runs are still read** as they were: `mw runs`, `mw run <id>` and
  `mw logs <id>`.

The words a step was handed (`text.put`'s prompts) are files: those that
ship come with the program, and a project's own are kept in the factory's
place for the project (`@blueprints/` among its files, `mw file read
<project> @blueprints/prompts/<name>.md`).
