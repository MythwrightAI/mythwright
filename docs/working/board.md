# Cards on a board

This file covers what a card is and what happens to it outside the work a
fleet does: what a card can do beyond being moved (`std/cards`), why
nothing runs for an idle card, how a card's row and its events are kept in
step, the `moved` field, buttons pressed on a card, sending a card back,
what a card cost, assignees, kinds and parts, releases, pools, packages that bring in work
from a service, and the examples that ship. Read it before changing
`std/cards`, `std/board`, the board in `studio`, or anything that moves,
presses or counts a card. How the fleet works cards (stages, rounds,
reviews, segments and its tables) is in `fleet.md`.

## What a card is

- A card is a row of the board's table. **Nothing is started for a card
  nobody is working on**: not when it is added, not while it waits its
  turn, not while it waits in review for a person. What looks after cards
  is one instance per board (`std/cards`) and one per stage
  (`std/working` and the other stage texts), whose handlers take turns by
  the card (`turn:`, `crates/runs/src/turns.rs`).
- Anything either has to remember about a card between whiles is a `quiet`
  field of the card's row (`asker`, `taken`, `again`), never an instance
  per card and never per-card state in an instance. What exists for one
  card is the work in hand, only while it is in hand: a round, a review, a
  seat. `crates/api/tests/suite/rows.rs` checks that adding cards, and
  cards waiting their turn, start nothing.
- A record the daemon's own code reads by field is a model
  (`crates/typed/src/models.rs`). A new field of a card is one line there
  and one in `std/board`; a test says when they disagree.
- A card's own review policy (`seats`, `needed`, `picks`, `seating`,
  `decides`, `models::POLICY`) is model fields that are set by name, as
  what its board keeps beyond a card's own is (`Changes::more`, the
  route's top-level names and `fields`, `mw board set`), with what
  changing the card takes; unsaid is empty or 0, and read as nothing.
  What its review is then under, field by field and whose each is, is
  `GET /api/board/items/{id}/review` (`mw board review`, *Review:* in the
  card's form, the classic client's `src/cardreview.ts`); see `fleet.md`.
- A test that waits for a card to reach `doing` to know work began is
  waiting for its round (see `fleet.md`).

## Questions in a card's details

A fenced `decide` block asks the question above it, with the same choices
and answer rules as a message. A choice can include a Markdown picture,
such as `A ![Cover](a.png)`. Use `name: cover` to keep the block's id
when editing the question.

`mw board decide shop-1` lists the questions, answers and history.
`mw board decide shop-1 cover 2` chooses the second option.
An agent may comment with `mw board decide shop-1 cover --comment "Try B"`
even when only people may choose.

The factory journal keeps each answer in `card_decided` with its
`board.item.decided` event and the author's inbox line. Choosing leaves
the details, column and review unchanged.

## A column's colour

- A board's column is drawn in the colour of its `status` option, as any
  choice's option is (`typed::hues`, the classic client's `src/hues.ts`; `data.md` and
  `client-tables.md`): there is no second colour path. `std/board` (23)
  declares the columns that ship in colours that read as progress
  (`behaviours::board::COLUMN_HUES`: backlog grey, ready yellow, doing blue,
  review purple, done green), of those it offers; a column somebody adds
  has none and is drawn in the colour its word comes to until given one.
- Whoever may change the board's cards and a table's columns (`board:write`
  and `columns`) chooses another (`colours_chosen`), which stands over the
  declared one and is kept when the board is declared again: by the board's
  door (`POST /api/board/{project}/columns` with `colours`,
  `mw board columns <project> --colour done=green`, `done=declared` to let
  it go; `studio::board::hued`, every word checked by
  `typed::hues::columns_chosen`, refused naming the column), by the option's
  colour menu in the client, or by `mw table column`. `GET /api/board/{project}`
  says each column's colour (`colours`, of those drawn in one).
- The board's settings file says them beside its columns (`colours = { ... }`,
  left to right): applied, a column is drawn as it says and one it leaves
  out as its board declares; a file that says no `colours` changes none
  (`settings::kept`, `colours_wanted`).
