# 0024: What is asked through the conductor is the asker's; what runs unasked is the conductor's

## Status

accepted

## Date

2026-12-08

## Context

On 2026-12-08 the owner asked whether new commands could be added to the conductor's registry while the factory
runs. The answer was that workflows can be added already (a project's own blueprints, run as rows of its `triggers`
table say), while the conductor's chat commands are the command line's own and fixed. The owner chose to keep it so
("we have the proper catalogue of actions"). They then set down who an act through the conductor is credited to: "we
should yes say who did what action through the conductor (agent or human) however, we should also still have
commands that are ran by the conductor (things on a timer, scheduled, for example)", and added: "we should also still
make sure there's a way of expressing that the agent or human action done was done through the conductor".

Some of this was already so:
- A command said to the bot in a channel runs as whoever said it, within the bot's ceiling (`talk::commanded`,
  `REACHES`).
- A command said to the bot leaves no mark of the bot on what it did: the card's history reads as if its asker had
  moved it themselves (`talk::bidden::answer` asks the route as `who`, and nothing on the event says the bot carried it).
- A rule of the board moves or gives a card as the conductor, said in the card's history as the bot's by the rule
  (`docs/working/board.md`, `fleet.md`).
- An agent never acts on behalf of a person: an approved escalation runs as the agent, with a grant naming whoever
  approved it, and an agent's take of a person's blueprint is asked of that person (card 1075).

One thing was not so. A project's pipeline started on a timer, at a time of day, or by any other row of `triggers`
runs as whoever applied `std/pipeline` (`docs/working/projects.md`, *Pipelines and triggers*). So an act that nobody
asked for at that moment is credited to a person.

## Decision

The conductor is a door for what somebody asks, and an actor for what nobody asks.

- **What a person or an agent asks through the conductor is theirs.** This covers a chat command, a button pressed,
  and a pipeline or blueprint asked by hand. It is done as them, within what they hold and the conductor's ceiling,
  and its history names them, and says that it was asked through the conductor (and where: the channel, the
  button). The conductor is never named as having done it, but the door is never hidden either: "Adam moved it from
  ready to doing · through the conductor in #mythwright".
- **What runs with nobody asking at that moment is the conductor's.** This covers what runs on a schedule, on a
  timer, at a time of day, on a rule of a board or a table, or on hearing an event: the hand-off gate's send-back,
  housekeeping and the nightly are among them. It is done by the conductor of its project, or the factory's for the
  factory's. Its history names the conductor, which rule or schedule moved it, and who set that rule or schedule up.
- An agent never acts as a person, and a person is never credited with an agent's act (unchanged).

## Reasons

- Who did what has to be readable after the fact. A card moved at 03:00 by a schedule did not happen at a person's
  hand, and saying it did misleads whoever reads the history.
- A command asked through the conductor is still somebody's choice. Crediting the conductor would hide who chose it,
  and would let anyone act beyond what they hold by asking the bot.
- Things on a timer have to keep running when whoever set them up is away, or has lost a permission since. They need
  an actor of their own, and the conductor tree (card 859) already gives each project one.

## Alternatives considered

- **Everything through the conductor is the conductor's.** Simpler to read, but it hides who asked, and the
  conductor's ceiling would become everybody's.
- **Everything is whoever set it up.** This is how a scheduled pipeline runs today. It credits a person with acts
  they did not take at that time, and a schedule stops being right when that person's standing changes.

## Consequences

- A scheduled or triggered pipeline run is to be credited to the project's conductor, naming its trigger row and who
  set that row up, and is to act within what the conductor was given when the row was set. Changing that is a card
  of its own: a run's actor, the history's words, and what the conductor may hold for a project's pipelines (card
  859's ceilings).
- A rule or gate that writes on a card, such as the hand-off gate's comment naming the board's admins and the worker
  (card 1142), writes as the conductor.
- The nightly check run by the factory itself (card 1141) runs as the factory's conductor.
- What the conductor carries for somebody says so wherever the act is read: the event it writes names the door
  beside the asker (as a blueprint's step is named by `through` today), and the history and the client say it as
  "· through the conductor in <where>". Today nothing does; that is a card of its own.
- A chat command keeps running as whoever said it. A command the owner adds later as a row of a project follows the
  same rule: asked, so the asker's.

## Where it lives

- `talk::commanded` (`REACHES`, the bot's ceiling for what is asked) and `talk::bidden` (what it carries, as whom).
- `kernel::worded::through` (how a line names what carried it).
- `served::rules` and the board's rules (`docs/working/board.md`, `fleet.md`).
- `conducting` and `std/conductor` (what the conductor holds).
- `docs/working/projects.md`, *Pipelines and triggers* (who a triggered run is today, to change).
- Cards 1075, 1141, 1142 and 859.
