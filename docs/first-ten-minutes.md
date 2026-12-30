# The first ten minutes, as commands

Where this page says *the client*, it means Mythwright client
[put beside the factory](install.md#a-client) (`mw help client`).
Everything here is done with `mw`.

This is the shortest way to get an agent working on something, as
commands, with the daemon running. The client does the same with
buttons, and its **Setup Guide** walks you through.

```sh
mw whoami                                    # the first start made you the factory's owner and signed this terminal in, so nobody registers
mw package add claude                      # an agent that can do work: Claude Code, installed and signed in (or codex, kimi, cursor-agent, grok)
mw project create shop                       # with a board, a fleet (the project's channel, an architect to talk to in it, and a worker) and a library of its docs
mw board add shop "Write a README for the shop" --body "What it sells, and how to run it."
mw board move shop-1 ready                   # the fleet takes the card, which needs its details, when its turn comes, and gives it to the worker
mw board shop                                # in doing while the worker has it, then in review, for you
mw read shop                                 # what the worker said it did, in the project's channel
mw post shop "@conductor board"              # the board, asked for in the channel
```

The command line's tests (`cli`: `usage.rs`, `fleets.rs`; `api`:
`commanded.rs`) run each of those but `mw package add claude`, which needs
that program installed and signed in. The experiment below is also run
exactly as written.

## What a project starts with

A board, a fleet and a library of its documents, each a blueprint started
by whoever added the project.

- `mw project create shop --without docs` leaves one out. Leaving out
  `board` also leaves out the fleet, which works a board.
- `--bare` adds the project alone.
- Environments (`dev` and `prod`), feature flags and pipelines are off
  unless asked for (`--with environments`).
- A/B testing is turned on with `--with ab`, or in the client in the board's
  Settings (the gear at the end of its head).
- How long each card took needs nothing turned on: `mw board activity
  <project> --times` says it. In the client it is in each card's Stages tab
  and on the board's Analytics.
- Work bigger than a card is a card others are part of. Each card has a
  kind of the board's own (Feature, Task, Bug and Issue to begin with)
  (`mw help kinds`).
- The factory makes a folder for each project, unless its owner names one
  (`--path`, or **Folder** in the client's dialog).

**Workspaces.** Every project is in exactly one workspace, which lists the
projects that belong together and has channels of its own. It does not
decide who may read anything (`mw help workspace`). The first one is
called *Unnamed workspace* until its owner gives their name.

**The bot.** Everything the fleet's blueprints post comes from
[the bot](blueprints-by-example.md#the-bot-in-a-channel) `conductor`
(`mw help channel`).

## The fleet

The fleet belongs to the project, and is two of its tables: `agents`, who
is in it, and `stages`, what they do with a card. At first they make close
to the smallest fleet there can be: an architect to talk a change over
with in the project's channel, one worker, and you to review.

Change a row and the fleet follows, whether or not work is under way. In
the client, the tables are under **Tables** in the board's Settings, or
**Team** under the project in the side panel. From the terminal:

```sh
mw record list shop agents                   # a row for each kind of agent, and how many
mw record set shop-agents-2 count=3          # three who work: three cards at once
mw record set shop-agents-3 count=1          # one who reviews: work is looked over, sent back or merged
```

Any table in the client can be sorted, filtered, grouped and frozen from a
column's header, and can take columns of your own. Its Settings export it
to a CSV file and import it back.

## Example fleet configurations

A fleet is nothing more than the rows of its two tables, so each of these
runs the same blueprints with different rows. Once `mw settings export
shop` has written them, the same rows are lines of
`mythwright/teams/shop.toml` and `mythwright/boards/shop.toml` in the
project's folder (`mw help settings`).

| What you want | In `agents` | In `stages` |
|---|---|---|
| One agent works and you review | an architect to plan with, and one worker (what a project starts with) | cards are worked, then wait for you |
| Three cards worked at once | the worker's row with `count=3` | as it was |
| Work looked over before you see it | the reviewer's row with `count=1` | a card is passed or sent back with what is wrong; what passes is merged |
| A council on three models | three rows of the reviewer's role, each on its own model | a card passes when two approve |
| Tested after review | a row for a role that tests | another column and its row, and review told to send cards on there |

When you pass a card yourself by moving it to done, its branch is merged
where the stage's row says `merge`, as the review stage's does. A row that
says `by_hand: leave` leaves it on its branch for you.

Anything more done with a card is a row in a third table, `segments`. For
example, the project's tests can run once the work is kept and before the
card is handed on (`mw record add shop segments title=Tests stage=work
order=25 does=std/run command='cargo test'`). A card that fails them goes
back to its worker with what they printed. A project that names its test
command as the fleet's `tests` is given that row as a gate (`std/tests`):
no card goes on to review until its tests pass.

If the daemon is stopped while agents have cards, the work goes on once it
starts again. All of it is done by [blueprints that ship](fleet.md), and
[one of your own](blueprints.md) can stand in for any of them
(`mw help blueprint`).

Without a real agent you can still walk through everything but the work
itself. The built-in assistant needs no model and no network, and given a
card it says what could do that work. A fleet set up before an agent
package was installed keeps the assistant until its rows say otherwise
(`mw record set shop-agents-2 adapter=claude`).

## Two ways, side by side

Next, try something two ways. The program comes with an example,
`research`: two blueprints that put questions to one of the project's
agents. How the agent is asked is a setting (`words`) with two ways,
`brief` and `careful`. Each question goes one way, and the results are
counted side by side:

```sh
mw example add research                      # its blueprints, loaded into the factory
mw compare start prompts --project shop --of research-answer --per question \
    --count question=research.answered:question:came \
    --way brief \
    --way careful --with careful.words=careful
mw apply research --project shop --param project=shop --param channel=shop \
    --param 'questions=["What should a small shop measure first?","When is a queue too long?","Which shelf sells most?","How many tills does a shop need?"]'
mw compare show prompts                      # a column for each way: what came of its questions, what its agent chose
mw compare end prompts --goes careful        # yours to say: from now on, the careful way
```

A comparison only counts: which way did better depends on what you wanted
to find out. To have agents judge the work itself against what you tell
them to look for, give the card
[an A/B test with judges](ab-testing.md).

On the built-in assistant the comparison runs, but counts
[every question as unanswered](first-run.md#9-an-experiment-two-ways-of-asking).
The board's own cards are [compared the same
way](first-run.md#two-ways-of-working-a-card), two rows of agents each given
every other card. The second row is added first (`mw record add shop agents
title=careful role=careful count=1`), and then they are compared (`mw compare
start workers --project shop --of std/lane-round --per item --way usual --way
careful --with careful.role=careful`; `mw help compare`).

It has been done on real work, in [a real A/B run, Claude Opus 5.5 against
GPT-5.6 Sol](ab-run-opus-sol.md). Five cards from Mythwright's own
board were each worked by both and judged blind. Every figure is read back
from the factory that ran it.

To watch at any point, `mw read shop`, `mw board shop`, `mw processes`
and `mw runs` show the channel, the board, and every process and run. The
client shows the same, processes and runs under **Activity**, and has
[a longer walk of its own](first-run.md). `mw help` lists every command, for
what to try next.