- A board made before is given the declared colours of what it offers as
  the daemon starts (`Collections::grow`, `coloured` of `collection.grown`,
  with no note in the project's channel), where its `status` says none;
  nothing else of it changes. `crates/api/tests/suite/hued.rs`.

## When a card was made and last edited

- A card has what every row has (`data.md`, *What every row has that
  nobody writes*): `created`, `created_by`, `edited`, `edited_by` on the
  board's items as on any record. A move, a press and something said on it
  are when it was last edited; what `std/cards` and the stages keep on it
  for themselves (`quiet`) is not. The board's view shows them on its cards'
  faces as quiet lines where its `stamps` say (`client-tables.md`).

## What a card waits on and what it fixes

- A card's `after` (the cards it waits on; **Waits on** in its form) and
  `fixes` (the cards it is a fix for; **Fixes**) are relations to the
  board's own cards, `records` of `board` (`behaviours::board::fields`):
  a list of card ids, as they were when they were lists of words (one
  that names no card is kept as nothing, as any relation's is, and a
  change from nothing to a list of none is no change), so everything
  that reads them (`std/cards` and the fleet's waiting, a
  plan's `tickets.placed`, the merge train's and `std/merge`'s fixer,
  `card.fixed` in `merge_each`, the Order view) reads what it always read.
  A card named there is checked as any relation is: it has to be on the
  board when it is named (`Collections::pointed`), and whoever names it has
  to be able to read the board (`may_name`); one since taken away goes on
  being named. `crates/api/tests/suite/cardsnamed.rs`.
- **A card's dependencies** (card 726, Notion's Dependencies): `after` is
  named back by `blocking` (**Blocking** in its form), each the other's
  `reverse`, `after` the one that `depends` (`typed::depends`; `std/board`
  21). The daemon keeps the two in step for any table whose relations to
  itself have reverses, in the write that changes either
  (`studio::depended`, called by `Collections::save_also` inside the
  journal's write): each other row is read in that transaction, given or
  stripped of the row's id, written, and said (`board.item.updated` /
  `record.updated` with `changed: [blocking]`, so its history says *now
  blocks …*), all in one `Journal::write`. A write that does not say it
  changed such a field (a move, a press, `Collections::put`) keeps what the
  row holds there now, which a reverse may have changed since the writer
  read it. A change that would close a ring (a card waiting, through what
  it waits on, on itself) is refused with nothing written, the ring said
  (`depends::ring`, with cases in the studio suite's `depends.rs`). A card
  taken away is left named where it was, as any relation's is, and given
  back from the Trash both sides are whole again.
- **A card in the Trash is waited on by nobody** (card 1342). Named there
  still, it is read as gone by everything that reads what a card waits on
  (`board.after`, `Board::blocking`, `Board::left`, the client's
  `blockersOf`), so taking it away frees what waited on it: `std/cards`
  looks again at this board's cards that said they wait on it
  (`taken_away`), those of other boards are told `after.again`, and a
  board that frees cards to Ready moves those of its Backlog that wait on
  nothing else, saying *nothing it waited on is left: the last went to the
  Trash* (`Board::remove` in `board/removed.rs`, `FREED_TRASHED`). Freeing
  rather than a mark that it waits on a removed card is by the rules
  already there: a gone card blocked nothing in any of those readers, and
  the Trash is where a thing is left out of everything that reads what it
  belonged to (`data.md`); only the bot's move to Ready had not been asked.
  What answers the delete says the cards not done that waited on it as the
  asker may read them (`waited`) and how many more they may not
  (`unseen`). Given back, every card that names it is told `after.again`
  (`Board::given_back`, from the Trash's restore route), so one that says
  what it waits for says it again; it is blocked again, and one freed to
  Ready meanwhile waits for it when the round asks. Both are second writes
  after the one that moves the card, as a move's are, each its own write
  with its event. The delete is answered once what it frees is moved
  (card 1359), and `waited` says each where it is then: left to a task
  after the answer, the board was read again whenever the task ran, so a
  `freed` chosen after the delete was answered moved a card the delete had
  left. A daemon stopped between frees them as it starts (`unsaid`, which
  looks at the board's rows put in the Trash since about the stop,
  `projects::trashed::records_since`), and needs no event of it.
  API suite `trashedwaits.rs`.
- **`mw board remove <card>`** (card 1341) is the client's Remove from
  the command line: `DELETE /api/board/items/{id}?in_hand=refuse`, refused
  with a sentence where an agent's turn on the card is running
  (`Agents::holding_card`: who, what it does there, and to move the card
  out of its column first, which calls its round off). `allow`, the usual,
  is what the client asks: a card taken away mid-round has its round
  called off by its stage (`unboarded`). CLI suite `unboarded.rs`.
- **Waiting on a card of another board** (card 1079): `after` may name a
  card of another project's board, where whoever names it may read that
  board (and that card, `may_read_row`) as well as change this one
  (`Collections::may_name_elsewhere`, asked before `pointed`, which takes
  such a card as there). One they may not read and one that is not there
  are refused in the same words, with nothing written.
  - **Only the waiting card keeps the link.** The other card's `blocking`
    is never written: the two cards' rows are in two projects' journals
    wherever those keep their records, and one write is one transaction of
    one database (`journal.md`, *A write is one journal's*). What waits on
    a card from other boards is read as it is asked for
    (`Collections::waiting_elsewhere`, `Board::across`,
    `GET /api/board/items/{id}/across`), as Linked entries are; a card the
    reader may not read is `{ "hidden": true }`, never its id, title or
    column.
  - **Nothing of a card the reader may not read** (card 1119; an id names
    its project). Every door that hands a board's rows to somebody takes
    out of `after` and `blocking` each card of another board they may not
    read (as its row is read; one taken away, as its board is) and says how
    many by field in the row's `withheld` (`studio::withheld`,
    `Collections::withhold`, one answer asking each card once): a record
    read, a table's records, the rows a window at a time (and `around`,
    `ids`), the board, its lanes and a column of them, a card read, added
    or changed, and what is counted of a view gathered by Waits on, whose
    band of such a card is left out and counted (`withheld`). The client
    draws each as *A card you cannot read*, with nothing to press or
    remove (`RelationPick`'s `withheld`, `Shown`'s). A write of `after` by
    somebody who may not read one keeps it, named once
    (`Collections::kept_unseen`, in `Board::change`): taking one out is only
    for whoever may read it. A history is one text for every reader, so
    every line says a card of another board only as `a card of another
    board` (`typed::depends::ELSEWHERE`): a change of what a card waits on
    (`became::called`), a move begun while blocked and a move refused, a
    ring dropped on a restore (whose `dropped` names only this board's),
    and what a card waits for (`board.after`'s `says`, `card.waiting`;
    its `left` names only this board's). The `was` and `now` of an event of
    such a change carry each as `elsewhere:<n>` (`depends::unnamed`, in
    `typed::changed::carry`), and `after.again` names only the card to be
    looked at. Search hands no field's value; a filter by such an id
    answers only whether a card the reader may read names it. API suite
    `hiddenacross.rs`; client `hiddenacross.mjs`.
  - **What every card waits on** is held in memory (`studio::across`),
    read from every board the first time it is asked for, and kept by each
    write that may change it (`across::may_change`, `across::keep` in the
    write's `once_kept`). Every such write takes one turn for the whole
    factory first (`Collections::holding_across`), after the record's own
    turn and never before one: so a ring across boards is walked
    (`depended::in_step`, a card of another file followed by what it was
    last kept to wait on) with nothing changing under it. A card taken
    away is let go of under the same turn (`Board::remove`); a card given
    back from the Trash takes it too, and leaves out of what it waits on
    any card that would wait on it in a ring by now
    (`depended::unringed`, `let_go`), said in its history in the write
    that gives it back (`board.item.unringed`).
  - **Moved, or taken away**, a card's waiters on other boards are told
    `after.again` in their own projects' journals once the move is kept
    (`Board::came_to`, `tell_elsewhere`). That is a second write: a daemon
    stopped between the two leaves it unsaid, which the look `std/cards`
    takes at every card that says it waits as it comes up holds, and
    `Board::settle` says it again of each card written about when the
    daemon stopped.
  - **Who reads it**: `board.after` (what the fleet's round waits for,
    `after.clear`) and `blocked_start` (`Board::blocking`) take a card of
    another board as waited on until it is in its own board's last column.
    What reads only its own board's, and says so: a plan's
    `tickets.placed` (it names the cards it makes), the Order view (a card
    it waits on that is not on the board is placed by the rest), the merge
    train and `std/merge`'s fixer (they read `fixes`, which names only the
    board's own), `board.held` and `board.came`'s `holds` (cards of the
    same board; one of another is told by `after.again`).
  - **A card freed** (`freed` on the board's `after`, `typed::depends::Freed`:
    `stays`, the usual, or `ready`, with who chose it): once the last card a
    card waits on comes to its own board's last column (or goes to the
    Trash, card 1342), a card of a board that says `ready`, in Backlog (or the board's first column,
    `depends::freed_from`), is moved to Ready by the factory's bot as whoever
    chose it, asked again each time (`Board::free`, `FREED_BY` as its
    `through`, so its history says the bot moved it and why). It is moved
    before the move that freed it is answered, so the board is read as it
    was at that move: a `freed` chosen after the answer decides only later
    moves (card 1361). Every caller of a move waits for it (the routes, a
    told line's press, the application project's merge card and the
    `board.move` action), since none holds a turn there. Where they are
    nobody any more or may not move it, it stays and its history says why
    (`board.item.stays`). A move done and a card taken away free their
    cards the same way (`Board::frees`): one whose move fails (a card it
    also waits on could not be read, its board's store not answering) stays
    and says why in its history (*it could not be moved: …*), and the cards
    after it are freed all the same; a move once stopped at the first that
    failed. Chosen with `PATCH …/fields/after` `{ "freed": … }`,
    `mw table column <project> board after --freed ready`, the board's file
    (`freed`) or the Dependencies part of its Tools panel; said in Ready's
    rules (`served::rules`). API suite `waitsacross.rs`; client
    `waitsacross.mjs`.
- A board from before `blocking` is given it as the daemon starts
  (`Collections::grow` pairs `after` with it and fills it from what each
  card waits on, in the grow's write, `paired` of `collection.grown`); a
  table declared again with a reverse it lacked is filled the same way
  (`added::carry`). Any other table turns its own on (**Dependencies** in
  its Tools panel; `POST …/fields` with `kind: dependencies`): two added
  columns, **Blocked by** and **Blocking**, refused for a table kept
  outside the factory's database or a model's; one of them taken away
  takes the other with it.
- **Moving a blocked card to `doing`** (`typed::depends::BEGUN`), by any
  door (the client, `mw`, the bot, `board.move`): `Board::moved` reads
  what it waits on that is not in the board's last column, and goes as the
  board's setting says (`blocked_start` on `after`, `Start`; default
  `allow`). `allow` and `warn` move it and say `board.item.blocked` in the
  move's write (a history line, *moved it to doing while it waits on …*);
  `warn` is the client's to ask first. `refuse` refuses it with a sentence
  naming the blockers. The fleet is unchanged: a round already waits for
  what a card waits on before it takes it (`after.clear`, below), so it
  never moves a blocked card and needs no new version for `refuse`; under
  `allow` a person may still begin one by hand while the fleet waits.
- A board made while the two were lists is made to name its cards as the
  daemon starts (`Collections::grow`: a `list` its declaration now says is
  `records`, never one a person added), where every word its rows hold is
  written as a card's id (`windowed::is_record_id`), in the write that
  says `collection.grown` with `retyped`. Where one is not, the field is
  left a list and that is said once in the project's channel
  (`setup::grown::LEFT`), and a start after it is put right makes it a
  relation. No migration step: the table's row is all that changes.
- In the form the review fields a card leaves empty say what applies
  instead and where that comes from (`1, the column's`, `2, by default`),
  from what `mw board review` reads (`GET /api/board/items/{id}/review`,
  the classic client's `src/cardfields.ts`).

## What a card can do beyond being moved

- That is not in `studio::board`. It is `std/cards`, one instance per
  board, over `record.commented` and the board's own field `question`
  (declared by `std/board`, not the model; `quiet`, so setting it is not a
  history line). The daemon only knows that something was said on a record
  (`Records::comment`).
- Talking a card over with an agent named in its comments is not a handler:
  the agents' listener asks it (`agents::carded`; `inbox.md`, *An agent
  talked with on a card*), reading two of `std/cards`' params, `follows`
  (whether an agent named follows the card, `on` by default) and `done`.
  Changing them is applying the board's `std/cards` again with them
  changed (`mw apply --process <id> --param follows=off`,
  `POST /api/processes/{id}/apply` with `params`, each over what it had),
  read from the next comment; beside them it takes `history` (30) and
  `comments` (40), how much of a card an agent asked on it is shown.
- `std/cards` says its events by its own word (`cards::SAYS`), whoever
  began the board (decision 0060, `runner::declared`). An event it comes to
  say is added there, or a board begun by a small key is silent about it.
  - Only of the project's own board: applied by its name with no key, and
    started by nothing. A second one, or one under another key alone, is
    silent unless whoever applied it holds `emit`.
  - Applied by hand, or with a setting somebody changed by hand, it says
    only what they may. So a small key that changes `follows` silences its
    board until the board is applied again.
  - Refused, it says so on the card and on those that wait on it, once, with
    what mends it (`cards::tell`, from version 10), and its run fails. The
    part of a second board writes nothing on a card.
  - An answer is said before its question is taken off the card (from
    version 10), so one that is refused leaves the question standing.
  - 10 was raced against 9 (the API suite's `cardsraced.rs`) on a card that is
    freed, one that is answered and one that a person passes. The rows, the
    events, the histories and what the worker was told are the same, in as many
    runs and steps. Only the order differs: 10 says `card.freed` and
    `card.answered` before it empties the row, and 9 after.
- A new thing a card can do starts as a handler in `std/cards` that says
  `turn` by the card. What the handler decides is a block
  (`studio::cards`: `board.came`, `board.said`, `board.waits`,
  `board.after`): a function of the row and what was said, with a table of
  cases, handed the columns it distinguishes and naming none.
- `std/cards` remembers nothing in its instance, since what an instance
  remembers is gone when another takes its place and what is asked before
  it listens is not heard. A card asked whether it may begin, and told no,
  records what it waits for on its own row (`studio::cards`: `waiting_for`
  writes it, `waits_on_others` reads it, `board.held` lists such cards).
  `first` in `std/cards` looks again at each card that says it waits on
  others when it starts; nothing waits on having been asked. A card looked
  at again (`after.again`) is told nothing is left only if it says it
  waits; one asked (`after.asked`) is always answered, so two cards
  finished at once free a card that names both exactly once.
- As the daemon starts, what a silent board left is found by the rows
  (`studio::unsaid`, once a start for each project). A card that says it
  waits and names nobody any more is looked at again (`work::cards::held`).
  One in Ready that names cards, says nothing of a wait and was taken by
  nobody is asked for (`after.asked`). A stage told twice that a card may
  begin begins it once.
- A card counts how many times it was sent back from review (`rounds`,
  counted by `std/cards` on the move and kept on the card). Whatever caps
  a loop between agents reads that and ends by leaving the card to a
  person: a loop between two agents always has a number in it. A move
  that sends a card back for something other than a verdict on its work
  says so (`uncounted` of `board.move`, said on `board.item.moved`, read
  by `board.came`) and is not counted; the only one is a card going back
  to be brought up to date (`fleet.md`, *Reviews and councils*), which
  has a cap of its own. Something new that sends a card back and is no
  verdict says `uncounted`, and is bounded where it is kept.
- **An agent's own move has a card worked again no more often than its
  stage's `rounds` with its own `given`** (card 1992). `review.owed` alone
  asked it before, so an agent that moved a left card had it worked with
  no end. An agent's own move is one it makes itself, from outside too, or
  a step that carries its decision (`decided`); a stage's own step is not,
  whoever applied it.
  - The board refuses it in `Board::may_move` and in the move
    (`board/rounds.rs`), by `work::putback::PutBack::asked`, with cases.
    Only an agent's own move reads the project's rows for that.
  - What it goes by is `put_back`, a model field only the board writes, in
    the write of the move itself. So a second move is asked by the first
    one, before `std/cards` has heard of either.
  - `put_back` is a list of lines in the order things came to be. One for
    each column says how often the card was taken back from it, and
    whether an agent did that last (`2 agent review`). One says how often
    an agent had it worked again before it was looked over (`1 again`).
  - `rounds` of the row is read too, for a card from before `put_back`:
    in the column it is looked over in, and past it while `put_back` has
    no line for that column. Before that column it is not read: in the
    last round a card may have, it equals the number and nothing is wrong.
  - A card put back before it was looked over is said `uncounted`, so its
    first review is still asked for. `came` heeds that by hand too.
  - An agent's own change of `rounds` is refused (`Board::change`). A
    person's clears `put_back`, which would outlive what they said.
  - An automation that sets `rounds` is refused where an agent wrote any
    of its cells, as it is saved and again before it acts
    (`Board::may_set`). A person's acts.
  - A card its board frees (`FREED_BY`) is asked as an agent's own move
    where `put_back` says anything of it.
  - A card an agent routes back while it rides a merge train is asked and
    counted at the route (`Board::routed`), in one write with
    `card.routed`. Past the number the route is refused and nothing said.
  - Until the card is moved its line says so (`2 routed review`). The
    train's own move back counts nothing more. A move another way, or a
    later route, takes back what was counted.
  - Not held: a step that carries no decision counts as a stage's,
    whoever applied the blueprint it is of.
- **One card is given more rounds than its stage allows by a move that
  says so** (card 485): `give` of the move, through every door (the
  route's `give`, `mw board move --give N`, the bot's `board move`,
  `give` of `board.move`, *Send back* in the drawer where its rounds are
  used up, and a person's Fail of a card a message lists, `told::press`
  over `Board::rounds_lacked`: as many as it lacks to go round once more;
  an agent's Fail gives none, and is refused past the limit). Only a person may give more rounds. The board refuses a positive
  `give` from an agent or a step carrying an agent's decision, before writing any accompanying edit. The board
  writes, in the move's write, how many it was given all told and the
  words it was last sent back with (`given`, `sent`: model fields only
  the board writes, `work::cards::sending`, with cases); a give-move that
  says something says that alone, and keeps it as `sent` (card 1696); one
  that says nothing says what `sent` held, so whoever works it is told
  something (`Moved` carries it, `work.turn` reads it as any note). The move says `given` (a history line), and `board.came`
  counts no move that gives. `review.owed` leaves a card only after
  `rounds` plus its own `given`. A give-move redone after a stop finds
  the card moved already and gives nothing twice. The client offers it
  where a card has been sent back as often as its stage's row says,
  beside what it was given (`roundsLacked` in the classic client's `src/sentback.ts`). Not
  held: a stage that works cards caps its own retries (`given_again`) by
  `rounds` alone.

## A card's row and its events

- **The row is what is so.** A row may exist whose event was never
  emitted: in a journal an earlier version wrote (it wrote, then emitted,
  and a stop could fall between), or for a board not kept in the database.
  The two are reconciled after the daemon starts by the board itself
  (`Board::settle` in `crates/studio/src/unsaid.rs`, called as
  `board.settle` by a working stage's step `owed` as it starts, and by
  `started` and `first` in `std/cards`).
- A card whose row is in another column than it was last said to be in
  has that move emitted then, late (`late` on `board.item.moved`), by the
  system. From there it is a move like any other, heard once by whatever
  would have heard it. It is done under the record's turn, so a move in
  progress is seen whole or not at all, and it is idempotent. A card added
  with nobody told is emitted the same way (`late` on
  `board.item.created`).
- **Nothing judges a card by what its row looks like.** What was said with
  a move is on the row, written with the move (`models::Moved`), and is
  emitted with a late move; who made it is not known beyond the kind of
  actor. A board with no history of its cards' moves, and nothing said of
  late, is left alone.
- A board is settled once per daemon start however many stages ask
  (`Board::settle` keeps which in memory), looking closely only at rows
  written since a minute before the journal's last event before this
  start. `started` in `std/cards` also asks again each card that says it
  waits on others.
- Something new that is written and then emitted, which something waits to
  hear, is reconciled the same way: from what was emitted, never from what
  the row looks like.
- **A record's row and its event are one write** where its table is kept
  in the journal's database (`studio::whole`: `Say`,
  `Collections::add_saying`, `put_saying`, `remove_saying`, which the
  board and `Records` write through). A history line is written with its
  event and the keeper's place the same way (`Collections::note`). Tables
  kept as files, by a store service, or as documents are still written
  then emitted. A test that wants a row written and never emitted plants
  it as an earlier journal would (`moved_and_not_said`,
  `added_and_not_said` in the API suite's `late.rs`).
- `rows.read`'s `count` is how many rows the table has, whatever `saying`
  asked. Whether any row matches is `steps.<id>.out.those[0] == null`.

## How a card came to be where it is

- A card's row says how it came to be in its column, in the write that
  puts it there (`moved`, a model field only the board writes,
  `Board::moved`): the column it came from, the kind of actor, what was
  said as it was moved, and how many times it has been moved.
- What is done with a card that arrived is decided from that, never from
  which handler heard the move first. The count tells one move from the
  next for whatever must say which it has taken up. A board whose own
  blueprint keeps something else under that name is left with it.
- A round that begins writes which move it was told of
  (`again: [heard, n]`). A card in hand is owed a round for being sent
  back where its row says it was moved there by a move no round has been
  told of; `back` in `std/working` only asks for the card's turn. Rows an
  earlier version left (`again: [back, words]`, `[said, words]`) are read
  as meant.

## Buttons pressed on a card

- What a column offers to press on a card is the rows of a table that is
  an action's (`studio::models::ACTION`, read by `kernel::pressed::Action`)
  and sits beside the board: a fleet's `actions`, which starts empty. The
  board finds it by model and `beside`, never by name; nothing in Rust
  goes by a column's or action's name.
- **Pressing is one door, `Board::press`** (`crates/studio/src/pressed.rs`):
  the route (`POST /api/board/items/{id}/press`), `mw board press`, the
  bot's `board press` and a step's `board.press` all go through it, as
  whoever presses (a key as the key, a step as whoever applied it, never
  whoever applied the fleet). It checks what the row says (`who`,
  `scope`) beside `board:write`, and writes the press on the card's row
  (`pressed`, a field only the board writes) in the write that emits
  `board.item.pressed`.
- Whether a card is held is asked by the stage of its column before it
  begins anything, inside the block it already calls (`work.due`,
  `review.owed`, `work.owed` answer `held`, over `deciding::pressed::held`:
  a function of the rows the arrangement hands each stage as `actions`,
  the card's presses and its move count). A hold is emitted once per
  arrival and kept on the row (`board.hold`, `board.item.held`); the fleet
  tells of it (`held` of `std/told`). The press that frees a card emits
  `released`, which a stage hears as the card arriving (`pressed`).
- Something new a stage begins for a card checks the hold in its block;
  something new that presses goes through `Board::press`. What a press or
  a move follows from is said in its write, never before it: a card
  passed from a told line is approved (`card.approved`) in the write of
  the press (`Board::press` with an `Approval`) or of the move
  (`Board::move_approved`), or alone in its turn where nothing follows
  (`Board::approve`); everything either asks is asked in the card's turn
  before that write, and a card no longer where the approval saw it (in
  another column, or moved since) is refused with nothing written
  (`studio::board::approved`). Stopped anywhere, a card is approved and
  pressed or moved, or neither (`passedwhole.rs` in the API suite).

## Cards added in the client

- No column has a `+`. Adding a card is the board's own action: *Add
  card*, in a group at the right of the row the board's views are on
  (`.board-acts` in `board.tsx`), where whatever else a board comes to
  offer goes beside it. It opens a new card's form in the drawer
  (the classic client's `src/views/newcard.tsx`), standing in the board's first column
  until another is chosen there. There is no setting for it and nothing
  is written in a column itself: a project that wants a `+`
  on its columns or another way of adding has its code changed.
- The *Add a card* of the board's Details (the last tab of the Tools
  panel beside it, which has the gear's place) opens the same form where the view is laid
  out as a board. Laid out as a table, list, gallery or order it still
  writes a title in place (`NewCard` in `board.tsx`, `onAdd` of the
  table).
- The views and the actions share one row (`.view-bar` in `table.css`),
  which wraps upward: with more views than fit beside the actions, the
  views take a whole line under them and the row of tabs scrolls
  sideways there (wheel, trackpad, touch), the button that adds a view
  at its end; the actions do not move. The view being looked at is kept in
  sight in that row (`reveal` in `views/sideways.ts`, called by
  `ViewTabs`): as the page opens and as the row changes width, at once;
  as a tab changes width (the one chosen drawn bolder), on to it;
  as another is chosen or one is added, gliding there where motion is not
  asked to be less. Only the row moves. On a phone the views are always
  under the actions.
- The form's inputs are a card's own form's, one component
  (the classic client's `src/views/cardinputs.tsx`), so a field a card's form gains is
  there for a card being added too. What it sends is worked out in
  the classic client's `src/newcard.ts`, with cases.
- Nothing is said to the board until Add is pressed: Cancel, Escape and
  the drawer's button add nothing. What is written is kept with the
  drawer by its tab (`useKept`), so it is back when the tab is; a form put
  away by itself keeps nothing.
- Adding takes the title, details, column, labels and what else the board
  keeps of a card (`fields`); the assignee and the day are a card's own,
  which `POST /board/<project>/items` takes none of, so they are given
  the card in a change right after. A refused assignee is said and the
  card is there all the same.
- An added card is drawn at the foot of its column from what adding
  answered, before the board is read again. A word that it moved that came
  before the answer (a fleet takes a card on from Ready within a few
  milliseconds) is put on it only once it has been seen where it was
  added, so that it slides on from there (`placed` in
  the classic client's `src/cardsmoved.ts`) and never appears where it was taken.
  `addcard.mjs` checks both, and the head with few views and with many.
- Whoever does not hold `board:write` is not offered *Add card*, and the
  form, reached from the Details, is closed and says what adding takes.

## A board read a column's window at a time

- **A long column shows its newest cards, with Show more at its foot.** `GET
  /api/board/{project}?first=50` answers each column's first fifty cards in the order the column
  shows them (`sort`, the whole view's; `lanes`, each column's own), with for each column how many
  cards it has, the order it was read in and a cursor to read on (`windows`); and of the cards
  left out, those part of another (`rest`) and what the cards answered are part of
  (`called`), so a card's face says its parts of the whole board (`api::routes::lanes`). `GET
  /api/board/{project}/columns/{column}/cards?sort=&after=` answers the next window of one column,
  read by the column's index alone (`Board::column`). Which cards come first, their places and the
  cursors are `windowed::lane`, with cases in the `windowed` suite; the routes' are the API
  suite's `boardwindows.rs`.
- A column longer than its first window, shown as placed, is shown from where cards arrive, the
  last put there first (`arrived`, `Lane::shown`, `shownAs` in the classic client's `src/longcolumns.ts`): a move
  puts a card at a column's foot, so in Done what was finished last is at the top, a card moved
  there appears at the top, and more is read on at the foot. A card let go in such a column is
  placed by the order it is shown in (`dropBefore`). A column in an order of its own (newest
  first, priority, due) is read in it.
- A column's count in its head is always every card it has, counted as words of cards come
  (`counting`: a card added, moved in or out, or taken away, whose word says the column it was
  in, `status` of `board.item.removed`). A card read again where it is not in hand is put in
  where it was added or moved there, and left out where it was changed among those not read.
- `GET /api/board/items/{id}` reads one card as the board lists it, by whoever may read the
  board: what the page reads of a card it heard was changed, and of a card it was asked to open
  that it has not read.
- Search, a filter of the whole view or of a column, bands and every other layout read the board
  whole (`client-tables.md`). What a card's form offers to name (Part of, Waits on) and the labels
  it offers are of the cards in hand, as a large table's relation pickers are; a card's own
  parts are read by the form from the daemon as before (`Board::parts`). Export reads every card
  when it is pressed (`every` of `TableActs`).

## Cards moved by people

- A card somebody puts straight into `doing` is theirs: the working stage
  takes up again only a card it had taken (`taken` on the row is its own
  column), so a person's card asks for no turn and no agent is asked
  (`crates/api/tests/suite/byhand.rs`). This is how work done outside the
  fleet shows in hand on its board. `ready` and `review` are the fleet's
  whoever puts a card there.
- A card somebody moves out of `doing` while its agent works on it has its
  round stopped where the stage's row says `moved_away: stop` (the
  default). See `fleet.md`, *Rounds*.
- A card is moved by keys as by a drag: `m` then a column's letter or
  place, to the column's foot, several at once where `x` chose them
  (`views/boardkeys.tsx`); `a` gives it from a menu of whom its drawer
  offers. *Keys everywhere* in `client.md` has the rest.

## Columns a gate guards

- A row of a project's `segments` that says `guards` is a gate on that
  column (the `guard` model, `typed::guards`). A move or add that takes a
  card from before it to it or past it is refused, by the board's order
  of columns (`kernel::guarded`, with cases). Nothing knows a column by
  its name.
- It passes three ways. The step that went through the row's stage's
  list to its end says so (`listed` of `board.move`), believed only of the
  blueprints the daemon names (`lists_gone_through_by`: the shipped round
  and review stage). A mover the row's `who` names passes, said as
  `let_past` with the row's `because`. A closing the row's `closes` names
  passes too.
- A row may say `requires` as well, or alone: fields that must be written on the card, each with an optional
  least length (`body:40`, `work::guarded::Required`). It is asked first, of everybody, with no way past but a
  closing in `closes` (`lacks`). A row with `requires` and neither a `stage` nor a `who` is no gate (`gates`):
  it refuses nothing else, and the conductor starts no checker for it.
- What a card lacks is told to whoever moved it and kept among the card's comments, said by the factory
  (`Board::keep_refused`): who moved it, where it stays and what is missing. It is said once until something is said
  on the card or it moves. A row with `unsaid` on keeps none, and a card refused as it is added has nowhere to keep it.
- What is read is the card as the move would leave it: a change and a move in one request are asked together
  (`may_move`, over `Changes::cells`), so details may be written with the move.
- What moves cards by itself meets the same refusal. A card freed stays, with why in its history
  (`board.item.stays`); `build.start` moves the others and says which were `refused`; a blueprint's step fails
  with the sentence. Merge fixes, plans and milestones write a body of their own.
- `std/fleet` lays in what its `segments` says as it is first made. Only `std/project`'s fleet row hands it one
  (`tables::first_segments`), so a fleet applied again, and every project there was, keeps the rows it has.
- It is safety, not policy: the cells are the row's, read at every move,
  and the refusal is the row's `refused` with its holes filled. It is
  asked in the move's turn (`moved_here`), in `may_move` before a change
  is written, and as a card is added. A project with no such row reads its
  tables once and is held to nothing.
- The fallback is the conductor's (`std/conductor` 7, `conducting::ready`):
  while a row guards a column, the project's conductor applies the checker
  the rows name in `ready` (`std/ready` where they name none) as itself,
  under `ready-<name>`, holding beside its own only `CHECKING_SCOPES`. It is
  asked again whenever the project's fleet is arranged, and stops a checker
  no row names. `std/ready` puts back a card whose gate did not pass on the
  commit the round said with its hand-on (`commit` of `board.move`), says
  who let one by, and leaves one for a person after the row's `rounds`.
- A project's own round passes no gate by being its own: its step's
  `listed` is not believed. What is not kept out is a blueprint of the
  program's own applied by hand for a card: it goes through the stage's
  list, the gate included, so its hand-on is what the gate allows.

## Sending a card back

- Where a card that is sent back goes is said by a row, and nothing else
  names the column: `fail` of the reviewing stage (`doing` where the row
  says none).
- The client's Send back reads the rows about the board's columns (a
  table that sits beside the board and says `about`; the project's
  `stages` by name only for a fleet from an earlier version:
  `sendingBack`) and sends the card where the row about its column says
  (`backTo` in the classic client's `src/sentback.ts`, drawn by `views/sendback.tsx`). Only
  where no stage has the column, or it names none, is it `review` to
  `doing`.
- A card sent to the column it is worked from arrives like any card, and
  its row says it was worked from there before (`work.turn`: given to its
  agent again, told what was said). It is counted, by anyone, where it is
  put from `review` into an earlier column (`before` of
  `studio::cards::Columns`, read by `board.came`; `std/cards` hears a
  move out of `review` for that).
- Not checked: `std/cards` names `review` and `doing` itself, so a card
  sent back from another column to anywhere but `doing` is not counted on
  its row; the sending stage still counts its own verdicts (`back` in
  `std/reviewing`), which caps the loop.
- A card a person moves from a reviewing stage's column to its `pass`
  column is passed, and where the row merges its branch is merged for them
  (`by_hand`, `std/pass-by-hand`; `fleet.md`, *Reviews and councils*).
  Nothing in the client or `mw` merges: the move is the pass, whichever
  door makes it.
- **Handing back a log.** Give the result and mark the lines that show it when attaching a check to a card.
  For example, `mw record attach shop-1 check.log --says "717 passed, none failed" --mark 446="A still adds a row"`.
  Read it with `mw attachment <id> --marked`, open a fold with `--lines 440-450`, or omit both for the raw log.
  Ask on any line with `mw record comment shop-1 --line <id>:446 "@worker Why did this change?"`.
  The agent sees the neighbouring lines and answers under the question. Use the same line with `--resolve` or `--reopen`.
- **A card in review reads as a pull request** (card 921; the owner, 2026-12-04). At the top of a card's Details
  (`views/cardwork.tsx`, cut up by the classic client's `src/worked.ts` with its cases): where it waits on a person (the review route's
  `person`: in the column its stage reviews, with nobody of the role or no seat; or left there for a person), *Waiting on
  you to review* with how much its work changed and Approve beside Send back, Approve being the same move to the row's
  `pass` (the route's `pass` and `by_hand`), so it merges where the row says so; then each hand-back of its worker
  (what `std/asks` said on the card for it, every round's, the latest first) as one line, as an attachment is in its
  tab: who handed it back, the first thing it says it did and when (card 1038; the owner, 2026-12-06: "it should just be
  an attachment ... that I can read in its own space"). Pressed, or Enter on it, it opens over the window as an
  attachment does (`views/handback.tsx`, in the viewer's look and keys): its worker's pictures of that round first, then
  its three parts (What I did, How I checked it, What is left / what I need from you: what `lane-round.md` and
  `turn/told.md` ask for) each under its name where it has them, as it came otherwise; the arrows, the buttons at its
  sides and the strip at its foot step between hand-backs, Escape gives the keyboard back to its line, and on a phone it
  has the whole screen. Its words are nowhere in Details. Then one line of its code, which leads to its Version
  control (below); then the card's own fields. What a worker hands back is
  said on the card by its round as the worker's own comment wherever its stage says it first on the card (`asks_first:
  card`, the default; `std/asks`), and is drawn among Comments as said, not asked; a stage that says it in the channel
  first says it there alone, as it always did. `mw board review <card>` says the
  hand-back and what the work changed, and `mw board approve <card>` passes it as Approve does. Checked by
  `prreview.mjs`, `passed.rs` and the CLI suite's `fleets.rs`.
- **A card's code is in a tab of its own**, Version control, in the classic client (`views/versioncontrol.tsx`): its
  branch and how much of it the project's own branch has not yet (`onto`), or where it landed; its pull requests; its
  commits, each opening what it alone changed (`GET /api/projects/{id}/git/commits/{commit}`); and what the branch
  changes, file by file, unified or side by side. What its branch has is `GET /api/board/items/{id}/diff?whole=true`;
  with its branch gone, the commits its history kept; and of a card its history says nothing of, those whose words name
  it (`?named=true`, `mw board diff <card>`).
- **What happened to its code is in its history, each thing once** (`api::coded`): `card.branched`, `card.committed`,
  `card.landed`, said as the repository says a branch moved and never worked out as a card is looked at.
  `places::seen::follow` follows every project's branches; `places::noted` reads what a move says of a card: a branch
  called as a card's is (`places::branched`) was made or has commits; the branch the project's folder is on has commits
  whose words name a card (`shop-12`, whole). Where each branch stood is kept in the write that says it, apart from what
  a pipeline's trigger is told (`branches::said`), so a branch moved while the daemon was away is said as it is back; what
  was there as a project was first followed is said of no card. Work replayed by a rebase is not said again, nor a revert
  as landing. A commit is by whom git says, which anybody who commits writes: the line names them (`by`), and is the
  system's. Tested by the API suite's `coded.rs`.
- **Every Approve says that it approved it**: the card's page, `mw board approve` and Pass in a message. It is
  `POST /api/board/items/{id}/approve` (`told::approve`), the act Pass is. Where the stage that looks the card over hands
  what passes on (its row's `pass`), the card goes there in the write of the approval; where none does and an inbox line
  of whoever approves still asks about it, what that line's part says follows; else it stays. An agent approves no work
  of its own by it. Where the project has a stage that looks cards over and the card is in the column of none, it is
  refused, naming its column (`told::Stage::waits`).
- **A decision may name the commit that was looked at** (`seen`, the diff's `worked.head`; `kernel::looked`): Approve,
  the move of a card, and Pass and Fail from a line. The route reads where the branch is (`places::worked::tip`), and the
  write holds the two together (`Approval::still`, `Looked::holds`). Elsewhere, it is 409 with `seen` and `now` beside the
  sentence and nothing written (`reviewed::later`). Naming one takes `projects:read`, as the diff does.
- **History says one act in one line** (`kernel::worded`, `did` on `board.item.moved`): "Ada approved it, and it went to
  done", and "Ada sent it back to doing" with her words, for Send back (`sent_back` of the route) and for Fail. Approved
  with nothing to follow, it says where that leaves the card ("and it stays in review"); given more rounds, how many
  ("with 1 more round"). A move by hand is a move. `card.approved` and `card.finished` are kept beside it, and left out where a history is listed for
  somebody to read (`worded::said_beside`; `saidBeside` in the classic client's `src/journey.ts`).
- Something new in the client that moves a card for what a stage does
  reads the row the same way (`crates/api/tests/suite/sentback.rs`,
  the classic client's `scripts/review.mjs`).
- A card its round left for a person says so in its drawer with the
  reason and the column it is taken up again from (`leftFor` in
  the classic client's `src/left.ts`, with a case for every shape of `again`), only while
  nobody has moved it since (per its `moved`).

## What a card cost

- A card's cost by round is computed once by the daemon (`deciding::spent`,
  pure functions with cases; `api::spent`,
  `GET /api/board/items/{id}/cost`). `mw board cost` and the drawer
  (`views/cardcost.tsx`, over the classic client's `src/cardcost.ts`) only render it.
- Beside its rounds is what agents spent **answering** on the card: every
  turn of what is said on it (`card:<card>`, `spent::ANSWERING`, the
  conversation `agents::carded` asks in), an agent named in a comment or
  following them. Those turns are of no round (`rounds` leaves them out,
  and none opens a round under way); they are laid out apart
  (`answering`: their turns, in the order written, and what they came
  to), with what the rounds came to (`rounds_spent`) and the whole of
  both (`spent`). `mw board cost` says the two parts under its first line
  and lists the answering turns after the rounds; the drawer says them
  under its figures, which are the whole, and lists them after the rounds
  (*Answering on the card*). Where nobody answered, nothing is said of
  parts and the whole is the rounds'. A council on a card is its review's
  seats (`review:<card>:<seat>`), counted in its rounds. A council or a
  discussion in a channel names no card in its conversation, and is not
  counted with one: nothing reads its words to guess which card it was
  about. A turn is counted once by its id: one taken up after a restart is
  the same row, and a comment heard again after one is never asked twice
  (`has_turn_for`; the restart play in `talkedon.rs` reads what the card
  cost at every place). No table of a board's cards sums what they cost:
  Card times count rounds, which answering does not change, and a
  board's money is the factory's metrics (`agent.cost_usd`), which count
  every turn already. The card-cost budget (`costed.rs`) is of what the
  factory does for a card and of the steps reading its cost takes; the
  answering conversation is one more lookup by the same index, the same
  beside four cards and 254.
- Nothing is stored for it: it reads the card, its board's columns, its
  history and its turns, each by key or index (`Agents::turns_in`, by the
  turns-by-conversation index; checked beside 253 cards in `costed.rs`).
- A card's turns of its rounds are those whose conversation is the card's
  (`spent::CONVERSATIONS`: `lane:<card>`, `plan:<card>`, `review:<card>`,
  each optionally with a seat; `contend:<card>:<way>`; `judge:<card>`),
  the same words the client reads (`heldIn` in the classic client's `src/heldin.ts`). A new
  conversation an agent holds about a card is a line of both, or its
  turns cost the card nothing.
- What was decided is what the card's history says (`card.approved`,
  `card.left`, and a move back or to the last column after `card.worked`).
  A turn belongs to the round decided by the first line after the event
  its asking names (`spent::begun_by`: a worker's word is the number of
  the event that gave the card its turn, a plan's `round-<number>`, a
  seat's the review instance `review-<card>-<number>`). Both numbers are
  of the one journal that keeps the card's project.
- Nothing places a turn by time, so the API suite plays it on a stopped
  clock (`spent.rs`). A turn from an earlier version that names no asking
  goes with the turn written beside it (`turns.nth`); where none names one
  they are grouped by order written, which is said (`by_order`).
- Which card an agent's turn is about is read from its conversation by
  one function (`heldIn` in the classic client's `src/heldin.ts`, with cases), so what an
  agent is said to be doing (the classic client's `src/doing.ts`), whether it is writing in
  a channel (the classic client's `src/typing.ts`), a card's cost and an agent's history
  agree. An agent the factory does not start has no turns: what it has in
  hand is the cards given to it that are in hand on its project's board
  (`inHand` in the classic client's `src/external.ts`). Something new an agent can have in
  hand is a case of `heldIn` and a conversation named for it.
- Something new that asks an agent for work on a card says a word ending
  in the number of the event that began the asking, or it is placed by
  order. A turn of a members-only channel is returned by `turns_for`'s
  rule: figures, not what it chose. It counts and never scores.

## A card's path

- Where a card has been and is expected to go is laid out once by the
  daemon (`deciding::path`: `been` and `ahead`, pure functions with cases;
  `agents::path`, `GET /api/board/items/{id}/path`). `mw board path` and a
  card's Stages tab (`views/cardprocess.tsx`, `views/cardpath.tsx`, drawn
  from the classic client's `src/cardpath.ts`) only render it. Nothing is stored for it.
- Where it has been is its history, a stay per column it came to: how it
  came and went (`board.item.moved`, `card.approved`, `card.left`,
  `card.asked`), who held it (the agents its history names, and those
  whose turns are of the stay's round, placed as the cost places them, by
  what began their asking and never by time), and which round of its cost
  the stay is part of; and the turns themselves, each as the cost lays a
  turn out, where those agents are placed, with the turns taken answering
  what was said on it put with the stay they were asked in
  (`deciding::path::answered`, the one thing placed by time).
- Its stages are one list of tabs in the drawing (keyboard first: the
  arrows, Home and End move, Enter and Space open, Escape closes). One
  pressed opens what happened there (`views/cardstage.tsx`, worded by
  the classic client's `src/cardstage.ts`), under the drawing, or in place under the stage
  where the drawing is narrow (`laidOut`'s `room`): when it came and left
  and how long, who brought it and the note given, who held it, how it
  left with the whole of what that was said with and the line that says
  so (in History, or Comments for a question), its round (opening that
  round of the cost), the turns there with their cost (each opening its
  log), and the lines of the card's history written while it was there,
  by their numbers from the line that brought it to the one that took it
  on, each opening where it is in Comments or History. A step ahead opens
  what is to happen, on what, whose it is and its rule. Nothing is asked
  for it but the path and the history the drawer holds; no node has a
  tooltip. Client check `stagedetail.mjs`.
- Where it is expected to go is the board's rules as they are now, walked
  from where it is: its column's rule says what is to happen there, then
  each rule's `pass` is followed, with `fail`, a question waiting on an
  answer and a card left for a person as branches beside it. A column no
  rule moves cards out of waits for a person, who is expected to move it
  to the next column. A loop back is a step of its own and is not
  followed further. Where this stay already says `went: left`, the review
  step is `person` and names no reviewer. A later stay starts afresh.
- Why it waits now is a value, `deciding::path::Waits`, given as the
  path's `waits`; the first step's `says` is `Waits::says` and is written
  nowhere else, so the two cannot differ. A new reason is a variant there,
  a word of `Why`, its place in the order (`path/standing.rs`) and a row
  of the table in `docs/fleet.md`. `deciding/tests/suite/waits.rs` has a
  case for each word and for each pair that can hold at once.
- What the rules and the card do not say of it is read by
  `agents::standing` as the path is asked for: the project's stop
  (`engine.hold_of`), the cards it is behind and whether the reader may
  read them, what is to be pressed, and its column's pool. Nothing is
  kept, so work started again changes the field with no write to a card.
  `Ahead.stopped` is one agent stopped; the project's stop is
  `Facts.halted`.
- What a card says of how it is worked (its review policy and asks, the
  fields of `deciding::path::TRIED`) may be given in the query and is
  tried over it, nothing written: the Stages tab asks again as one of
  those inputs changes, so what is expected is redrawn before it is saved.
  A new field a card holds that changes where it goes is read in `ahead`
  and added to `TRIED`.
- Where it is now and what is to happen there are one node: the step of
  its column's rule (`here`) is said on the node of the stay it is in
  (`laidOut`), and its branches leave that node.
- That node says what is being done there now (`now` of the path,
  `agents::doing`; worded by the classic client's `src/cardnow.ts`): an agent's turn on the
  card in hand, how long so far, the last thing it reported (the later of
  the last line its program printed, `agent.output`, and the last thing
  its agent said on the card) and a pulse while it is live; else the
  agents whose queue it waits in and how many of their turns are ahead;
  else whoever it is given to (an agent the factory does not start, or a
  person) and the last thing they said on it. Leaving Doing clears the
  path’s `now.holder` until a new assignment or a return to Doing. The
  card keeps its assignee for a send-back. The path is read again as a
  turn on the card is queued, begun or ended; between readings the turns
  are the page's fold of `agent.turn.*` (`replying.ts`), the steps are
  followed from `agent.output` by the card its `thread` names, and how
  long is said again each second by the page's own clock.
- Each line a turn's program prints is kept as it is said, in a log of the
  turn's own among the logs of runs' steps (`turn.<id>`, so it is let go
  of with them where the factory says how long), and read as the turn's
  log (`GET /api/board/items/{id}/turns/{turn}/log`, `mw board path
  <card> --log`) by whoever may read the card, but for a turn of a channel
  kept to members they do not read. Its log, in what the node opens, opens it in the
  drawer (`views/turnlog.tsx`), following new lines as they come. API suite
  `doing.rs`, client check `cardnow.mjs`.

## How long a card took

- Every card's times are read from its history as they are asked, with
  nothing to turn on and nothing kept for them (`agents::timeline`, over
  `deciding::timed`, a function of a card's lines with its cases, and its
  rounds as its cost lays them out, `deciding::spent`): when it was added
  and came to the last column, how long it was in each column it left,
  where it is now and since when, how often it was sent back and came to
  the last column, how many rounds it was worked in and who worked it.
- On the card they are `times` of its path, drawn under the path in its
  Stages tab (`views/cardtimes.tsx`, worded by the classic client's `src/cardtimes.ts`), the
  column it is in counted so far by the page: a row a column, with a bar
  as long as its time against the longest (`barsOf`). They say what the
  drawing does not: how long in each column in all, however often it came
  there, beside when it was added and done, how often sent back and who
  worked it.
- Every card's are a view anybody who reads the board opens: Card times
  on the board's Analytics, a window of cards at a time in the order of
  their numbers (`GET /api/board/{project}/times`, each card with its
  title, column and labels; `mw board activity <project> --times`), read
  again as a line of the board's history is written. Reading a window
  reads each of its cards' history and turns by their indexes, and nothing
  of the rest of the board.
- Card times is one table laid out by the one table view (card 774,
  the classic client's `src/cardrows.ts`, `views/cardtimes.tsx`; *Lists that are no table*
  in `client-tables.md`): every window read in turn (5,000 cards at most,
  said where there are more), a row a card with its column (a choice, in
  the board's order), Added and Done (days), In all and a column a column
  of the board but the last (lengths, `duration`: sorted as lengths,
  filtered as `2h 30m` or `1d` is written), Sent back, Rounds, Worked by,
  Labels and Columns reached (lists); filtered, sorted, gathered and saved
  under names in this browser. Who did what beside it is the same.
- There is no Card times switch: it was a row of what a project starts
  with, which put a table beside the board (`std/timed`). That blueprint
  and `std/timed-cards` are retired (`behaviours::retired`): a project
  that was given the table keeps it as it was, and what kept it is stopped
  as the daemon starts. API suite `timeline.rs` and `retired.rs`, client
  check `cardtimes.mjs`.

- **What changed on a board, for a blueprint** (card 1049). `board.activity` hands a blueprint the board's
  changes since a time, newest first, as the board's Analytics read them: each card made, moved (with `from` and
  `to`), given (`assignee`), commented on (`comment`) and finished, with who did it and when; held to kinds, a card,
  who and a span, 50 at a time and 200 at most. It takes `board:read` and a project the asker opens (*A table's
  whole history* in `data.md`). So a blueprint that writes a day's note is handed what changed, and works nothing
  out from the cards.

- **A card's measures as it is done** (card 915). A turn on a card says the card as it finishes
  (`card` of `agent.turn.finished`, by its conversation: `agents::holding::card_in`), and a card that comes to its
  board's last column says what it came to, once (`cards.measured`, `std/cards` from version 9, over the action `board.measures`
  in `agents::timeline`): what its turns cost and took (`board cost`'s `spent`), its rounds, how often it was sent
  back and how often that was a verdict (`verdicts`, also in `board times`: a move back whose note begins `Not a
  verdict:` is none), its time in each column and from added to done (`board times`). Whoever may read the board
  hears it, and a pipeline keeps it as a row with no program of its own (`examples/insights/card-measures.toml`;
  `measured.rs` in the API suite).

## Assignees

- A card names one agent (its assignee). Each stage honours the name only
  where it is one of that stage's role in that project
  (`agents::actions::pick`): whoever planned a card is not whoever works
  it. A name that is nobody's who is up leaves the card where it is.
- **The bot gives a card a rule takes** to the agent the rule says
  (`agent.assign`, `fleet.md`, *Agents of the fleet*): the assignee is then
  the bot's choice, said in the card's history as the bot's by the rule,
  and a person's change of it while the card is in hand is heard by the
  stage (`regiven`). A card given to a person is never taken by a rule.
- Who the drawer offers is one function (`givable` in the classic client's `src/givable.ts`,
  with cases): agents of the card's own project, then of other projects in
  its workspace, then agents of no project, and whoever already has it;
  never an agent of another workspace's project.
- The daemon refuses what the drawer does not offer, however the card is
  given (`studio::assigned`, called by the board on every change of
  assignee: `Board::gives_with`, installed by the agents' keeper as it
  opens). It is checked only for the change: other cells of a card already
  naming such an agent can still be changed, a name that is no agent is
  left to its readers, and a person can be given any card. It lets nobody
  in and keeps nobody out.
- This is the first thing a workspace bounds. Anything else that is to
  stop at a workspace's edge is checked the same way, in the write that
  would cross it and with a sentence, never only by leaving something out
  of a list. Something new that offers agents for a project's thing calls
  the same function; something new that gives a card to somebody goes
  through the board (`crates/api/tests/suite/assigned.rs`).

## Who has a card, and who is here

- A card's face and form say who has it now beside whom it is assigned
  to, never in its place: the assignee is who a person gave it to, which
  a stage honours; this is who has it. Both are shown, and they do not
  contradict: a stage that honours the name gives the card to that agent.
- Who has it is read from the agents' turns, which are what an agent
  having a card is (`agents::holding`, `GET /api/board/{project}/holding`,
  `mw board holding`): each turn not over whose conversation names a card
  (`heldIn`'s words), waiting in its agent's queue or in hand. A turn is
  queued, begun and ended in the same write that says so
  (`agent.turn.queued`, `.started` and `.finished` each carry its `card`,
  as `working` and `waiting` of `GET /api/agents` do), so the
  page reads it once and follows those events (the classic client's `src/holding.ts`), and a
  daemon started again reads the turns it took up. Nothing is kept for it
  and no behaviour changes. Work done for a card that is no agent's turn
  (a `std/run` command, a merge, a train and its gates) is read from the
  live instances doing it, by the param that names the card, for whoever
  may read behaviours, and read again as one of them begins or ends.
- Something new that has an agent work on a card is a conversation named
  for the card (a case of `heldIn` and of `agents::holding::card_in`), and
  is then said on the card with nothing more; something new done for a
  card that is no agent's is a line of `WORK` in `api::routes::holding`.
- Who is here on a card (the classic client's `src/present.ts`) is whoever said something
  on it, the agents following its conversation (`talking`) and whoever is
  answering on it now, each once and marked as which: in its Comments as a
  channel's head shows its participants (`FacesMenu`), and on its face on
  the line of whom it is assigned to: the assignee's face first, always
  where it is assigned to somebody, then whoever else is here, the
  assignee counted once (`CardHereLine`, the classic client's `src/faced.ts`), from who said
  something on each card of the board (`GET
  /api/collections/{project}/board/talked`). A card assigned to nobody
  with nobody here has no faces. In a list or gallery whoever a cell
  names has their face before their name.
  Each of them pressed opens them (`readAbout`), and the way back returns.

## A card's members

- **Who.** Everyone on a card (`GET /api/board/items/{id}/members`, `mw
  board members <card>`, the card's Members in its Details,
  the classic client's `src/views/cardmembers.tsx`): whoever added it (`author`,
  the bot where a blueprint's step did), its assignee, whoever has it now
  (`agents::holding`, marked as in its review for a seat), the reviewers it
  names, whoever commented, the agents following its conversation,
  whoever was brought onto it, whoever else did anything with it (`part`,
  by the name its history last has where they have left,
  `studio::done::parts`), and the factory's bot where a blueprint's
  step moved the card (`moved`) or gave it to somebody (`assigned`), as
  its history says (`studio::done::on_card`; a step that did what an agent
  decided is the agent's), each once and marked as which
  (`api::routes::membered`); the bot is `kind: bot`, by its current name,
  with no role or settings. Having added it, or had a part in it, gives
  nobody anything. Read by whoever may read the board.
- **What each did.** A member's History in the classic client is the lines
  of the card's history that are theirs; what is nobody's is the bot's, so
  that all of them together are the whole of it.
- **Kept.** What a card says of somebody on it is its own field `members`
  (`models::MEMBERS`, `own`: written only by `Board::set_members`, in
  `studio/src/board/membered.rs`), a line a member
  (`kernel::members`: `agent:helper role=reviewer follows=off may=read
  model=deep turns=3 cost=1.5`, `user:7 notify=all`), with cases in the
  kernel suite's `members.rs`. A change is a change of the card, by
  whoever may change it (`board:write`, its table's takes), never by an
  agent of itself; said in its history as theirs in the words of what
  changed (`kernel::members::said`, carried as `worded.members`:
  `kernel::became::WORDED`, which says a field's change in the door's own
  words). Made its worker, the member is given the card (its assignee) in
  the same write: the worker is not kept beside the assignee.
- **Each setting, and where it is held.** Every setting falls back where
  unsaid, and the listing says beside each what applies and where from
  (`card`, `role`, `board`, `own`, `assignee`, `fleet`).
  - Role here: `worker` (the assignee), `reviewer` (a seat of its review:
    `deciding::policy` reads named reviewers into the card's own policy as
    `reviewers`, `review.owed` begins a review for them whoever of the
    role is there, with `agent` the names and at least as many seats, and
    `agent.task`'s `looker` seats them one a seat from the first; seated
    each, `std/seat` takes `agent`; a change while a card waits for a
    person, or before its review is seated, is taken in at once through
    `retold`, the change saying `policy: ["reviewers"]`), `watcher`
    (follows, and a person is told of every comment), `asked` (answers
    only when named).
  - Follows (agents): `kernel::talked::talk_as` with the card's own say
    over the board's `follows`, in the card's conversation and in each
    thread; set to follow, an agent follows from the first comment and is
    not handed off. Words of stopping (`@helper stop`) still stop it: the
    card is set there not to follow (`Agents::stopped_on`), said in its
    history as whoever said them where they may change the card, else as
    the factory. A person can always stop an agent by words.
  - May (agents): `read` is refused by the board itself wherever that
    agent changes, moves, presses or takes away the card
    (`board::may_act`), and an agent answering on such a card adds no
    card split off it (`api::routes::membered::may_split`); it is asked in
    `card/only.md`. Never more than it holds.
  - Model (agents): its turns on the card, of any of the card's
    conversations, run on it (`Agents::model_on`, read as each turn
    begins); the route takes only a model its package offers where its
    package has said.
  - Spend (agents): `turns` and `cost` over every turn it had on the card
    (`Agents::spent_on`, a turn called off before it began not counted);
    past either, no turn of it on the card is queued (`enqueue_chosen`),
    and the factory says why on the card once for the same words.
  - Notify (people): `all` tells them of every comment, as one named is;
    `none` of none, named or not (`talk::commented::Comment`'s `every` and
    `muted`, from `studio::named::notified`).
- Tests: the API suite's `membered.rs`; the client check `cardmembers.mjs`.

## Kinds and parts

- **A board's kinds are rows of a table beside it** (`kinds`, declared by
  `std/board` before the board: `title`, `description` (20), `colour`,
  `icon`, and `shipped`, the word a row that ships is known by, quiet and
  hidden). They are settings of the board: changed as any rows are (the
  client's board's Tools panel, under **Card types** in its Board settings, lists them as **card types**
  the way GitHub lists issue types: a row each in the table's order, its
  mark in its colour, its name and description, a ⋯ with Edit and Delete
  (to the Trash), and New type, a form of name, description and colour;
  `views/cardtypes.tsx`; its own table under *Tables*; `mw board
  kinds`), and said in the board's settings file (`settings::file::KINDS`,
  `[[kinds]]`). People see *type*; the code and the API keep *kind*. A
  card's `kind` is a `record` of `kinds`, empty allowed. **Nothing in the
  daemon or the client treats a kind specially** unless a setting names it.
- The usual project's **Finish epics** row in `segments` names Epic in
  `finish_parts`. Clear the cell or remove the row to turn it off.
  The bot moves an unmoved parent from the first column to the last
  when its last part arrives there (`studio::board::finishing`, card 1661).
  A return leaves a line on the finished parent in the part's own write.
  Startup checks recently written parts again alongside freed cards.
- **A kind is read only where a setting names it**: a rule's `gives_to`
  and a stage's `only` and `skip` (`docs/working/fleet.md`, *Which cards a
  stage is for*), beside the hierarchy's `parents`. A line names a kind by
  the word it ships as, what the board calls it now or its row's id
  (`agents::assign::kinds_of`), so a line written by the word a kind ships
  as keeps working when it is renamed.
- **The kinds that ship are given once** (`rows.defaults`,
  `studio::defaults`, generic over any table): what a table has had of
  them is kept by project and table in the project's journal
  (`rows.defaults`, which a copy keeps): `seen`, `given`, `declined`. A
  table with nothing kept is given all of them, once (a board made now:
  Feature, Task, Bug, Issue, `behaviours::board::kinds`); a table with
  something kept is given none of them again, by an apply or a start, so
  one taken away or renamed stays so. What this version ships and the
  table never saw is offered (`offered.new`: "This version adds a kind,
  Epic. Add it?"), and so is one it was given and holds no more, by its
  `shipped` word or its title (`offered.back`: "Bug was a default and you
  removed it. Restore?"); taken by one press or `mw board kinds take`, or
  turned down (`decline`), after which it is offered no more. Something
  new that ships rows for a table its people then own goes through
  `rows.defaults`, never `rows.start`, which gives a row again once it is
  gone.
- **A board made before kinds is given none** (`setup::kinds`, as the
  daemon starts, before the board is grown): its kinds table is declared
  empty and said to have had none, so all four are offered. A board people
  have used for a while gaining four kinds by itself would be given what
  nobody asked for; an offer is not.
- **A card is part of another by its `part_of`**, a `record` of the board
  (`std/board` 19): any card of the same board, checked as any relation.
  A board made while it was words (a feature's id) is made to name its
  card by the grow step's retyping (`Collections::grow`: words of one,
  `text`, that its behaviour now declares a `record`, where every word is
  an id; the field's `quiet` is then what is declared), once its features
  were carried (below). What a card is part of and its parts, with how
  many are in the board's last column, is `Board::parts`
  (`GET /api/board/items/{id}/parts`, `mw board parts`), its parts read by
  what names it (`Collections::naming`), never by reading the board into
  memory. The client works the same out of the board it has read
  (the classic client's `src/kinds.ts`: `partsOf`, `progressSaid`), and draws it on a
  card's face and in its form (`views/cardkind.tsx`). On a board's card
  what it is part of is a breadcrumb before its id on the top row
  (`Crumb` in `views/boardcolumn.tsx`, card 1046), its title cut short
  where long, which opens that card; the line under the title is for
  lists and tables only.
- **No card is part of itself, through others or not** (card 1355). A
  write that would close a circle of `part_of` is refused with nothing
  written, the circle named (`work::parted::refused`), whichever door asks.
  The check is in the transaction that keeps the card (`board::closes`,
  from `Collections::save_also`), as a ring of Waits on is refused there.
  A write that leaves `part_of` as it was is let through, so a card in an
  older circle is still moved. A plan's tickets are held to the same
  (`gathered::fit`): one may not be what the planned card is part of.
- **A card given back from the Trash comes back part of nothing** where
  its `part_of` would close a circle by now (`board::unparted`), said in
  its history in the same write (`board.item.unparted`).
- **A circle made earlier is read, never walked for ever.** Every walk up
  the parts stops at the first card it passes twice (`work::parted`,
  `circleOf` in the classic client's `src/kinds.ts`). `Board::parts` says the circle and what
  to do (`circle`, `said`), and so do `mw board parts` and the card's form.
  Tests: the API suite's `circled.rs`, the CLI suite's `circled.rs`.
- **A board's hierarchy of card kinds is a setting** (card 1032). Each kind
  says the kinds a card of it may be part of: its `parents`, a `records` of
  `kinds` (`std/board` 25). A kind that says none is held to no rule, which is
  how every board starts, so a board changes only when its people say so.
- The rule is said in the board's settings file by titles (`parents =
  ["Feature", "Bug"]`): a cell naming rows of its own table is written by
  their titles and read back to their ids (`settings::file`).
- It is set kind by kind or as the hierarchy offered (`work::nested::PRESETS`:
  tasks part of features, bugs and issues, the owner's own), all in one write:
  `POST /api/board/{project}/hierarchy`, `mw board hierarchy`, and the client's
  card types (`views/cardtree.tsx`: Part of in a type's form, the offer above).
- **Every door holds a card to it** (`board::nested`, beside `board::closes`
  in `Collections::save_also`). A write changing what a card is part of, or
  its kind, is refused with nothing written where the parent's kind is not
  one its kind may be part of, or where a part of it may not be part of its
  new kind. The sentence names the rule (`work::nested::up_refused`,
  `down_refused`).
- A write that leaves both as they were is let through, so a card made
  before a rule is still moved and retitled. A card given back from the Trash
  comes back as it was. A kind a rule names that is in the Trash is passed
  over. Tests: the API suite's `nested.rs`, the CLI suite's `nested.rs`.
- **A board of one type** is a saved view (the classic client's `src/kindviews.ts`): Add a
  view offers one for each kind, laid out as a board and filtered to it, and
  opens the one there is rather than making another. A kind with `parents` is
  gathered by `part_of`, so tasks stand in bands under their features.
- The board is filtered to a kind or a parent, and gathered by parent into
  bands (swimlanes), as any view is (`filter`, `group`; `groupable` in
  the classic client's `src/ordered.ts` offers a `record` field, of another table or, where
  two cards share one, of its own); the Order view keeps
  gathering by `part_of`.
- **Features are retired.** A feature was a record of a project's
  `features` with an instance of `std/feature`; as the daemon starts, each
  is carried into a card of the board (`setup::featured`): of kind Feature
  (the board's kind called so, or the one that ships, taken and said where
  it has none: `featured::kinded`, after the board is grown), in the
  board's first column or, where the feature was done, its last; the cards
  that named it, it made or gathered are made part of the card, and a
  segment of the fleet's that went by the feature goes by the card. The
  card says what it was carried from, with its plan, and whether what ran
  it was stopped (`stop_retired`, `why: retired`). Each feature is carried
  once, the card found again by what its adding said (`doing: carried
  <feature>` of `board.item.created`) where a start stopped between; the
  project's channel is told once; the `features` table is left as it was.
  `std/features`, `std/feature` and `std/feature-round` ship no more:
  an instance from before is found by its name and version only, and
  stopped as the daemon starts, saying why (`behaviours::retired`, for one
  release); nothing begins one. API suite `kinded.rs` and `retired.rs`.
- **Planning is a conversation on a card**: an agent asked on a card
  (`@shop-architect-1 plan this into cards`) is told it may add cards that
  are part of it and wait on others (`card/acts.md`, one line), and does so
  with `mw board add … --field part_of=<card> --field after=<card>`.
  `crates/cli/tests/suite/written.rs` plays a stand-in that does.
- **A kind's description** (`std/board` 20): the four that ship each have
  one (Feature: "A new capability or request", Task: "A specific piece of
  work", Bug: "Something isn't working", Issue: "A problem or question to
  look into"). A board's kinds made before it are given the field as the
  daemon starts (`setup::kinds::described`, before `setup::grown`, which
  would otherwise say it gave an empty field), and each row that ships and
  never said a description is given the one it ships with, whatever it is
  called now; a row people added is given none. It is said once where the
  project reports. Kept as pending in the project's journal
  (`board.kinds.described`) before the table is grown, so a start stopped
  between finishes it at the next and a description taken away after is
  never given again. Checked by `kinded.rs` (both cases) and
  the classic client's `scripts/cardtypes.mjs`.
- The versions: `std/board` 20 declares a kind's description, 19 the
  kinds and the two relations (16, 17, 18 and 19 stay registered,
  answered by what it is now, what they lack given as the daemon starts); `std/fleet` 35 tells a new fleet's architect
  nothing of features (34 stays; rows filled earlier keep their words);
  `std/project` 4 offers no features (3 stays). Checked by the API suite's
  `kinded.rs` (kinds, defaults remembered and offered, parts, views, and
  features carried from a board left as an earlier version made it) and
  the classic client's `scripts/kinds.mjs`.

## Releases

- **A board's releases are rows of a table beside it** (`releases`,
  declared by `std/board` 22 before the board, `behaviours::board::
  releases_table`), as GitHub's projects and Linear keep them: a `title`
  ("0.3.0"), a `description`, a `target` day, a `state` (a choice of
  `planned`, `staging`, `released`; `unsaid: planned`, so a row that says
  none is planned), and once out, the day it went (`released`) and the git
  tag it went out as (`tag`). **A board is given none**: no `rows.defaults`,
  nothing offered. Releases are a project's data, not its settings: they
  are not in the board's settings file. They are made and changed as any
  rows are (`POST /api/collections/{project}/releases/records`, `mw record
  add <project> releases title=0.3.0`, the table opened from the board's
  Details, *Tables*).
- **A card's `release` is a `record` of `releases`**: at most one, checked
  as any relation (an id of another table is refused with a sentence; a
  list is refused). It is the card's own: nothing reads the release of the
  card it is part of. The command line gives it by the release's name
  (`mw board set shop-2 release=0.3.0`), as it gives a kind. **Nothing in
  the daemon reads a release**: no model field, no event of its own; what
  changes one is `record.updated`, said in its history.
- The board is filtered to a release and gathered by release as by any
  `record` field (`filter`/`only`, `group`; `groupable` offers it), counted
  by the daemon a band at a time (`rows/counted`). The client draws a
  card's release on its face beside its kind (`views/cardkind.tsx`,
  the classic client's `src/releasing.ts`), leaves the form's Release out while the board has
  none and the card names none (`releaseUnmade`), and a board laid out as a
  table without its Release column until one exists, and draws a release's
  own page over its form (`views/releasecards.tsx`): where it stands, its
  cards counted by column ("8 of 11 done, 3 in review", done being the
  board's last column, the other the one before it), each under its
  column, and **Mark released**, which writes `state`, `released` (today
  unless changed) and `tag` in one change. Who marked it and when is its
  history's line.
- **A board made before releases is given the table, empty**, as the
  daemon starts (`setup::released`, after `setup::kinds` and before
  `setup::grown`, which then gives the board its `release`, said once where
  the project reports). A board whose instance runs anything but the board
  that ships is left alone. `std/board` 21 stays registered.
- Checked by the API suite's `cardreleases.rs` (none to begin with, one a
  card, refused otherwise, a view held to and gathered by release, a board
  from before), the CLI suite's `written.rs` (step 11 of `first-run.md` run
  as written), `behaviours`' `fleeted.rs` (what `std/board` declares) and
  the classic client's `scripts/cardreleases.mjs`.

## Why a card was closed

- **A card in its board's last column is closed, and says why where it was not completed** (card mythwright-36; the
  owner, 2026-11-16: the board's items follow the model people know from issue trackers): `closed_as`, a choice of
  `completed`, `not-planned` and `duplicate` (labelled Completed, Not planned, Duplicate), and `duplicate_of`, the card
  of the same board it duplicates, both declared by `std/board` 24 (`hidden`: no column of a view to begin with) and
  fields of the card's model (`typed::models::CARD`, `Card::closed_as`, set by name as its review policy is,
  `models::set_by_name`). A closed card that says nothing was completed, which is what closing means where nobody
  says otherwise: nothing is written for it.
- **What they come to is `typed::closing`** (pure, with cases in the studio suite's `closing.rs`): said with the move
  to the last column, in its write (`Board::moved_here`, `Moving::closing`; `closed_as`, `duplicate_of` and `closed`,
  in words, on `board.item.moved`, and its history says *moved it from doing to done as not planned*, *as a duplicate
  of shop-3*); said again of a card already there with nowhere else to go, or changed in its form, as a change of it
  (`Board::change`); and let go of by any move out of the last column, which is opening it again. Refused, with
  nothing written: a reason said of a move anywhere else or of an open card, a word that is none of the three (any
  case, `_` or a space for `-`), a card named that is not on the board or is the card itself, and `duplicate_of`
  beside a reason that is no duplicate. A card named as what it duplicates is closed as a duplicate; closed as
  something else, it lets go of the card it named. A board whose declaration keeps no `closed_as` refuses a reason in
  a sentence and is given the fields as the daemon starts (`setup::grown`).
- Every door: the route (`PATCH /api/board/items/{id}` with `status` and `closed_as`, `duplicate_of`, top-level or in
  `fields`), `mw board move <card> done --closed-as not-planned`, `--duplicate-of <card>`, `mw board set <card>
  closed_as=…` of a closed card, a blueprint's `board.move` (`closed_as`, `duplicate_of`), and in the client the
  card's form, which offers Closed as and Duplicate of only while the card stands in the last column (and not for a
  card being added) and sends them only then, so a card opened again in the same save is told no reason
  (the classic client's `src/closing.ts`, with cases). A closed card's face says Not planned or Duplicate of shop-3 on the line of its
  kind (`views/cardkind.tsx`); a completed one says nothing.
- API suite `cardsclosed.rs`, CLI suite `closedas.rs`, client check `cardclosed.mjs`.

## Where a card's change can be tried

- **`try` is a field of the card's model** (card mythwright-1708; `typed::models::CARD`, `Card::tried`, set by name as
  its review policy is, `models::set_by_name`): one web address, `http` or `https`, and after a space what to call it,
  in 60 letters at most. `hidden`: no column of a view to begin with. `std/board` 27 declares it; 26 stays registered, and a board from before is given it as the daemon
  starts (`setup::grown`, `Model::complete`).
- **What it may be is `typed::tried`** (pure, with cases in the studio suite's `tried.rs`), the model's `fits`: asked
  where a card is added and changed (`Board::added`, `Board::change`) and at the record's own doors
  (`models::values_refused`). Anything else is refused in a sentence, with nothing written. A card kept as a file may
  still say something else, so whoever draws a link of it checks it again.
- Doors: `mw board set <card> try=https://staging.example/cart`, `PATCH /api/board/items/{id}` (`try`, top-level or in
  `fields`), `fields` of a card being added. A told line's part that lists cards says each one's `try`
  (`told::listed`).
- In the classic client it is **Try it**: above the words of Approve and Send back on a card that waits on a person,
  above the box in a message about one card, and on its row in a message about several (`src/tryit.ts`,
  `views/tryit.tsx`). It opens in a new tab. The form has it under More properties, as *Try it at*.
- API suite `tried.rs`, client check `tryit.mjs`.

## Pools

- A stage (`std/working` 25) withdraws a waiting request when the card
  leaves its column or a change to `after` makes it wait. In `std/pool`
  11, `pool.released` with `withdraw` names only a request. It leaves
  any grant in hand, with the same checks on who may speak for the name.
- At a grant, the stage reads the card and checks any dependencies with
  `board.after`. If any remain, it gives back the grant and says
  `after.asked`. The board records the wait and says `after.clear` when
  the card can ask again, including for a retry still in Doing.
- This also covers a grant from a queue kept across a restart and an
  immediate grant at a stage without a pool. A round already under way
  continues. A new request joins the queue under the pool's usual order.

- A place in a pool (`std/pool`) is held by an instance and freed when the
  instance ends (the pool hears `instance.finished`). It asks with
  `wait … say:`, which emits the question once the wait is listening; an
  `emit` then a `wait` loses an answer in between.
- Or it is held by a name (`as`), so something looking after many things
  can ask for one without anything waiting: the pool keeps the name,
  emits `pool.granted`, and the place is freed only by `pool.released`
  with the name. Whoever asks by name gives it back on every way out (in
  `std/working` that is `go`, whose steps before the round may all fail
  without failing the run, and whose last gives back what the round did
  not).
- A name is bound to the instance that asked for it (card 1645, decision
  0052): the pool keeps it (`owners`), and `pool.turn` takes the name asked
  for again, or given back, only from that instance or something started
  under it (the round and the work a stage calls; `Engine::is_within`).
  Each place given by a name says whose it is (`for`), and `std/working`
  takes no grant for another. Said by no instance, a place given back is
  passed by, as an ask always was (`released` in `std/pool`).
- An ask by a name another asked for is refused and said to the asker,
  naming the holder (`pool.refused`). Once the name is free, each refused
  it is told once (`pool.freed`), and `std/working` takes up that card
  alone as due (`freed`): nothing is handed on, and no stage looks again
  at its whole column (`forged.rs`).
- Whoever asked by a name and is gone holds and waits for nothing: the
  pool hears it end (`ended`), and `pool.turn` drops every name whose
  asker is not there. So a stage stopped and brought back takes up what
  the one before it left, and its giving back of those places finds them
  free (`forged.rs`). If the runner cannot read whether an asker is
  alive, it reports `instance.read_failed` and keeps the place.
- Only an instance in the pool's tree can give back a held name kept
  from before the pool recorded owners. Only one in that tree can ask
  again and bind such a name, held or waiting (`nobodys`).
- When the last instance refused a name ends, the pool drops the list
  for that name even while the place is still held.
- A place is taken only from the pool that gives it (card 1645, decision
  0052). `std/working` hears `pool.granted` and `pool.listening` from its
  own tree (`scope: tree`): its pool, or itself where it has none. A round
  or a review started under a stage waits the same way
  (`stage::place_waited`). A merge and `std/tests` start a pool of the
  project's own, which is of no card's tree, and take the place from that
  very instance (`event.source.instance`, `stage::place_waited_of`).
  `std/pipeline` waits on its own pool, under it. A key that may say
  `pool.granted` may still say it, and nothing here acts on it.
- A round or review applied on its own names a pool only by what it is
  called, and hears as it did: nothing the runner keeps says which instance
  a name is. What a pool itself hears (`pool.asked`, `pool.released`) comes
  from other trees by design: it is held not to a tree, but to the
  instance that said it, as above.
- A name asked again while holding a place waits for its next, as an
  instance does, on purpose: a card put back in its column while its round
  is still ending is taken up again. So a card said to be due twice gets a
  second turn once its round gives the first back, or none if the second
  saying is looked at after the round took the card. Which comes first is
  up to the machine; `rows.rs` checks both orders. What such a turn
  results in is decided by the card's row (`work.turn`): `go` gives it
  back where the card has moved on, or is in hand and owed no round.
  Never have the pool drop a second asking; it cannot tell a meant one
  from an unmeant one.
- Something holding its place is not said to wait (`runner::pool::told`).
  One that gave its place back and must wait behind someone else is told
  then (`told` in the pool's `released`). One that waited holding nothing
  and is asked for again did wait, whichever asking its place is given for
  (`sat`, handed to `kernel::pool::told`). What something asked about is
  said once, when it asks, and kept by the pool (`abouts`,
  `pool::kept_about`).
- A place is given only to an instance that exists (`pool.turn` drops
  whoever is gone). A name asked `as` is written `key:<name>` and is gone,
  a restart included, only when given back or when whoever asked for it is.
- **A pool says when it is listening** (`pool.listening`, from a handler on
  its own `instance.active`, each time it is first there or carried over,
  with who holds and who waits), because a stage may ask before its pool
  listens. What asks by name asks again: `listening` in `std/working` says
  each card in its column is due once more; a waiting name is kept once
  (`pool::turn`); an unmeant turn is given back by the row (`work.turn`).
  An instance waiting for its own place must never ask a second time
  beside its wait; so a review whose session has not begun, and which the
  listening pool lacks, ends and has its stage begin another (`unheard` in
  `std/review`, via `review.due` with `again`). A pool's handlers take
  what they hear in order, so one that comes to say it listens late (a
  loaded machine) says it without an ask made after it was active and not
  yet taken in: that review ends too and another is begun, and the place
  then given to it is handed on as it ends. So a card may have a review
  begun and ended before anybody looks; a test counts the reviews that
  stand from a place (`reviews_standing` in the API suite's `lanes.rs`),
  never every review a card had. Something new that asks a
  pool from a handler does one of the two; something that asks in its
  steps is started once its pool exists. Checked in
  `crates/api/tests/suite/listening.rs`, the `blocks` suite's `pool.rs`,
  and the `BroughtUpOver` scenario.
- A step that hands on `...: ${params}` or `...: ${state}` hands on all of
  it, later additions included; the receiver must accept them (a pool's
  state is what `pool.turn` takes). A copy of `std/pool` that keeps more
  names again what `pool.turn` takes: who holds, who waits, why it is
  paused, what each asked about.
- Who a pool gives a place to is `runner::pool::turn` (`pool.turn`); the
  order of waiters is the pool's `order` (`first`, `last`, `priority`:
  `kernel::pool::Order`, cases in the `blocks` suite's `ranked.rs`), set
  for a stage by its row (`next`). `priority` is a number each asker gives
  (`priority` of `pool.asked`), kept by the pool (`priorities`,
  `kernel::pool::ranked`, `kept_priorities`). A card's priority is where
  the board's `priority` field (a choice) stands among its words now
  (`kernel::ranked`, returned as `ranked` by `board.get`), read by
  `std/working` and `std/review` each time they ask and by nothing in
  Rust, so it is not a model field. A number written there by an earlier
  version is converted to a word when the board is declared again
  (`studio::reworded`, `record.reworded`). The pool knows no record.
  Something new that asks a pool for a card gives its `priority` the same
  way.

## Blocks know no card

- A block is called with an `item` and knows no card: `place.*` make, keep,
  send, merge and clear a place for a piece of work (`places`), `rows.read`
  reads any table (`studio::rows`), `pool.turn` says who is next,
  `review.tally` what votes come to. What the work is, what follows what,
  what failure leads to and who is told are the blueprint's. Something new
  a block would need a card, stage or fleet for is a blueprint step or an
  argument the blueprint passes.
- An agent is asked by writing or saying, and a blueprint does the rest:
  an architect writes a plan and `std/plan` adds its cards; a reviewer is
  shown what changed. An agent held to `read` or `edit` may be unable to
  run commands, so instructions that make it run one work only for their
  author.

## Packages that bring in work from a service

- Something kept in two places (a row here, its counterpart at a service)
  is reconciled by what the two last agreed on, recorded each time by
  whoever keeps them in step, never by how the two stand now
  (`deciding::sides`, called as `sides.cross`; what has not crossed yet is
  `sides.owed`). What was sent is what is agreed, so it never comes back as
  a change, and a call and a timer reach the same result. Whose changes on
  the other side are taken (`takes`: everyone's, a trusted writer's,
  nobody's) and what happens to a held one (`held`: `waiting`, `take`,
  `keep`) are arguments and cases of the block; whether the other side is
  trusted is the package's action's to say. Something new that crosses is
  a field handed to it; something new decided is a case there, never an
  expression in a package blueprint.
- A package blueprint that brings in what somebody outside wrote
  (`github/issues`) steers no agent by it unasked. What it says on a card
  goes through its own step, and `std/cards` takes nothing a blueprint says
  as an answer (`through`). Where relayed words may answer, the blueprint
  calls `board.said` for those it was told to trust and emits
  `card.answered` as `std/cards` does; its `answered` handler does what
  `said` of `std/cards` does and is changed with it (the package's case in
  `extensions/github/examples/` fails if they diverge).
- A card's title and body are what an agent works from: an outside change
  comes in only as the blueprint's setting says, and a held one says so
  once on the link's row and on the card. Of a service call, only which
  thing it was about is taken, and the thing is read again as it is. Its
  own events carrying who did something (`ticket.labelled`, `ticket.said`)
  are heard only from its own tree (`scope: own`).
- Something a package blueprint does at a service that cannot be done
  twice (an issue made, a comment) is refused after a stop in the middle,
  done or not. So what is made carries a mark it can be found by; the
  blueprint looks for the mark after the step however it ended (`there`),
  does it again only if absent (`again`), and reports trouble only if
  nothing carries the mark (`make` and `say` of `github/issues`). Cases
  play the three places (`stopped_at`, `stopped_inside`, the look). Adding
  a card is idempotent, so needs no mark; that a card is being made is
  still recorded first (`bringing`).
- A blueprint that reports in a channel ensures the channel as its steps
  run (`channel.ensure`, as `std/fleet` does), and nothing rests on the
  report: a posting step allows failure. A handler whose event comes from
  outside (a caller) says `outside: true`; a package's case fails if
  applying any of its blueprints warns (`crates/cli/tests/suite/packages.rs`).

## Examples that ship

- An example that ships is run by a test or a check, or it goes stale
  unnoticed. A test in the API suite fails for one nothing runs
  (`examples.rs`); a new example is applied in a test that says what it
  does.
- Every example is a behaviour written as JavaScript (or a package, as
  `examples/tracker`), and each that is not a package loads and answers
  its own cases in a test (`examples.rs`). `examples/research` is two,
  `research` and `research-answer`, how the agent is asked a setting of
  the second (`words`), so that a comparison of `research-answer` gives
  each question one way or the other (`--with careful.words=careful`). It
  is the first run's experiment (`docs/first-run.md`, step 9, and the
  README).
- A new user has a package with no `examples/` and no checkout. So an
  example the notes ask someone to try is built in
  (`api::examples::OFFERED`: name, description, the behaviours it brings
  and every file, checked against the folder by a test) and loaded into
  the factory by the daemon (`mw example add <name>`, `POST
  /api/examples/{name}`), as `behaviour load` loads one, as the
  requester. Loaded again it keeps nothing new. Never tell anyone to copy
  files anywhere by hand.
- The commands the notes give for the first run's experiment are read out
  of `docs/first-run.md` and `docs/first-ten-minutes.md` and run as written, by a copy of
  the program in its own folder (`crates/cli/tests/suite/written.rs`), with
  the stand-in program and the built-in assistant. `researched.rs` checks
  more of the experiment and is changed with them.

## The first run

- With all six steps done, the Setup Guide says what is next (`whatNext`
  in the classic client's `src/next.ts`, with cases; drawn by `views/home.tsx`): the board,
  the table whose rows say what the fleet's agents run on (found by what it
  declares, never by name), the example put among the project's
  blueprints, and System for inviting a device. System › Version reopens
  the guide (`views/versionpanel.tsx`). A line is added only where pressing it does
  something.
- A package carries the first-run notes (`FIRST-RUN.md`,
  `package::notes`): the page `package::walk` names, which is
  `docs/first-ten-minutes.md` with no client in the package and
  `docs/first-run.md` with one. It stands under a head saying how a command
  is typed on that system, with links left as words. So the walk as commands
  names no other page by its file and sends nobody to a window (`systems.rs`).
- Forgetting a project stops nothing of what was applied for it and is not
  refused for what runs (a project can be let go and taken up again with
  its fleet); only the factory's own, its conductor and keeper, go with it
  (`docs/working/runner.md`, *Runs kept*). The answer
  lists what was applied for it and is alive, its agents that are up and
  its channels (`still_running` in the API's `routes/work.rs`), each only
  to whoever may read it, and the command line prints the command that
  ends each.
- A start applied by hand for a project lacking what it works on (a fleet
  without a board) is not refused: the apply's `said` says so with the
  command that fixes it (`usual::lacks`), since a fleet up before its board
  works the board once it exists. The built-in assistant names the board
  before the fleet.

## Tests around stand-ins and rest

- A test that stops a daemon while the stand-in program
  (`crates/hosting/standin`) has work waits for it to say it began, where
  the test listens (`restarted.rs`, `Held::until_asked`; the stand-in's
  `tell`, read by `Listening`); `agent.turn.started` is emitted a moment
  before the program exists.
- A test that lets a held stand-in go more than once waits between
  releases for what the first went on to do. A hold is a connection per
  waiter (`crates/hosting/standin/holds.rs`).
- A fleet's apply having answered is not the fleet at rest: stages may
  still be starting their first looks. A test that checks nothing ran for
  something tells by what set each run off (`RunInfo.event`), never by
  counting runs. The simulation waits for a factory it set up to be at
  rest before a play begins (`rested` in the API suite's
  `simulation.rs`). A play is a scripted run, stopped at each point and
  restarted.
