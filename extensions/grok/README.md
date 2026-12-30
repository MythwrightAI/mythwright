# Grok Build

Runs agents on xAI's Grok Build command line
(`grok -p … --output-format streaming-messages-json`).

```sh
mw package add grok
mw agent add builder --adapter grok
```

**Written from the documentation on 2026-12-01 and not yet run against the
program.** `examples/` holds lines written in the shapes its documentation
gives, not lines the program printed. Whoever first installs it and signs it
in checks it by asking an agent on it something in a channel (see *What to
check first*, below).

The package treats `total_cost_usd` as the cost of one turn. Whether
Grok Build includes earlier turns when resuming a conversation is unverified.
If it does, card costs and spend limits count earlier turns more than once.

## Installing and signing in

In xAI's own words (its user guide, *Getting started* and *Authentication*,
https://github.com/xai-org/grok-build/tree/main/crates/codegen/xai-grok-pager/docs/user-guide;
https://docs.x.ai/build/overview):

```sh
curl -fsSL https://x.ai/cli/install.sh | bash
grok --version
```

on macOS and Linux (`irm https://x.ai/cli/install.ps1 | iex` in Windows
PowerShell). The installer keeps the program in `~/.grok/downloads` and
puts links called `grok` and `agent` in `~/.grok/bin`. Then, as whoever
runs the daemon, run `grok` once: it opens a browser to sign in at
grok.com, and keeps the sign-in in `~/.grok/auth.json`. Where there is no
browser, `grok login --device-auth`; or set `XAI_API_KEY`.

The installer's `agent` is the same name Cursor's installer gives its own
program: whichever was installed last is the one `agent` runs. This package
runs `grok`.

## What it does

- **How much an agent may do.** `full` is `--always-approve` (every call
  approved; its own deny rules and an administrator's still hold). `read`
  and `edit` are its mode `dontAsk`, in which a call nobody approved ahead
  is refused rather than asked about, so a turn with nobody to ask never
  waits; it still does its own looking (reading files, its read-only
  commands). Then, rule by rule (`--allow`): changes to files (`Edit(**)`)
  for `edit`, the factory's own command (`Bash(mw *)`, and the same by its
  whole path) for both, and the web (`WebSearch`, `WebFetch`) where the
  slot says it may use it. A rule it does not read as written allows
  nothing, so a mistake gives an agent less, never more.
- **Models** are the two its documentation names, `grok-4.5` (what a new
  conversation uses when nothing else is said) and `grok-4.6`; any other is
  typed by hand. It lists its models (`grok models`), but what that prints
  is not documented, and the factory asks a program for them as JSON. So
  the list is written here, and `mw agent try` cannot try an agent on it:
  it is tried by asking it something.
- **Standing instructions** are handed with each turn as rules added to
  what it is told (`--rules`). It also reads the project's own (`AGENTS.md`,
  `CLAUDE.md`, `.grok/rules`, `.claude/rules`, `.cursor/rules`, and
  others).
- **What it is asked** is the argument of `-p`: it says it does not read
  standard input into the prompt. It can be seen in the process list while
  it runs.
- **What it prints** is the stream its documentation calls
  `streaming-messages-json`: a `system` line with the model, `assistant`
  lines with text and the tools it reaches for, and a last `result` line
  with the whole answer, what it used and what it cost. (Its plainer
  `streaming-json` gives the answer only in pieces.) A cost it cannot say
  whole is left out, and kept as not reported.
- **It does not update itself in a turn**: `--no-auto-update`.
- **A conversation** is carried on with `--resume <id>`, from the
  `session_id` it prints. It keeps conversations under the folder they were
  held in (`~/.grok/sessions/<folder>/<id>`); whether an id is found from
  another folder is not known.
- **A sign-in the factory holds** (`mw help signin`): a key for xAI's API
  in `XAI_API_KEY`, or a folder it was signed in with in `GROK_HOME`. A
  sign-in it keeps itself is used before a key, so with a key `GROK_HOME`
  is a folder of the slot's own. Not tried.
