# Claude Code

Runs agents on the Claude Code command line (`claude`), in its headless mode.

```sh
mw package add extensions/claude
mw agent add builder --adapter claude --model <one of its models>
```

`claude` must be installed and signed in on the daemon's device, as whoever
runs the daemon. What an agent is asked, and what it reads, go to that
service under that account; the application itself sends nothing anywhere.

- **Models** are the list Claude Code's own picker shows for the account,
  asked of the program. Asking sends no prompt.
- **How much an agent may do** maps to its permission modes: `read` is
  `plan`, `edit` is `acceptEdits`, `full` is `bypassPermissions`.
- **The factory's own command is not asked about.** Run for one request
  the program has nobody to ask, so a command it would ask leave for is
  refused; an agent held to `read` or `edit` could not run `mw board` to
  see its own board. Held either way it is started with
  `--allowedTools "Bash(mw *),Bash(<data>/bin/mw *)"`: that one command
  under its name and under its whole path (a rule is matched against the
  command as it is written), and nothing wider. What the agent may do
  with it is what its slot's key holds, which the factory checks. Every
  other command is as it was.
- **A conversation** is carried on with `--resume`.
- **The helpers it starts** (its subagents) are counted with each turn:
  a call of its `Agent` tool (`Task` before 2.1.63) starts one, under the
  description it gave it; the usage of each message on a line carrying
  `parent_tool_use_id` is that helper's, counted once a message. Its
  `task_notification` lines' `usage.total_tokens` is not read: the
  documentation says the same figure elsewhere is a helper's last request
  alone. Its result's `usage` is its own
  loop's alone, so a helper's tokens are beside the turn's; its
  `total_cost_usd` counts them, and no cost of one helper is said.

## What a turn costs

From the first release after 0.5.3, run `mw package update claude` to
use this rule in an existing installation. The package reads
`total_cost_usd` as the conversation's running total (`cost_total_usd`).
Earlier records stay as written.

The first report counts in full, including the first after updating an
open conversation. Each later turn costs the increase since the previous
report. Equal totals mean zero. A lower total counts in full, but a reset
above the previous total cannot be detected and understates the cost.

A failed turn keeps its share of the reported total. The next turn
on that conversation pays only the increase. A turn stopped before
reporting a total has an unknown cost.

## A sign-in the factory holds

An agent told to draw its sign-in (`mw agent add builder --adapter claude
--signin subscription --signin key`; `mw help signin`) is handed one of the
factory's for each piece of work, as `extension.yaml` says under `signin`:

| Kind | How the program is handed it |
|---|---|
| `key` | `ANTHROPIC_API_KEY`, and a helper that prints it (below) |
| `token` | `CLAUDE_CODE_OAUTH_TOKEN`: what `claude setup-token` prints, for a subscription |
| `folder` | `CLAUDE_CONFIG_DIR`: a folder the program was signed in with (`CLAUDE_CONFIG_DIR=<folder> claude`, then `/login`). It renews its sign-in there; behind a wall its conversations are kept in the agent's own home (*A home of its own*) |

With a key or a token, `CLAUDE_CONFIG_DIR` is a folder of the slot's own
(`<data>/slots/<slot>/home`), so that the sign-in under the home of whoever
runs the daemon cannot be used instead. The program then also has none of
that user's settings, memory files or MCP servers. `ANTHROPIC_AUTH_TOKEN`,
`CLAUDE_CODE_USE_BEDROCK` and `CLAUDE_CODE_USE_VERTEX` are taken out of its
environment, with the variables of the kinds it was not handed.

**A key is taken by a helper.** With a key in `ANTHROPIC_API_KEY` alone the
program answers "Not logged in", until a person has approved that key in the
folder it keeps its things in. Nobody is there to in a turn. So a turn handed a
key is also started with
`--settings '{"apiKeyHelper":"printenv ANTHROPIC_API_KEY"}'`: the program runs
that and takes what it prints. The argument names the variable and never holds
the key. A turn handed a token or a folder has no such argument.

**What was played**, with version 2.1.349 in December 2026:

- A token signs in.
- A key signs in, on `read`, `edit` and `full`: on 30 December, with an empty
  `CLAUDE_CONFIG_DIR`, a made-up key, no network and a stand-in for the provider,
  which was sent the key. Without the helper nothing was sent.
