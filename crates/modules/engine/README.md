# The JavaScript engine behaviours written as JavaScript run in

`javy-plugin-9.1.0.wasm` is javy's prebuilt QuickJS plugin, as released:
`plugin.wasm.gz` of <https://github.com/bytecodealliance/javy/releases/tag/v9.1.0>,
unpacked (gz sha256 `dc237a6fb9c7e58423456a12fc3c4e7a97d9d1eeb91b89ca73db76b78ae95e83`,
508,726 bytes packed; unpacked 1,341,746 bytes, sha256
`180230f9346dc4b7d7139791280c9f4da09b2292eef751a3d35ae80154d88350`; import
namespace `javy-default-plugin-v4`). It was fetched on 2026-11-26 for the
Rust-like-Erlang spike and copied here from it on 2026-11-27 (card 499); it
is not fetched by any build. Nothing else of javy (no CLI, no build step)
is used. `crates/modules/src/script.rs` runs it, built into the program
with `include_bytes!`, and `crates/modules/src/system.rs` answers its
system calls with nothing of the machine's.

Its licences are in `LICENSE.md` beside it: javy is Apache-2.0 WITH
LLVM-exception, and it is built from rquickjs (MIT) and the QuickJS engine
(MIT). `THIRD-PARTY-NOTICES.md` says so among what is built into the
programs that is no crate (`xtask/src/notices.rs`, `BUILT_IN`), as the
tool that writes it reads only crates and the client's packages.

To take another release: put its `plugin.wasm.gz`, unpacked, here under
its version, say its hashes above, change the name in `script.rs`, and run
the `modules` suite, whose sandbox tests hold the engine to asking the
system only what `system.rs` answers.
