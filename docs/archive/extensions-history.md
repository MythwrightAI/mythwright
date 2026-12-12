# What docs/extensions.md once said

Passages of [extensions.md](../extensions.md) moved here on 2026-12-11 (card 1329), as they were written: dates, history and pointers into the code that a reader of the guide does not need. Nothing here is a rule the guide no longer states.

## The packages that bring an agent: when two were written

| Package | Its program | Tried |
|---|---|---|
| `cursor-agent` | Cursor's command line, under the second name its installer gives it (`cursor-agent`; `agent` is also Grok Build's) | Written from its documentation on 2026-12-01; not yet run. Lists no models, so `mw agent try` cannot try it. |
| `grok` | xAI's Grok Build (`grok`) | Written from its documentation on 2026-12-01; not yet run. Its models are written in the package, so `mw agent try` cannot try it. |

## `modes`: how a row's permission was read before modes

A row's `permission` that is any word but `read` or `edit` takes `shell`, as `full` always did.

## Running a page's blocks of code: where the code holds it

- **The limits** hold every run [...]. Each has a least and a most (`extensions::runners::BOUNDS`).
- **Where it runs**: a scratch folder of its own, behind the wall (`hosting::wall`, as an agent's program is) [...].

## Examples keep a package honest: where the steps are

The steps a case may have are listed at the top of `crates/cli/tests/suite/packages.rs`.

Where `EVERYWHERE=1` is set, a case that stops the daemon as a step begins is played once more with nothing stopped, to learn the steps of the run it stops in, and then stopped as each of those begins: each must come to what the case says (`everywhere.rs`).

## Commands and keys a package brings: where the client holds the layer

A package will add commands and bindings of its own through its manifest, as a layer between the client's keys and the person's: in the client that layer is `packagedKeys` (`ui/src/keymapkept.ts`), whose bindings say `layer: "package"`, and the person's own keys still come before it, as an editor's user keymap comes before an extension's. Nothing of a manifest says commands or keys yet; a keymap's form, and what a binding is, is in `docs/working/client.md`, *Commands and keymaps*.