- Another `apiKeyHelper` is not run, and ours is:
  - on `full`, in the `settings.json` of the agent's own folder, and in the
    project's `.claude/settings.json` and `.claude/settings.local.json`;
  - on `edit`, in the project's `.claude/settings.json`.
- After the turn the key is in no file of that home.

**What was not played:**

- a `folder`, on any system. On macOS the program keeps its sign-in in the
  keychain, and whether a folder is a sign-in of its own there is not known;
- a token beside an `apiKeyHelper` in that folder's `settings.json`;
- any of it on Windows, where there may be no `printenv`. A key then does not
  sign in, and a token needs no helper.

## What an agent on `read` or `edit` goes by

As it starts, `claude` reads settings in the home and in the project. A hook
there is run, a server there is started, and a rule there lets a command pass.
The agent writes in both places. So on `read` and `edit` the program is started
with `--setting-sources=` and `--strict-mcp-config`, and reads none of them. On
`full` it is started as before.

**It no longer has**, from the home and from the project:

- hooks, permission rules and any other setting;
- skills and subagents kept there. Its own `Agent` tool is the program's, and
  is not taken away;
- servers (`.claude.json`, `.mcp.json`);
- `.claude/rules`, `CLAUDE.local.md`, and a `CLAUDE.md` in a folder below the one
  it works in. It can open such a file itself, as any other.

**The factory hands it instead** (`held` in `extension.yaml`):

- its standing instructions, whole, each turn (`--append-system-prompt`);
- the project's `CLAUDE.md` and `.claude/CLAUDE.md` as text after them, from the
  top of the project down to the folder it works in, with what they bring in by
  `@`. How, and what is left out, is in
  [docs/extensions.md](../../docs/extensions.md), *`guides`*;
- of the person's own `settings.json`, the keys below and no other, in a file of
  the factory's (`--settings`).

| Key | What goes along |
|---|---|
| `env` | How the person signs in: `ANTHROPIC_API_KEY`, `ANTHROPIC_AUTH_TOKEN`, `ANTHROPIC_BASE_URL`, `CLAUDE_CODE_OAUTH_TOKEN`, `CLAUDE_CODE_USE_BEDROCK`, `CLAUDE_CODE_USE_VERTEX`, `AWS_REGION`, `AWS_BEARER_TOKEN_BEDROCK`, `CLOUD_ML_REGION`, `ANTHROPIC_VERTEX_PROJECT_ID` |
| `apiKeyHelper` | The command that prints a key, only on the terms below |
| `permissions.deny` | What the person never lets the program do |
| `model` | The model, where the agent's slot names none |

`mw agent try <name>` names every key that is there and stays behind. An agent
that draws a sign-in the factory holds is handed none of them.

**`ANTHROPIC_API_KEY` by itself may not be enough**, in these settings or in the
daemon's environment, for an agent that draws no sign-in. The program takes it only in
a home whose own `.claude.json` says that it was approved, and answers "Not
logged in" otherwise. In a home where nobody has approved it, use an
`apiKeyHelper`.

**`apiKeyHelper`** goes along only where the agent can put no other command in its
place. It has to be the whole path of one script and nothing more, in a folder
the agent may not change and that it is shown:

```sh
mw agent add builder --reads ~/bin/print-key
```

The factory looks at what this agent may change, and not at other agents: keep
the script where no agent may change anything.

Otherwise the agent is not started, and its turn says why and what to do. A sign-in
the factory holds (`mw help signin`) needs none of this.

### What was played

With version 2.1.349 on 29 and 30 December 2026, with a home and a project of its own, a
made-up key, no network, and a stand-in for the provider that wrote down what it
was sent:

| Started | Hook run | `CLAUDE.md` and skills sent | Server started |
|---|---|---|---|
| as before | the home's and the project's | the home's, and the project's `CLAUDE.md` | the home's and the project's |
| `--setting-sources=` | none | none | none |
| `--strict-mcp-config` alone | not looked at | not looked at | none |

With `--setting-sources=`, what `--settings` names was still read, and what
`--append-system-prompt` gives was still sent.

The arguments of this package were then played all together. No hook, server,
`CLAUDE.md`, `CLAUDE.local.md`, rule of `.claude/rules`, skill or subagent of the
home or the project got in.

What `--settings` names holds:

- a rule of `permissions.deny` refuses, by a whole path, by one from the project
  and by one from the home, also what `--allowedTools` lets pass;
- an `apiKeyHelper` is run, and its key is sent;
- `ANTHROPIC_AUTH_TOKEN` and `ANTHROPIC_BASE_URL` are used.

