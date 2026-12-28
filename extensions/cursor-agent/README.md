# Cursor Agent

Runs agents on Cursor's command line
(`cursor-agent -p --output-format stream-json --trust …`).

```sh
mw package add cursor-agent
mw agent add builder --adapter cursor-agent --permission full
```

**Written from the documentation on 2026-12-01 and not yet run against the
program.** `examples/` holds lines written in the shapes the documentation
and others who run it show, not lines the program printed. Whoever first
installs it and signs it in checks it by asking an agent on it something in
a channel (see *What to check first*, below).

## Installing and signing in

In Cursor's own words (its installer, read on 2026-12-01):

```sh
curl https://cursor.com/install -fsS | bash
```

on Linux, macOS and WSL (`irm 'https://cursor.com/install?win32=true' | iex`
in Windows PowerShell). It puts the program in
`~/.local/share/cursor-agent/versions/<version>/`, and two links to it in
`~/.local/bin`: `agent` and `cursor-agent`. Add `~/.local/bin` to the
`PATH` if it is not there. Then sign in, as whoever runs the daemon:

```sh
cursor-agent login
cursor-agent status
```

**This package runs the program as `cursor-agent`, not `agent`.** Grok
Build's installer also puts a program called `agent` on the path (in
`~/.grok/bin`), and whichever was installed last is the one `agent` runs.
`cursor-agent` is Cursor's alone.

## What it does

- **How much an agent may do.** `full` is `--force` (it runs every command
  and makes every change unless its own settings deny it) with its own
  sandbox for commands set aside (`--sandbox disabled`), since the agent
  is held by its wall. `read` is its mode `ask` (`--mode ask`: it explores
  the code and changes nothing). `edit` is not offered: nothing said for one
  turn holds it to changing files only, and without `--force` a change it
  would make is not made.
- **The factory's own command, held to `read`.** Whether it may then run
  `mw` to look at its board is not known: an allowance for one command
  (`Shell(mw)`) is said only in its settings file
  (`~/.cursor/cli-config.json`, `permissions.allow`), never for one turn.
- **Models** are not listed: the program lists them (`cursor-agent
  models`, or `--list-models`) only as text whose lines the documentation
  does not show, and the factory asks a program for them as JSON. A model
  is typed by hand (`mw agent add builder --adapter cursor-agent --model
  <id>`), or the program's own choice is used. So `mw agent try` cannot
  try an agent on it: it is tried by asking it something.
- **Standing instructions** have no place of their own in one turn, so a
  conversation opens with them. It also reads the project's own
  (`AGENTS.md`, `CLAUDE.md`, `.cursor/rules`).
- **What it is asked** is its last argument, because reading it from
  standard input is not said in what was read. It can be seen in the
  process list while it runs.
- **A conversation** is carried on with `--resume <id>`, from the
  `session_id` on every line it prints.
- **What a turn used** (tokens, cost) is not in its lines as documented,
  and is left unreported, never counted as zero.
- **A sign-in the factory holds.** A key for Cursor's API is handed in
  `CURSOR_API_KEY`, the variable its documentation names for scripts. Not
  tried. Behind a wall, an agent handed a key is shown none of what the
  program keeps, so it has only the key; with no wall, whether a sign-in
  kept by `cursor-agent login` is used before it is not known.
- **Behind a wall** it is shown, besides its work: the folder of its
  installed versions, read-only (the file on the path runs what is beside
  it), and all of `.cursor` and `.config/cursor` in the home of whoever
  runs the daemon (where its installer looks for what it is set up with;
  `CURSOR_CONFIG_DIR` or `XDG_CONFIG_HOME` move it). Which file there is
  its sign-in is not known, so this package says no `wall.signin`: an
  agent on it signs in as whoever runs the daemon, has no home of its own,
  and is in no private channel, until that is known.
- **What such an agent can do.** It may change the program's settings too,
  and the person's own starts go by those with no wall: it can have the
  person's own program run a command of its choosing. Hand it a key
  (`CURSOR_API_KEY`, above) and it is shown none of them.

## What to check first

1. `cursor-agent status` says it is signed in, run by whoever runs the
   daemon.
2. `mw package add cursor-agent`, `mw agent add tryer --adapter
   cursor-agent --permission full --channel lab`, then `mw post lab
   "@tryer say hello"` and `mw read lab`. It answers; a second message
   carries on the same conversation.
3. Run by hand once, `cursor-agent -p --output-format stream-json --trust
   "say hello"`, and compare its lines with `examples/a-turn.jsonl`: the
   `system` line with `model`, `assistant` lines, `tool_call` lines with
   `subtype` `started`, and the last line of `type` `result` with the whole
   answer in `result`. If it says what it used (`usage`, a cost), add it to
   `output`.
4. `cursor-agent models` (or `--list-models`): if it can print JSON, add
   `models.ask` so that `mw agent try` works.
5. Behind the wall: if a command fails there and not with `--no-wall`,
   look first at `--sandbox disabled` and at what `beside` shows.
6. Held to `read`: whether it may run `mw board <project>`.

## Where each fact came from

Cursor's pages for its command line (`cursor.com/docs/cli/...`) now send a
reader on to xAI's pages for Grok Build, so they could not be read whole on
2026-12-01. Cursor's staff said on its forum (10 September 2026) that the
two are separate products and its command line is not being retired.

- From Cursor's installer, read on 2026-12-01 (https://cursor.com/install):
  where it is installed, the two names `agent` and `cursor-agent`, and
  where it looks for what it is set up with (`CURSOR_CONFIG_DIR`,
  `$XDG_CONFIG_HOME/cursor`, `~/.cursor`).
- From Cursor's documentation as search keeps it
  (https://cursor.com/docs/cli/headless,
  https://cursor.com/docs/cli/reference/parameters,
  https://cursor.com/docs/cli/reference/output-format) and its changelog
  (https://cursor.com/changelog/cli-jan-16-2026,
  https://cursor.com/changelog/cli-feb-18-2026): `-p`/`--print`,
  `--output-format stream-json` and its `result` line (`type`, `subtype`,
  `is_error`, `duration_ms`, `result`, `session_id`), `--force`
  (`--yolo`), `--mode plan|ask`, `--trust`, `--sandbox enabled|disabled`,
  `--model`, `--resume`, `models`/`--list-models`, `login`, `status`,
  `CURSOR_API_KEY`, `~/.cursor/cli-config.json`.
- **Not from Cursor**: the shape of the `system`, `assistant` and
  `tool_call` lines (a key per tool such as `readToolCall`, or `function`
  with a `name`), from others who run it
  (https://0xranx.github.io/golembot/reference/coding-cli-cursor.html,
  https://docs.rs/harnesscli/0.1.4/src/harness/agents/cursor.rs.html, and a
  thread on Cursor's forum with lines it printed,
  https://forum.cursor.com/t/stream-partial-output-assistant-events-have-multiple-undocumented-forms-how-should-consumers-parse-them/156289),
  and that `--sandbox disabled` is needed for it to write files where it
  runs (the first of those).
- **Not known here for certain**: which file is its sign-in; whether it
  reads standard input; what it prints of what a turn used; what `models`
  prints; which file in the home it reads as standing instructions; what
  it does with a command it would ask about, held to `ask`.
