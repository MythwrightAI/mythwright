<!-- public -->

# The fleet: who is in it and what is done with each card

A project's fleet is its agents and what each of them does with the cards
on its board. In short:

- **Two tables say it.** `agents` is who is in the fleet (the client's
  **Team**), and `stages` is what is done with a card in each column.
  Change a row and the fleet follows, even while work is under way.
- **A third table adds more.** A row of `segments` does something more
  with a card where it is: tests before review, a second look, a command
  after the merge ([segments](#something-more-done-with-a-card-where-it-is-segments)).
- **They are settings.** The rows are also files of the project's folder,
  `mythwright/teams/<project>.toml` and `mythwright/boards/<project>.toml`
  ([settings.md](settings.md)).
- **Blueprints decide.** What happens to a card is decided by blueprints
  those rows name: those that ship, or your own ([blueprints.md](blueprints.md)).
- **Changing it is held.** The tables take `agents:write`, and some cells
  take `shell` too ([Who may change it](#who-may-change-it)).
- **A restart loses nothing.** Work in hand goes on when the daemon starts
  again ([When the daemon is stopped](#when-the-daemon-is-stopped-in-the-middle)).

## The fleet that ships

Nothing in the factory itself is about architects, workers or reviewers.
Which role gets what, when, and what it is told, is blueprints and table
rows. The fleet that ships (`std/fleet`) brings a project's agents up
from its `agents` rows, and keeps a stage for each row of `stages`.

A project added with `mw project create` (or the client's +) is given its
fleet, unless it was added with `--bare` or `--without fleet`. A project
that has none is given it with:

```sh
mw fleet init shop
```

This starts the fleet for the project, reporting in its channel, and
writes nothing into the project's folder. Asked in a channel, the
built-in assistant sets it up the same way where its slot holds what
that takes. Where it does not, it says what it lacks.

The fleet makes its tables and fills them the first time. You change
them wherever tables are changed: in the client, from the board's page,
from the terminal, or in the settings files.

```sh
mw record list shop agents
mw record set shop-agents-3 count=3                  # three who review
mw record add shop agents title=second role=reviewer model=...
mw record set shop-stages-2 seats=1                  # one of them to a card
```

### `agents`: who is in the fleet

A row of **`agents`** is so many agents of one role:

| Field | Says |
|---|---|
| `title` | what they are called, as `shop-worker-1`: the project before, a number after. Unique in the factory, so no two rows share one |
| `role` | the word their work is given by, which a stage names; the title, if not said |
| `count` | how many there are; one if not said. 0 means none, the row waiting for when there should be some |
| `rank` | how they rank among their role, higher first; 0 if not said. Read only by a stage whose `picks` is `rank` |
| `adapter`, `model` | what runs them, and on which model; the device's default if not said |
| `permission` | how much one may do unasked: `read`, `edit`, `full`, or its program's own mode (`mw package modes <package>`) |
| `commands` | the commands its program may run unasked under `edit` (`mw help commands`) |
| `holds` | what each one's credential may ask of the factory, as scopes (`board`, `channels:read`); what an agent usually holds, if not said (`mw help agent`) |
| `outlives` | `on` or `off` (default): whether its program keeps working while the daemon is down |
| `web` | `on` or `off` (default): whether its program may search and fetch the web unasked (`mw help web`) |
| `wall` | `on` (default) or `off`: whether its program works behind a wall (`mw help wall`) |
| `reads`, `changes` | what else its program may read, or change, behind its wall: folders or files, from the top or from home (`~/.cargo`) |
| `secrets` | the keys its program is handed, as `VARIABLE=name` (`GH_TOKEN=github-bot`), from secrets the factory keeps (`mw secret set`) |
| `git` | what its program may do with the project's repository: `off`, `read` (default), `commit` or `write` |
| `listens` | whether they listen in the project's channel |
| `plans` | whether they are told how to write a plan so that its tickets become cards |
| `told` | what each is told on every turn |
| `prompt` | words that stand in for what each is usually asked |
| `steps` | `on` or `off`: whether each is asked to list its steps before it starts (`mw help steps`) |
| `order` | the order each takes what waits for it: `oldest`, `people_first` or `cards_first` |
| `on_stop` | what stopping one does to what waits for it: `fail`, `keep` or `hand_on` |
| `activates` | the blueprints each activates beyond the usual, by name; `usual` for those that ship for every agent, `none` for nothing |

Changing a program setting applies it to every agent of the row from
its next turn. A turn already running keeps its settings. Editing the
row also resets program settings changed by hand on individual agents.
The exception is a model the row does not name: each agent keeps the
one it has.

If the fleet cannot apply the change, `mw record set` says so.
Check the project channel for the reason and correct the row.
For example, only a package that accepts a command list can use `commands`.

What some of those cells mean in full:

- **`permission`.** `full` means running commands as whoever runs the
  daemon. Its package puts the word to the program as one of the
  program's own modes. For one package, `read` changes nothing, `edit`
  asks before running a command, and `full` asks nothing.
- **`outlives`.** With `off`, the program ends with the daemon, and the
  next daemon starts it again for the same turn. With `on`, it does not
  end: the next daemon takes it up where it is, still working or
  finished, without asking it again ([`outlives`](#an-agents-outlives)).
- **`web`.** With `off`, a program that asks permission for the web is
  refused, since nobody is there to give it. Which of a program's tools
  this covers is its package's to say.
- **`wall`.** Behind a wall a program is shown its work and a home of its
  own, and nothing else of the device. With `off` it sees the device as
  whoever runs the daemon sees it. A toolchain it builds with goes in
  `reads`.
- **`secrets`.** This is how an agent gets a key for another service, and
  that key says what it may do there.
- **`git`.** `off`: the repository is not there. `read`: it reads it, and
  what it changes is committed for it. `commit`: it commits its own work,
  in a card's worktree, on the card's branch and not the project's; it can
  move other cards' branches too, which are in the same folder.
  `write`: everything. Its settings and hooks are never the agent's to change.

A role with a count, and one agent with a program and a model of its own,
are both rows. A role may be several rows: three reviewers on three
models are three rows of one role. A cell left empty takes the default
above. A row titled the same as an earlier row brings up nobody, and the
channel is told: an agent is known by its row's title.

### Who may change it

Changing a row changes what agents there are, what they are told and how
much each may do. So the fleet's tables are guarded more closely than
other tables:

- **Both tables take `agents:write`.** A row is changed by whoever may
  change agents, not by whoever may write a record. An agent does not
  hold `agents:write` unless its row's `holds` gives it.
- **Nobody gives more than they hold.** The fleet brings agents up as
  whoever applied it. A row is added, or changed in any cell, only by
  somebody who holds every scope the row then gives. `holds` is never
  more than whoever applied the fleet holds.
- **Nobody steers an agent that holds more.** `told` and `count` are
  cells of the same row, so somebody who holds less than an agent cannot
  steer it or multiply it. A row that says nothing of `holds` gives what
  an agent usually holds, and is held to that.
- **A stage steers agents too.** It gives them work as whoever applied
  the fleet. So a stage is added or changed only by somebody who could
  have written each row of `agents` as it stands: every scope those rows
  give, and what their cells take.
- **Work goes only where you could have sent it.** An agent that holds
  more than you is not given work on your say, as with a blueprint you
  start (`agent.task`). Change its row first, as somebody who holds what
  it gives.
- **Stopping gives nobody anything.** A row is removed, as an agent is
  stopped, by whoever may change agents.
- **Some cells take more.** `secrets` takes `secrets:use`. `activates`
  naming any blueprint takes `blueprints:run`. `commands` naming any takes
  `shell`.

These cells take `shell` on top, from whoever sets them, because each
shows a program more of the device or lets it work unwatched:

| Cell | Takes `shell` for | Why |
|---|---|---|
| `reads`, `changes` | any value | showing a program more of the device is what running a command there gives |
| `wall` | `off` | removing a wall is the same; saying there is a wall is not |
| `outlives` | `on` | the program works unwatched while the daemon is down, and nobody can stop it through the daemon |
| `web` | `on` | a wall does not hold the network, a page may say anything to an agent, and a search carries what the agent puts in it |
| `permission` | any word but `read` or `edit` | as `outlives`; whoever applied the fleet must hold `shell` too |

Setting any of these back (`wall` on, `outlives` or `web` off) takes only
what changing the row takes.

### How `agents` groups its columns

`agents` puts its columns in seven groups, because a row says three
kinds of limit that look alike side by side:

| Group | Columns | What it is |
|---|---|---|
| *Who they are* | `role`, `count`, `rank` | which role, how many, and how they rank |
| *What they are told* | `prompt`, `told`, `listens`, `plans` | their instructions, and what they hear |
| *What they may ask* | `holds` | what each one's credential lets it ask of the factory, which the factory enforces |
| *How their program works* | `permission`, `commands`, `adapter`, `model`, `outlives`, `web`, `steps` | what the agent's own program does unasked, which the program keeps to |
| *How their work waits* | `order`, `on_stop` | the order they take what waits for them, and what stopping one does to it |
| *What their program can reach* | `wall`, `reads`, `changes`, `git`, `secrets` | what of the device the wall around the program lets through |
| *What they activate* | `activates` | the blueprints each one activates |

`permission` and `holds` are not two words for one thing. An agent held
to `read` by its program may still hold `board` at the factory. One whose
program may run anything still asks the factory only what its credential
holds.

In the client, `holds` is shown and filled by area, one line per area,
as anybody's scopes are. The cell says `the usual` where the row says
nothing.

### What the fleet keeps to its rows

- **Each turn starts as its row says.** A turn says which `permission` it
  began with (`permission` of `agent.turn.started`, and of what
  `agent.task` gives).
- **A slot set over is set back.** Something applied beside the fleet may
  change an agent's `permission`, `wall`, `reads`, `changes`, `git`,
  `outlives` or `web`. As the daemon starts, the fleet sets it back to its
  row, and says so (`agent.slot.set_again`).
- **A refusal is reported.** A turn whose program was refused something
  says so on its card as it ends, and where the fleet reports. It says
  which tools, how often, under which permission, and what to change in
  the row. The card goes on as its agent said.

### Where the fleet's tables are shown

The fleet's tables are how the board is worked, so they sit beside it.
The client reaches them from the board's Settings, lists only `agents`
under the project (as Team), and shows a column's stage at the column's
head. This affects only how they are shown.

### `stages`: what is done with a card

A row of **`stages`** is a column of the board, and what the agents of a
role do with the cards there. Each kind is a blueprint that ships
(`std/working`, `std/reviewing`, `std/planning`), handed the row. Its
cells fall into five groups, each a table below.

#### What the stage is

| Field | Says |
|---|---|
| `title` | what the stage is called |
| `column` | the column whose cards are its; the one its title names, if not said |
| `does` | `plan`, `work`, `review` (the default), or the name of a blueprint |
| `role` | the role whose agents do it; the one its title names, if not said |
| `pass` | the column a card goes to when it is planned, worked or passed |
| `fail` | for a review, the column a card goes to when it is sent back: `doing` by default |
| `another_program` | for a review, `true`: no seat to an agent on the program that worked the card, nor to its worker (*External agents in a seat*, below) |
| `seat_waits` | for a review, how long a seat given to an external agent is waited for, as `4h`; a day unless said |
| `merge` | whether a card's branch is merged into the project's when it passes here |
| `by_hand` | what happens to a card's branch when a person passes the card on from here: `merge` or `leave` |

- **`does`.** `plan`: an agent of the role says how the card would be
  done, or asks what it needs to know. `work`: an agent does what the
  card asks. `review`: the role's agents look the work over, and pass it
  or send it back.
- **Any other word in `does`** names a blueprint, the factory's own (`mw
  blueprint load`) or a package's. The stage starts it for each card that
  comes, as `<word>-<card>`.
- **What such a blueprint is handed:** `project`, `item`, `channel`,
  `role`, `picks`, `from` (the column), `to` (`pass`), `pool`, and `note`
  (what was said as the card came). One that moves the card on itself is
  done with it. One that says what it came to and moves nothing has its
  stage hand the card on (`stage.came`, [below](#where-cards-are-planned)).
- **`pass` not said.** A planning stage leaves a planned card where it
  is, for a person to accept by moving it on. A review leaves a passed
  card where it is, saying who approved it.
- **`fail`.** Sent back to `doing`, a card is taken up again at once by
  whoever worked it. Sent to the column it is worked from, it waits its
  turn again. Sent anywhere else, it waits there for a person.
- **`by_hand`.** `merge` is the default where the row says `merge`: the
  branch is merged as an agent-approved one is, if whoever moved the card
  holds `projects:write`. `leave` is the default otherwise: the branch is
  left as it is ([Passed by a person](#passed-by-a-person)).

#### How it reviews

| Field | Says |
|---|---|
| `seats` | how many of the role look at each card; all of them, with 0 or nothing |
| `needed` | how many of those must approve; more than half, with 0 or nothing |
| `seating` | `together` (default), seated as one review; or `each`, each seat asked by itself ([A card's own review policy](#a-cards-own-review-policy)) |
| `decides` | when the verdict is given: `enough`, as soon as it is sure; or `all`, once every seat has marked it |
| `review` | the blueprint that reviews one card here: the fleet's `review` (`std/review`) by default |
| `proposal` | for a planning stage, the blueprint that plans one card: the fleet's `proposal` (`std/proposal`) by default |
| `rounds` | how many times a card may be sent back from here before it is left for a person: 2 by default |
| `in_flight` | what a change of the row does to a review in session: `finish` (default) or `restart` |
| `reports` | what the stage says where the fleet reports: `trouble` (default), only what goes wrong; or also `verdicts` |

- **`seating: each`.** Each seat is asked by itself, in the queue of the
  agent who takes it, when that agent is ready. It marks the card as it
  is done.
- **`decides`.** With `enough`, the rest are called off once enough have
  approved or enough no longer can. Unsaid, it is `all` where seats are
  taken `each`, and `enough` where they are taken `together`.
- **`review` and `proposal`.** A blueprint of the factory's own takes the
  settings `std/review` takes, and says `review.passed`, `review.failed`
  or `review.undecided`. One named as `proposal` is held to the same rule.
- **`rounds`.** The stage counts a card sent back wherever it sends it,
  so workers and reviewers never go round forever. A card left so is said
  where the stage reports, in its history, and as the event `card.left`.
  That carries `card`, `project`, `rounds`, and `words`: what it was last
  sent back with.
- **Raising `rounds`.** A card left under the old limit is looked at
  again. One card alone is given more with a move that says `give`
  ([Sent back](#sent-back)).
- **`reports: verdicts`** also says what each review of a card came to,
  with who looked and what each said.

#### How it takes cards

| Field | Says |
|---|---|
| `picks` | which of the role's free agents gets a card, or a seat at its review: `first` (default), `turn`, `least` or `rank` |
| `next` | which waiting card is taken next: `first` (default), `last` or `priority` ([Priority](#priority)) |
| `at_once` | how many cards are taken at once: as many as the role has agents (default, or 0), and never more |
| `next_after` | when the next card is taken where cards are worked: `handed` (default) or `merged` |
| `most` | the most things done with a card in one pass through its list: 6 where cards are worked, 5 otherwise; 0 for no bound |
| `moved_away` | where cards are worked, what moving a card out of `doing` does to its round: `stop` (default) or `finish` |
| `driven` | where cards are worked, who moves the column's cards on: `bot` (default), `person`, or an agent by name |
| `paused` | where cards are worked, `true`: the bot takes no card from the column; what is in hand goes on |
| `gives` | where cards are worked, who a card the bot takes is given to: `role` (default), `labels`, `members`, `least` or `person` |
| `gives_to` | lines of what a card fits and whom, read where `gives` says `role` or `labels` |

- **`picks`** chooses among agents with equally little in hand. `first`
  is the one brought up first, `turn` each in turn, `least` the one given
  least so far, and `rank` the one its row ranks highest.
- **`at_once: 1`** with two agents is one card at a time.
- **`next_after: merged`** takes the next card only once no card worked
  from here waits unmerged, in `doing` or in the column it was handed on
  to (`pass`, or `review` where that says none). It is one card at a time,
  whatever `at_once` says.
- **Why `merged`.** A card's branch is cut from the project's as the card
  is taken. So with `handed`, a card taken while the one before is in
  review has none of that one's work.
- **A card held back by `merged`** says so (*no work is being started here
  for now: shop-1, worked from here, is not merged yet*). It is taken once
  that card is done, sent back, put aside or taken off the board. A card
  left for a person in review or in `doing` holds the next back until
  somebody moves it.
- **`most`.** A card whose list holds more is left for a person, and the
  message gives the command that raises it on this row ([How many things
  at most](#how-many-things-at-most)).
- **`moved_away: stop`.** The round is stopped and the agent's turn called
  off, which is no failure. What it changed is left uncommitted, and the
  card records it was taken out of its agent's hands (`again: [away,
  <column>]`).
- **A card put back** after `stop` is taken up where it was left, and its
  agent is told so and what was said. With `finish`, the round runs to its
  end and hands nothing on, and a card put back is worked again as new. A
  move a blueprint made, such as a round handing its card on, stops nothing.
- **`driven: person`.** Whoever moves a card into `doing` by hand drives
  it. The bot then gives it to an agent, told what was said as it was
  moved. An agent named in `driven` (`shop-lead-1`) moves cards the same
  way. A card moved by hand is taken only while the rule is not `paused`.
- **`paused`.** Each waiting card says why.
- **`gives`.** `role`: whom the first fitting line of `gives_to` names,
  else the first free agent of the row's role, in the order `picks` says.
  `labels`: the same. `members`: an agent on the card's Members of no
  other role there, else as `role`.
- **More of `gives`.** `least`: the agent of the role given least so far.
  `person`: nobody; a card is taken only once a person has given it to an
  agent ([Who it is given to](#who-it-is-given-to)).
- **`gives_to`** lines fit a card by its labels or its kind:
  `ui=shop-worker-2` (a label and an agent), `kind:bug=role:fixer` (a kind
  and a role), `label:docs=agent:shop-writer-1`.
- **A kind in a line** is named by the word it ships as (`bug`) or what
  the board calls it now (`Defect`, `Design`), in any letters.

#### Which cards it is for

| Field | Says |
|---|---|
| `only` | lines of the cards the stage is for, in the words of `gives_to`'s left side: `kind:bug`, `label:docs`, or a label alone; any other card passes through |
| `skip` | lines of the cards the stage passes through, in the same words |

Both are empty by default, so every card is the stage's. A card can say
it too, over the rows, in two fields of its own:

| Card field | Says |
|---|---|
| `skips` | the stages it passes through, each by its title or column |
| `through` | the stages it goes through whatever their rows say |

- **Passing through.** The stage does nothing with the card: no plan, no
  work, no review. It moves the card on, and the move's note says why
  (*it passed through Design: the stage skips cards of kind bug*).
- **Where it goes.** To the stage's `pass`, or `review` for a stage that
  works cards. Where the row says no `pass`, it goes to the board's next
  column.
- **A stage that merges** merges a card it passes through first, as it
  merges an approved one. Passing it skips the looking, never the merge.
- **What wins.** The card's `through` stands over its `skips`, and both
  over the row. A card is never passed back to the column it just passed
  through: the stage keeps it instead, and the channel says why.
- **Changed while cards wait.** A changed row is looked at again: a card
  waiting in the column that it is no longer for passes through. A card
  the stage has begun with goes on as it began.
- **Said.** The rule's sentence ends with it (*Cards of kind bug pass
  through to Ready.*), in `mw board rules` and the column's menu. A card's
  Stages tab draws the column as passed through. Each one is the event
  `stage.passed`.

```sh
mw record set shop-stages-1 skip=kind:bug            # bugs skip design
mw record set shop-stages-3 skip=label:docs          # docs-only cards skip the tests
mw record set shop-stages-4 only=label:payments      # a stage only some cards go through
mw board set shop-12 skips=design                    # this card alone
```

A table automation sets a card's `skips` as it sets any field: *when kind
is Bug, set skips to design*.

#### After a restart

| Field | Says |
|---|---|
| `after_restart` | what becomes of an agent's work here when the daemon is stopped and started again: `again` (default) or `leave` |
| `restarts` | how many restarts in the middle of one piece of work before it is left for a person: 3 by default |

[When the daemon is stopped in the middle](#when-the-daemon-is-stopped-in-the-middle)
says what each does.

#### Where a worker's questions go

| Field | Says |
|---|---|
| `asks_first` | where a worker's question or report for a person is said first: `card` (default) or `channel` |
| `asks_wait` | how long it waits on the card for somebody to answer: `1h` by default, or `never` |
| `asks_then` | where it goes once nobody answered in time: `channel` (default), with a link to the card; or `nowhere` |
| `asks_lead` | `on` (default) or `off`: whether the card's lead is named with it |

A card may say any of these for itself ([Where a worker's questions and
reports go](#where-a-workers-questions-and-reports-go)).

#### Priority

With `next: priority`, a card's `priority` is a word of the board's
choice: `urgent`, `high`, `normal`, `low` on the board that ships, and
nothing means `normal`. A word ranks by where it stands among the
choice's words as they are ordered now, first highest (`ranked` of
`board.get`). Among equals, the first to arrive goes first.

A board whose words somebody reordered ranks by the new order. A number
written in `priority` before it was a word becomes a word once, when the
board is applied: as far above `normal` as the number was above zero, or
below it for less. The card's history records it (`record.reworded`).

The order is that of the stage's pool. It holds wherever cards take
places in that pool: a card's turn to be worked, and a review that ships
(`std/review`). Each reads the card's `priority` at the moment it asks.

A plan (`std/proposal`) takes no place in a pool. A review or blueprint
of your own that a row names asks with no priority unless it says one
(`priority` of `pool.asked`), so it is first come, first served.

### What a new fleet starts with

When the tables are first made, the fleet is close to the smallest it
can be:

- **`agents`**: an architect that listens and plans, one worker, and a
  row of reviewers with a count of 0, so a worked card waits in review
  for a person.
- **`stages`**: `ready`, worked by a `worker`, going on to `review`; and
  `review`, looked over by the `reviewer`s, going on to `done` merged, or
  back to `doing`.

- **`segments`**: nothing, unless the project names its test command.
  Then it has one row, the gate below
  ([The gate that ships](#the-gate-that-ships-a-projects-tests)).

The starting rows are settings of `std/fleet` (`agents`, `stages`, and
`gate` with `tests`), read once.

### Where the fleet reports

A fleet reports in a channel. What becomes of its cards is said there,
its agents are in it, and those whose row `listens` answer there. Unless
its team says otherwise, that is the project's own channel, called after
the project.

Several projects' fleets may share one channel instead, a workspace's
say. Then each project needs no channel of its own:

```sh
mw channel create self-education --workspace learning
mw project create statistics --channel self-education   # makes no #statistics
mw fleet channel physics self-education                 # moves physics' fleet there
mw fleet channel physics                                # where it reports now
mw fleet channel physics --own                          # back to #physics
```

It is the team's setting: `channel = "self-education"` in
`teams/<project>.toml` (`mw help settings`), left out for the project's
own. The rules for the channel:

- It must exist, be open to everybody (not kept to its members), and not
  be archived. Everybody who works on the project is to read what its
  fleet says.
- Whoever names it must read it.
- Moving the fleet applies it again, as whoever moved it. Its agents
  join the new channel, its stages report there, and the move is said in
  both channels.
- A card's round under way at the move finishes saying what it has to
  say where it began. The old channel is then a channel like any other,
  to be archived or removed.

In a shared channel, each line a fleet or its agent says is marked with
its project, in the client and in what an agent is shown. An agent asked
there answers for its own project, and is told so.

Where several agents listen (an architect of each project), a
line that names nobody is for the agent whose project it names: by id
(`statistics`, `#statistics`) or by name. It is for nobody where it names
none or several. Begin with `@` and the agent's name to be sure.

### What each kind of stage does

#### Planning

The agents of a row that `listens` hear the project's channel. With one
such agent, anything said there that names nobody is for it.

An agent whose row says `plans` is told, when asked for a plan, to write
it as a document under `docs/plans/` that ends with its tickets. It
writes a file and runs nothing. A plan written there, by it or a person,
has its tickets added as cards by `std/plan`
([below](#a-plans-tickets-become-cards)), each saying which cards it
waits on.

The fleet's `planned` says where those cards land: `backlog`, where they
stay until someone moves them to ready, or `ready`.

#### Working

A card that reaches a stage that works belongs to that stage. Nothing is
started for it until an agent of the stage's role takes it, in a round
(`std/lane-round`). That happens once the cards it waits on are done and
a place is free: there are as many places as the role has agents.

Worked, the card goes to the stage's `pass`. If nobody is in the role,
the card stays where it is, the channel is told, and it is taken up when
somebody is.

#### Planned

With `does: plan` (`std/proposal`), a card added to or moved into the
column is put to an agent of the role. That agent keeps it for as long
as it is there, in one conversation. It reads the card and ends its turn
one of three ways:

- It *asks*: its question is put on the card, which waits. What somebody
  then says on the card is passed back to it.
- It *proposes*: what it wrote is kept on the card as its `plan`, shown to
  whoever works the card and whoever reviews the work. The card goes to
  the stage's `pass`, or stays for a person to accept by moving it.
- It *leaves* the card as it is.

Where the project's `segments` adds something after the plan, the
planner says the card has a plan, and the stage hands it on once that is
done.

The agent is told again when what the card asks changes, when something
is said on it, and when the card is sent back with what was wrong.
`rounds` is 8 by default for a planning stage. What it is told about
planning is its row's `told` plus the `told` of `std/proposal`. For
another blueprint altogether, set the stage's `proposal`, or the fleet's
for every stage.

A planning stage in the first column, then a stage that works `ready`
and one that reviews, give a card planned, accepted, worked and
reviewed, each by its own role:

```sh
mw record add shop stages title=plan column=backlog does=plan role=architect
```

#### A stage is a rule of the bot's

People see a stage as what the factory's bot does with a column's cards,
in a sentence: *When a worker is free, conductor moves the next card to
Doing and gives it to a worker; on pass, to Review.*

The column a rule moves cards into says so too (*conductor brings cards
here from Ready (2 at work, 1 worker free)*). The column it takes cards
from says what waits there because of it (*1 held for people*, *3 wait
while it is paused*). The menu at each column's head says them, and so
do `mw board rules <project>` and `GET /api/board/{project}/rules`.

Who moves a rule's cards, whether it is paused and who gets each card
are cells of its row (`driven`, `paused`, `gives`, `gives_to`), each with
its default.

#### The bot gives a card to an agent

As a rule takes a card, it sets the card's assignee to the agent it
gives it to. The card's history says so, as the bot's (*conductor
assigned it to shop-worker-1 · by the rule for Ready*). That agent is
given the card's turn; an agent the factory does not start is told in
its inbox too.

- A card already given to an agent goes to that agent, waiting in its
  queue where it is busy.
- A card given to a person is theirs, and the bot leaves it where it is.
- Given to another agent by hand while its agent is at it, the card's
  turn is stopped as a card moved away is (`moved_away`; with `finish` it
  goes on). The new agent takes it up, told it was given to it.
- Given to a person so, it is left for them.

#### Who it is given to

An agent does one thing at a time, so a card goes to an agent of the
role with nothing in hand before one that is busy. Among several free
agents, the stage's `picks` chooses: the one brought up first, each in
turn, the one given least so far, or the one ranked highest.

`rank` is a number on the `agents` row: the better model, the cheaper
one, whatever you make it mean. A review that seats fewer than there are
chooses who sits the same way.

Who works a card by what it is can be said three ways. A line of the
stage's `gives_to` (`kind:bug=shop-worker-2`); the card's assignee, given
by hand; or a table automation that gives it (*when kind is Bug, set
assignee to agent:shop-worker-2*), which the stage then honours.

A card that names an agent as its assignee is worked by that agent,
whatever the stage says. Name it on the board, or with `mw board give
<card> <agent>` before the card is made ready. If that agent is not up,
the card goes to nobody else, and the channel is told.

A stage takes the name only where the agent is of its own role in its own
project. A card given to the agent that planned it is worked by a worker,
as if it named nobody. Once a card has been begun, every round of it is
the same agent's.

#### A rule of your own: `dispatch`

Where work is asked of a role and nobody is named, the daemon orders
those who could take it as `picks` says, and gives it to the first. A
rule of your own is a blueprint the factory keeps called `dispatch`,
written as JavaScript and loaded with `mw blueprint load`.

It is asked once, never run. Its `about` holds what the work is (`about`:
for a card, its id, title and labels). It also holds each agent who could
take it (`agents`: name, role, rank, model, how much it has in hand and
was ever given).

It answers with an end whose `said` names who takes it (`take`). It must
name one of those it was shown; naming nobody, or
failing, means the first.

```js
// dispatch.js: cards about the till to one agent
var meta = { name: "dispatch", takes: [{ name: "about", kind: "table", default: {} }, { name: "agents", kind: "list", default: [] }], ends: ["done"] };
function next(view) {
  var title = String((view.about.about || {}).title || "").toLowerCase();
  var first = (view.about.agents[0] || {}).name;
  return { end: "done", said: { take: title.indexOf("till") >= 0 ? "shop-worker-2" : first } };
}
```

It is asked from the next piece of work after it is loaded, and shown
the project, so one rule may go by each.

#### Reviewing

A card that reaches a stage that reviews is looked at by the agents of
its role, side by side, each on its own. Each is a different agent, in a
conversation that is its seat's on that card (`std/review`, or the
blueprint the fleet's `review` names). They are a council: of one if the
role has one agent, of three if it has three, fewer if `seats` says so.

It passes when `needed` of them approve, more than half by default. It
is decided as soon as it can be, and the seats still looking are called
off. The seats are one step of the review (`agent.task` with `seats`),
which keeps which turn is whose.

Reviews take turns, as many at once as there are councils to seat, and
a card waiting for its review says so. A role with nobody in it, or too
few for `seats` and `needed`, reviews nothing.

Then the card waits for a person, which is said once each time it comes (`card.waits`, `kind:
review`). That is a line of its history, told to whoever the project's
`tells` names for `review`. Once the row has somebody, they take up what
was waiting.

#### Sent back

`review.failed` means too few approved and someone said what is wrong.
The card goes to the stage's `fail`, with what each reviewer said. The
stage that worked it treats this as a person sending it back, and the
agent that did the work takes it up again.

How many times a card was sent back is counted on it (`rounds`, by
`std/cards`). It counts when the card is put where cards are in hand, or
moved from `review` into any column before it, by anyone. After the
stage's `rounds`, nobody is asked: the card is left for a person, and the
channel is told.

One card can be given more without changing the row:

- A move that gives it more rounds sends it back to whoever worked it:
  `mw board move <card> doing --give 1`, or `give` of `board.move`.
- A person who sends it back in the client, or fails it in a message that
  lists it, gives it what it lacks to go round once more. An agent's review
  does not: the card is left for a person, as before.
- The agent is told what the mover said, and that alone. Where the mover
  said nothing, it is told what the card was last sent back with.
- The move is not counted as a sending back. What was given is kept on
  the card (`given`) and said in its history.

A review that did not pass with nobody saying what is wrong
(`review.undecided`) is left for a person too.

**An agent cannot go past that number by moving the card itself.** A card
that has no rounds left waits for a person:

- An agent that moves it back to be worked, or to be looked at again, is
  refused, whichever way round it goes. So is one that routes it back
  while it rides a train. It is told why, and what it may do: say on the
  card what it would have done.
- It may still pass the card, close it, or put it in a column no stage
  works.
- A card put back before it came to review, as when its worker was
  blocked, is counted apart, up to the same `rounds`. That count begins
  anew when a person moves the card, and when its work is handed on to
  review.
- An agent cannot change `rounds` of a card, nor write an automation that
  does. A person can, and gives a card more with `--give`.
- A person is never refused, and neither is a stage's own verdict.

Where an agent leads your cards and two rounds are too few, raise
`rounds` on the row of the stage that reviews:
`mw record set shop-stages-2 rounds=6`.

#### Passed

On `review.passed`, the card records who approved it and why
(`card.approved`, a line of its history). Where the stage says `merge`,
its branch is merged into the branch the project's folder has checked
out, as a commit that names the card. Then it moves to the stage's
`pass`.

A branch that no longer merges is not forced:

- The merge is called off, and the project's branch is merged into the
  card's instead. Where nothing conflicts that way, that merge is made,
  and the card's branch goes in with nobody asked anything.
- Otherwise the merge is left under way, with the conflicts marked in
  each file. The card goes back to whoever worked it, told which files to
  put right, and to change files and nothing else.
- An agent behind a wall cannot write git's own files: the commit that
  keeps what it leaves ends the merge. A commit with git's markers still
  in it is not made, and the card is given back again.
- Going back for that is no verdict on the work, and does not count
  against `rounds`. A card brought up to date three times and approved
  each time is left to a person.
- Anything else blocking a merge is said in the channel and left to a
  person.

A git repository that an agent makes or clones inside its worktree is not
part of the card's work until somebody says what it is. Git would keep only
which commit it is at, and none of its files. So nothing is committed, and
the card goes back with the folder's name:

- to keep its files, take the `.git` in that folder away;
- to leave it out, take the folder away or name it in `.gitignore`;
- to have it as a submodule, name it in `.gitmodules`.

After as many tries as the stage allows, the card is left for a person. A
worktree that holds such a repository, or a submodule that is checked out, is
kept when the card is done, and the channel is told.

Where git is older than 2.45, a card whose worktree holds one and whose branch
no longer merges is left for a person too, and not given back to its agent.
`mw status` says when git is older.

#### Passed by a person

A person may move a card on from the stage's column themselves. The card
is where they put it, and the row's `by_hand` says what happens to its
branch:

- With `merge` (what a row that says `merge` comes to), it is merged for
  them (`std/pass-by-hand`) by what merges an agent-approved card
  (`std/merge`). The card's history says so, and who passed it
  (`card.merged`).
- A branch that no longer merges has the project's branch merged into it
  for its worker, and the card goes back to them uncounted, as an
  approved one does.
- With `leave` (what a row that does not merge comes to), the branch is
  left as it is, for that person to merge.

**Safety: the person is checked first.** The fleet merges with what
whoever applied it holds. So it first asks whether whoever moved the card
holds `projects:write` now (`actor.holds`). If not, they passed the card
and merged nothing. The card stays where they put it, its history says it
was not merged (`card.unmerged`), and the channel says why and what to do.

A card moved with a key counts as the key's doing, checked against what
the key holds, which may be less than its maker holds. The card's place
is tidied once the merge is done, not alongside it.

**Whoever passes a card can say which commit they looked at.** `mw board
diff shop-12` ends with the commit it read, and the command that passes
exactly that:

```sh
mw board approve shop-12 --seen <commit>
mw board move shop-12 doing --note "The total is wrong." --seen <commit>
```

- **The branch has moved on already:** nothing is approved or moved. The
  refusal says which commit was looked at and which it is now.
- **It moves on after the approval, before the merge:** nothing is merged.
  The card goes back to the column it was passed from, uncounted, and its
  history says which commits came after.
- **It no longer merges:** the project's branch is merged into the card's,
  as above, and that goes in. It has nothing of the card's beyond the
  commit looked at.
- **What merges here is a blueprint of the project's own** (`hands`): it
  is handed the commit as `seen`. One that takes no such setting merges
  nothing, and the card comes back saying so.

With no commit named, what is merged is whatever the branch has by then.

**Approve is for a card that waits.** Where the project has a stage that
reviews, a card in no such column is refused, with the column it is in
(*it is in done*), unless a message in your inbox asks about it.

### Counted

What comes of all this is measured, and what the figures mean is up to
whoever asks: nothing here defines a score. Each turn records what the
agent chose, in the words it was given to choose between. Each reviewing
stage records what it came to each time it was shown a card:

```sh
mw metrics agent.turn --by slot,decision --project shop    # how often each approved, and sent back
mw metrics review.verdict --by stage,verdict --project shop  # how often each stage passed what it was shown
```

Each is also an event: `review.passed` and `review.failed`, with who
approved or sent it back and what they said; `card.worked`, with who did
the work. So a blueprint of your own can keep its own tally in a table,
or act when a figure is reached.

### More stages

Anything that should look at a card before it is done is a row. Give the
board a column for it (`std/board`, `columns`), give the role a row of
`agents`, give the column a row of `stages`, and have the stage before it
send cards on to it:

```sh
mw apply std/board --project shop --param 'columns=["backlog","ready","doing","review","test","done"]'
mw record add shop agents title=tester permission=read
mw record add shop stages title=test role=tester pass=done merge=true
mw record set shop-stages-2 pass=test merge=false
```

A card that passed review is then looked at by the testers, and merged
and done when they pass it. Sent back from there, it goes to whoever
worked it, as one more round. A fleet has one stage that works cards,
taken from its column into `doing`; any number may review them after.

What is wrong with a row is said in the channel each time the row is
changed, for as long as it is wrong:

- a stage that names a column the board does not have;
- a stage whose role no row of `agents` has;
- a stage that asks more agents to look or to approve than there are;
- two stages with one column.

### A button on a card: actions

A column may offer a button a person presses on a card in it: `Approve`,
`Signed`, whatever you call it. Each is a row of the project's
`actions`, a fourth table of the fleet's. It starts empty and sits
beside the board, about a column:

| Cell | What it says |
|---|---|
| `title` | what the button is called |
| `name` | what it is pressed by on a command line and in a text; its title written as a name, if it says none |
| `column` | the column a card must be in to be offered it |
| `who` | who may press it: `anyone` who may change cards (the default), or a `person` and not an agent |
| `scope` | a scope whoever presses it must also hold, if one is said (`admin`) |
| `holds` | whether the column's stage waits for it: a card there is taken up only once it is pressed |
| `again` | whether a press counts only this time the card came, so a card sent back is pressed again; if not said, a press counts for good |
| `says` | what pressing it writes in the card's history; that it was pressed, if it says nothing |

```sh
mw record add shop actions title=Signed column=ready who=person holds=true
mw board press shop-4 signed            # as whoever this terminal is signed in as
mw board press shop-4 signed --back     # taken back, while the card is where it was pressed
```

The hold is the fleet's, not the client's: the client is one place to
press from. A press is kept on the card's own row (`pressed`, beside
`moved`), in the same write that says so (`board.item.pressed`).

**Safety: a press is always the presser's.** Every way of pressing acts
as whoever presses, never as whoever applied the fleet. That holds for
the client, the command line, the factory's bot in a channel (`@<bot>
board press shop-4 signed`) and a blueprint's decision (`board.press`).

Before a stage begins anything for a card in its column, it asks whether
the card is held. The answer comes from the rows, the card's presses,
and the count of its moves, which says which time it came there
(`work.due`, `review.owed`, `work.owed` answer `held`).

A held card asks for no place, and nothing is started for it. It says so
once each time it comes (`board.item.held`), in its history and to
whoever `tells` names for `held`. It is due at once when the last thing
holding it is pressed.

- A row that holds nothing is a button whose press is kept and
  announced, for a blueprint to hear.
- A card deleted and restored from the Trash keeps what was pressed on
  it: its row is kept whole, and a restore is not a move. A press made
  for the time it came still counts, and it is not announced as held a
  second time.
- With no rows, nothing changes.

## Something more done with a card where it is: segments

A stage does a usual thing with each card in its column. To do more
there, add a row to the project's third table, `segments`. A row names
one small thing (a *segment*), the stage whose list it joins, and where
in that list it goes.

For example, run the project's tests once a card's work is kept, before
it is handed on to be looked at:

```sh
mw record add shop segments title=Tests stage=work order=25 does=std/run command='cargo test'
```

Where cards are worked, the usual list is the work (10), keeping it (20)
and sending it (30), so a row at 25 runs on what was kept. `std/run` runs
the command where the card was worked:

- If the command passes, the card goes on to be reviewed.
- If it fails, the card is given to whoever worked it again, with the end
  of what was printed. It is counted as a card sent back is, and nobody
  is asked to look.
- With `with=fails=left`, a failing card is left in the column for a
  person instead, and the channel says why.

A row can sit before a review as well (`stage=review order=5`). It is
gone through also where nobody of the fleet reviews: the card waits for
a person only once the row has passed it.

### A gate that guards a column

A row that says `guards` makes its stage's list the only way past that
column. Nobody else may move a card from before it to it or beyond, a
card's own agent and a person included, unless the row names them:

```sh
mw record set shop-segments-1 guards=review closes=not-planned,duplicate
mw record set shop-segments-1 who=person because='we test by hand on Fridays'
```

- `guards`: the column. The board's order of columns says what is before
  it and what is past it.
- `who`: who else may move a card past it. `person`, `agent`, `key` or
  `blueprint` for any of those, or one by name (`user:<id>`,
  `agent:<name>`, `key:<id>`, `blueprint:<name>`). The move says who let
  it by, with `because`, in the card's history.
- `closes`: the reasons a card may be closed for past it, such as
  `not-planned` and `duplicate`.
- `refused`: what a refused move is told, with `{card}`, `{column}`,
  `{title}`, `{stage}`, `{row}`, `{mover}`, `{cli}` and `{because}` filled
  in. Left empty, it says how the card goes on and the one command that
  lets the mover by.

### What a card must have to come into a column

A row may also say what a card has to have written on it, with
`requires`: the card's fields, each by its name, with the least number of
characters after a colon where there is one.

```sh
mw record add shop segments title=Details guards=ready requires=body:40
```

- A card needs those fields when added there or beyond, moved forward
  to or past the column, or sent back into it. A reviewer sending a card
  back to Ready can supply missing details with the move. Otherwise the
  card stays where it was, with a message saying what to write.
- It holds for everybody: a person, an agent, a key and a blueprint's
  step. Nobody in `who` is let by it.
- A closing the row's `closes` names asks for nothing, so a duplicate is
  closed without details.
- A row that says `requires`, and neither a `stage` nor a `who`, refuses
  nothing else. With either it is a gate as well, as above.
- `refused` may say it in the project's own words, with `{missing}` and
  `{write}` filled in beside the others.

A new project comes with one such row: a card comes into `ready` only
with its details (`body`). Change it or take it away as any row; the next
move goes by it. A project made before has no such row until somebody
adds one.

A project's own round passes no gate by being its own. Only the steps
of the program's own round and review stage say they went through the
list.

### The gate that ships: a project's tests

A project names its test command as the fleet's `tests`. Its fleet then
lays in the rows of its `gate` setting, where `segments` has no row of a
stage's yet:

```sh
mw apply std/fleet --project shop --param project=shop --param tests='cargo test'
```

The row it lays in runs `std/tests` once the work is kept, and guards
`review`:

| Cell | Says |
|---|---|
| `stage`, `order` | `work`, 25: after the keeping, before the sending |
| `command` | the project's `tests` |
| `guards`, `closes` | `review`; closing as `not-planned` or `duplicate` passes |
| `record_to` | `test-runs`, which the conductor's checker reads |
| `rounds` | 2: given back twice, then left for a person |
| `stop_after` | `1h`: past that the run is stopped, and does not pass |
| `at_once` | 1: one card's tests run at a time, the rest wait their turn |

A project that names no command has no gate, and nothing changes. A row
somebody wrote stands: the gate is never laid over it. Every cell can be
changed afterwards, and the row taken away.

What `std/tests` does with a card:

- **Passed:** the card goes on, and the run is kept as `passed`.
- **Failed:** the card goes back to whoever worked it, saying "Tests
  must be passing" and the end of what was printed. `with=fails=left`
  leaves it for a person instead.
- **Past `stop_after`:** stopped, and counted as failed, with what it
  printed until then.
- **Cut off by the machine:** an exit code its `machine` setting lists
  (137, a program killed from outside, such as for memory), or no code at
  all. It is run again, kept as `cut`, and never counted against the card.

Its words are files of the program's words (`tests/failed.md`,
`tests/stopped.md`, `tests/cut.md`). `fails`, `machine`, `pool` and
`tail` are its settings, said in `with`.

A card worked outside any fleet is not held by it: its work is nowhere
the factory can run the tests. The board still holds its moves past the
guarded column.

### What the conductor does with a card past a gate

While a row guards a column, the project's conductor runs a checker for
it, as itself: `std/ready`, or the blueprint the row names in `ready`.
It hears every move past the gate. A card is ready only where the gate's
newest run, kept in the row's `record_to` table, passed on the commit
the card went on with.

- Ready, or closed for a reason `closes` names: nothing is done.
- Let by a `who` entry and not ready: it stays where it was put, and the
  conductor says on the card who let it by and why.
- Otherwise it goes back to `back_to` (where it came from, if that is
  empty), with a comment saying why. After the row's `rounds` it is left
  for a person instead, said once.

So what passed is what goes on: a step after the gate that changes the
work has the card put back. The words are files of the program's words
(`ready/back.md`, `ready/let.md`, `ready/left.md`), and `std/ready` is a
blueprint a person can copy, change and name in `ready`.

`std/run` keeps nothing as it goes. If the daemon stops while the
command runs, the command runs again from its start once the daemon is
back. A command that was cut off has not said that the card fails.

### Around a review

Where a stage reviews cards, its usual list is two things:

| Order | Segment | What it does |
|---|---|---|
| 10 | `std/review` | Those who look. The stage begins it and hears what they decide. |
| 20 | `std/merge` | Puts approved work with the rest, where the stage's row says `merge`. |

Rows go around either. Here: something run on approved work before it
is merged; a second look by two others who both have to approve; and,
in place of the usual look, three who look at cards labelled
`payments`, two of whom have to approve:

```sh
mw record add shop segments title=Licences stage=review order=15 does=std/run command='reuse lint'
mw record add shop segments title=Second stage=review order=12 does=std/review role=auditor seats=2 needed=2
mw record add shop segments title=Payments stage=review order=10 does=std/review labelled=payments seats=3 needed=2
```

The rules:

- A row that names what the stage usually begins for a review
  (`std/review`, or the blueprint its row of `stages` names) is one more
  review, begun and heard from the same way. Who looks and how many must
  approve come from the row (`role`, `picks`, `seats`, `needed`), else
  from the stage's row.
- Each review that passes has what comes after it in the list done: the
  next review begun, a thing called, the merge.
- A review that sends the card back, and any thing called that says
  `back`, sends it where the stage sends a card back, counted.
- A thing that says `left` leaves the card in the column and says why.
- A row at 20 that names a blueprint of your own puts approved work with
  the rest another way.

### Where cards are worked

Where a stage works cards, its usual list is three things in a round
(`std/lane-round`):

| Order | Segment | What it does |
|---|---|---|
| 10 | `std/work` | An agent works the card. |
| 20 | `std/keep` | What it changed is kept as a commit. |
| 30 | `std/send` | The card's branch is sent to the remote, where the stage's row says `push`. |

Rows go among those the same way:

```sh
mw record add shop segments title=Tidy stage=work order=15 does=std/run command='cargo fmt'
mw record add shop segments title=Docs stage=work order=10 does=std/work labelled=docs with=agent=shop-worker-2
mw record add shop segments title=Look stage=work order=15 does=std/turn role=reviewer ends='approve=on send_back=back' with='told=Look at what was changed here with git diff and say whether it may be kept'
mw record add shop segments title=Asked stage=work order=10 does=std/work ends='done=on ask=asks'
mw record add shop segments title='Second look' stage=work order=15 does=std/turn role=reviewer seats=2 needed=2 ends='passed=on failed=back'
mw record add shop segments title=Release stage=work order=25 does=std/turn role=reviewer seats=2 needed=2 yes=ship no=hold
```

1. **Tidy** tidies what an agent leaves with the project's own command,
   between the work and the commit, so what it leaves is committed. If
   it fails, the card goes back to whoever worked it with what was
   printed, as often as `rounds` gives. Then it is left in `doing` for a
   person.
2. **Docs** sends cards with a label to one agent. It stands in for the
   usual work for those cards, and hands `std/work` what `std/work` has a
   setting for.
3. **Look** has a second agent look at the work before it is kept: an
   agent's turn on the card (`std/turn`, which `std/work` also uses), of
   the role `reviewer`. It works in the card's place (`dir`, which
   `std/work` hands on), is told the row's words (`told`), and is offered
   words to end with (`ends`).

   `send_back` sends the card back to whoever worked it with what was
   said, as a failing command does.
4. **Asked** takes away `blocked`, the third word a worker is offered when
   nothing is said. With `blocked`, an agent that could not do what it
   needed, because something was refused, ends with `blocked`. Its card
   is left in `doing` for a person, told of as `blocked` (`left_as`, said
   by `card.left` as `as`).

   Each word comes to one of the words a segment ends with (`on`,
   `back`, `again`, `asks`, `left`; see *Writing a segment*). If the
   agent chooses none of them, the first is taken.
5. **Second look** is a council in the work stage. Two agents of the
   role look at once, each on its own, before anything is kept. Each is
   offered `approve` and `send_back`, and both must approve (`needed`).
   `ends` says what they come to together:
   - passed: the card goes on to be kept;
   - failed (as soon as one sends it back, where both are needed): the
     card goes back to whoever worked it, told what each said as
     `<agent>: <words>`, and counted as a card sent back by a command is;
   - undecided (neither, once all have spoken): the card is left for a
     person, unless `ends` says otherwise.

   Each who looks is asked once. If the daemon stops while they look,
   each is given the turn it had when the round begins again.
6. **Release** has two look once the work is kept. They are offered the
   row's words (`yes`, `no`) and counted by them: both choosing `ship`
   passes it.

A round takes the rows as they are when it begins. A row added while a
card is in hand runs from the next round.

### What a command is handed

A command a row runs (`std/run`) gets the card in its environment:

| Variable | What it holds |
|---|---|
| `CARD` | The card's id. |
| `CARD_TITLE` | What the card is called. |
| `CARD_LABELS` | Its labels, with a comma between; empty where it has none. |

It runs where the card was worked: the card's own worktree, or the
project's folder where the card is worked there. A row that says
`in=project` in `with` runs it in the project's own folder instead. For
example, a line in `CHANGELOG.md` for each card that is done, after the
merge where cards are reviewed:

```sh
mw record add shop segments title=Changelog stage=review order=25 does=std/run with=in=project command='echo "- $CARD_TITLE ($CARD)" >> CHANGELOG.md'
```

### A table of test runs, by saying where

A row that runs a command may name a table to keep each run in
(`record_to`). Here the project's tests run before anybody looks at a
card, and each run, passed or failed, is a row of `test-runs`:

```sh
mw record add shop segments title=Tests stage=work order=25 does=std/run command='cargo test' record_to=test-runs
```

The table is made the first time a run is kept, as a table of the
project listed under it in the side panel. It fills as cards come to the
command. Its rows are the command's, not written by hand (`by_hand:
false`): the client offers nowhere to write, and the daemon refuses a row
written by anybody but the command's runs.

The one exception is a wrong row mended with `mw record set --override`.
That takes `columns`, and is kept in the row's history as yours. Each row
is one run:

| Field | |
|---|---|
| `title` | A run id: when the command began, in UTC, and the card (`20261122-140312-shop-7`). It sorts by when it began. |
| `day` | The day it began, in UTC, as a date (`2026-11-22`), which a view filters and sorts by. |
| `time` | The time it began, in UTC (`14:03:12 UTC`). |
| `card` | The card it ran for, which opens it. |
| `result` | `passed` or `failed`, as the command's ending said. |
| `code` | The exit code; nothing where it ended with none. |
| `seconds` | How long it took. |
| `command` | The command, as the row says it. |
| `commit` | The commit it ran on, in a repository with history; nothing otherwise. |
| `printed` | The last forty lines it printed, four thousand characters at most. Hidden in the table's view until shown, and read whole in a row's form. |

Rules:

- It counts and never scores. Every run is kept, passed or failed. The
  card goes on, back, or is left exactly as it would with nothing kept.
  A run the table refuses changes nothing of that either.
- If the project already has a table of that name, it keeps its own
  fields, and only those of these it has are filled.
- A table is never written to if it says what writing or reading it
  takes, says what its rows steer, or is a model's (the board, a fleet's
  own tables). A row is kept there only by whoever writes it.
- A run cut off by a stop of the daemon ended nowhere and is not kept.
  The command runs again when the daemon is back, and that run is kept.
  A run stopped after it was kept, before the card went on, is run and
  kept again: each is a run that was made.
- The commit is asked of git by an action (`place.head`), and the row is
  put together by `segments.recorded`.
- Saying where runs are kept takes `shell`, as saying the command does
  ([Who may write a row](#who-may-write-a-row)).

### A command that runs long, told once

A row that runs a command may say how long it may run before somebody
is told (`warn_after`, a time such as `20m` or `1h30m`; nobody is told
where it says none). Here a run of the whole test suite still going after
twenty minutes is told to whoever the project's `tells` names for `slow`.
That is whoever applied the fleet, unless a row of `tells` says otherwise:

```sh
mw record add shop segments title=Tests stage=work order=25 does=std/run command='cargo test' warn_after=20m
mw record add shop tells title=lead whom=@grace of=slow
```

- The line says which card, which command, and how long it has run.
- Nothing stops the command. It comes to what it would have come to.
- The time is a rule that watches the step running the command, on the
  conductor's clock. It says `card.slow` of the card, and `std/told`
  tells of it.
- It is told once for each time the card comes. If the daemon stops and
  the command runs again from its start, nobody is told a second time
  (`once` of `inbox.tell`).
- A card that comes to the command again (sent back and worked again) is
  another coming, and is told of again, which raises the line already there.
- A row whose `warn_after` is not a time is refused when a card comes to
  it, and the card is left for a person, saying so.

### Where a command runs

A card to be worked in a worktree of its own may have none yet, or none
any more. That is a row before the work (an order under 10 where cards
are worked), or one after its worktree was tidied away. Then the command
is not run, and the card is left for a person, saying so. A row meant
for the project's folder says `in=project`.

The command is never run in the project's folder instead. Somebody may
be working there, and a command meant for a card's own copy (one that
tidies or rewrites files) would run over what they have in hand. Where
a card is never worked here (it is planned, or came to review by hand),
the project's folder is where it runs.

**Safety on Windows.** That system's shell puts what a `%NAME%` holds
into the line before reading it, so a card's title would be read as part
of the command.

So a command there reads the variable in a program of
its own (a script, or the project's tool), and is never `echo
%CARD_TITLE%`. On Linux and macOS the shell reads the line first, and
nothing a `$NAME` holds is run ([status.md](status.md), *Systems*).

### Where cards are planned

Where cards are planned, or a stage starts a blueprint its row names for
each card, the usual list is one thing at 10. That is whoever says how
the card would be done (`std/proposal`), or that blueprint. The stage
begins it, and it has the card for as long as the card is there.

Rows go before or after it the same way: a check that a card says enough to be
planned, and a look at the plan before the card goes on:

```sh
mw record add shop segments title=Triage stage=plan order=5 does=std/run command='./triage'
mw record add shop segments title=Lint stage=plan order=15 does=std/run command='./lint-plan'
```

- What is before is called first, and the usual thing is begun once it
  has passed.
- What is after is called once what was begun says what it came to and
  leaves the handing on to its stage. `std/proposal` does this when its
  stage says something is laid after (`hands`). A blueprint of your own
  does it by saying so, and moving nothing itself:

```js
{ key: "done", do: "emit", with: { topic: "stage.came", card: view.about.item, project: view.about.project, stage: view.about.from, came: "on", says: "sorted", hands: true } }
```

- The stage then goes through what is laid after. The stage itself moves
  the card to its `pass`, with what was said (`says`), once it has checked
  the card is still there as it was. A card somebody moved meanwhile is
  theirs.
- Nothing is sent back from such a column. A thing that says `back` or
  `left` leaves the card where it is, and the channel says why.
- One thing is begun for a card there, so a row that names the usual
  thing again after itself leaves the card for a person.

### A row's cells

| Cell | |
|---|---|
| `title` | What it is called, in what is said of it. |
| `stage` | The stage whose list it is in, by what that row of `stages` is called. A row that names none runs nowhere. |
| `order` | Where in the list, by the usual orders below. |
| `does` | The blueprint that does it: one that ships (`std/run`, `std/tests`, `std/work`, `std/turn`, `std/keep`, `std/send`, `std/merge`, `std/review`) or one of the factory's own. |
| `command` | A command of the project's own, for `std/run`. |
| `record_to` | A table each run of `command` is kept in, made the first time ([A table of test runs](#a-table-of-test-runs-by-saying-where)). |
| `warn_after` | How long `command` may run before whoever `tells` names for `slow` is told, once: `20m`. It stops nothing ([above](#a-command-that-runs-long-told-once)). |
| `stop_after` | How long `command` may run before it is stopped and does not pass: `1h`. For `std/tests`. |
| `at_once` | How many cards run `command` at once, each taking a place in turn; 0 for as many as come. For `std/tests`. |
| `with` | Anything else the blueprint has a setting for, each `name=value`. |
| `role`, `picks`, `seats`, `needed` | Who looks, and how many must approve, for a review or a council; the stage's, where the row says none. |
| `ends` | What each word an agent may end with comes to: `done=on ask=asks`. For a council: `passed=on failed=back`. |
| `yes`, `no` | For a council, the two words each who looks is offered and counted by: `approve` and `send_back` if not said. |
| `rounds` | How often its segment is given again at most before the card is left for a person; 2 if not said. |
| `item`, `labelled`, `part_of` | Held to one card, to cards with a label, or to the parts of one card. Of two rows at one order, the one held to more stands. |

- **The usual orders.** Where cards are reviewed, the review is at 10
  and the merge at 20: a row at 5 runs before anybody looks, one at 15
  after approval and before the merge. Where cards are worked: the work
  at 10, the keeping at 20, the sending at 30. Where they are planned, or
  handed to a named blueprint, that one thing is at 10.
- **`with`** is not for a cell the row has (that goes in its cell), nor
  for what the stage hands it of itself ([below](#writing-a-segment)).
- **`role`, `picks`, `seats`, `needed`** also serve a segment that asks
  agents and has settings of those names: `std/turn` with `seats` has
  that many look at once, a council.
- **`ends` for a council** says `undecided=left` where it says nothing.

The rows are changes to the usual list, not the list. So a project with
no row does exactly what it did:

- a row at an order between two usual things goes between them;
- a row at the order of a usual thing stands in for it;
- a row there with no `does` takes it out.

#### Who may write a row

- Writing any row takes what writing a row of `stages` takes:
  `agents:write`, and being able to have written every row of `agents`.
- `command` runs as whoever applied the fleet, so writing one takes
  `shell`.
- `record_to` writes what the command printed as whoever applied the
  fleet, so it takes `shell` too.
- `with` is handed to what runs as whoever applied the fleet, and may be
  a command or a secret's name. Writing it takes `shell` and `secrets:use`.
- `warn_after` is a time, and `ends`, `yes` and `no` are words: writing
  them takes no more than writing the row.

### Writing a segment

A segment is a blueprint that does one thing with one card, written as
JavaScript and loaded into the factory (`mw blueprint load`). It is
handed `project` and `item`, and beyond those only what it declares a
setting for (`takes`). What it may be handed:

- **From its row:** the cells `role`, `picks`, `seats`, `needed`,
  `ends`, `yes`, `no`, `command`, `record_to`, `warn_after`, `tail`,
  `again_most`, `stop_after`, `at_once`, and whatever `with` says.
- **From the stage's row:** `role`, `picks`, `after_restart`,
  `restarts`, `remote` and `key`; and `fetch` and `base` where cards are
  worked. Its own row does not say these again in `with`.
- **From the card's journey:** `channel`; `note` (what was said as the
  card came); `title`; `labels` (a list, or comma-separated to a param
  that is text); `asking` (a word for this asking alone, for a segment
  that keeps nothing as it goes).
- **Where cards are reviewed:** `from`, `to` and `fail` (the stage's
  column, and where it sends a card on and back). Once the card is
  approved: `by`, `words`, `approved`, `against` and `seats` (who
  approved it, what they said, and how the looking came out).
- **Where cards are worked:** `back`, `answer`, `unkept`, `tries` and
  `most` (why the card comes to its agent, and how often it has);
  `worktree` (whether it has a worktree of its own); `place` (the pool a
  place was taken in).
- **From earlier in the same round:** whatever a thing done before it
  handed on (`by`, who worked it, and `dir`, where).

Rows that are not run:

- A row that says something its blueprint has no setting for is not run.
  The card is left for a person, and the channel says what the blueprint
  takes.
- A row that names something that itself goes through such a list
  (`std/through`, `std/segments`, `std/lane-round`) is not run either: it
  would go through the list inside itself. This is said where the fleet
  reports, and a card that comes to it is left for a person with the same
  sentence. A round of your own under a name of its own is a thing done
  like any other.

A segment ends by giving out one word, `came`, in what its end says
(`{ end: "on", said: { came: "on", says: "…" } }`), and what goes with it:

| `came` | Means | With |
|---|---|---|
| `on` | Done: what comes next in the list runs, or the card goes on. A segment that gives no word came to this. | `says` |
| `back` | The card goes back: where reviewed, to the stage's `fail`, counted; where worked, to whoever worked it, as often as the stage gives. | `says`, the words it goes back with (or `why`) |
| `again` | The same segment once more, as often as its row's `rounds` allows; then the card is left. | `why` |
| `asks` | It asked instead of doing. Where worked, the question waits on the card, and its answer resumes the round here. Where reviewed, the card is left for a person. | `asker`, `question` |
| `left` | Left for a person. | `says`, which the channel is told; `why`, which the card keeps |
| `nothing` | The card was gone from under it: nothing more is done for it. | |

Any other outputs of a segment are handed on to whatever comes after it
in the same round and declares a setting of that name.

A segment that cannot be called at all (it is not loaded, or the call is
refused) came to `left`, with why. The least one says is two settings
and what it decides:

```js
// licence.js
var meta = {
  name: "licence",
  takes: [{ name: "project", kind: "text" }, { name: "item", kind: "text" }],
  does: ["shell"],
  ends: ["on", "back"],
};
function next(view) {
  var look = { key: "look", do: "shell", with: { cmd: ["reuse", "lint"] } };
  var done = (view.done || []).filter(function (one) { return one.key === "look"; })[0];
  if (!done || done.status === "in hand") return { do: [look] };
  if (done.status === "ended") return { end: "on", said: { came: "on" } };
  return { end: "back", said: { came: "back", says: "The licence check did not pass." } };
}
```

```sh
mw blueprint load licence.js
mw record add shop segments title=Licences stage=review order=15 does=licence
```

### `std/turn`: a segment that asks an agent

`std/turn` is an agent's turn on the card, and keeps nothing as it goes.
It takes:

- who: `role`, `picks`, `agent`;
- where: `dir`;
- what the agent is asked: `prompt` whole, or the row's own words
  (`told`) with the card, in `prompts/turn.md`;
- which conversation it is: `thread`, put before the card's id;
- what becomes of it at a restart: `after_restart`, `restarts`,
  `asking`;
- the words it may end with, each `word=what it comes to`: `ends`
  (`done=on ask=asks` if not said). What a word comes to is decided by
  the program (`turn.came`), never in a text;
- with `seats`, how long a seat given to an external agent is waited
  for: `seat_waits` (the stage's row's, else a day). A turn of work is
  never given to an external agent; a seat of a council may be.

If the daemon stops in the middle of it, whatever called it calls it
again, and its agent is given the turn it had: the agent is asked once.

A segment of your own is the version that is current when the card comes
to it (`mw blueprint current`). One that is not loaded leaves the card
with a sentence that says so.

### How a list is gone through

Where cards are reviewed, the stage that has the card's column goes
through the list itself, in the card's turn, as steps of its own run. It
calls each thing in order until there is a review to begin. Once that
review has passed, it goes on from where the review was.

- A card with nothing laid before the review has its review begun at
  once. So a row costs only the cards it is for, and a row laid after the
  review costs nothing before it.
- Where cards are planned, or handed to a named blueprint, it is the
  same around the one thing begun there.
- What the things done before came to is said as the stage's event
  `stage.came`. It carries the `card`; `came` (`review` where what is
  usual begins); the `row` and `order` of that, or of what said the word;
  and `says`. Where the stage is to hand the card on itself, it also
  carries `hands`.

Where cards are worked, the round calls the things one after another and
keeps nothing as it goes. If the daemon stops in the middle of one, the
round begins again from the first thing, which finds done what was done.
Its agent is given the turn it had, and nothing is committed twice.

A failure in one of them fails the round, and the card is left in `doing`
saying why.

Either way, what goes through the list calls a thing, asks what comes
after it (`segments.next`), and calls that. There is no process for the
list.

### How many things at most

A stage does so many things at most with a card in one going through its
list. Its row says how many (`most` of `stages`):

- 6 where cards are worked and 5 where they are reviewed or planned, if
  it says none;
- 0 for no bound but the list's own length.

A card whose list holds more is left for a person, and what is said
tells how to raise the number on the stage's row:

```text
shop-7: there is more to do with it in ready than is gone through at once (6 things at most), and Announce was not begun: it is left for a person. Take a row of `segments` away, put two of them in one blueprint, or raise how many are done: `mw record set shop-stages-1 most=7`
```

A review, begun and heard from by the stage, is not counted. It ends the
going through, and what is done once it has passed is another going
through.

The number is read when a going through begins, as the rows are. A card
under way keeps the number it began with, and the next card
takes the new one. A round begun again after a restart takes the number
as it is then.

### What a going through is fixed to

Three rules follow, and hold for a segment of your own:

- **What a list is gone through with is fixed when it begins**: the rows
  as they then are, and for each thing its name and what it is handed.
  A row changed or added meanwhile is for the next coming of a card: the
  next round, the next card's review.
- **After a review**, what is done is what was laid after it when that
  review began. Where nothing was, what is usual is done by itself.
- **Stopped in the middle, it is like anything called.** One that keeps
  nothing is called again under the same name when the daemon is back,
  handed the same `asking`. One that is kept goes on where it was.
- **A card moved while its list is gone through has left the list.**
  What the list came to is then nothing's: the card's move counts, as it
  does for a round.

A whole round of your own is named in a row at the place of the work
(`order: 10`) under a name of its own. It is handed what a round is
always handed, does all of it, and hands its card on itself. Nothing
after it in the list is done for that card.

Not there yet:

- A review whose way of reviewing is changed while it is in session
  begins again at the first of the card's list, so what a row lays
  before it is done once more.
- With nobody in a reviewing stage's role, nothing is run at all: the
  card waits for a person.

## A plan's tickets become cards

`std/plan` takes a document of the project that ends with its tickets as
a block,

````markdown
```tickets
[
  { "title": "Lay the floor", "body": "What is wanted, and how one would know it is done." },
  { "title": "Put the shelves up", "after": [1] },
  { "title": "Fix the till's screen", "labels": ["ui"], "kind": "bug", "priority": "high" }
]
```
````

and adds a card for each ticket to the board's first column:

- Each card says which cards it waits on. `after` lists tickets by their
  place in the block, counted from 1, and becomes the ids of their
  cards: the card's `after` (Waits on, in its form), which names cards
  of the board, as `mw board set <card> after=<id>,<id>` does.
- A ticket may say its card's `labels` (a list of words, or one word),
  its `kind` (one of the board's kinds, by name in any case, or by id) and
  its `priority` (one of the words the board's priority offers: `urgent`,
  `high`, `normal` and `low` as it ships).
- So a stage that gives cards by their labels or kind (`gives = "labels"`
  with `gives_to = ["ui=shop-worker-2"]`, *stages* above) routes a plan's
  cards to a workstream's worker, as it routes any.
- A label is taken as `mw board add --label` takes one: any word, a new one
  becoming one of the board's labels. A misspelt label routes nothing and
  is not refused.
- A kind or priority the board has not got, or labels that are not words,
  add no card of the plan at all. The channel is told every ticket that is
  wrong and what the board has, and the document keeps its block, to be put
  right and saved again.
- With `ready`, the cards are then made ready, once each says what it
  waits on and not before.
- The block is replaced, in the document, by the list of cards it came
  to. So the plan says which cards are its own, and is never added
  twice. A block written into it later is added the same way.
- A block that cannot be read is said in the channel, with why, and the
  document is left as it was written.

The fleet calls it for whatever is written under `docs/plans/`. To do
the same for one document by hand: `mw apply std/plan --project shop
--param project=shop --param path=docs/plans/cart.md`.

## Changing a fleet while work is under way

Change a row. Each change to either table is an event (`record.created`,
`record.updated`, `record.removed`, with the `project` and the
`collection`), which the fleet hears. It brings itself to what the tables
now say, then says `fleet.arranged`. That carries the `project`, how
many `agents` and `stages` it now has, and what it was `asked` for
(`apply`, or `row` and the number of the change it heard).

Anything else that follows a fleet being changed listens for either:
what was written, or the fleet having taken it. The tables are read whole
each time, so a change is taken by the arrangement it asked for or a
later one. Two changes made together may be taken by one.

A change made from outside (the client, `mw record`, a program with a
key) is answered once the fleet has taken it. So a card moved in the very
next command goes the new way.

That holds for a row of any table that
steers another or is steered, whatever hears it. The write is answered
once each handler that hears it has done with it, and with each row
those wrote in turn.

A hearer still at it after 10 seconds no longer holds the answer up. The
row is written, and the answer says which had not taken it yet
(`untaken`; `mw record` prints it under what it did).

```js
// rearranged.js: says in #ops how many agents the shop has, each time its fleet is changed
var meta = {
  name: "rearranged",
  hears: [{ name: "rearranged", on: "fleet.arranged", where: { project: "shop" } }],
  does: ["channel.post"],
  ends: ["done"],
};
function next(view) {
  var said = { key: "said", do: "channel.post", with: { channel: "ops", body: "shop now has " + view.heard.data.agents + " agents." } };
  var done = (view.done || []).filter(function (one) { return one.key === "said"; })[0];
  return done && done.status !== "in hand" ? { end: "done" } : { do: [said] };
}
```

What is asked for from then on is done the new way:

- **More of a row**, or a new row: its agents are brought up, and the
  stages of their role make room for as many cards as there are now
  agents for.
- **Fewer of a row**, or a row taken away: an agent no longer counted
  takes no more work, and leaves once it finishes what it has in hand.
  Nobody's work is cut off. To have one gone at once, stop it by name.
- **A stage changed**: it takes what its row now says once it has
  finished what it was in the middle of. A card being merged is merged.
- **A stage taken away** is stopped, and so is what was under way there.
  This one does stop work, and the channel is told.

A review waiting its turn is begun as now arranged. A review *in
session*, when how many look or how many are needed has changed, follows
its stage's `in_flight`:

- `finish`, the usual: it is finished as it was begun. A council looking
  at a card reaches its decision as a council, and the next card is
  reviewed the new way.
- `restart`: it is stopped where it is, and its card is reviewed again
  from the start as now arranged.

The stage says the new arrangement as an event (`review.arranged`, with
its `stage` and `in_flight`), and each review takes it from there. One of
your own does the same, or ignores it.

A blueprint named as `review` takes the settings `std/review` does, and
says one of `review.passed`, `review.failed` (`card`, `project`, `by`,
`words`) or `review.undecided`. One that says which review it is
(`review`, its key) is ended by the stage once that is taken in, as
`std/review` is. One that does not ends itself.

Whatever reviews, what it comes to is on the card and in its history. It
is said in the project's channel too where the stage says `reports:
verdicts`. That holds for the fleet's own agents, and for a blueprint
that has cards looked at elsewhere and says what was said as `by` and
`words`.

What the tables start with is the fleet's to say, and no more: setting
the fleet up again changes neither. What a stage *is* (`std/working`,
`std/reviewing`, `std/planning`) is the program's own. What it starts for
each card is what its row names (`review`, `proposal`, `merges`, a
`segments` row), and that is where a blueprint of your own goes.

## How a stage merges, and where a card goes next

Where a stage's row says `merge` (the review stage's does), two more
cells name blueprints. `merges` says how the cards it passes go into the
project's branch, and `routes` says where each card goes once merged.
What each is set to are more cells of the same row. Write them as lines
of the stage's `[[stages]]` in `mythwright/boards/<project>.toml`
([settings.md](settings.md)), or set them with `mw record set`.

A row that says none of them merges each card as it passes, onto the
branch the project's folder has checked out, and sends it on to its
`pass`.

| Cell | What it says | Where it says nothing |
|---|---|---|
| `merges` | how cards are merged: `std/merge-each`, `std/merge-train`, or a blueprint of the project's own | `std/merge-each` |
| `into` | the branch merged onto; made from the project's branch where it is not there yet | the branch the project's folder has checked out |
| `merge_as` | how a card's branch goes into the project's: `merge`, `squash` or `rebase` (*Limits a stage says*) | `merge` |
| `message` | what the commit that puts it there says, a template of `${item}` and `${title}` | `${item}: ${title}` |
| `branch` | of the stage that works cards: what a card's branch is called as its place is made, a template of `${item}` and `${title}` | `lane/${item}` |
| `after` | a command run in the project's folder after each merge, handed the card as `CARD` | nothing is run |
| `after_fail` | what a failure of `after` does: `card` or `revert` | `card` |
| `size` | of a train: how many cards make one | 4 |
| `wait` | of a train: how long its first card waits for more before a smaller train goes | `15m` |
| `gates` | of a train: a command run once on the cards gathered | the train lands with nothing run |
| `on_fail` | of a train whose gates fail: `back` or `fix` | `back` |
| `fixer` | with `on_fail = "fix"`: the role a card to put it right is for | |
| `routes` | the blueprint that says where a merged card goes | `std/next-column`: the row's `pass` |
| `reroute` | what a change of `routes` does to cards it routed already: `new`, `waiting` or `unlanded` | `new` |

**Who may set them.** `merges`, `into` and `merge_as` take
`projects:write`. `after` and `gates` are commands, so they take `shell`.

A project made by 0.1.0 has a `stages` table without these cells. A file
or a `record set` that names one is refused (*`stages` has no column
`merges`*) until the fleet is applied again: `mw apply fleet --project
<project> --force`.

### Each card as it passes: `std/merge-each`

Each card's branch is merged as the card passes, one after another, onto
`into` where the row says one. With `after` said, that command is run on
what was merged. Where it fails:

- `after_fail = "card"` adds a card, *Put right what shop-12's merge
  broke*, with what the command printed, and the merged card goes on.
- `after_fail = "revert"` takes the merge back as a commit of its own,
  and sends the card back to whoever worked it with what was printed. It
  adds the card instead where the merge cannot be taken back.

With `after` said, cards are merged one at a time. A card's merge, its
command and its being taken back hold the project's one place to merge,
and the next card's merge waits. Otherwise another card merged while the
command ran would be in what it tests: a sound card could be taken back
for what the card before it broke.

That place is a pool of one, a process of the project called `merging`.
It is given back once the command has spoken, or the card's merge ends
however it ends. A daemon stopped in the middle takes it up held by the
same card. A row with no `after` waits for nothing.

```toml
[[stages]]
title = "review"
column = "review"
does = "review"
merge = true
pass = "done"
role = "reviewer"
merges = "std/merge-each"
after = "cargo test"
after_fail = "revert"
```

### A group gated once: `std/merge-train`

The cards the stage passes wait for a train. Once `size` of them wait,
or the first has waited `wait`, they are gathered onto `into` in a place
of the train's own, each card's branch after the last. The row's `gates`
are run once on all of them.

- **Passed:** the branch is brought forward to the train at once, so it
  holds every card of the train or none, and each card is said to be
  merged.
- **A card that does not go** with those before it is sent back with what
  git said, and the rest are gathered again without it.
- **Gates failed, `on_fail = "back"`:** it finds which cards broke it by
  gathering again without half of them. It sends those back with what
  the gates printed, and lands the rest.
- **Gates failed, `on_fail = "fix"`:** it adds a card for the role
  `fixer` names, in the column that role works. The train's cards wait
  for the next train with it.

```toml
[[stages]]
title = "review"
column = "review"
does = "review"
merge = true
pass = "done"
role = "reviewer"
merges = "std/merge-train"
size = 4
wait = "15m"
gates = "cargo xtask check"
on_fail = "back"
```

A train whose gates run is cancelled with

```sh
mw board train cancel shop review --why "main moved under it"
```

which cuts its gates off and sends its cards back to wait for the next
train. The stage is named by its title or its column. It is refused
where the train's gates are not running.

A card moved out of the column while it waits for a train is taken out
of the train. Switching `merges` is changing the cell: a card whose merge
is under way, or that has joined a train, ends the way it began. Every
card that comes after the change goes the new way.

### Where a card goes next: `routes`

A card that is merged goes to the row's `pass`, unless `routes` names a
blueprint of your own that says otherwise. It is asked once for the card
and shown:

- the card: its `id`, `title`, `labels`, who made it as `by`, the `paths`
  its branch changed, how many lines as `size`, and what `after` printed
  as `tests`;
- every stage: each one's `title`, `column`, `merges`, `into` and `pass`.

It ends `on`, saying `to` (a column) or `into` (a branch: the column of
the stage that merges onto it). This one sends a card labelled `hotfix`
to the stage that merges onto `main-line`, one that changes anything
under `core/` to the column `b`, and any other to the row's `pass`:

```js
var meta = {
  name: "hotfix-first",
  takes: [
    { name: "project", kind: "text" }, { name: "item", kind: "text" },
    { name: "here", kind: "text", default: "" }, { name: "pass", kind: "text", default: "" },
    { name: "card", kind: "table" }, { name: "stages", kind: "list", default: [] }
  ],
  ends: ["on"]
};
function next(view) {
  var card = view.about.card || {};
  var labels = card.labels || [];
  if (labels.indexOf("hotfix") >= 0) return { end: "on", said: { into: "main-line" } };
  var paths = card.paths || [];
  if (paths.some(function (path) { return path.indexOf("core/") === 0; })) return { end: "on", said: { to: "b" } };
  return { end: "on", said: { to: view.about.pass } };
}
```

```sh
mw blueprint load hotfix-first.js
mw record set shop-stages-2 routes=hotfix-first reroute=waiting   # the review stage's row (mw record list shop stages)
```

`reroute` says what a change of `routes`, or a new version of the
blueprint it names, does to the cards the stage routed already:

- `new`: nothing; only cards routed from now go by the new rule.
- `waiting`: each card it routed that is not yet in a train is asked the
  rule again, and is moved where it now says.
- `unlanded`: those, and each card in a train still gathering, which is
  taken out of it. A card in a train whose gates run is not moved while
  they run; it asks the rule again once its train lands or is cancelled.

One card is sent to another stage by hand, with who and why kept in its
history (`card.routed`):

```sh
mw board route shop-12 hotfix --why "needed today"
```

A card waiting for a train leaves it and is moved at once. One riding a
train whose gates run goes there once its train lands. The stage is named
by its title or its column.

Routing by hand is no way to give a card a council: a card in work is
moved out of `doing` at once, which stops its round where it is.

## A card's own review policy

How a card is reviewed is its column's row (`seats`, `needed`, `picks`,
`seating`, `decides`), and a card may say any of those for itself. What
the card says is taken over the row a field at a time. Every field it
leaves out is the row's, and what neither says is the default. So one
person may give a column its policy, and another one card its own:

```sh
mw board set shop-12 seats=3 needed=2 seating=each
mw board review shop-12
```

```
shop-12 is reviewed in review:
  seats    3          this card's
  needed   2          this card's
  picks    first      the default
  seating  each       this card's
  decides  all        the default
```

`board review` says what the review is under, and where each field came
from. So does the line *Review:* in the card's form, where the card's
review is anything but the usual. A field is taken away by setting it to
nothing (`seating=`), and the column's is the card's again.

**Who may set it.** A card's policy takes what changing the card takes
(`board:write`). A column's takes what changing the stage row takes
(`agents:write`).

Either may be changed at any moment, and holds from then. Nothing is
applied again and no other card is touched:

- **Before review** (the card in work, or waiting): its work goes on
  untouched, and it is reviewed by the policy it has when it comes.
- **Seats taken `each`.** The card stays in the column and says it waits
  for its council (*it waits its turn: the council: 0 of 3 marked, 2 to
  approve*). Each seat is asked by itself, of its own agent, in that
  agent's queue. Nothing waits for the council to be seated, and the
  column's other cards are reviewed meanwhile.
- **Each mark** is said as it is made (*shop-reviewer-2 marked it:
  approve*), and the verdict is weighed on the marks so far.
- **Changed between marks:** a seat added is asked. A seat taken away
  that has not marked is called off; one that has keeps its mark, no
  longer counted. `needed` or `decides` changed weighs the marks again.
  Across a stop a marked seat stays marked, and only those owed are asked.
- **Seats taken `together`, a review in session**: the row's `in_flight`
  says, as for a row changed. With `finish`, the review under way ends as
  it began, and the card's next review follows the new policy. A review
  still waiting for its place is begun the new way. With `restart`, it is
  stopped and begun again under the new policy.
- **Taken from `each` to `together`** (the card's policy taken away, its
  column reviewing together): with `finish`, its council goes on as it
  began. With `restart`, its seats are called off and the card is
  reviewed again as now arranged.
- A column's change reaches every card in it that does not say that
  field itself, by the same rules, and passes by one that does.

Each change taken in is a line of the card's history saying the policy
and whose each field is (*it is reviewed by 3 seats (this card's), 2 of
them to approve (this card's), each taken when its agent is ready (its
column's); …*). A `stages` table made before `seating` and `decides`
existed has the two cells once its fleet is applied again.

What a card's own policy and the rows come to is seen in its path: where
it has been, and where it is expected to go, step by step. Each step has
its condition: on pass, on fail with the rounds left, while it waits on
an answer, or waiting for a person where no rule moves it on.

```sh
mw board path shop-12
mw board path shop-12 seats=3 needed=2   # as it would go, nothing changed
```

The card's Stages tab in the client draws the same. It holds its
policy's fields and where its worker's questions go, and redraws what is
expected as one is changed, before it is saved.

## Why a card waits

A card's path says why it waits now in one field, `waits`, for a program
or a client that need not read the sentence. It is `null` where the card
waits for nothing: it is being worked, or it is finished. Its `for` is one
word, and what goes with the word is beside it:

```json
{ "for": "stopped", "by": "user:1", "by_name": "Ada", "since": 1796000000000, "until": null }
```

Several can hold a card at once, and one is given. The order is this one.
What holds the whole project is first, then what somebody has to undo or
do, and last what passes by itself.

| `for` | The card waits because | What goes with it |
| --- | --- | --- |
| `stopped` | its project's work is stopped (`mw work stop`), whoever is in its role | `by`, `by_name`, `since`, `until` |
| `agent_stopped` | it is in hand, and the agent that has it was stopped | `agent` |
| `person`, `to: answer` | something was asked on it | `asked_by` |
| `person`, `to: own` | in hand, it is given to a person | `who`, `who_name` |
| `person`, `to: move` | its round left it for a person (`left: true`) | `left` |
| `rule` | the rule of its column cannot be read | `rule`, `why` |
| `paused` | the rule is paused | `rule` |
| `person`, `to: move` | a person moves it on: no rule does, or the rule says so | `left` |
| `agent` | the rule says an agent moves it on | `agent` |
| `person`, `to: own` | it is given to a person | `who`, `who_name` |
| `to_be_given` | the rule leaves to a person who works it | nothing |
| `role` | nobody is in the role | `role`, and `person`: a person may do it instead |
| `worker` | it is in hand with nobody on it | `role` |
| `seats` | its council cannot be seated, or could never pass it | `role`, `seats`, `needed`, `has` |
| `no_places` | its column begins nothing for now, as somebody said | `why` |
| `person`, `to: press` | its column holds it until something is pressed | `press`: each `action` and `title` |
| `cards` | it is behind other cards | `cards`: each `card` and `until`; `unread` |
| `turn` | as many are worked as may be at once, or it is next | `role`, `limit`, `behind`: each `card` and `agent` |

- Work stopped comes before all others, but a turn that a safe stop lets
  finish is not waiting. A card in the board's last column waits for
  nothing, stopped or not.
- A card behind others says until when: `done` for one it waits on
  (`after`), `merged` for one worked before it where the row says
  `next_after: merged`.
- A card of another project's board is named only to somebody who may read
  that card. `unread` counts the ones that are not named.
- What is not known is `null`: `limit` where as many are worked as ask.
- The step where the card is (`expected`) says the same in words, made
  from this field. `mw board path` prints that sentence, and `--json` the
  field.

The field is read as things are when it is asked for. Work started again
changes it with nothing written on the card.

### A card whose wait is over and that nobody takes

A card is taken once the cards it waits on are done because the board says
so. A project's own board says it whoever began the project, an app with a
small key too. That is the board applied by its name, with no `--key`; a
project has one.

Any other board says only what whoever applied it may say (`emit`). With a
small key it is silent: its waiting cards are not taken, and an answer on a
card does not reach the agent that asked. So it is with a board applied
under a `--key`, and with one that a blueprint of your own starts.

Where such a board is the project's only one, apply the project's own with
the settings the other has, and then stop the other. The cards stay:

```sh
mw processes --all                 # the other board, by its id
mw apply std/board --project shop
mw stop <id>
```

A setting of the board's `std/cards` changed with a small key silences the
board too. The card then says so, with what mends it.

## External agents in a seat

An agent you bring yourself, which the factory does not start (an external
agent, `mw help invite`), may sit in a seat of a review as any agent may:
by its role (`mw agent invite walls --role reviewer`, or later `mw agent
role walls reviewer`; `--program` says what it works with, for
`another_program`), or named by the card (`mw board set shop-12
reviewers=walls`). Nothing is started for it. Its seat waits in its queue,
and a line in its inbox says so; it reads what it is asked and answers,
asked as itself:

```sh
mw --as walls agent seats
mw --as walls agent answer turn-01J… approve The total is right
mw --as walls agent answer turn-01J… send_back The empty cart shows 1.
```

Its answer counts as any agent's: said where the review is reported,
weighed with the other seats, and its words go back to the worker where
it sends the card back. A seat is waited for a day, or as long as the
stage's `seat_waits` says. Not answered by then, it is called off and has
chosen neither, which a review of one seat comes out undecided on: the
card is left in review for a person. The card moved out of review, the
review decided by the other seats, or the agent stopped, ends its seat as
it ends anybody's.

How many look at a card counts it: each external agent listed with the
project (`invite --project`) that sits in the stage's role is one more of
the role beside the fleet's own `agents`, for a stage that reviews and
never for one that works, since it is given no work. So a review whose
role has only an external agent opens for it, one seat, rather than
waiting for a person; and a card that waited for a person because nobody
was there is begun as soon as one is invited, given the role, or let in
again (the fleet is arranged again as an external agent of the project
comes, goes, is stopped or is given a role). An external agent of no
project still sits where it is named or drawn, but is not counted.

Councils seat external agents the same way (`docs/councils.md`), waited
for as long as the council's `waits` says; so does a council a row of
`segments` lays in (`std/turn` with `seats`), waited for as long as its
`seat_waits` says, or the stage's row, or a day.

## Talking a card over with an agent

A card can be where a feature is talked over: write it, then name an
agent in its comments, in the client's Comments box or with

```sh
mw record comment shop-12 @assistant what is left to decide here?
```

An agent the factory starts that is named there is asked on the card.
It is given the card: its title and words, its column, whose it is, its
labels and its review policy. It is also given what happened to it, what
was said on it, and what its work changed on a branch of its own (its
commits and git's summary; `mw board diff shop-12 --whole` shows all).

Its answer is said on the card as its own comment, under the one that
asked it. While it works, the Comments say it is typing. The factory's
own agents, of no project, such as an `assistant` added with `mw agent
add assistant`, are named on any project's card the same way.

From then on it follows what people say on the card: a comment that
names nobody is said to it as well. That lasts until the card is in its
finished column, somebody says `@assistant stop` (the Comments' *Stop
assistant*), or another agent is named, which is handed the conversation.
`mw board talking shop-12` says who follows a card.

Whether an agent named on a card follows it is the board's to say:
`follows` of its `std/cards`, `on` unless it is set `off`:

```sh
mw processes --all                 # the board's std/cards, by its id
mw apply --process <id> --param follows=off
```

What an agent says never starts a ring of agents. An agent that names
another hands the card to it, and between two comments by people each
agent is asked at most once by what agents say.

The agent acts on the card with this command, as itself: `board move`,
`board set` (its review policy too), `board give`, `board add` for a card
it splits off, and naming another agent. Each change is its own in the
card's history. What it is told is the words that ship,
`std/prompts/card.md`, or a project's own `prompts/card.md`.

### Who may ask an agent on a card

- **An agent acts only as far as it holds.** Where it may not do what it
  is asked, it is told so and says so in its answer. A change it asks for
  instead (`mw ask`) is told back on the card once somebody decides it.
- **Nobody gets by an agent what they do not hold.** Naming an agent
  gives it work, so it is asked only where it may read the card, and only
  by whoever holds everything it holds.
- **A refusal is said.** The factory says on the card why an agent that
  was named was not asked.

## Checking a worker’s log

A worker handing back a check attaches the log with the result and marks the lines that explain it.

```sh
mw record attach shop-12 check.log --says '717 passed, none failed' --mark 446='A still adds a row'
mw attachment <id> --marked
mw attachment <id> --lines 440-450
mw record comment shop-12 --line <id>:446 '@assistant Why does this row remain?'
```

Use the attachment id printed by the first command. Repeat `--mark` for other lines or ranges.
A named agent sees the line and its neighbours and answers under the question.
Use the same `--line` with `--resolve` or `--reopen`. Read the complete log with `mw attachment <id>`.

## Where a worker's questions and reports go

What an agent working a card has for a person is said on the card first:

- its question (`ask`);
- why the round left the card for a person (`blocked`, a check that
  failed, its rounds used up);
- what it reports of the work it did.

It is said there as the agent's own comment, naming the card's **lead**.
The lead is the agent that follows what is said on the card ([above](#talking-a-card-over-with-an-agent)),
else an agent the card is given to (`mw board give`), and nobody where
there is neither. Named, the lead is asked on the card as card talk asks
it, however lately it answered there, and its answer is said there.

```sh
mw record comment shop-12 @assistant keep an eye on this one
mw board move shop-12 ready
mw board history shop-12
```

```
shop-worker-1 said: @assistant I changed the till's rounding; the tests pass.
assistant said: Looks right. I moved the card on to review.
```

Nothing more goes once the card is acted on. That is when anybody but the
worker says something on the card, on it or in a reply there. It is also
when the card moves on: passed, merged, or moved by a person or the
fleet. An answer to a question is the answer, and the round goes on with
it.

Where nobody says anything there within the wait (an hour), it is said
where the fleet reports, with a link to the card. It names the lead, or
nobody where there is none:

```
@assistant shop-worker-1 reported on shop-12 (on the card, where nobody has answered in 1h):

I changed the till's rounding; the tests pass.
```

All of it is the stage's row (`asks_first`, `asks_wait`, `asks_then`,
`asks_lead`, [above](#where-a-workers-questions-go)). A card may say any
of it for itself, a field at a time, over its column's, as with a card's
own review policy. What neither says is the default.

```sh
mw record set shop-stages-1 asks_wait=4h          # every card worked here waits four hours
mw board set shop-12 asks_first=channel           # this one says it in the channel at once
mw board set shop-13 asks_wait=never              # this one waits on the card for good
mw board set shop-14 asks_then=nowhere asks_lead=off
mw board asks shop-12
```

```
what shop-12's worker asks or reports for a person (worked in work):
  asks_first  channel  this card's
  asks_wait   4h       its column's
  asks_then   channel  the default
  asks_lead   on       the default
  its lead is assistant, which follows its comments
```

`board asks` (`GET /api/board/items/<card>/asks`) says what applies to a
card, where each field came from, and who leads it now. A word a field
cannot be (`asks_wait=soon`) is passed over for the next one down, and
said there to be wrong. The row's and the card's are read as the card's
round begins.

- A question is said on the card by the fleet's telling, which also
  names whom `tells` gives (*A card that asks is told by naming*,
  [docs/chain.md](chain.md)); naming the lead first is what is added. A
  question asked of nobody is said where the fleet reports at once.
- With `asks_first: channel`, it is said there at once: by the worker
  itself, and by the stage where the card is left for a person. The lead
  is named under it (*shop-worker-1 reported on shop-12, as said here.*).
  A question is still put on the card, where the answer is taken.
- The wait is kept, on the conductor's clock. A daemon stopped while it
  waits takes it up where it was, hears what was said on the card meanwhile,
  and says what it says once (`std/asks`).
- Another agent's turn that a row of `segments` lays in the round
  (`std/turn`, *Look* above) says its answer the same way: on the card,
  naming the same lead, and in the channel after the same wait. What a
  worker's program was refused goes with its report.

## When the daemon is stopped in the middle

A daemon stopped while agents have cards (by `down`, by an upgrade, by
the machine going off) is started again and finds their turns in hand.
Three cells say what becomes of each. Unless one is changed, everything
goes on.

### An agent's `outlives`

`outlives` says whether the agent's program is tied to the daemon.

- `off`, the default: the program ends when the daemon does.
- `on`: the program is started by a wrapper of its own that the daemon
  only follows. What it prints goes to files in the daemon's data folder
  (`run/turn.<id>.*`), and how it ended is left there too.
- The next daemon reads what it said from the first line. It waits for
  the program where it is, or finds it finished and takes its answer.

**Safety.** Saying `on` takes `shell`, in a fleet's row and for an agent
made by hand alike (`mw agent add --outlives`). It lets a program loose
on this device with nobody watching. Saying `off` again takes no more
than changing the agent does. With `on`:

- The files are readable by whoever runs the daemon and nobody else.
  Every key and sign-in the turn was handed is taken out before they are
  written, as with anything a daemon writes down.
- The program is behind the wall it would have been behind, shown
  nothing more, and not told where those files are.
- Nothing it leaves there is believed further than what it prints: it is
  read as its answer, by the same rules.

### A stage's `after_restart`

`after_restart` says what becomes of work that was *cut off*: a turn
whose program ended with the daemon.

- `again`, the usual: the turn is taken again by its agent, asked again
  in the conversation it had, and the work goes on from there. For a
  review, each seat waiting for its reviewer goes on waiting, and nobody
  chooses again who looks. A seat called off because enough had decided
  chose neither, and is not asked again.
- `leave`: it is not begun again. The step that asked for it fails,
  saying the daemon was stopped while the agent had it, and that it was
  to be left. A card being worked stays in `doing`, one in review stays in
  `review`, and the channel is told why. Moved by a person, it is taken
  up as any card is.

An agent whose program outlives the daemon was not cut off, so its work
is taken up whatever `after_restart` says.

### `restarts`

`restarts` caps both. Each time a daemon starts and finds the same turn
in hand, it is counted on the turn. After more than the stage's
`restarts`, the turn is left as `leave` leaves it, and its program is
stopped if it was still going by itself. So something that brings the
daemon down every time it is tried does not go round forever.

### Timeouts and programs that went on

- A step's `timeout` still holds for a program that went on by itself.
  If that time has passed when the daemon is back and the program is
  still at work, it is stopped, and the step fails saying so. If it
  finished within its time, its answer is taken however long ago that was.
- A program that went on by itself and is gone without a word (killed
  outright with what kept it, or the machine was restarted) was cut off
  after all. `after_restart` applies: begun again, or left.
- A program that ended by itself, however badly, said how, and its turn
  ends as it would have with the daemon there.
- A program nobody asks for again (a person finished or stopped its card
  while the daemon was down) may finish, and is stopped when its time
  runs out. It moves nothing.

A copy of a factory (`up --from`) takes up nothing. Turns in hand in the
factory it was copied from are ended in the copy, saying so, and the
other factory's programs are not looked for.

### What is shown

- `agent.turn.started` says `again` (how many times now) and `taken_up`
  (whether its program had gone on by itself).
- `instance.stopped` says `why`: `asked`, `parent`, or `restarted` for
  one that keeps nothing and was over at a restart.
- The card's history has a line for it.
- `mw agent list` says of each agent whether it goes on without the
  daemon.

### `agent.task` in a blueprint of your own

A blueprint of your own says the same of a turn it asks for, with
`after_restart` and `restarts` of `agent.task`. The decision's `again`
is how many times it happened. A blueprint of your own that a stage
starts (a word of its own in `does`, or a `review` or `proposal` that is
not the one that ships) is started with what it was always given, and
not these two.

A daemon stopped while the agent has the task finds it in hand when it
starts again:

- With `after_restart: again`, the usual, the task goes on. The step
  waits for the same turn, which the agent takes again (or, where its
  program outlives the daemon, is found still at it or finished). It gets
  its answer as if nothing had happened. A step of an instance that keeps
  nothing, run again, is given that turn too, not a second one.
- With `after_restart: leave`, the step fails instead, as something not
  safe to retry.
- `restarts` is how many such stops at most before it is left, whatever
  was said (3). The step's `again` says how many there were.

With `channel`, the agent says its reply in that channel when it has
finished, as itself: the message is the agent's, not a notice from the
blueprint that asked. The blueprint needs `channels` as well as
`agents`. A channel that is not there fails the step before the agent is
asked anything.

A task that fails says nothing there: the step failed, and what is said
of that is the blueprint's to say. Without `channel`, what the agent said
is in the step's `reply` and nowhere else.

With `options`, the work may end more than one way, and the agent says
which. It is asked to end on a line `DECISION: <done | ask>`. The choice
is the step's `decision`, and the line is not part of `reply` or of what
is said in the channel.

An agent that chose nothing has not failed, as
with `agent.consult`: `decision` is null, and the blueprint treats that
as whichever it takes as usual.