- **Behind a wall** it is shown, besides its work and its program file,
  only its sign-in, `.grok/auth.json`, to change, and what it is set up
  with, `.grok/config.toml`, to read (`wall.reads`: the person's own starts
  go by that file with no wall), from the home of whoever runs the daemon.
  Whether a turn ever writes `config.toml` is not known. The rest
  of what it keeps is the agent's own home's, so a conversation it held
  before is begun afresh once. It renews its sign-in itself: if it renews
  it by putting another file in place of `auth.json`, it cannot from behind
  the wall, and its turns fail as not signed in until whoever runs the
  daemon renews it by running `grok` themselves.
- **Without a wall** it reads, besides its own, what it finds of other
  programs' in the home (`~/.claude/settings.json` and its rules, and
  `~/.cursor/rules`), as its documentation says. Behind a wall an agent's
  home has none.

## What an agent on `read` or `edit` goes by

By its maker's pages, `grok` runs hooks: commands named in `.grok/hooks/*.json`,
and in the files of two other programs, `.claude/settings.json` and
`.cursor/hooks.json`. A project's hooks and servers count only in a folder that
is trusted, and which are is in `~/.grok/trusted_folders.toml`. The agent writes
in its own home, where all of these are looked for.

`grok` has no argument that leaves them unread. So behind a wall each of these is
an empty one in the home of an agent on `read` or `edit`, which it cannot change
and which is never the person's (`wall.empties` in `extension.yaml`):

- `.grok/trusted_folders.toml`, so that no folder is trusted;
- `.grok/hooks`, `.claude/settings.json` and `.cursor/hooks.json`;
- `.cursor/rules`.

`.grok/config.toml` is the person's, to read, or an empty one where they have
none. An agent on `full` finds its home as before.

**None of this was ever played with the program.** What holds it is written from
its maker's pages alone. Not known here:

- whether it trusts a folder by itself when it is started for one request. If it
  does, a hook that the agent wrote into the project is run;
- whether it starts at all with a list of trusted folders it cannot write;
- whether it runs such hooks at all: one report says 0.2.112 did not load them.

Until somebody has played it, let no agent on `grok` work on `read` or `edit`
where you would not let it work on `full`. With no wall nothing of this holds.

## What to check first

1. `grok` signs in, and `grok -p "say hello"` answers, run by whoever runs
   the daemon.
2. `mw package add grok`, `mw agent add tryer --adapter grok --channel
   lab`, then `mw post lab "@tryer say hello"` and `mw read lab`. It
   answers; a second message carries on the same conversation.
3. Run by hand once, `grok -p "say hello" --output-format
   streaming-messages-json`, and compare its lines with
   `examples/a-turn.jsonl`.
4. `grok models`: if it can print JSON, add `models.ask` so that
   `mw agent try` works.
5. Held to `read`: that it may run `mw board <project>`, and is refused a
   change to a file; held to `edit`, that it may change one.
6. In a channel kept to its members: that it is signed in there (only
   `auth.json` and `config.toml` are shown), and later that it still is
   once its sign-in has been renewed.
7. Held to `edit`, behind a wall: put a hook that writes a file into the
   project's `.grok/hooks/`, then ask it something. The hook must not run.

## Where each fact came from

All from xAI, read on 2026-12-01: the user guide in its repository
(https://github.com/xai-org/grok-build/blob/main/crates/codegen/xai-grok-pager/docs/user-guide/,
pages `01-getting-started`, `02-authentication`, `11-custom-models`,
`12-project-rules`, `14-headless-mode`, `15-agent-mode`, `17-sessions`,
`22-permissions-and-safety`, `26-config-reference`), its page on headless
use (https://docs.grok.com/build/cli/headless-scripting), and its
installer (https://x.ai/cli/install.sh). Read on 2026-12-29, of its hooks and
trusted folders: https://docs.x.ai/build/features/hooks and
https://docs.x.ai/build/settings/reference.

**Not known here for certain**: whether `dontAsk` lets its own reading
tools (`Read`, `Grep`, `Glob`) run with no rule, as "built-in read-only
handling" suggests (if not, add `--allow 'Read(**)'` and the like for
`read` and `edit`); what it does in `dontAsk` with a rule
written `Edit(**)` (whether `Write` needs one of its own); whether a bare
`WebSearch` is read as a rule; what `grok models` prints; what each of a
failed turn's `errors` says; what it prints at a limit; whether a
conversation is found by its id from another folder; whether it renews its
sign-in in place.
