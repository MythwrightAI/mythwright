<!-- public -->

# Extension packages

In short:

- An **extension package** is a folder with one file, `extension.yaml`. It
  says how to run someone else's program as an agent, as actions, as
  blueprints, or as several of these.
- Install one from **Extensions** on the rail, or with `mw package add`
  ([Installing and listing packages](#installing-and-listing-packages)).
- Make one a step at a time, by hand or with an agent
  ([Making one, step by step](#making-one-step-by-step)).
- A package runs its program as you. Read
  [Safety and permissions](#safety-and-permissions) before you install one
  you did not write.
- Every field of the manifest is listed under [The manifest](#the-manifest).

Out of the box, an agent runs on the built-in assistant. It needs no model
and understands only a few requests. A real agent is a command-line program
from someone else, and the application knows none of them by name. Each
comes as a package. For a program that has no package here,
[own-agent.md](own-agent.md) gives three ways to bring it in, least work
first.

A package can also, or instead, bring **actions** and **blueprints**.
Actions are named ways to run a product's program. Blueprints, written in
JavaScript, decide what is done with that product step by step
([blueprints.md](blueprints.md)). This is how the application uses a
product it does not know, even with no agent involved: see
[Actions a package brings](#actions-a-package-brings) and
[Blueprints a package brings](#blueprints-a-package-brings).

## Making one, step by step

These steps are written to be followed one at a time, by a person or by an
agent asked to make a package. In the client, **Create extension** offers
two ways. It is the **+** at the head of the Extensions panel, or the menu
of **Extensions** under Factory in the side panel.

- **From a file** installs a package you have.
- **With an agent** opens a channel named for the extension to be
  (`extension-<name>`), with you, an agent of the factory and the
  factory's conductor.

The conductor says there how an extension is made, links to this page, and
tells the agent what the channel is for. Its words are the factory's own:
`prompts/conductor/extension.md` and `prompts/conductor/extension-asked.md`
of its application project, which may be changed while it runs. An agent
asked so follows these steps.

1. **Find out what it is for.** Which program it runs, and what is done
   with it: run agents on it (`agent`), run it a named way from a
   blueprint (`actions`), or decide what is done with a product step by
   step (`blueprints`). Ask the person where they have not said. A package
   names its program and nothing else: never a key, a password or a
   sign-in ([`signin`](#signin-a-sign-in-the-factory-holds) says how one is
   handed over).
2. **Make its folder.** It is named as the package is to be called, with
   one file in it, `extension.yaml`. The name is small letters, digits and
   dashes, and not `builtin`, `std` or `external`. `extension:` in the file
   says the same name.
3. **Write the manifest.** Always `extension`, `title` and `description`;
   `install` says how somebody who lacks the program gets it. Then what it
   brings. [The manifest](#the-manifest) lists every field, and a field it
   does not list is an error.
   - For an agent, find the program's mode that prints one JSON value a
     line. Write `args` and `input` for one turn
     ([`args` and `input`](#args-and-input-one-turn)), `output` for what it
     prints ([`output`](#output-reading-what-it-prints)), and `models`.
   - For actions, see [Actions a package brings](#actions-a-package-brings);
     for blueprints, [Blueprints a package brings](#blueprints-a-package-brings).
4. **Keep what its program printed.** For an agent, keep the lines it
   printed for one small request in `examples/<what it was>.jsonl`. Beside
   them, `examples/<what it was>.expect.json` says what they come to: the
   reply, the session, the model, what was shown, what was used and the
   failure. They show the manifest reads its program right, now and when
   the program changes ([Examples keep a package honest](#examples-keep-a-package-honest)).
5. **Check it**, with no daemon asked and nothing installed:

   ```sh
   mw package check path/to/folder
   ```

   It reads the folder as installing it would. It says what the package
   brings (`` `hello` checks: it brings an agent, which runs `hello-agent` ``),
   or every problem at once, each a sentence that begins with its field.
   Put each right and check again.
6. **Install it**: `mw package add path/to/folder`, or **Create extension**,
   **From a file**. It is checked again as it is installed. Installing takes
   `admin`. An agent without `admin` does not install what it wrote: it
   says where the folder is and how it checked, and the person installs it
   once they have looked.
7. **Try it.** For an agent: `mw agent add trial --adapter <name>`, then
   `mw agent try trial`, which starts the program and asks only which
   models it offers. Then send a message to `@trial` in a channel. For
   actions: `mw actions <name>.<action>`. For blueprints:
   `mw apply <name>/<blueprint>`.

### A worked example

A package for a program called `hello-agent`. It answers a request on its
standard input and prints one JSON value a line: `{"type": "text"}` as it
writes, and `{"type": "done"}` with its answer and its session at the end.
Its folder is `hello/`, and its `hello/extension.yaml` is:

```yaml
extension: hello
title: Hello Agent
description: Agents that run on the hello-agent command line, signed in as whoever runs the daemon.
install: Install hello-agent, and sign in with `hello-agent login`.

agent:
  program: hello-agent
  args:
    - ["run", "--json"]
    - when: ${ turn.model != null }
      args: ["--model", "${ turn.model }"]
    - when: ${ turn.session != null }
      args: ["--resume", "${ turn.session }"]
  input: ${ turn.system + "\n\n" + turn.prompt }
  output:
    - when: ${ event.type == "text" }
      show: ${ event.text }
    - when: ${ event.type == "done" }
      reply: ${ event.text }
      session: ${ event.session }
    - when: ${ event.type == "error" }
      failed: true
      error: ${ event.message }
  models:
    list:
      - { id: hello-small, label: Hello Small, default: true }
      - { id: hello-large, label: Hello Large }
```

What it printed for one request, kept as `hello/examples/a-turn.jsonl`:

```jsonl
{"type":"text","text":"Hello, Ada."}
{"type":"done","text":"Hello, Ada.","session":"s-1"}
```

and what that comes to, `hello/examples/a-turn.expect.json`:

```json
{
  "reply": "Hello, Ada.",
  "session": "s-1",
  "model": null,
  "shown": ["Hello, Ada."],
  "cost_usd": null,
  "input_tokens": 0,
  "output_tokens": 0,
  "failure": null
}
```

`mw package check hello` says it checks and brings an agent. A test reads
this example as a package's own are read, so what this page shows is what
the factory does.

## Installing and listing packages

In the client, open **Extensions** on the rail. The packages that came with
the product are listed, each with an **Install** button. **Create
extension** (the **+** at the top) installs any other package from its
`extension.yaml`, or opens a channel to make one with an agent
([above](#making-one-step-by-step)).

Each extension opens as a page of its own, listing the models its program
offers. An installed package that differs from the one that came with this
version says so, with an **Update** button for whoever may install
packages ([Updating an installed package](#updating-an-installed-package)).

From a terminal:

```sh
mw package list                     # what is installed, and what came with the product and is not
mw package add codex                # install one that came with the product, by name
mw package add path/to/package      # or any package, from its folder or file (it is checked first)
mw package add pkg.tar.gz --sha256 <hex>   # or from its archive, refused unless its SHA-256 is that one
mw package check pkg.tar.gz         # read and check it here, and say its version and SHA-256
mw package update codex             # take the one that came with this program in place of the installed copy
mw package update --all             # the same for every installed package that is not the one that came
mw package models codex             # the models it offers, as the program itself lists them
mw package remove codex
```

`mw package list` says what each package brings: `agents`, the names of
its blueprints, or both. Under that it lists the actions installed
packages bring, each with what it takes and gives. It also says what each
program reads from your environment
([`variables`](#variables-what-its-program-takes-of-your-environment)):
`` `github` reads from your environment: GH_TOKEN, ... ``.

`mw package list` also says each package's version and where it came from:
`came with the program at 0.5.0`, `from the folder <path>`, `from the
archive <path>` or `from a manifest's text`. It adds `changed since` where
the copy differs from its manifest as it came.

`mw package add` says the same of the one it installs, and so does its page
in the client. `mw actions` lists package actions among all others, and
`mw actions <name>` shows one.

The program must be installed on the daemon's device. It signs in to its
provider as the user who runs the daemon, unless its agent uses a sign-in
the factory holds ([`signin`](#signin-a-sign-in-the-factory-holds);
`mw help signin`).

Some packages are kept with the source, in `extensions/`, and a daemon
built from source offers those. A packaged product offers what is in the
`extensions` folder beside its program (`--packages DIR` names another).
Offered is not installed: nothing runs until someone installs it. The
packages are short; read one beside this page.

The packages that bring an agent, and how far each has been tried (each
one's README says more):

| Package | Its program | Tried |
|---|---|---|
| `claude` | Claude Code (`claude`) | Behind a wall, started and asked its models. |
| `codex` | Codex (`codex`) | Has answered in channels; behind a wall, started and asked its models. |
| `kimi` | Kimi Code (`kimi`) | Has answered in channels; behind a wall, started and asked its models. |
| `cursor-agent` | Cursor's command line (`cursor-agent`) | Written from its documentation; not yet run. Lists no models, so `mw agent try` cannot try it. |
| `grok` | xAI's Grok Build (`grok`) | Written from its documentation; not yet run. Its models are written in the package, so `mw agent try` cannot try it. |

Cursor's installer gives its program two names, `cursor-agent` and
`agent`. The package uses `cursor-agent`, since `agent` is also Grok
Build's.

### Installing from an archive, checked by its hash

A package may be handed over as one file: a `.tar`, a `.tar.gz` (`.tgz`) or
a `.zip`. It holds the package's folder, at its top or in one folder. It is
installed only with its SHA-256, as whoever made it published it:

```sh
sha256sum reach.tar.gz                          # what the person who made it publishes
mw package add reach.tar.gz --sha256 9f86d08...  # refused unless the archive's SHA-256 is that
```

- An archive given no hash, or another hash, is refused in a sentence, and
  nothing is installed.
- A folder may be given `--sha256` too. Its hash is of its files: the
  SHA-256 of what `sha256sum` prints of them, run in the folder and sorted
  by place. `mw package check <folder>` says it.
- Only what a package holds is read from an archive: its manifest, its
  blueprints and their words. Links, devices, places outside the package and
  more than 16 MB unpacked are refused.
- Nothing is fetched from anywhere: the archive is a file on this machine,
  sent to the daemon by `mw`.
- No signature is checked yet, and there are no sources to install from by
  name. Both wait; the hash is what holds an archive to what was published.

### `version` and `requires`: what a package needs

A package may say its version, and what it needs of the program and of other
packages:

```yaml
version: 1.2.0              # three numbers, and a word after a dash before release (1.2.0-rc1)
requires:
  version: ">= 0.5"         # the program's version, as `mw status` says it
  packages:
    tracker: ">= 1.0, < 2"  # another package, at a version
    helper: "*"             # another package, at any version
```

- What is wanted is comparisons (`>=`, `>`, `<=`, `<`, `=`) with commas
  between, each in quotes, or `*` for any version.
- A package whose needs the program or the packages installed do not meet
  is refused. Each need is said in a sentence, and nothing is installed.
- A package another installed one needs is not removed until that one is,
  and is not replaced (`mw package add` over it, or `mw package update`) by
  a version that does not meet that need: the refusal names the package
  whose need it would break and what it needs, and nothing is installed.

### Several packages as one step

Where the new `tracker` needs `helper` 2 and the old `tracker` needs `helper`
below 2, neither can be updated first. So several packages go in as one step:

```sh
mw package update --all              # every one that is not the one that came
mw package update tracker helper     # those named
mw package add ./tracker ./helper    # several folders, files or archives
```

- The set's needs are checked against each other as if all were in place,
  and against the packages left as they are.
- All of them are installed, or none. Every unmet need is said in one refusal.
- Each new copy is written whole beside the old ones, then all are put in
  place together. A daemon stopped part-way starts with the old copies, or
  with every new one, never some of each.
- Each copy replaced is kept in its new folder (`extension.was.yaml`).
- `package.added` is said of each, with `together` naming the whole set.
- Archives each take their own `--sha256`, given in the same order.

### Where an installed package came from

Each install keeps, beside the copy, where it came from (`origin.json` in
the package's folder under the data folder's `extensions`):

- the program, a folder, a file, an archive or a manifest's text, with the
  path it was given;
- its version, its SHA-256 and what was hashed (the archive, or its files);
- the program's version that installed it, and its manifest as it came.

The manifest as it came tells a copy changed since from one an earlier
program left. A package installed before this was kept says nothing of it.

### Updating an installed package

A package is installed as a copy of its one file. The copy keeps saying
what it said when installed, even as the one that ships changes. A newer
one may say what its program needs behind a wall, which file is its
sign-in, or how to ask it what it offers. An upgraded installation keeps
the copy.

**A package is never replaced unless someone asks**: not at a start, not by
listing, not by opening a page. The copy may be one you changed. What you
are told is that the two differ, and where:

- `mw package list` marks each installed package that differs from the
  one of its name that came. It says where, as a place in the manifest by
  its keys (`says agent.wall.signin besides`). `mw status` names them in
  one line.
- In the client, such a package says so in its line under **Extensions**
  and on its page, to whoever may see what agents run on.
- An error caused by the difference names the command. For example, an
  agent whose installed package does not say which file is its sign-in is
  refused a private channel. Where the one that came does say it, the
  error says `mw package update <name>`.

Where it came from is kept with the copy, so `mw package list` also says
which kind of copy differs: one as an earlier program left it, one changed
since it was installed, or one installed from a folder, a file or an
archive. Updating means taking the one that came, whichever it is.

The installed copy cannot be edited through the factory: it is in the data
folder. A package that came with the program is a part of the application
project, and is changed there. An upgrade merges that part three ways and
offers the merge as a card; `mw package update` then takes it.

`mw package update <name>`, or **Update** in the client, replaces the
installed copy with the one that came, whatever was changed in the copy.

- It is installing over the copy (`mw package add <name>` does the same
  and says less), so it needs `admin`.
- It keeps the replaced copy once, as `extension.was.yaml` in the
  package's folder under the data folder's `extensions`. The next update
  overwrites it.
- It says where the two differed.
- A package that is already the one that came is left alone, and says so.
  A name nothing shipped, or a shipped package that is not installed, is
  refused with a sentence.
- `--all` does it for every installed package that differs.
- The client asks first, in a dialog that says what is replaced and what
  becomes of the copy.

Anything that depends on what a package says is checked again on update.
An agent refused a private channel because of its package can be brought
in by adding it again.

## Safety and permissions

A package decides what the factory runs, so each point below is held by
the factory, not by the package. The sections linked say each in full.

### Installing

- Installing, updating or removing a package takes `admin`.
- A package is checked as it is installed. One that does not check, or
  whose blueprints do not load, is refused whole.
- Being offered is not being installed: nothing runs on a package until
  someone installs it.

### What its program runs as

- A package's program runs as the user who runs the daemon, signed in as
  them, unless it is handed a sign-in the factory holds. Install only
  packages you trust.
- An agent's program is started behind a wall, where the system holds one
  ([`wall`](#wall-what-its-program-needs-behind-a-wall); `mw help wall`).
- A package's actions run with no shell, from a clean environment
  ([How the program is run](#how-the-program-is-run)).

### What it may read

- Of your environment, an action's program is handed only the variables
  its manifest lists under `variables`, and each install says which.
- An agent's program behind a wall inherits only what any program needs,
  plus the variables `signin` names
  ([The environment behind a wall](#the-environment-behind-a-wall)).

### Keys and sign-ins

- A manifest never holds a key, a password or a sign-in.
- A sign-in the factory holds is handed in an environment variable the
  package names, never in an argument. No expression can read its value.
- A variable a package sets itself is never a secret.

### Who may use it

- Using a package's actions takes `extensions:<package>`, not `shell`;
  `extensions` alone covers every package
  ([What using one needs](#what-using-one-needs)).
- People have `extensions` unless it was taken from them. An agent has
  neither unless it was given one.
- A package's blueprints hand out nothing a person does not hold
  ([Example: cards kept in step with issues](#example-cards-kept-in-step-with-issues)).

## What a package can run

A package can run a program that is started once per turn, is given its
request on standard input (or as arguments), and prints **one JSON value
per line** while it works. Most agent command lines have such a mode.

A program that only reads a prompt and prints a reply needs no package:
`mw up --command name="program args"`.

## The manifest

The manifest is written in a strict subset of YAML. A `${ }` expression
works a value out from what a program printed. Every field is listed here;
any other field is an error, reported with where it is.

```yaml
extension: example          # its name: lowercase letters, digits, dashes; not `builtin`, `std` or `external`
title: Example Agent        # what people are shown
description: One line about it.
version: 1.2.0              # optional: its version (`version` and `requires`, above)
requires: { ... }           # optional: what it needs of the program and of other packages

install: Get it from example.com, and sign in with `example login`.   # optional: shown to someone who does not have the program

variables: [EXAMPLE_TOKEN, EXAMPLE_HOST]   # optional: what the program its actions run may take of your environment

agent:                      # optional: a package brings an agent, actions, blueprints, or several
  program: example          # found on the PATH, or a path

  args:                     # how one turn is started
    - ["run", "--json"]                       # always
    - when: ${ turn.model != null }           # only when this holds
      args: ["--model", "${ turn.model }"]

  input: ${ turn.prompt }   # what it is given on standard input

  output:                   # what to take from each line it prints
    - when: ${ event.type == "done" }
      reply: ${ event.text }

  models:                   # optional: which models it offers
    ask: { ... }            # ask the program, or
    list: [ ... ]           # list them here

  signin:                   # optional: how it is handed a sign-in the factory holds
    key: EXAMPLE_API_KEY    # the variable it reads a key from
    limit: { ... }          # how a limit shows

  retry:                    # optional: when to try a turn once more
    files: [".example.json"] # the files it reads as it starts
    says: ["is empty"]      # what it says of one it could not read

  wall:                     # optional: what its program needs behind a wall
    keeps: [".example"]     # what it keeps in the home of whoever runs it
    signin: [".example/auth"] # of that, what is its sign-in and no conversation
    reads: [".example/settings.json"] # of that, what it may read and never change
    empties: [{ file: ".example/trusted.toml" }] # what a held agent finds empty, always
    empty: { ".example/settings.json": "{}" } # what an empty one says
    instructions: ".example/INSTRUCTIONS.md"  # the file it reads as its own standing instructions

  held:                     # optional: what an agent on `read` or `edit` is handed
    guides: ["GUIDE.md"]    # the project's own guides, told as text
    settings: { ... }       # which keys of the person's settings go along

actions:                    # optional: ways its program is run, each under a name
  status:
    description: Say whether it is signed in.
    args: ["status", "--json"]
    ...

blueprints:                 # optional: blueprints it brings, each a name and its file in the package's blueprints/
  setup: blueprints/setup.js

repository:                 # optional: what it shows of a repository it serves, on a project's Git page
  serves: ${ contains(remote.url, "example.com") }
  parts:
    - { name: open, title: Open requests, action: open, columns: [{ field: title, title: Title }], link: url }

runners: / limits: / gpu:   # optional: how a page's blocks of code are run (Running a page's blocks of code, below)
```

A package with none of `agent`, `actions`, `blueprints` and `runners`
brings nothing and is refused. A package of 0.1.0 whose `blueprints:` holds
texts in that version's language still loads; the texts are passed over
([Blueprints a package brings](#blueprints-a-package-brings)).

A package with no agent names the program its actions run at the top
level, `program: example`. An agent's program is named under `agent`
instead. That name is looked for on the daemon's device to tell whether
the package can be used there. [The rule](#the-rule) keeps it out of the
application. A package whose blueprints run no program need not name one.

### `variables`: what its program takes of your environment

The program a package's actions run starts from a clean environment, as
everything the factory starts for a project does (decision 0027). It is
handed:

- what any program needs to run: the `PATH`, the home and the user's
  folders, the locale, temporary folders, the proxies, where the
  toolchains are;
- what the application tells it: `FACTORY_URL`, `FACTORY_CLI`,
  `FACTORY_PROFILE`, `FACTORY_ENVIRONMENT`;
- what the blueprint doing the action hands it: its `env`, and a key the
  factory keeps;
- of everything else in the daemon's environment, only what the manifest
  lists under `variables`:

```yaml
program: example
variables: [EXAMPLE_TOKEN, EXAMPLE_HOST]
```

So a package somebody else wrote cannot quietly read every secret in the
shell that started the factory. What it may read is in its manifest, and
said where it is added and listed
(`` `example` reads from your environment: EXAMPLE_TOKEN, EXAMPLE_HOST ``).

- A listed variable that is not set is not handed.
- One the blueprint hands under the same name (a key the factory keeps)
  stands over the person's own.
- Each name is letters, digits and `_`, does not start with a digit, and
  is said once.
- A name the application sets itself (`FACTORY_URL` and the rest, or one
  starting with its prefix) is refused, with where.
- Left out, the program takes nothing of the person's environment beyond
  what any program needs. A sign-in kept in its own folder under the home
  is still found, since the home is kept.

This is for the program its actions run. An agent's program keeps the
agents' rule ([`wall`](#wall-what-its-program-needs-behind-a-wall),
[`signin`](#signin-a-sign-in-the-factory-holds)).

### `args` and `input`: one turn

`turn` is what the slot asks for:

| Field | What it is |
|---|---|
| `turn.prompt` | What the agent is asked. |
| `turn.system` | What it is told about itself and the fleet. One line where `wall.instructions` holds it ([below](#instructions)). |
| `turn.model` | The model chosen for the slot, or `null` for the program's own choice. |
| `turn.session` | The program's handle on the conversation so far, or `null` for a new one. |
| `turn.permission` | How much it may do without asking: `read`, `edit` or `full`. |
| `turn.slot`, `turn.workdir` | The slot's name, and the folder it works in (also the program's working directory). |
| `turn.lane_git` | Folders the wall lets a lane change for `git=commit`. Empty for other turns. |
| `turn.reads` | Files and folders the slot adds to read, as whole paths. Empty without a wall. |
| `turn.changes` | Files and folders the slot adds to change, as whole paths. Empty without a wall. |
| `turn.web` | `true` where the slot lets its program use the web unasked (`mw help web`), else `false`. |
| `turn.steps` | `true` where the slot asks its agent to list its steps first (`mw help steps`), else `false`. |
| `turn.settings` | The file of settings a held agent is handed ([`held`](#held-what-an-agent-on-read-or-edit-goes-by)), or `null`. |
| `turn.signin` | The kind of sign-in the factory handed it ([`signin`](#signin-a-sign-in-the-factory-holds)): `key`, `token` or `folder`, or `null`. |
| `turn.commands` | The commands the slot lets its program run unasked (`mw help commands`), on `edit` only. |
| `turn.cli`, `turn.cli_path` | The factory's own command: its name, and its full path as the program finds it. |

More on some of these:

- **`turn.system`**: where it was written as the program's standing
  instructions (`wall.instructions`), it is one line saying that what
  follows was asked through the factory. For an agent on `read` or `edit`
  whose package says `held`, it is always the whole text, with the project's
  guides after it: at most 100 KiB.
- **`turn.web`**: which of the program's own tools it covers is the
  package's to say. A package that says nothing of it leaves the program
  as it is.
- **`turn.steps`**: where a program keeps a list of tasks only when told
  to, the package turns that on for such a turn, with `args` or `env`. A
  package that says nothing leaves the program as it is.
- **`turn.signin`**: for a program that takes what it was handed only when an
  argument says so too. It is the kind alone. Which sign-in it is and what it
  holds are in no expression, so an argument can name the variable and never
  the value.
- **`turn.commands`**: each is a program and its first words (`npm test`),
  checked to hold nothing that joins, redirects or expands commands. It is
  a list under `edit` and empty under any other mode, where it has no
  effect.
- **Holding a program to `turn.commands`**: map each to the program's own allowance for a command, as
  written alone and with anything after it, usually with `each`. A package
  whose `args` never read it cannot hold a program to a list, and an agent
  on it is refused one ([`commands`](#commands-what-a-list-of-commands-is-to-its-program)).
- **`turn.cli`, `turn.cli_path`**: the command is first on the program's
  `PATH`, and visible behind a wall. `turn.cli_path` is `null` where there
  is no factory around the turn.

The wall follows links and leaves out missing places. Neither list includes
anything shown solely for the program, its sign-in or the factory's command.
For a program that takes rules in one argument,
`join(format_each(turn.reads, "Read(/{})"), ",")` puts each path in a rule.
Each `{}` in the pattern takes the same item.

Where some characters have special meaning in those rules, name them in
`agent.wall.rule_excludes`, for example `',()'`. Under `read` and `edit`,
`args` skips paths containing those characters or control characters and
the turn logs why. The wall still holds the same places.

An entry of `args` is a list of arguments always passed, or a mapping with
`when` and `args`. With `each`, its arguments are passed once for every
element of a list, each element being `item` in them. Nothing is passed
for an empty list:

```yaml
  - each: ${ turn.commands }
    args: ["--allow", "Bash(${ item } *)", "--allow", "Bash(${ item })"]
```

A program that takes such a list as one argument is given it with `join`
(`'${ join(turn.commands, ",") }'`). `each` is for an agent's turn; an
action's `args` that say it are refused. Map each permission to the
program's options with three such entries. A program with no place for
`turn.system` can be given it at the start of `input`.

Put what the agent is asked in `input`, not in `args`, wherever the
program allows: arguments are visible to everything else on the machine.

`env` gives the program variables for a turn, beside what any program is
started with. It is a list; each entry is `set`, a mapping of each
variable to an expression of `turn`, with a `when` where they are not
always set. It is for what a program turns on by a variable, as one
program's list of tasks is:

```yaml
env:
  - when: ${ turn.steps == true }
    set: { EXAMPLE_ENABLE_TODOS: "1" }
```

A variable a package sets is never a secret. A key is handed by `signin`
and the slot's own keys, never written in a manifest.

An agent acts on the factory with the factory's own command, signed in as
its slot, and the factory checks what the slot's key holds. A program that
asks permission for each command has nobody to ask during a turn. So the
package says, in the program's own terms, that this one command needs no
asking (`turn.cli` and `turn.cli_path` are for that). Nothing wider: every
other command stays the program's to ask about or refuse.

### `output`: reading what it prints

Each line that is JSON is `event`. Every rule whose `when` holds is
applied, in order. Lines that are not JSON are ignored.
At least one rule must say `reply` or `answer`. Choose one for the whole package.

| Field | What it does |
|---|---|
| `when` | Which lines the rule is for. Left out: all of them. |
| `each` | A list in the line; the rest of the rule is applied once per element, as `item`. |
| `session` | The program's handle on this conversation, carried to the next turn. |
| `model` | The model the program says it is using, shown beside the agent's messages. Without it, the model the slot asked for is shown. |
| `show` | Text for whoever is watching, as it happens. |
| `reply` | Each reply replaces the previous one. The last one seen is the turn's. |
| `answer` | Keep answers in order with a blank line between them. Skip empty answers and exact repeats of any earlier answer. |
| `failed`, `error` | Whether the turn failed, and what to say about it. |
| `cost_usd`, `input_tokens`, `output_tokens` | What the turn used, where the program reports it. A cost not reported is kept as not reported, never as zero. |
| `cost_total_usd` | Dollars spent on the conversation so far. Choose either this or `cost_usd` across all output rules. |
| `refused` | Something the program was refused as it went, as a word, added to the turn's list of refusals. |
| `plan` | The turn's whole list of tasks, each time it changes: `tasks`, and for each element (`task`) its `words` and `state`. |
| `task` | One task of that list, where the program says one at a time: its `id`, its `words` and its `state`. |
| `helper` | A helper the turn's program started (what some programs call a subagent), or what one took: its `id`, its `words`, `tokens`, `adds` (with `once`) and `cost_usd`. |

A field that reaches for something a line does not have is skipped, not an
error: lines differ.

In a rule with `answer`, `input_tokens` and `output_tokens` count what that
answer took. The factory adds them up, even for empty or repeated answers.
In every other rule the last count wins. For cost the last figure always wins.

If Claude Code answers again when a background command ends, the package
keeps both answers. Run `mw package update claude` to give an installed
copy this rule.

If a later line reports an error, the failed turn keeps earlier
`answer` lines from its last try. A worker’s
card shows those words before the error. Any choice in them is ignored.
A `reply` may be a passing remark, so it contributes no answer on failure.

From the first release after 0.5.3, a package can report a running total
with `cost_total_usd`. The first turn costs the full amount. On resuming
the conversation, the factory charges only the increase since the last
reported total. Equal totals mean a reported cost of zero.

A lower total starts the count again and the turn costs that amount.
If the program restarts its count and spends more than the old total,
the factory cannot tell and charges too little.

Earlier records stay as written. A conversation already open
has no saved total, so the next report counts the whole amount once.

A failed turn keeps the cost and tokens its program reported, even when
a consult ended without a choice. A program stopped before reporting a
cost leaves it unknown.

The factory adds charges across tries and sign-ins. On one resumed
conversation it counts only the increase since the turn began. A failed
program cannot replace the conversation with a new one.

- **A cost not reported** is said so wherever a turn, a card or an A/B
  test's columns show it.
- **`refused`**: say, a tool it asked permission for and was not given. It
  is shown with the turn's result and decides nothing by itself, unless the
  stage's row says `refused_means: blocked`.
- **`task`**: `id` is what the program calls it, by which a later line
  changes it. A task first seen with no words is passed over.
- **`helper`**: another agent the program handed a piece of its work to. `words` is what it was given to do, which start it; of `tokens` the last said is kept; `adds` is what one line adds, with `once` a value said again on each line that repeats the same figure, so it is counted once. A helper first seen with no words is passed over.
- **A task's `state`** is `pending`, `doing` (being done now) or `done`,
  and for `task` also `gone`, a task taken off the list. Anything else says
  nothing, and a new task is `pending`.

Write the program's own words into these with an expression:

```yaml
- when: ${ event.type == "plan_updated" }
  plan:
    tasks: ${ event.steps }
    words: ${ task.text }
    state: '${ task.status == "completed" ? "done" : task.status == "in_progress" ? "doing" : "pending" }'
```

The plan read so far is the turn's. Each change is said to whoever follows
the agents (`agent.planned`, the whole list), and the client draws it as a
bar of the agent's steps wherever it is shown at work. An agent can also update that list with `mw working`. The latest change
wins and the last list stays with the turn.

A slot may ask its agent for a list (`steps`). That adds the words of the
prompt `prompts/steps.md` to what it is told, and sets `turn.steps`. The
prompt is a part of the factory, changed while it runs.

The helpers a turn started are kept with the turn: how many, what each
was given to do, and what each took where the program says. The agent's
history shows them under each turn, the Agent requests table says how many
and what each was given (`helpers`, `helped`), and a card's measures add up
those of all its turns (`helpers`, `helper_tokens`). A helper's tokens are
beside the turn's own, never in them: map `input_tokens` and
`output_tokens` to what the program says of its own loop alone, where it
says that apart. A package that says no `helper` reports none.

### `models`: what can be chosen

So that people choose from what the program really offers, not a list that
goes stale, a package can say how to **ask** the program:

```yaml
  models:
    ask:
      args: ["models", "--json"]              # how it is started for this
      send:                                   # written to its standard input, one JSON value a line
        - { request: models }
      answer: ${ line.models != null }        # which line it prints holds the answer
      list: ${ line.models }                  # the list in that line; each element is `model`
      id: ${ model.id }                       # what the program is given to select it
      label: ${ model.name }                  # what a person is shown
      note: ${ model.description }
      hidden: ${ model.retired == true }      # optional: leave it out
      default: ${ model.isDefault == true }   # optional: the one it uses when none is named
```

- The answer is a line the program prints. A program that prints one value
  over many lines and then ends has answered with all of it.
- `list` is a list of models, or a map of them by name. In a map, each
  `model` is its `key` and `value`.
- `held` beside `args` is what comes before them where the program is asked for
  an agent on `read` or `edit` (`mw agent try`). It is written as the agent's
  own `args` are, and reads `turn.permission` and `turn.settings` alone. Say
  there what [`held`](#held-what-an-agent-on-read-or-edit-goes-by) says of a turn.
- The program is stopped as soon as it has answered. The answer is
  remembered until the daemon restarts or someone asks again.
- A program that cannot be asked can have its models written under `list`,
  each with `id` and optionally `label`, `note` and `default`. With
  neither, a model is typed in by hand.
- Choosing the program's default stores no model, so the slot follows the
  program when its default changes.

A program whose list does not say its default, but says so elsewhere, can
be asked that too:

```yaml
      usual:
        args: ["models", "--default"]
        when: ${ starts_with(line, "Default: ") }   # which line it prints holds the answer
        id: ${ replace(line, "Default: ", "") }
```

Here each line the program prints is `line`: its JSON value, or for a line
that is not JSON, its text.

An agent is shown with the name its provider gives its model, the first of
these that names one:

1. the model chosen for it;
2. the one its program last said it used, on any turn (a `model:` of its
   `output`), whether or not the turn said anything in a channel;
3. the one marked `default`.

Where none names one yet, it is shown as on its program's default, not
reported yet. Nothing runs its program to find out; its first turn says.

### `permissions`: what its program can be held to

An agent is given one of three modes: `read`, `edit` or `full`. A package
maps them to its program's options in `args`. A program that cannot be
held to all three lists the ones it can:

```yaml
  permissions: [full]       # it asks nobody's leave, whatever it is told
```

An agent on such a package asked to run in another mode is refused, with
what it can be given instead. Left out, the program is taken to honour
every mode. So leave it out only when `args` really holds it to each.

### `commands`: what a list of commands is to its program

A slot may name commands its agent's program runs unasked on `edit`
(`turn.commands`, above). A package whose `args` read `turn.commands`
holds its program to that list. One whose `args` do not cannot, and an
agent on it is refused a list, with why. It is never kept to a list that
has no effect, or run more freely.

Either way, the package says what such a list is to its program, in a
sentence under `agent.commands`:

```yaml
  commands: 'Under acceptEdits it runs each command named unasked, as it is written and with anything after it.'
```

or, for a program that cannot be held to one:

```yaml
  commands: 'It runs any command where it works unasked, held by its own sandbox, so it cannot be held to a list of commands'
```

The client shows it under the box where an agent's commands are named, and
`mw package modes <name>` says it. Left out, the factory says one of two
sentences of its own, as the `args` read the list or not.

### `modes`: its program's own approval modes

How much a program does unasked is its own approval mode. The program
enforces it, not the factory, and it differs from one program to another.
A package says its program's modes in the program's own words, each with:

- `says`: a sentence of what it may do unasked;
- `is`: which of the factory's three words it stands for (`read`, `edit`
  or `full`), which a slot keeps and `args` start a turn by;
- `default`: whether it is the program's default.

```yaml
  modes:
    - name: plan
      is: read
      says: 'It reads and plans, and changes nothing: a change or a command it would ask about is refused.'
    - name: acceptEdits
      is: edit
      default: true
      says: 'It changes files where it works without asking.'
    - name: bypassPermissions
      is: full
      says: 'It does anything unasked, as whoever runs the daemon.'
```

Run for one turn, nobody can answer the program, so whatever a mode would
ask about is refused: say so in `says`. A package that says `modes` says
no `permissions`; its modes' words are what it can be held to. A package
that says neither has the three words as its modes.

- The client offers the modes under *Approval mode, set by <program>*. That
  is apart from what the agent holds (what it may ask of the factory, which
  the daemon enforces) and its wall (what of the device it sees, which the
  system enforces).
- `mw package modes <name>` lists them.
- `mw agent add --permission <mode>` and a fleet row's `permission` take a
  mode by its name or by the factory's word. One the program lacks is
  refused, naming the modes it has.
- A row's `permission` that is any word but `read` or `edit` takes
  `shell`, as `full` does.

### `signin`: a sign-in the factory holds

With nothing said, a program signs in as the user who runs the daemon. The
factory can hold sign-ins of its own (`mw signin add`) and hand one to an
agent for each piece of work (`mw agent add ... --signin subscription
--signin key`). The factory knows nothing about any program, so the
package says how its program takes a sign-in:

```yaml
  signin:
    key: EXAMPLE_API_KEY          # the variable its program reads a key for the API from
    token: EXAMPLE_TOKEN          # the variable it reads a subscription's long-lived token from
    folder: EXAMPLE_HOME          # the variable that says which folder it keeps its own sign-in in
    home: EXAMPLE_HOME            # optional: see below
    without: [EXAMPLE_PROFILE]    # optional: other variables it would sign in by
    limit:                        # optional: how a limit shows
      when: ${ matches(error, "limit reached") }
      until: ${ int(split(error, "resets at ")[1]) }
      for: 5h
```

| Field | What it does |
|---|---|
| `key`, `token`, `folder` | The environment variable each kind of sign-in is handed in. At least one is needed. |
| `home` | A variable set to a folder of the slot's own whenever a `key` or `token` is handed. |
| `without` | Variables removed from the program's environment whenever it is handed a sign-in. |
| `limit.when` | A condition on a failed turn: when it holds, the sign-in hit its limit, not the work. |
| `limit.until` | When the sign-in is good again, in seconds since 1970, where the program says. |
| `limit.for` | How long the sign-in is set aside otherwise, such as `5h`. Needed with `when`. |

- **`key`** is a key for the provider's API, and **`token`** a
  subscription's long-lived token: the variable is set to the value.
  **`folder`** is a directory where the program keeps and renews its own
  sign-in: the variable is set to its path, and the folder is used in
  place, never copied. A kind left out cannot be added for this package or
  used by its agents.
- **`home`** is `<data>/slots/<slot>/home`, created empty the first time.
  It is for a program that would otherwise find, in its usual folder, the
  daemon user's sign-in and use it. It is often the variable `folder`
  names. The program then has none of that user's settings either.
- **`without`** takes away other ways the program would be told who to
  sign in as, whatever the daemon has them as. Variables of the kinds it
  was *not* handed are always removed.
- **`limit.when`**: the sign-in is set aside, and the turn starts again on
  another, from what it was asked. `limit.until` left out, or giving no
  future time, means `for` is used.

`limit` can read:

- `error`: the sentence the turn failed with (what an `output` rule gave
  as `error`, or how the program ended);
- `reply`: what the agent had answered by then;
- `code`: the code the program ended with;
- `stderr`: the last 16 KB of what it printed on standard error;
- `now`: the time, in seconds since 1970.

It is only checked for a turn that failed and was handed a sign-in.

A package with no `signin` cannot be handed a sign-in. None can be added
for it, and an agent on it told to use one is refused, with a sentence. A
value is never put in an argument, and no expression of a manifest can
read one. The variable names must not be the application's own (`PATH`,
and names beginning `MW_` or `FACTORY_`).

### `retry`: when to try a turn once more

A program reads its sign-in and settings from files as it starts. The
person's own copy of it may be rewriting one at that moment, and the turn
ends at once, though nothing is wrong a second later. `retry` says what
such a failure looks like.

Two agents can also try to renew a shared sign-in at the same time, even
well into a turn. The one that fails can read the renewed sign-in on a
fresh start. If renewal fails again, the error asks a person to sign in again.

Either failure gets one more try after a moment. That is said on
the turn (`agent.turn.again`) and in the history of the card its
conversation is about. One that fails the same way again is left as any
failure is.

```yaml
agent:
  retry:
    files: [".example.json", ".example/settings.json"]
    says: ["is empty", "unexpected end of json"]
    renewal: ["could not renew the shared sign-in"]
    within: 10s                   # optional: how soon a file error must occur (10s)
    after: 2s                     # optional: how long it waits first (2s)
```

| Field | What it is |
|---|---|
| `files` | The program's own files it reads as it starts, as it names them when one could not be read. |
| `says` | What the program says of a file it could not read: any of them, in any case. |
| `renewal` | What the program says when it cannot renew the sign-in, in any case. |
| `within` | How soon after startup a file error must occur. |
| `after` | How long it waits before the turn is tried again. |

Give `files` and `says` together, or `renewal` alone, or both rules.
The turn's error and standard error are searched for a filename and one
of the phrases in `says` within the startup window, or a phrase in
`renewal` at any time. A package without `retry` gets no such retry.

One cause needs no package to name it. Where something the program was to be
shown behind its wall is taken away as it is started, the program never began.
It is started again at once, up to three times, and `agent.turn.again` says so.

### `wall`: what its program needs behind a wall

An agent's program is started behind a wall unless its agent is told
otherwise (`mw help wall`; [architecture.md](architecture.md), *Walls*).
Behind the wall it sees the system, the folders on the path, its work, a
home of its own, and its own program file, wherever links lead. A package
says what else its program cannot do without:

```yaml
  wall:
    beside: ["../.."]
    keeps: [".example", ".example.json"]
    signin: [".example/auth"]
    reads: [".example/settings.json"]
    instructions: ".example/INSTRUCTIONS.md"
```

#### `beside`

Folders of the program's own, for a program that is one file among several
(a script in a package of scripts). Each is written relative to the
program's file, with links followed, and shown read-only. One that would
show a folder never shown whole (the home, the factory's data) is left out.

#### `keeps`

What the program keeps in the home of the user who runs it, such as its
sign-in and its conversations, written relative to that home. One that is
not there is not shown.

- An agent that signs in as the daemon's user, on a package with no
  `signin`, is shown all of these, writable. Its sign-in cannot be told
  apart from the rest. So it has no home of its own, is in no private
  channel, and is told what it is ahead of what it is asked.
- Any other agent is shown only its sign-in (`signin`, below), writable, and
  what it may only read (`reads`). The rest is its own home's.
- An agent that uses a sign-in the factory holds is shown none of them. A
  folder it was handed is shown as *A folder in place of the usual one*
  says, below.

#### `signin`

Of what the program keeps, the part that is its sign-in and nothing it was
asked or answered. It is one of `keeps`, or a folder or file within one
(`.example/auth`), written the same way. A path written from the top,
containing `..`, or outside what `keeps` lists is refused when the package
is read.

Name here what the program has to write to renew its sign-in, and nothing
else. Its settings go under `reads`, even where they say how it signs in.
Whatever is named here, an agent can change for the person's own program too.

Every turn behind a wall runs in a home of its own. An agent has its
ordinary home, plus one for each private channel (kept to its members) it
is asked in. So what it keeps of one is seen by no turn asked anywhere
else ([architecture.md](architecture.md), *Identity*).

In each of these homes, an agent signed in as the daemon's user is shown
its sign-in, writable, where it is. The folder it is in is created in
that home. For a symbolic link, each turn shows the current target at the
name the package gives, even if that home has an older file there.

A link may lead to a file elsewhere in that user's home, or outside it. Some
are refused, and the turn then ends with a sentence that names the link and
says what to do with it. It is not tried again. Refused is a link that leads:

- to the factory's own data, to the settings of whoever runs it, or to a
  folder that holds either or the whole home;
- to another link, or by way of one. An agent that works in the folder your
  sign-in is linked into could have put it there. Link to the file itself;
- into a folder this agent may change: its project, or one of its `changes`;
- to what this agent may only read: its program, one of its `reads`, or the
  system's own folders, such as `/usr` and `/opt`.

For settings (`reads`, below) only the first two hold. It is safest to keep a
sign-in where it is, or to link it into a folder no agent works in.

One honest set-up is stopped by this: a sign-in kept in a folder that the
agent's own row also lists under `reads`. An example is `~/dotfiles`, listed so
that the agent finds your tools, with the sign-in in it and a link to that.
The agent may only read the folder, and would change the sign-in through the
link. Do one of these:

- move the sign-in out of the folder, back to where the program keeps it;
- or list in the row only the folders in it that the agent needs.

The rest of what the program keeps (its history, its conversations, and
settings that `reads` does not name) belongs to that home. So a sign-in
renewed in one home is the one every other home reads, and the program sees
nothing else of that user's. A sign-in that is not there is not shown, and
that is no error.

**A package that says no `signin` has agents that are in no private
channel** while they sign in as the daemon's user. Its program keeps its
sign-in beside what it is asked, which every agent signed in that way is
shown. It is shown the program's settings with it, writable. If they can name
a command to run, such an agent can have the person's own program run one
with no wall. Hand it a sign-in the factory holds, and it is shown none of them.

Name a folder where the program keeps its sign-in in one. A file shown on
its own can be written in place, but no other file can be put in its place
from behind the wall. Many programs renew a sign-in that way.

#### `reads`

Of what the program keeps, what it needs to read and must never change: its
settings above all. It is written as `signin` is, and refused for the same
reasons. One path cannot be under both.

It needs `signin` beside it, and is refused alone. A package that says no
sign-in has its folder shown whole, where nothing can be held to being read.
Nor can anything in a folder that `signin` names: a path in one is refused too.

The person's own program goes by the same settings, with no wall around it.
Such files can often name a command to run: a hook, a program to notify, a
tool server. An agent that could write there could have that command run as
the person. So settings never go under `signin`.

| What it is | Where it goes |
|---|---|
| A file or folder the program writes to renew its sign-in | `signin` |
| Settings the program only reads | `reads` |
| History, conversations, caches | Neither: each home has its own |
| A file it opens to write as it starts, such as an id | Neither: each home has its own |

An agent signed in as the daemon's user is shown these in each of its homes,
where they are, at the name the package gives. A link is followed, and
refused, as one of a sign-in is.

A file that is not there depends on what the agent may do:

- on `full` it is not shown, and a file of that name the program then makes is
  that home's own;
- on `read` or `edit` an empty one is laid there, which the agent cannot
  change. It is laid too where the agent is shown none of the person's, as with
  a sign-in the factory holds. Otherwise the agent could write settings that its
  own program goes by at the next turn. What an empty one says is under
  [`empty`](#its_own-empties-and-empty).

A program that tries to write one is told that it cannot. Check that yours
goes on when that happens: `codex` ended at once over the id of its
installation. If yours does not go on, name the file nowhere: each home then
has one of its own. In a home that was shown it before, the wall left an empty
file nobody may write. The factory takes that away before the next start.

**A folder in place of the usual one.** A program can be pointed at another
folder than the one in the home. The factory hands one out as a sign-in, or a
variable that the package's `agent.signin` lists named one to the daemon as it
started. Behind a wall such a folder is laid out as the home is:

- At its path the agent is shown a folder of its own, writable: the one the
  program would use in the agent's own home (`.example`). What it keeps there
  is there again in its next turn.
- In it, from the real folder, is what `signin` names, writable, and what
  `reads` names, to read. Each is looked for at the same place in that folder
  as in the usual one. Links are followed and refused as in the home.
- Nothing else of the real folder is shown, and nothing else the agent writes
  reaches it. A file `reads` names that is not there yet is not made there.

**Only a package with no `signin` has a folder shown whole**, writable. That is
all `keeps` lists, and any folder it is pointed at. The same goes for a package
whose `signin` is the whole folder. Such an agent can change every setting
there, and the person's own program then goes by it.

**A folder an agent was given to change** (`changes`) may hold what `reads`
names. It is writable, but for those files:

- One that is not there yet can still be made, by an agent on `read` or `edit`
  too: an empty one laid there would be left in your own folder. Make it
  yourself first.
- One that is a link, or in a folder that is a link, ends the turn with a
  sentence: another could be put in the link's place. Put the file itself there.

A package from before `reads`, with settings under `signin`, goes on as it
was: they are writable. Move them. A shipped package installed before is put
right by `mw package update <name>`.

#### `its_own`, `empties` and `empty`

These say more of what an agent on `read` or `edit` finds in its home. They
change nothing for one on `full`, nor for one with no wall.

```yaml
    reads: [".example/settings.json", ".example/device_id"]
    its_own: [".example/device_id"]
    empties:
      - { file: ".example/trusted.toml" }
      - { folder: ".example/hooks" }
    empty: { ".example/settings.json": "{}" }
```

- **`its_own`**: of `reads`, what names nothing to run, such as an id. No empty
  one is laid for it: where the person's is not shown, the agent has its own.
- **`empties`**: files and folders that are always empty for such an agent,
  never the person's. Name here what its program reads and the agent must not
  write: a list of folders it trusts, a folder of hooks, another program's
  settings. Each is written relative to the home, and need not be in `keeps`.
- **`empty`**: what an empty file says, where one with nothing in it does not
  read (`{}`). It is at most 60 characters, for a file of `reads` or `empties`.

Use `empties` for a program that has no argument to leave such files unread.
Where it has one, use that, and [`held`](#held-what-an-agent-on-read-or-edit-goes-by).

#### `instructions`

The file the program reads as its own standing instructions in every
project, written relative to the home (`.example/INSTRUCTIONS.md`). A path
written from the top, containing `..`, or inside what `signin` or `reads`
lists is refused when the package is read.

Before each turn, the factory writes into this file what the agent is and
how it stands:

- its name, its project and the folder it works in;
- the factory's command, and what its wall shows it;
- the variables its keys are under;
- what its slot lets it do, in words: by area of the factory, on the
  device, and in what it signs in with (never a value);
- that its slot is set by others and never by itself;
- the standing instructions it was given.

The text goes under a comment saying the factory writes it each turn and
that edits are overwritten. It is written only when it differs from what
is there. `turn.system` is then one line.

The file is written only in the turn's own home: behind a wall, in the
agent's own home. It is not written:

- where what is there is shown from the daemon user's home (what `signin`
  lists, or all `keeps` lists for a package with no `signin`);
- where the program is pointed at a folder instead of its home (a sign-in
  handed with `home`, or a `folder`; a variable `signin` names that was
  set where the daemon started);
- where the agent was told it may read or change what is there;
- for an agent on `read` or `edit` whose package says `held`: its program reads
  no such file. One left from before is taken away.

Everywhere else, and for a package with no `instructions`, the agent is
told all of it ahead of what it is asked, as `turn.system`.

- A file the factory wrote (known by its opening comment) that no turn
  uses any more is removed: the package no longer names it, or it could
  not be written. A file without that comment is never touched.
- A link the agent put on the way to the file is not followed. It is taken
  away, and a folder made in its place. Where that cannot be, the agent is
  told all of it as `turn.system`.
- A key's value is never written there. What the agent is handed is named
  by its variables, and whatever it was handed is removed from the text,
  as from what its program prints.
- Changed standing instructions (in the agent's row, or the Tools panel)
  are in the next turn's file.

#### Whether a program reads `instructions`

The field is written from the program's documentation. To check it:

1. Take an agent that has a wall (on `full`, where the package says `held`),
   and give it standing instructions it cannot miss (`mw agent add <agent>
   --instructions "End every answer with the word Noted."`).
2. Ask it something. Check that it does as they say, and that the file is
   in its home: `<data>/slots/<agent>/home`, or for a private channel
   `<data>/slots/<agent>/kept/<channel>/home`.
3. Change the instructions and ask again: it follows the new ones.
4. Ask it what its standing instructions are. It should say them, not go
   looking for where they came from.

A conversation the program held in the daemon user's home, before its
agent had a home of its own, is not carried on there. Each such
conversation starts afresh once.

#### Writing `signin` for a program, and testing it

The field is written from where the program keeps what, and only running
the program shows whether it holds. Take an agent of the package that
signs in as the daemon's user and has a wall, and go in this order:

1. Install the package version that has `signin`, if an older copy was
   installed (`mw package update <name>`). Ask the agent something in an
   open channel: it answers as before.
2. Bring the agent into a private channel (`mw channel create <name>
   --kept`, then `mw channel add <channel> <agent>`). Try its program there
   without asking anything (`mw agent try <agent> --channel <channel>`). It
   starts in its home for that channel and reports whether it is signed
   in. Then ask it something there.
   - It should answer. If it says it is not signed in, something it signs
     in by is missing from `signin`. Look in the daemon user's home at
     what the program keeps beside its sign-in, and add it.
3. Ask it again there, then in the open channel. What it was asked in one
   is not something it remembers in the other.
4. Wait until its sign-in is due to be renewed (for a subscription,
   usually some hours), then ask it in the private channel first.
   - If that turn fails as not signed in, and the open channel then works
     and the private one after it too, the program renews by putting
     another file in place, which it cannot do to a shown file.
   - Then name the folder the file is in, if that folder holds nothing the
     program was asked. Or give the agent a key or token the factory holds
     (`mw help signin`), which is a value and is kept nowhere.

#### The environment behind a wall

Behind a wall, the program inherits none of the daemon's environment but
what any program needs (`PATH`, `HOME`, the language and the proxies).
For an agent that signs in as the daemon's user, it also inherits the
variables `signin` names: those are how that user told the program who
they are.

A program that needs something on the device no package could know (a
toolchain it builds with) is given it by its agent (`reads`, `changes`),
not by its package.

### `held`: what an agent on `read` or `edit` goes by

Many programs read settings as they start, in the home and in the project they
work in. Such a file can name a command to run, a server to start, or rules
that let any command pass. An agent writes in both places. So one held to `read`
or `edit` could give itself more by a file its own program reads next time.

Look for an argument that has your program read none of them, and pass it
in `args` where the agent is held. Then say under `held` what is to reach it all
the same, and the factory hands that over:

```yaml
  args:
    - when: ${ turn.permission != "full" }
      args: ["--no-settings", "--no-servers"]
    - when: ${ turn.settings != null }
      args: ["--settings-from", "${ turn.settings }"]
  held:
    guides: ["GUIDE.md", ".example/GUIDE.md"]
    settings:
      from: ".example/settings.json"
      keys:
        - { key: env.EXAMPLE_API_KEY, is: secret }
        - { key: signInCommand, is: command }
        - { key: rules.never, is: texts }
        - { key: model, is: model }
```

With `held`, such an agent is told all it is told of itself as `turn.system`,
every turn, and no `instructions` file is written for it. An agent on `full` is
started as ever, and `held` changes nothing for it.

#### `guides`

The files a project keeps for whoever works in it. Each is looked for in every
folder from the top of the place the agent works in (a card's worktree, or
the project) down to the folder it works in. What is found is told as text after
the agent's brief, outermost first.

- A line of a guide may bring in another file (`@notes/style.md`), and that one
  others, four deep.
- Only a file of that place is read, and by no link. A whole path, one that
  begins with `~` and one whose `..` leads out of it are not told.
- All that an agent is told is held to 100 KiB. A guide that does not fit is left
  out whole, never cut.
- What was left out is named in the same text, so the agent knows to look.

An agent of no project is told no guides.

#### `settings`

Which keys go along of the settings that whoever runs the daemon has for the
same program. `from` is their file, one of `wall.reads`, and is read as JSON.
**A key that is not listed is never handed over.** `mw agent try` names each that
is there and stays behind, and never says its value.

| `is` | What it holds, and when it goes along |
|---|---|
| `text` | A text. |
| `secret` | A text nobody is to read. It is taken out of what the program prints. |
| `texts` | A list of texts. |
| `model` | The model it runs on, where neither the agent nor the turn names one. |
| `command` | A command the program runs, such as one that prints a key. One at most, and only on the terms below. |

The factory writes the listed keys to a file for each start, which only the
daemon's user can read. It is shown behind the wall at a place of its own, and
its path is `turn.settings`. The file goes when the turn ends, however it
ends. Nothing goes along to an agent whose sign-in the factory holds, and
`turn.settings` is then `null`.

A turn that is handed a `secret` does not outlive the daemon
(`mw help outlives`): the daemon has to read what it prints, to take the secret out.

**A `command` goes along only where the agent can put no other in its place.** It
is one whole path to a file and nothing more, in no folder the agent may change.
Behind a wall the agent has to be shown that file, so list the script among
what the agent may read (`--reads`), or keep it in a folder of the system's.
Otherwise the agent is not started, and is told why and what to do.

It is not started either where the person's file does not read as settings, or
where it holds a listed key and an agent may have written it. That is so where
the file, or a link on the way to it, is in one of these:

- a project, or an agent's own folder;
- a folder this agent was given to change (`changes`). The one exception is the
  file itself at its usual name in the home, with no link: the wall holds it there;
- a folder that another agent with a wall was given to change, with a link or
  without.

Keep the file, and what a link to it leads to, in a folder no agent may change.

#### What `held` does not do

It closes what the program goes by, and not what a command does. A command the
slot names that runs the project's own code (`cargo test`) runs what the agent
wrote, and can do whatever the wall allows.

An agent with no wall can write wherever the daemon's user can, and so the
person's own settings too.

## Actions a package brings

A blueprint that works with someone's product has to run that product's
program. It could decide `shell`, but a `shell` step is a script. It is
written for one system's shell, reads output by searching text, and needs
permission to run any command at all.

Instead, a package lists under `actions:` each way its program is run, and
a blueprint decides one by name:
`{ key: "serve", do: "example.serve", with: { port: 8443 } }`. The
application runs the program itself, with the package's arguments and
**no shell**, the same on every system. It reads the output with the
package's own expressions.

```yaml
program: example

actions:
  serve:                    # decided by a blueprint as `do: "example.serve"`
    description: Serve something on a port.   # what `mw actions` and the editor show
    makes: { what: something served on the port, named: port }   # what is there afterwards, for a summary
    with:                   # what a decision gives it, checked like any action's arguments
      port: { type: int, required: true, description: "The port to serve on." }
      to: { type: string, default: "${ daemon.url }", description: "What is served; the daemon itself unless said." }
    refuse:                 # looked at before the program is run
      - when: ${ !starts_with(with.to, "http://") }
        says: "`to` must be a full local address such as http://127.0.0.1:7700; it is ${ with.to }."
    args: ["serve", "--port=${ with.port }", "${ with.to }"]
    answer: json            # how what it prints is read: `json`, or `text`
    fails:                  # looked at after it ran
      - when: ${ code != 0 && contains(stderr, "--operator") }
        says: "It does not take this from ${ daemon.user }. Allow it once with `example allow`, and do this again."
    out:                    # what the step gives out
      address: ${ answer.address }
    repeatable: true        # it may be run again after an interruption
```

### The fields of an action

| Field | What it does |
|---|---|
| `description` | One line saying what it does. Required. Shown by `mw actions`, and wherever a run shows a step that does it. |
| `makes` | What it creates that outlasts its run: `what` (`an issue`), and `named`, the argument that names it. Left out: it creates nothing lasting. |
| `with` | Its arguments, each with `type`, `required`, `default` and `description`. Anything else, or a wrong type, is refused. |
| `first` | Another action of this package that runs before this one, every time. Only one. |
| `refuse` | A list of `when` and `says`, checked before the program runs (and after `first`). The first that holds is the failure. |
| `args` | The arguments the program runs with, in the forms `agent.args` takes. Each is passed as it is. |
| `answer` | `json`: the program prints one JSON value, and `answer` is that value. `text`, or left out: what it printed, as text. |
| `fails` | A list of `when` and `says`, checked after the program has run. The first that holds is the failure. |
| `out` | What the step outputs: a name each, and the expression for its value. |
| `repeatable` | `true` if running it twice does no harm. A step cut off by a daemon restart is then run again. |

More on some of these:

- **`description`**: write it as a sentence someone who has never seen the
  program can read.
- **`with`**: a `type` is `string`, `int`, `bool`, `list` or `map`. It is
  any type unless set, or implied by the default. A default may read
  `daemon`.
- **`first`**: it is handed the arguments of this action that it also
  takes. Its output is `first` in this one's expressions. If it fails, this
  one has failed, in its words. Use it to act only when the program first
  says it should: `refuse` then decides by `first`.
- **`refuse`, `fails`**: the program is not run when `refuse` fails. When
  no `fails` rule holds, a program that ended with a non-zero code has
  failed, with the last line it printed.
- **`args`**: a list always passed, or entries with `when` and `args`.
  Nothing splits an argument, expands it or treats it as more than one.
- **`out`**: a blueprint reads it as the `output` of the decision in its
  view's `done`.
- **`repeatable`**: a step that is not, cut off by a restart, fails and
  says so.

### What its expressions can read

| Name | Is |
|---|---|
| `with` | What the step passed, with what it left out filled in from `default`. |
| `daemon.url` | Where the daemon answers, such as `http://127.0.0.1:7700`. A command the factory runs gets it as `FACTORY_URL`. |
| `daemon.user` | The user the daemon runs as on its device, from its environment; empty if it does not say. |
| `first` | The output of the action named by `first`. |
| `answer`, `code`, `stdout`, `stderr` | Only in `fails` and `out`, after the program ran: its output read as `answer` says, its exit code, and each stream. |

`code` is `null` if the program was killed. `answer` is `null` where
`json` was asked for and the output was not JSON. So a package can say for
itself what an answer it does not understand means.

Its functions are few and plain: `trim`, `split`, `replace`, `contains`,
`starts_with`, `string` and the like, with `==`, `!=`, `&&`, `||`, `!`,
`in` and `??`. A manifest that reads a name not there where it is read
(`answer` in `refuse`, an argument the action does not take) is refused
when the package is checked, with where.

### How the program is run

- **Directly, from the list of arguments.** There is no shell on any
  system, so nothing to quote and nothing that works on one system only.
  The program is found as an agent's is: on the daemon's `PATH`, or by its
  path.
- **From a clean environment, as a `shell` step's command is.** It gets
  what any program needs, `FACTORY_URL`, `FACTORY_CLI`,
  `FACTORY_ENVIRONMENT`, and the blueprint's `env` (its meta's `env`, and
  the secrets it names). Of the rest of the daemon's environment it gets
  only what the manifest declares
  ([`variables`](#variables-what-its-program-takes-of-your-environment)).
- **As whoever is signed in to it on the device**, with what it keeps in
  its folder under the home, which is kept; or as the key it is handed.
  Its standard input is empty.
- **In the project's folder**: the folder of the project its instance was
  applied to. So a program that finds a repository from where it runs
  finds the project's.
- **All its output is read**, up to 4 MB on each of its two streams. A
  program that prints more is stopped, and the step fails, saying so. Each
  line goes into the step's log as it is printed (`mw logs <run> <step>`),
  so a program that waits has said for what.
- **It ends with its step.** A step cancelled, or past its `timeout:`,
  takes the program and all it started with it. So does the daemon
  stopping: unlike a `shell` step's command, it does not outlive the
  daemon. When the daemon is back, the step is run again if the action is
  `repeatable`.
- **A program not on the device** is reported as such, with its package
  and the package's `install` text.

### What using one needs

- **`extensions:<package>`**, not `shell`. `shell` is permission to run any
  command. A package's action runs only that package's program, in the
  ways it wrote down, so it needs less. `extensions` alone covers every
  package. A blueprint that does one says so among what it `holds`.
- **People and agents.** People have `extensions` unless it was taken from
  them. An agent has neither unless it was given one.
- **The package, installed.** Its actions are in `mw actions` from the
  moment it is installed, and gone the moment it is removed.
  - A decision of `example.serve`, where `example` came with the product
    but is not installed, is told to install it.
  - A step of an instance still running after its package was removed
    fails, saying the package is not installed here any more.
- **A name of its own.** A package that brings actions cannot be named
  after one of the device's own action groups (`board`, `agent`,
  `service`, `shell`, ...): installing it is refused.

## Blueprints a package brings

What a package does with somebody else's service is what people change
most: keeping its tickets in step with cards, or opening a pull request
for each branch. So it is written in JavaScript, as a blueprint
([working/behaviours.md](working/behaviours.md)), where anybody can read
it, copy it and load their own. The three packages that ship with a
service of their own (`github`, `jira`, `notion-pages`) do all they do
this way.

A blueprint is a file of the package's `blueprints/` folder, and the
manifest names it under `blueprints:`:

```yaml
extension: jira
program: curl
actions:
  account: ...
  issue: ...

blueprints:
  issues: blueprints/issues.js
  issues-timer: blueprints/issues-timer.js
```

The file defines `var meta = {…}` and `function next(view)`, as any
blueprint does. `next` is shown what its run has done so far. It answers
what is done next (the package's actions, the factory's own, `emit`,
`set`, `start`, `stop`, `fail`), or how the run ends.

`extensions/jira/blueprints/issues.js` is the model. Each handler's steps
are decided one after another, each under a name of its own. So a daemon
stopped as one begins takes up there. What may not be done twice (making
an issue) is looked for before it is done again.

- **Its name is `<package>/<name>`**, and its meta calls it that
  (`name: "jira/issues"`), with a version of its own (`version: "2"`). A
  version is one text: another text under a version brought before is
  refused. Give the new text the next number.
- **Its handlers are named** (`{ name: "keep", on: "jira.due", scope:
  "own", turn: "${event.data.link}" }`). A run is then of `on.keep`, and
  the view's `by` says `keep`.
- **What it hears on a timer is a `poll`**: `{ name: "asked", poll: {
  every: "1m", do: "jira.changed", with: { site: "${params.site}" } } }`.
  It is begun each time the action gives something other than last time.
- **What its program acts as is said once**, in the meta's `env`
  (`env: { JIRA_KEY: { secret: "${params.key}" } }`). Every step it
  decides is run with it. Which secret is handed is named by a setting,
  never decided from what a run heard. A decision may say `timeout`
  (`"2m"`).
- **It goes with the package.** `mw package add <folder>` hands the daemon
  the manifest and the files of `blueprints/`. The daemon keeps what the
  manifest names beside the manifest it installs, and loads each then.
  One that does not load, or calls itself by another name, refuses the
  package, and nothing is installed.
- **Each version is kept.** Each version a package brought is kept by the
  factory (`blueprint.loaded`), as the blueprints it loads are. So an
  instance started on one goes on with it after the package is updated or
  removed.
- **The words it asks in may be files beside it.** A meta that says
  `words: ["ask.md"]` reads `blueprints/prompts/ask.md` of the package. It
  is in the view (`view.words["ask.md"]`), and `text.put` fills it
  (`{ from: "ask.md", with: { … } }`). The words are kept with the version
  that reads them, so other words under a version brought before are
  refused. One a meta names that the package lacks refuses the package.
- **It is found by its name**: `mw apply jira/issues` applies it, found
  after what ships and before what the factory keeps.
- **Its cases run at every load** (`meta.cases`), and the package's
  examples hold it ([Examples keep a package honest](#examples-keep-a-package-honest)).
- **A text of 0.1.0's language is not a blueprint.** A 0.1.0 manifest says
  its blueprints under `blueprints:` as texts in that language (and
  `prompts:`, the files they linked). It loads all the same; those texts
  are passed over, and nothing of them runs.
- **A 0.1.0 package is told so once.** That is said as it is
  installed or as the daemon first starts with it (`package.retired`, and
  a line of `mw package add`). Its actions and the `.js` files its
  `blueprints:` names are what it brings.

To change what one does for your factory, copy its file and give it a name
of your own (`name: "our-issues"`). Load it (`mw blueprint load
our-issues.js`), then apply `our-issues` with the same settings.

A blueprint that sets something up on the daemon's own account often needs
to know where the daemon is. A package's action reads it as `daemon.url`;
a command the factory runs gets it as `FACTORY_URL`.

### Example: a pull request for each branch a lane sends

A project's lane commits what its agent changed on a branch of its own.
With `push`, it sends that branch to the repository's remote. What happens
there is up to the service that hosts the repository, and the application
knows none of them. Their names are kept in `extensions/reserved`, and
each is reached only through a package written for it.

All the application does is emit an event saying the branch was sent:
`card.pushed`, with the `card`, the `project`, the `branch`, the `remote`
and the card's `title`.

The package in `extensions/github/` is the one for GitHub. Its program is
that service's own command-line tool, `gh`. Its blueprint
`github/pull-requests` uses three of its actions (`github.account`,
`.find` and `.open`). Applied once to a project, it:

- listens for `card.pushed` for that project;
- opens a pull request for the branch, with the card's title as its title
  and the card's body and id in its description;
- leaves a branch that already has one alone, so a card sent back from
  review and pushed again keeps its pull request;
- posts where the pull request is in the project's channel, and says it
  of the card (`card.proposed`), so the card's history keeps it;
- reports a pull request that could not be opened in the channel, with
  why.

```sh
mw package add github
mw apply fleet --project shop --param push=true        # the lanes send their branches
mw apply github/pull-requests --project shop           # and each branch sent is given a pull request
```

It needs `extensions:github`, plus `board:read` to read the card and
`channels:write` to post; no `shell`. Read `extension.yaml`,
`blueprints/pull-requests.js` and the README beside them.

Both act as the daemon's user unless given a key: a secret the factory
keeps, a token of a bot account or an app, passed as `--param key=shop-bot`
to each. The branch is then sent, and the pull request opened, by that
account. The program is handed the secret as a variable its blueprint
names in `env` (`mw secret set <name> < file` keeps one). Nothing in the
application knows what that program calls it.

### Example: cards kept in step with issues

The same package keeps a project's cards that are **linked** to an issue
in step with that issue, one ticket at a time (`github/issues`; its README
says how to turn it on). It shows a package that reaches a service and is
reached by it, and how little of that is the application's.

- **Nothing about the service is the application's.** How an issue is
  read, made, changed and commented on, who wrote it, and who counts as
  trusted are the package's actions. The blueprint declares a table of
  links, hears what happens to a card, and decides what is done.
- **Decisions are made by blocks that know no service.** `sides.cross`
  says which side of a ticket moved since the two last agreed, whose
  changes are taken, and what becomes of a held change. `sides.owed` says
  which comments have not crossed yet. Each is an action in Rust with a
  table of cases (`mw actions sides.cross` says what each takes and gives).
- **The service reaches the factory as a caller**, with signed requests
  (`mw help caller`). Where it cannot, the blueprint asks on a timer (a
  handler's `poll`). Of a call, only which issue it was about is used: the
  issue is read again, as it is now.

#### Its safety

- **Nobody gets through it what they do not hold.** A link is a row of a
  table that `takes` what running the package's program takes, since
  adding one makes a card's words public. Naming a record in a row needs
  being able to read it.
- **A comment on a card goes out** only where whoever marked it public
  holds that too (`actor.holds`).
- **Incoming text steers no agent unless asked.** Anyone who can write an
  issue is nobody the factory knows. Whose changes to a title or body are
  taken is a setting of the blueprint. A change by someone the service
  gives no standing is held until someone here says which side stands.
- **A comment on an issue answers no agent by itself.** The blueprint
  posts it on the card, and what a blueprint says on a card never answers
  an agent (`std/cards`). A blueprint that relays words that may answer an
  agent asks the board itself (`board.said`), for those whose words it was
  told to take.

The packages `jira` and `notion-pages` do the same for a Jira project's
issues and a Notion database's pages.
[Keeping a tracker in step](#keeping-a-tracker-in-step) says what the
three share, and how one is written for another tracker.

## Keeping a tracker in step

Three packages here keep a project's cards in step with tickets kept
elsewhere:

- `github/issues`: a repository's issues on GitHub;
- `jira/issues`: a Jira project's issues;
- `notion-pages/pages`: a Notion database's pages.

`examples/tracker` is the shape of one for a tracker nobody ships a
package for ([A tracker of one's own](#a-tracker-of-ones-own)). Nothing in
the application knows a tracker, and nothing holds the three to one
another. Each is its own manifest, with its own copy of the blueprint.
What they share is this pattern, written to with `github/issues` as the
worked example.

### The actions it declares

Each is one way of running the package's program, as any package's action
is ([Actions a package brings](#actions-a-package-brings)):

| What it does | `github` | `jira` | `notion-pages` | Again after a stop |
|---|---|---|---|---|
| Says the program is there and the service takes who it acts as | `account` | `account` | `account` | yes |
| Lists what changed last, each with when | `changed` | `changed` | `changed` | yes |
| Finds the ticket made for a card, by its mark | `issue-find` | `find` | `find` | yes |
| Reads one ticket whole, as it is | `issue` | `issue` | `page` | yes |
| Makes a ticket for a card, carrying the card's mark | `issue-open` | `open` | `open` | **no** |
| Changes its title, its body or both | `issue-edit` | `edit` | `edit` | yes |
| Closes it, and opens it again | `issue-close`, `issue-reopen` | `close`, `reopen` | `tick` | yes |
| Says something on it, carrying the mark of what said it | `say` | `say` | `say` | **no** |
| Finds whether that was said, by its mark | `said-find` | `said-find` | `said-find` | yes |

Where they differ:

- **`account`** runs as the blueprint is applied. Notion's also says that
  the database is shared with it.
- **Reading a ticket** gives its title, body, whether it is closed, when
  it changed, where it is read, what was said on it, and who wrote it.
  Notion's `page` has `comments` done first.
- **Jira's `close` and `reopen`** each go by a way its workflow offers,
  with `transitions` first.

The two not done again are the two a service cannot be asked twice for
without making two. So each carries a mark it is found again by:

| Service | Under a ticket's body | Under a thing said |
|---|---|---|
| GitHub | `<!-- card shop-1 -->` | `<!-- said 812 -->` |
| Jira | a label `card-shop-1` | `{anchor:said-812}` |
| Notion | the card in a text property (`Card`) of the database | `[said 812]` |

The number under a thing said is that of the event here that said it.
What a card says reaches the program as one argument after its option, or
inside a body of JSON after `--data-binary`. So none of it can be taken
for an option.

What reads a ticket shapes it, so the blueprint names its parts and works
nothing out: `title`, `body`, `closed`, `stamp`, `url`, `said` (each thing
said with an `id`). Where the service says who wrote it, there are also
`author` and whether the ticket as it stands is `trusted`. GitHub's
program shapes what it prints itself (`--jq`); for Jira and Notion, the
action's own `out` does it.

### The table of links

Nothing crosses unless it is linked. A link is a row of the project's
table `links`, which the blueprint declares as it is applied:

| Field | |
|---|---|
| `card` | The card, a record of the board. |
| `issue` (`page` for Notion) | The ticket there: its number, key or id. |
| `url` | Where the ticket is read. |
| `agreed_title`, `agreed_body`, `agreed_closed` | What the two last agreed on, which tells which side moved. Kept quiet and hidden. |
| `came` | What was said there and has been said here, by its name there. |
| `sent` | What was said here and has been said there (GitHub's). |
| `seen` | When the ticket last changed as the two were last brought together, as the service says it. |
| `state` | `bringing` while a card is being made for a ticket. |
| `held`, `held_by` | A change there that is not taken, and whose (GitHub's and Jira's). |

`seen` lets a look at what changed read only what did. Notion says it only
to the minute, so its package keeps none and reads each linked page it is
told of.

- A row that names a card has a ticket made for it.
- One that names a ticket has a card made for it, filled as the ticket
  stands.
- One that names both ties two that were there.

The table `takes` what running the package's program takes
(`extensions:<package>`), since adding a row makes a card's words public.
Naming a record in it takes being able to read it.

### What links a ticket besides a row

Left unsaid, only a row links. A blueprint may also say:

- **A label on a card** (`out_label`). It links the card for whoever
  labelled it, only where they hold what linking takes now
  (`actor.holds`). The channel is told where they do not.
- **A label on the ticket there** (`in_label`, on GitHub and Jira), or a
  tick in a checkbox of a Notion database (`in_property`). It links the
  next time the service is asked what changed. It is read from the ticket
  as it is, never from what a call said of it.

### What crosses, and what decides it

The blueprint reads the card and the ticket as they are and asks
`sides.cross`. It hands over:

- `here` and `there`: the title and body of each;
- `last`: what the link says they agreed on;
- `prefer`, `takes`, and `trusted` where whose changes are taken goes by
  standing.

It answers what goes out (`sends`, `goes`), what comes in (`takes`,
`comes`) and what the two agree on afterwards. The blueprint edits the
ticket with what goes, updates the card with what comes, and writes what
is agreed. It does nothing it worked out itself.

Whether it is closed is asked the same way. A card is closed by being in
the column `closed` says (the board's last unless said).

What was said on the ticket and not yet on the card is `sides.owed`,
handed what was said and the names the link keeps. Each is said on the
card once, with who said it and where, never as public. What is said on a
card goes the other way only where whoever said it marked it public and
holds what linking takes.

Something a person there says that may answer an agent's question on the
card is asked of the board (`board.said`), as a person's words on the card
are. What a blueprint says on a card answers nothing by itself.

### Who has standing there

Whose changes of a ticket's title and body come into the card, and whose
words may answer an agent, is the blueprint's `takes_in`. A card's words
are what an agent works from.

| | `trusted` | `everyone` | `nobody` |
|---|---|---|---|
| `github/issues` | The default: whom GitHub says has standing in the repository. | Anybody who can write there. | Nobody: the card's words change only here. |
| `jira/issues` | The default: anybody but a customer of a service desk. | Anybody the site lets write there. | Nobody. |
| `notion-pages/pages` | Refused. | The default: anybody the database is shared with. | Nobody. |

- **GitHub's standing** is its owner, a member or a collaborator. A change
  by anybody else is held in the link until somebody here says `take` or
  `keep`.
- **Jira's** goes by what Jira says of each account (`accountType`). A
  change of an issue a customer reported is held.
- **Notion's** `trusted` is refused: Notion says nothing readable of
  whether somebody is a member or a guest.

Whatever the setting, what is said there is said on the card with whose
words they are. So a person or an agent reading it knows.

### Hearing what changed: the caller and the timer

What changes on the board is heard as it happens. What changes at the
service is heard one of two ways. Either way, the ticket is then read whole
as it is: of a call, only which ticket it is about is taken.

- **As it happens**, where the service can reach the factory. Its webhook
  is a caller of the factory's, taken only where signed with a secret the
  two share (`mw caller set`). It is said as an event the blueprint hears
  from outside (`issues.called`, `jira.called`, `notion.called`; a handler
  that says `outside: true`). A call about another repository, project or
  database is passed over.
- **On a timer**, where it cannot. Applied with `timer`, the blueprint
  starts a small one of its own (`github/issues-timer`,
  `jira/issues-timer`, `notion-pages/pages-timer`). Its handler polls the
  action that lists what changed once a minute. It has the first look when
  the answer differs from the time before.

Each also looks once by itself, as it is applied and each time the daemon
comes back (`instance.active`, `system.started`). What changed while
nothing listened is seen then. Anybody who may say the event can have it
look at once (`mw emit jira.look project=shop`).

### Stopped in the middle

A daemon that stops as the step that makes a ticket begins cannot tell
afterwards whether the program was asked. The step is not done again, and
says so as a failure. So the blueprint looks for the ticket by the card's
mark, makes it only where it is not there, and looks again after a making
that failed. A card has one ticket wherever the daemon stopped.

- `github/issues` looks again after every making.
- Jira's and Notion's look again only after one that failed, since their
  search may not list a ticket made a moment before. They take where it is
  from what the making answered.
- What is said from here is found again by its mark the same way.

A card is added for a ticket by a step that is the same done twice
(`board.add`). A daemon stopped as it is added does it again when back,
and finds the card it added. It is written down as being made first all
the same (`state: bringing`). A run cut short another way leaves the link
for a person, saying so, and makes no second card.

### Where it says what it did

In a channel of the project (`channel`, the one called what the project is
unless said), which it makes sure of as it is applied. Nothing it does
rests on that: a line that cannot be posted is let be.

## A tracker of one's own

A tracker nobody ships a package for is reached by a package somebody
writes for it, in the same shape. `examples/tracker` is one: a package for
a made-up tracker reached by its owner's command (`tracker`). Its blueprint
(`blueprints/tickets.js`) keeps a ticket's title, body and whether it is
closed in step with a linked card. Its cases are played beside a stand-in
for the command, as the shipped packages' are.

1. **Say the command.** `program: tracker` at the top, and `install:` what
   to do where it is not on the daemon's device. It may be any program on
   the daemon's path: the tracker's own command line, or a small one over
   its web API. It is run with the manifest's arguments and no shell.
   Where it needs a key, it reads it from a variable the blueprint names
   in its meta's `env` (`TRACKER_TOKEN: { secret: "${params.key}" }`),
   never from an argument.
2. **Declare the actions** in the table above, as the command takes each:
   `account`, `changed`, `find`, `ticket`, `open`, `edit`, `close` and
   `reopen`.
   - Give each `args`, with what a card says after the `=` of an option,
     so none of it is taken for an option.
   - Say `answer: json` where it prints JSON, and `fails` for what an
     answer not understood comes to.
   - Give `out` the names the blueprint reads (`ticket`, `url`, `title`,
     `body`, `closed`, `stamp`).
   - Say `repeatable: true` of every one but `open`. Making a ticket
     carries the card it is made for (`--mark`), and `find` finds it by
     that.
3. **Copy the blueprints and point them at those actions.**
   `blueprints/tickets.js` (`tracker/tickets`) is `github/issues` cut to
   its first part:
   - the table of links, and a link made by a row;
   - the title and body crossing by `sides.cross`, and whether it is
     closed crossing the same way;
   - a look at what changed as it starts, on a timer
     (`blueprints/tickets-timer.js`), or when a caller says
     `tracker.called`;
   - the making of a ticket looked for again after a stop.

   Each handler decides its steps one after another under names of their
   own, so a daemon stopped as one begins takes up there. Its topics are
   its own (`tracker.out`, `tracker.due`, ...), heard only from its own
   tree (`scope: own`). The manifest names both under `blueprints:`.
4. **Add the rest as the tracker has it**, a handler and an action at a
   time, from `extensions/github/blueprints/issues.js`: a label that
   links, what is said crossing both ways (`say`, `said-find`,
   `sides.owed`), whose changes are taken where the tracker says who has
   standing, and the words of somebody there that may answer an agent
   (`board.said`).
5. **Hold it with cases.** Beside the manifest, `examples/stand-in.sh`
   answers as the command does, writes down how it was called, and keeps
   what the tracker would hold as files of its own folder. Each `<what is
   true>.case.json` is the steps that show it
   ([Examples keep a package honest](#examples-keep-a-package-honest)).
   The cases of `examples/tracker`:
   - make a ticket for a linked card;
   - carry a title each way;
   - close and open both sides;
   - make a card for a linked ticket;
   - stop the daemon as a ticket is about to be made.

Then, with the command on the daemon's device:

```sh
mw package add examples/tracker
mw apply tracker/tickets --project shop
mw record add shop links card=shop-12
```

## What a package shows of a repository

A project whose folder is a git repository of its own has a **Git** page.
It shows the branch the folder is on and how it stands against the branch
it tracks, what is changed and staged, a branch's commits, the branches
and the remotes. That page is the application's, read from git, and names
no service.

What the hosting service keeps about the repository (pull requests,
issues, how checks went) is for a package to show, under `repository:`:

```yaml
repository:
  serves: ${ contains(remote.url, "example.com") }   # which remotes it serves
  parts:                                              # what it shows, in this order
    - name: open                                      # what the part is known by
      title: Open requests                            # its heading
      action: open                                    # the action of this package that reads it
      columns:                                        # what of a row is shown, in this order
        - { field: number, title: "#" }
        - { field: title, title: Title }              # `title` left out is the field's name
      link: url                                       # the field of a row that is where it is read
```

- **`serves`** is a condition checked against each of the repository's
  remotes. It reads `remote.name` and `remote.url` (the address as git has
  it, with any user name and password removed) and nothing else. A package
  whose condition holds for no remote is not offered.
- **Each part is an action of the package** that needs no arguments and
  outputs `rows`: a list, each row a mapping. A program that can shape its
  output (`--jq`, `--json`) is told to in its `args`, so each row is flat.
- **It runs as a step would**, in the project's folder, with no shell and
  nothing passed to it. So its program acts as the daemon's user, signed
  in there or not. Its `fails` say what a program not signed in, or not
  knowing the repository, comes to. That sentence is shown in the part's
  place.
- **A part that answers nothing** (no `rows` at all; an empty list counts
  as rows) is reported as such, with the package's `install` text. It is
  never shown as having nothing to show.
- **A row is passed on as its columns say and no more.** Each cell is text
  or a number; a list becomes its items joined; true and false become yes
  and no. The link is kept only if it is an `http` or `https` address. At
  most two hundred rows are passed on, with a note of how many more there
  were.
- **Each part is a tab of the page**, after git's own (Changes, Commits,
  Branches, Remotes), titled by its `title`. It is known by its `name` in
  the page's address (`/<project>/git#pulls`), or by the package's name
  and its own (`sample.pulls`) where another tab has that name.
- **It only reads.** Doing something from the page (a comment, a merge)
  would be a package action checked against whoever asks, and is not
  built.

### When it is read, and by whom

- **Nothing is read unless someone asks.** A part reaches the service, so
  it is read when its tab is first shown, and when the person looking asks
  to read it again. Never on a timer, never because the repository
  changed, never for a tab nobody opened.
- **Reading one needs** what using the package's actions needs
  (`extensions:<package>`), and reading the project. Someone who lacks it
  is told so where the parts would be, and the program is not run for
  them.

`mw project git <project> --parts` reads the same parts from a terminal.

## Running a page's blocks of code

A package may say how a page's blocks of code are run: a **runner** for
each language, one line of its manifest. One comes with the program
(`extensions/run-blocks`), offered and not installed. Running blocks is off
until whoever manages the factory turns it on, in System › Code blocks or
with `mw code on`, which installs it. `mw code off` removes it.

That is all a core extension is here: a package that came with the
program, off until somebody turns it on, as Vim mode is in the client. The
application never names the package; it finds the installed one that says
runners.

```yaml
runners:
  python: { languages: [python, py], file: main.py, run: [python3, main.py] }
  c: { languages: [c], file: main.c, build: [gcc, -O2, -o, main, main.c], run: [./main] }
  rust: { languages: [rust, rs], file: main.rs, build: [rustc, -O, -o, main, main.rs], run: [./main], beside: [../../.rustup] }
  cuda: { languages: [cuda, cu], file: main.cu, build: [nvcc, -O2, -o, main, main.cu], run: [./main], gpu: true, missing: "No CUDA compiler on this machine." }
limits: { seconds: 10, build: 60, memory: 2048, output: 65536, files: 256 }
gpu:
  devices: [/dev/dxg, "/dev/nvidia*"]
  reads: [/usr/lib/wsl/lib]
  named: [[nvidia-smi, --query-gpu=name, "--format=csv,noheader"]]
```

- **A line** says the languages a block names for it (its fence's first
  word, in any case), the file the block is written to, what builds it
  (where something does), what runs it, and whether it needs the GPU. A
  line may hold its own `seconds` and `memory`.
- **Its tool** is the first word of what builds it, or of what runs it
  where nothing builds. A language whose tool is not on the daemon's path
  has no Run, and says why (`missing`, or a sentence of its own). Nothing
  is fetched: only the machine's own toolchains are used.
- **`beside`** names folders the tool needs, written from the folder it
  was found in, shown to read behind the wall (rustup's toolchains beside
  its `rustc`).
- **The limits** hold every run: how long it may run and build, in
  seconds; how much memory it may write to, in megabytes; how much of what
  it prints is kept; how large a file it writes may grow. Each has a least
  and a most. The memory limit is the data limit, so a runtime that
  reserves more than it uses still starts.
- **The GPU**: a runner that says `gpu` is given the devices `gpu.devices`
  names through the wall, and `gpu.reads` to read, only once the person
  allowed GPU runs. A path ending in `*` stands for each of a folder's
  devices whose name begins so. Its output names the GPU, as the first of
  `gpu.named` that answers says. Where no such device is, it has no Run.
- **What is kept**: the last run of each block, with the page: what it
  printed, its errors, how it ended, how long it took, who ran it and
  when. It is kept for whoever reads the page, or for each who ran it, as
  the project says (`mw code shown <project> all|own`, `all` unless said).

### Where blocks run, and what is asked

- **Behind the wall**, in a scratch folder of its own, as an agent's
  program is. It sees a home of its own where the daemon user's home is,
  the system's programs, the tool's folder and what it needs beside it.
- **With no network at all**, the daemon's own address included.
- **Where no wall can be held on Linux**, nothing runs. Where none is held
  at all (Windows, macOS, a factory started with `--walls off`), a person
  is asked once before blocks run with none.
- **Asked once**: running with no wall, the GPU, and a block somebody else
  wrote into a page, for each block as it is written.
- **An agent is asked nothing.** It is refused where a person would be
  asked about the wall or the GPU. It runs blocks with `mw code block` or
  the action `code.run`, to check what a page says a block prints. That
  takes what using the package takes (`extensions:<package>`).

A package's runners are held to its `examples/runners.json`: which runner
each language comes to, with its tool, what builds and runs it, and the
limits.

## Examples keep a package honest

A package's `examples/` folder holds lines the program really printed
(`name.jsonl`) beside what they should come to (`name.expect.json`). That
is the reply, the session, the model, what was shown, what was used, the
failure, and the plan where the lines say one. The application's tests
hold every package in `extensions/` to its own examples. So a change in
the program's output shows as a failed example, not a silently wrong
answer.

A package that brings an agent also says what it starts its program with,
in `examples/starts.json`. It is a list of cases, each a turn and the
`args` it should produce, in order:

- a turn is its `permission`, and where they matter `model`, `session`,
  `"web": true` and `"steps": true`; `"cli": false` is a turn with no
  factory around it;
- a case may say the variables `env` gives it (`"env"`; none where it says
  none);
- what a turn is told is written as placeholders: `<system>`, `<prompt>`,
  and the factory's own command as `<cli>` and `<cli-path>`.

There is a case for each mode its program can be held to, and the tests
check every one. So a dropped or reworded flag shows.

It says too what an agent is shown of what the person's own program keeps,
in `examples/shown.json`: the paths of `agent.wall` under `signin`, which
it may change, and under `reads`, which it may not. The tests hold the
manifest to that list, and ask for one of every package that brings an
agent. Look at each file before you list it.

A package that brings blueprints shows what they do in the same folder,
with two kinds of file:

- **A stand-in for its program** (`stand-in.sh`): a script that answers as
  the program does, changes nothing outside its own folder, and records
  how it was called.
- **Cases** (`<what is true>.case.json`): each a list of steps and what
  must then hold. A step can apply a blueprint with some settings, and say
  what it outputs or the sentence it is refused with. It can stop an
  instance, restart the daemon, or run the command line (to make the
  project or card a blueprint needs, or emit the event it waits for). And
  it can check how the program was called and what the stand-in holds.

The tests play every case against a daemon of its own: the real binary,
which finds the stand-in under the program's name and nothing else. So the
real program never runs. A package that relied on a shell, or on a tool of
one system, would fail its own cases.

The steps a case may have are listed at the top of the command line's
package tests. Besides those above, they include:

- a key that holds less than the case's owner, with the command line run
  as it;
- a command expected to be refused;
- a call to a caller of the case's daemon, as an outside service makes
  one, signed with the secret the case gives;
- the daemon stopped as a step begins, or while the stand-in is mid-way,
  and started again;
- a stand-in for an agent's program, where a case is about what an agent
  is then asked.

Long text a package's program is asked can be written once, in
`examples/words.json`, and named in its cases.

Where `EVERYWHERE=1` is set, a case that stops the daemon as a step begins
is played once more with nothing stopped, to learn the steps of its run.
Then it is stopped as each of those begins, and each must come to what the
case says.

An example that is a package (a folder of the repository's `examples/`
with a manifest in it, as `examples/tracker`) has cases and a stand-in the
same way, played with the rest.

## The rule

Nothing outside a package names what a package is for. `cargo xtask check`
fails if the name of a package here, or of its program (`program:`, at the
top level or under `agent`), appears anywhere in the application but its
documentation.

A name shorter than four letters is matched as a whole word, since a
two-letter program name is inside half the words there are. A longer one
is matched anywhere. That applies to the tests too, which is why a
package's blueprints are tested in the package, not in the application's
tests.

## Commands and keys a package brings (to come)

Every action of the client is a command with an id (`format.bold`,
`tab.next`). Keys are bound to commands per context, in layers: the
client's, then a package's, then the person's own, kept with their account
(System › Hotkeys, `mw keymap`).

A package will add commands and bindings of its own through its manifest,
as a layer between the client's keys and the person's. The person's own
keys still come first, as an editor's user keymap comes before an
extension's. Nothing of a manifest says commands or keys yet.

Where the person turned Vim mode on, a package may bind keys in its modes
(`vim_normal`, `vim_visual`, `vim_insert`, and `vim` outside a box). A key
bound in `vim_visual` is heard on the words Visual mode chose, before
Vim's own.
