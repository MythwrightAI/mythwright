# Working on it

## Contributing

- **Open an issue first**, for a bug or for a feature, using the
  templates: [a bug](.github/ISSUE_TEMPLATE/bug.md) or [a
  feature](.github/ISSUE_TEMPLATE/feature.md). Questions and ideas that
  are not yet an issue go in the repository's Discussions.
- **Pull requests are taken for issues marked `accepted`.** One for
  anything else may be closed without review; say in the issue what you
  would like to do, and wait for it to be accepted.
- **Issues are read as time allows.** No response times are promised.
- **Every commit carries a Developer Certificate of Origin sign-off**
  (`git commit -s`, which adds `Signed-off-by: Your Name
  <you@example.com>`): it says you wrote the change, or have the right to
  hand it on, as the [DCO](https://developercertificate.org/) sets out. A
  pull request whose commits are not all signed off is not merged.
- **What you contribute comes in under the repository's licences**, MIT
  or Apache 2.0 ([Licence](#licence), below), with no other terms.
- **Be kind.** The [Code of Conduct](CODE_OF_CONDUCT.md) applies to
  issues, Discussions and pull requests alike.
- **A security problem is not an issue**: report it privately, as
  [SECURITY.md](SECURITY.md) says.

## The gate

```sh
cargo xtask check            # every gate; it must pass before a change is done
cargo xtask check --changed  # only what local changes affect (a change outside every crate affects everything)
cargo xtask check --changed-since release  # the same, for what this branch changed since it left release
cargo xtask check --fast     # the static gates only, under a second
cargo xtask timings          # how long each gate has been taking, and the slowest tests of the last run
cargo xtask crowd <crate> <test>  # one test many times, several at once on a few processors: for one that fails now and then
cargo xtask left             # what is running here that a test or a check started and nobody waits for; it ends nothing
cargo xtask ways [one] [own] [gathered] [ungathered]  # the suites played another way than the gates play them; all four where none is named
cargo xtask changes          # how many commits needed a rebuild, week by week
cargo xtask notices          # after a dependency changed: the notices a package carries, made again
```

The client, Mythwright client, is checked in its own repository (`./check` there), against a daemon built here.

Each rule of the repository is a gate, and a gate that fails says why it
exists. The rules, and the things that are easy to get wrong, are in
[AGENTS.md](AGENTS.md) and the topic files under
[docs/working/](docs/working/): they are written for an agent working here
and are as true for a person. In short:

- The product's name is written in one place, `brand.toml`.
- The application knows no agent, and no other product, by name: each is a
  package under `extensions/`.
- Dependencies point one way, down the table below.
- One test binary a crate; a test's name is a sentence saying what is
  true; tests drive the public surface and never sleep.
- A test ends what it starts, however it ends: the daemon leaves its
  services running on purpose, so a rig ends what is of its folder as it
  is put away, and a stand-in that waits ends by itself as well. The
  gates that run the tests look at what is running before and after and
  fail for what was left, naming it; a check of the client stops each
  daemon it starts as the check ends.
- Every event is described where it is emitted. What the program
  promises is written down in `contract/` and held to: the steps its
  databases are made by, the pages it writes of itself, and each version
  of a package's blueprint (`texts.txt`).
- Blueprints that ship run no shell script and work nothing out for
  themselves: what is decided is a building block in Rust, tested as a
  function with a table of cases, which they ask. They are Rust in the
  `behaviours` crate for the core everyone uses, and JavaScript under
  `behaviours/std/` (listed in `behaviours::SCRIPTS`) for the rest.
- A change of what a running blueprint does is a new version beside the
  old one, never the old one changed, and it is raced against the one
  before on the same work before it is the default
  ([docs/working/behaviours.md](docs/working/behaviours.md)).
- The steps a database's tables are made by only grow at the end: a
  step that is there stays where it is, word for word, and a new one is
  added after the last, since a database that has run a list's first
  steps runs only those after. Each list is held to what it was
  (`contract/steps.txt`; `WRITE_STEPS=1 cargo test -p api the_steps`
  when a step was added last or a list is new, `BREAK_STEPS="why" …`
  where a step has to be changed where it stands, which keeps the
  reason and is built into the program).
- Files stay under 1000 lines and crates under 25000. A crate let past
  that for a while is said with its reason where the gate is (`ROOM` in
  `xtask/src/gates.rs`), and is owed a split. None is now: a crate that
  reaches its ceiling is split, and the crate it left offers what moved
  under the names it had ([docs/working/crates.md](docs/working/crates.md)).
- `docs/status.md` names the test that holds each claim, and says what
  is not held yet; the README says the shortest of it. Change them with
  what they describe.
- Nothing leaves the machine unasked, and a gate runs the whole product
  with the network cut off to hold it to that.
- Guides and working docs say what is true now. History (what changed,
  when, and the card behind it) goes to `docs/archive/`, never deleted.
  Sentences are short, 15 to 25 words; paragraphs are four lines at most;
  a table's cells two lines. The `prose` gate holds the public guides and
  `docs/README.md` to no new block of 150 words or more.

## How it is put together

The Rust workspace is sixty crates under `crates/`, in layers that
dependencies only go down. [AGENTS.md](AGENTS.md) lists them in order,
a line each, and [docs/working/crates.md](docs/working/crates.md) says
what each holds and where something new goes. Beside them:

| Where | What it is |
|---|---|
| `xtask/` | The repository's own tooling: the gates, installing, packaging. Standard library only. |
| `behaviours/std/` | The blueprints that ship as JavaScript, and the words they ask agents in (`prompts/`). |
| `extensions/` | Packages for what the application does not know by name. |
| `examples/` | Examples to read and load, among them the blueprints `mw example add` brings. |

The product ships no client ([decision 0050](docs/decisions/0050-mythwright-ships-no-client.md)): the
client, Mythwright client, and the desktop window onto it are a repository of their own kept
beside this one (`mythwright-client`). It is the one client.

[docs/architecture.md](docs/architecture.md) has the decisions behind this,
and [docs/roadmap.md](docs/roadmap.md) what is intended and not built. Read
both before proposing new structure.

## Working beside a factory you use

A daemon run from this checkout (`cargo run -p cli -- up`, or the program in
`target/`) reads the client and the packages from the checkout as they
are, so changing them never rebuilds Rust and never restarts that daemon.
The blueprints that ship are built into the program, so a change to one
is a build and a restart. An installed copy, or a package, reads none of
the checkout.

So run a second factory from the checkout, with a profile of its own,
which gives it its own data and its own address:

```sh
cargo run -p cli -- up --profile dev1     # or target/debug/factory up --profile dev1
mw --profile dev1 status                  # the same commands, said to that one
```

`cargo xtask install` puts a copy where it is used, and `cargo xtask
package` makes the folder that is released.

## Adding or updating a dependency

A package carries the notices of what it bundles: every crate the
programs are built from and every package in what the client's build
writes, each with its licence and that licence's text
([THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md)). The file is made by a
command and committed, so after adding, updating or taking away a
dependency, of the programs or of the client:

```sh
cargo xtask notices          # makes THIRD-PARTY-NOTICES.md again; commit it with the change
cargo xtask notices --check  # says whether the one there is what would be made, and writes nothing
```

The client's half is read from the client beside this repository
(`../mythwright-client`, its `node build.mjs --notices`); `--client DIR`
names another, as `cargo xtask install` takes it.

The programs' half is read by a tool, [cargo-about](https://crates.io/crates/cargo-about),
at the one version the file is made with. Its program is built only with
the feature named here:

```sh
cargo install cargo-about --locked --version 0.9.3 --features cli
```

It is needed for this and nothing else. A build, the tests, the gate and
`cargo xtask package` need no tool: a package copies the file as it is
committed. And a change to the client's packages alone needs none either:
the client's half is said by the client's own build, and the programs'
half is kept as it is while nothing it was made from has changed. The
tool fetches nothing and asks no service; it reads each crate's licence
where cargo keeps the crate's source, so on a machine that has never
fetched the crates of the other systems, `cargo fetch` once.

What holds the file is in the gate, and needs no tool either. A test of
the tooling fails, saying to run the command, where the crates the
programs can be built from are no longer the ones the file was made from
(a crate added, updated or taken away, or one that only tests used now
built into a program), where `about.toml` or `about.hbs` changed, or
where a library it names is not the version that is locked
(`xtask/tests/suite/notices.rs`). A crate only the tests use, and a tool
that only builds or tests the client, are in no package and move
nothing. A package the client brings another way than npm (moonglass,
a pinned copy of its repository) says no place and is held to no lock.

Which licences a library may be under is one list, `accepted` in
[about.toml](about.toml), for crates and for the client's packages alike.
Each asks only that its notice and its text go with a copy. Where a new
dependency is under one that is not there, the tool refuses to make the
file and names the crate and the licence:

- one that asks no more than its notice is added to the list, with a
  word of why beside it;
- one that asks more (its source offered with the program, or the
  program handed on under the same terms) is the maintainer's to accept
  and nobody else's, one library at a time, as an exception written in
  `about.toml` under that library's name with what the licence asks and
  when it was accepted. The licence is never added to the list. There
  is one today, `option-ext`, and the file says under it where its
  source is; a test holds that a library under such a licence has that
  line.

A crate whose licence text the tool cannot tell (a file under a name it
does not look for, a text it does not recognise) is written into
`about.toml` with the file and why, never skipped. One that carries no
file at all is said by the standard text of the licence its manifest
names, and the command lists those each time it is run. A crate that
builds in somebody's code that is no crate (C built from source, a
library carried built) is read for that when it is added, and what it
holds is said in `BUILT_IN` in `xtask/src/notices.rs`.

## Proposing a change

- Say what it is for before how it is done. For anything that adds to
  what a blueprint can depend on (an action, an event, what it is shown),
  open an issue first: those are kept few on purpose.
- A change comes with the test that says what is now true, and passes
  `cargo xtask check`.
- A change to where anything is kept (which journal, which file, which
  table), or to how the journal commits, passes `cargo xtask ways` too.
  The gate plays every suite as a daemon is: a project that is added has
  a journal of its own. That command plays them the other ways they
  are to hold, three of them a run of every test again: with every
  project in the factory's own journal, as a factory an earlier program
  made keeps them and every upgrade finds them; with the plays of the
  runner's suite each a project's with a journal of its own; and with
  whatever waits for a database kept by one commit. The fourth is the
  journal's own suite with every piece of work kept by a commit of its
  own. A test of a project's own journal asks first (`one_journal` in
  its suite's `main.rs`) and is not played the first way, saying so.
- New capability is usually a new action, and new behaviour is usually a
  blueprint (in the `behaviours` crate, or under `behaviours/std/` in
  JavaScript) that says what exists, what is heard, who may and when.
  What it has done step by step is an action.
- An action's `summary` is read by people who do not write blueprints
  (`mw actions`, the table of actions in `docs/blueprints.md`). Write it
  as a sentence, in the imperative, whose first full stop ends what the
  action does. An action that makes something that
  is there after the run says so (`.making("a table", "name")`), and one
  that runs a command says which of its arguments is the command
  (`.runs("cmd")`): nothing lists actions by name to work either out.
  And an argument that is a mapping with words of its own (a table's
  `fields`, a health check) says what is written inside it
  (`.within("health", ROWS)`: rows of where, what kind and a sentence,
  as `behaviour::inside` says them), in place of a long sentence that
  lists its keys: `mw actions`, the schema and the table in
  `docs/blueprints.md` are made from the rows, and a test holds them to
  the code that reads the words.
- A security problem is not an issue: [SECURITY.md](SECURITY.md).

## Branches: `release` by day, `main` by night

- **`main`** is what has passed the hosted gate. It is protected: a
  change reaches it only through a pull request, and only once the check
  *the gate, on Linux* has passed on it. The nightly is built from it.
- **`release`** is where finished work lands during the day. Each piece
  has passed `cargo xtask check --nightly` where it was made (and `cargo
  xtask ways`, where it changes how anything is kept) before it lands:
  every gate, with `size` and `budget` said but not failing it, which a
  version is held to (decision
  [0020](docs/decisions/0020-a-nightly-is-held-to-fewer-gates-than-a-version.md)).
  A test that fails there is run once more; one that then passes is named
  at the end, and needs a card.
- **Each night** that `release` has moved, one pull request takes it to
  `main`. The hosted gate runs once on it, as a nightly's check (no
  every-way plays), and it is merged with a merge commit, so what landed
  that day reads as the commits it was.
- **Before a version is tagged**, the commit is held to everything:
  `cargo xtask check` with nothing held, on four processors; `cargo
  xtask ways`; the hosted gate asked for by hand on it (`gh workflow run
  gate.yml --ref <branch>`); and no card open for a test that fails now
  and then.
- **Pull requests from outside** are opened against `release`. The gate
  runs on them as well, once a maintainer has let the workflows run.
- **A pinned line** has a branch of its own, `stable/<minor>`
  (`stable/0.1`), as the next section says.

## Releases: a pinned line and the nightly

There are two lines of what is released, and nothing in the program
moves anybody from one to the other: [docs/install.md](docs/install.md)
says how a person does, under *Which build*.

- **Pinned.** A tag `v<version>` is a release, built by
  `.github/workflows/package.yml` for the three systems, whichever branch
  it was made on. The tag and the version in the root `Cargo.toml` are
  the same (the workflow refuses otherwise), and the newest heading of
  `docs/releases.md` is that version (a test of the API suite,
  `releases.rs`, refuses otherwise).
- **Nightly.** `.github/workflows/nightly.yml` builds main once a night,
  where main has moved since the last nightly and the gate passes on that
  very commit, into one release called `nightly` whose files are
  replaced each time. Its version is the one in `Cargo.toml` with the
  night and the commit (`0.4.0-nightly.20261124+abc1234`,
  `cargo xtask package --nightly 20261124`), which the program says where
  it says its version; there is no heading of `docs/releases.md` for a
  night, and the notes are written for the next pinned version.
- **A night that fails** opens an issue, *The nightly wants a look*, or
  is said on the one that is open. So is a night on which a test passed
  only the second time. The next night that passes with none closes it.
- **Dependencies.** `.github/workflows/dependencies.yml` checks what the
  programs are built of against what is known of it, on each pull request
  from `release` to `main` and once a week on `main`: the crates by
  `cargo deny` as `deny.toml` says (a known vulnerability fails; an
  unmaintained or yanked crate is said; licences only those
  THIRD-PARTY-NOTICES.md is written for; crates.io alone). The client's
  packages are checked in its own repository. A weekly run that fails
  opens an issue saying so. It is never run where a change is made: it
  downloads the tool and the advisories. An exception goes in
  `deny.toml` with its reason.

### Signing a pinned release

The owner alone makes and uses keys. The safest place for it is an offline
computer where no agent runs. Use OpenSSL 3.5 to generate encrypted Ed25519
and ML-DSA-65 private keys for each role, release and change. Keep their
backups separately. Only public keys, lists and signatures travel between computers.

Keep each public set in `release-keys/N.list` and copy the latest byte for
byte to `release-keys/current`. Start at 1. Use LF including the last line.
Each public half is raw bytes in lowercase hex (32 and 1952 bytes).

```text
# a signed list of files, format 1
# keys mythwright 1
# release <ed25519> <ml-dsa-65>
# change <ed25519> <ml-dsa-65>
```

Record the first list's SHA-256, a space and the reason in
`contract/release-keys.txt`. Append a reason for any later set whose
previous change key is lost. Ship that set with the existing release key
before rotating it. Otherwise sign each next list with **both** previous
change keys and keep `N.list.ed25519` and `N.list.ml-dsa-65` beside it.

1. Push the tag. Wait for all three builds and the list in the draft.
   Nightlies stay unsigned and take a typed SHA-256.
2. Carry the list to the signing computer. On a phone, open the package run
   for the tag. Compare **every group** of the digest there with the output
   below. Check the commit and both key names against your own record.
   Each name is the first ten bytes of SHA-256 over the two raw public
   halves concatenated in the order above, in groups of four hex digits.

```sh
L=mythwright-0.7.0.list
sha256sum "$L" | cut -c1-64 | fold -w4 | paste -sd' ' -
```

3. Stop on any difference. Sign the unchanged list with both release keys.

```sh
openssl pkeyutl -sign -rawin -inkey release.ed25519.key -in "$L" -out "$L.ed25519"
openssl pkeyutl -sign -rawin -inkey release.ml-dsa-65.key -in "$L" -out "$L.ml-dsa-65"
```

4. Carry both signatures back. Check every archive with a trusted
   `mw install --check <file>` or do the [first check](docs/checking-a-release.md).
   Attach both signatures to the draft before publishing it.

### Fixes to a pinned line

A fix that a pinned line is to have is made on main first, as any change
is, and then carried to the line's branch, `stable/<minor>`, which is
made from the tag the first time:

```sh
git switch -c stable/0.1 v0.1.0        # the first fix only; after that `git switch stable/0.1`
git cherry-pick -x <commit>            # each commit of the fix, oldest first
# Cargo.toml: version = "0.1.1"; docs/releases.md: a heading `## 0.1.1: ...` above 0.1.0,
# saying what was fixed
cargo xtask check                      # the whole gate, on the branch, as anywhere
git commit -am "0.1.1"
git tag v0.1.1
git push origin stable/0.1 v0.1.1      # the tag makes a draft
```

What cannot be carried as it is (main has moved under it) is written
again on the branch, small, with its test; a fix that changes how
anything is kept (a step added to a database's tables) is not carried to
a pinned line at all: the steps would stand there in another order than
on main, and the next version would refuse every journal a program of
the line had made (*The steps a database's tables are made by only grow
at the end*, in `AGENTS.md`). Main's own version
stays where it is until the next pinned version is made from it: the
next minor (`0.2.0`), with its notes, a commit that raises `Cargo.toml`,
and its tag on main.

## Licence

Offered under either of two licences, as whoever uses it chooses:
[MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE). Unless you say
otherwise, anything you intentionally submit for inclusion in this work, as
defined in the Apache 2.0 licence, is offered under both of those, with no
other terms or conditions.