## A command nobody could check

On `read` the program has a command that is not on its list judged by a check at
its provider's. Where `ANTHROPIC_BASE_URL` leads to another address, a company's
gateway for one, that check may not be there. The command is then refused, and
nobody can be asked.

**What was seen**, with 2.1.349 on 30 December 2026, against a stand-in at an
address of its own, with a made-up key and no network
(`examples/unchecked.jsonl`):

- the turn went on and gave its answer, `subtype` was `success`, and `is_error`
  was true all the same;
- `errors` had one sentence for the two commands refused, ending in
  `[auto_mode_unchecked]`;
- `permission_denials` named each of the two. Files that were not there came into
  neither.

**What the package makes of it:** such a turn is done, with its answer and what it
was refused. That holds only where there is an answer and every entry of `errors`
ends in that name. A line with an `api_error_status`, or a `subtype` other than
`success`, is a failed turn whatever `errors` says.

**What was not tried:** Amazon's and Google's ways to the provider
(`CLAUDE_CODE_USE_BEDROCK`, `CLAUDE_CODE_USE_VERTEX`). The other `unchecked-*` and
`an-error-*` examples are written by hand after that recording's last line, not
printed by the program.

## Standing instructions

This section is about an agent on `full`. One on `read` or `edit` is handed them
as said above, and an old file of them in its home is taken away.

What an agent is and how it stands (its name, its project and working
folder, the factory's command, what its wall shows it, the variables its
keys are under, and the standing instructions it was given) is written
before each turn into `.claude/CLAUDE.md` in its home, which the program reads
as the user's memory file (`wall.instructions` in `extension.yaml`), and the turn then
hands the program what it was asked with one line more. The file is in the
agent's own home, where of `.claude` only the sign-in and the settings are shown, and is
never written in the home of whoever runs the daemon. With a key or a token
handed, the program reads `CLAUDE_CONFIG_DIR` in place of `.claude`, and the agent is
told all of it ahead of what it is asked, as before.

**None of this has been run against the program.** It is written from its
documentation. To be checked by whoever first tries it (`docs/extensions.md`,
*Whether a program reads `instructions`*): that the
agent does as standing instructions it cannot miss say, and says them when
asked what its instructions are.

## A home of its own

Behind a wall every turn of an agent is in a home of the agent's own
(`<data>/slots/<agent>/home`), and one that signs in as whoever runs the
daemon is shown there, of what the program keeps in that person's home,
only two files, where they are:

- its sign-in, `.claude/.credentials.json`, which it may change, to renew it
  (`wall.signin`);
- the settings, `.claude/settings.json`, which it may only read
  (`wall.reads`). They can name commands for the program to run, and the
  person's own starts of it go by the same file with no wall. Where the
  person has none, an agent on `read` or `edit` finds an empty one, which it
  cannot change (`wall.empty`): a second bolt beside the arguments above.

Everything else the program keeps under `.claude` (its history, its
conversations) is that home's own: it sees nothing else of that person's,
and what it remembered of a conversation held in their home before is not
carried on, so each agent begins its conversations afresh once.

A turn does not write the settings as a rule: that is known by the file's
date alone, older than many turns that ended well (2026-12-28). What a turn
does where it tries to and is refused is not known here.

Where the daemon is started with `CLAUDE_CONFIG_DIR`, or the agent is handed
a `folder`, that folder is shown the same way. At its path is the agent's own
`.claude`, with `.credentials.json` of the real folder in it, to change, and
`settings.json`, to read. Nothing else the agent writes there reaches the real
folder, and nothing else in that one is shown to it: no memory file, and no
`.claude.json` if the program keeps one there (not looked at here).

## In a channel kept to its members

A channel may be kept to its members, and an agent in one has a home of its
own for it behind its wall, so that what its program keeps of what it was
asked there is found by no turn asked anywhere else
([docs/architecture.md](../../docs/architecture.md), *Identity*). An agent
that signs in as whoever runs the daemon is shown, in that home, the same
two files as in its ordinary one: `.claude/.credentials.json`, to change, and
`.claude/settings.json`, where how it signs in may also be said, to read.
Everything else the program keeps under `.claude`, and
`.claude.json`, is then that home's own.

**None of this has been run against the program.** It is written from the
names of what it keeps on Linux. To be checked by whoever first has such an
agent in a kept channel: that it starts there and is signed in; and how it
renews its sign-in. The sign-in's file is written where it is and cannot
have another file put in its place from behind the wall, so a program that
renews its sign-in by putting a new file in its place will fail to from a
kept channel's home: its turns there then fail as those of a program that
is not signed in, until it has renewed it in a turn asked anywhere else.
An agent handed a key or a token the factory holds keeps no sign-in in a
file, and is not so.

**A limit is not declared.** What the program prints when a subscription
has reached its limit, and how it says when the limit lifts, is not known
here for certain, so `signin.limit` is left out: a turn that meets a limit
fails as any failed turn does, and the sign-in is not set aside. Add it
once the wording is known ([docs/extensions.md](../../docs/extensions.md),
*`signin`*).

- **The web is asked about unless the agent's slot says otherwise.** An
  agent whose slot says `web` (`mw agent add <name> --web`, or the cell
  `web` of its row in a fleet; it takes `shell`) is started with the
  program's two tools for it allowed as well, `WebSearch` and `WebFetch`,
  each by its name alone, which is every use of it. Without that the
  program asks leave for each search and each page, and in a turn is
  refused. Held to `full` it asks about nothing, the web included,
  whatever the slot says.

## Files and folders the slot adds

For each place in `reads`, the package adds two rules to `--allowedTools`,
for example `Read(//srv/shared)` and `Read(//srv/shared/**)`. Two leading
slashes mean an absolute path. The package adds no working directory.

Places in `changes` get the same rules, plus both `Edit` rules under
`acceptEdits`. In `plan` both lists get only `Read`. With no wall or
in `bypassPermissions`, neither list adds rules.

Spaces stay as written. A comma, bracket, parenthesis, brace, wildcard
(`*` or `?`), backslash or control character could change a rule's meaning.
The turn logs which path it skipped and why, and starts with the rest.

On 26 December 2026, Claude Code 2.1.349 ran twice with `--print` and
`acceptEdits`. Without rules it refused Read, `ls` and `cat` in another
folder. With the folder rules all three worked, including Read on a path
with a space. Write was refused and made no file.

That version offered neither Grep nor Glob in the trial. The trial also
left single-file rules, `Edit` for `changes` and `read` (`plan`) untested.

## What has not been tried

The rule for the factory's own command is written from the program's
documentation and **has not been run against the program**. To be checked
by whoever first uses it:

- Held to `edit`: that an agent asked to run `mw board <project>` runs it
  and reads the answer. The documentation says a rule given with
  `--allowedTools` takes effect in `acceptEdits`.
- Held to `read`: the documentation does not say whether a rule lets a
  command that is not read-only run in `plan`. If the agent is still
  refused there, the rule did not take, and what would is another way of
  holding it to reading: `--permission-mode dontAsk` with the reading
  tools and the factory's command allowed and the editing tools denied
  (`--allowedTools "Read,Glob,Grep,Bash(mw *),…" --disallowedTools Edit
  Write NotebookEdit`). That is a change to what `read` means for this
  program, and is not made here.
- With `web` on: that an agent asked to look something up does, held to
  `edit` and held to `read`. The documentation gives a tool's name alone
  as the rule for every use of it and shows it for `WebFetch`; for
  `WebSearch` it names the tool and shows no rule of its own. A page the
  program fetches is read by the agent as anything it reads is.
- What the rule does not cover, on purpose: a command joined to another
  (`mw board shop && ls`: every part must be allowed), one under `env` or
  after a variable of its own (`X=1 mw …`), and one whose output is sent
  to a file outside what the agent may change. An agent that writes the
  command plainly is not asked; one that wraps it is refused as before.
- The separate Bash rule for the factory's command has not been tried
  with a space, comma or bracket in the data folder's path. The command
  also has a rule under its name alone.

- The helpers it starts (card 1324), written from the Agent SDK's pages
  on subagents and its TypeScript reference (2026-12-11), not from lines
  it printed: that its `--print --output-format stream-json --verbose`
  prints a subagent's messages with `parent_tool_use_id`, with the usage
  of each, as the SDK's stream does; the reference speaks of subagent text being forwarded where an
  option says so, which may mean a turn shows fewer of a helper's lines
  than it had. A helper whose lines are not printed is still counted from
  the call that started it, with no tokens. `examples/a-helpers.jsonl` is
  written from the documentation, not printed by the program.

A factory that had this package before goes on with its own copy of it:
`mw package update claude` takes the one that came with the program.

Checked against version 2.1.321. `examples/` holds what it printed then.
