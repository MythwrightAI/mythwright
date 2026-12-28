# Workspaces, channels and the factory's bot

This file covers workspaces as the daemon keeps them, channels and who is in
them, kept (private) channels, archiving, renaming, a channel's details and
managers, discussions between a channel's agents, the Channel tab of the
Tools panel and what runs in a channel, the factory's bot (what it posts, its
commands, its ceiling, what it did), attachments of channels and of records,
a channel's documents, removing a channel into the Trash, and the one way
members are added. Read it before changing `crates/talk`, `crates/workspaces`,
the bot, or the client's channel views. How agents behave in channels is in
`docs/working/agents.md`; the inbox and conversations are in
`docs/working/inbox.md`.

## Workspaces

- A workspace is grouping only (`studio::workspaces`): a name, its projects,
  and the channels that are its own. It lets nobody in and keeps nobody out;
  the one thing it bounds is who a card may be assigned to. No route, event or
  check may ask which workspace something is in before deciding who may read
  it (`crates/api/tests/suite/spaces.rs`). Per-workspace or per-project
  permissions are separate work.
- Placement is kept in tables of its own, not on `Project` or `Channel`. A
  channel belongs to a project or to a workspace, never both and never
  neither, set by one write (`Workspaces::place_channel`); that, a project
  being forgotten and the factory being settled are the only things that
  change a channel's project after creation. Moving a project's own channel
  is refused while something of that project runs and posts there
  (`posts_in`).
- A row may name something gone: it is skipped when read, and whatever
  removes a channel reports it (`forgot_channel`). What keeps something of a
  channel by its project follows `channel.placed` (the search index rewrites
  messages under the new project, `said_in` in `crates/search/src/said.rs`).
- A kept channel is left out of what a workspace lists for somebody who does
  not read it (`Workspaces::shown_to`); that is the channel's rule.
- The side panel's two lists are pure functions of what was read and of the
  panel's workspace (`listed` and `gathered` in the classic client's `src/workspaces.ts`;
  reading and following is the classic client's `src/spaces.ts`). Choosing another workspace
  switches what shows beside the panel too: its set of tabs in the desktop
  window (`tabsof.ts`), its last place in a browser (`placeskept.ts`, card
  1136), never the channel of the one left.
- A channel's list never stands empty under its head while its messages are
  not held: being read it says so once the reading is slow enough to be
  seen, and a reading that failed says what the daemon said with Try again
  (`reading` in the classic client's `src/said.ts`, drawn by `views/channelsaid.tsx`, which
  also says nothing has been said yet). Every channel read, or whose
  reading failed, and every thread read is read again once as the event
  stream comes back after it was lost (`readSaidAgain`, card 1140): one
  opened while the daemon could not be reached shows what was said there
  as soon as it can, with nothing pressed.

### Settings list the workspace's (card 1058, decision 0019)

Credentials, Secrets, the Trash and the record of elevated access are asked of the workspace the side panel is of
(`spaced.ts`, `?workspace=`): each route answers its projects' things and what is of no project, flagged `factory`,
which the client lists under a small Factory heading (`routes/spaced.rs`; `workspaces::Workspace::holds`). A key
for scripts keeps the workspace it was made in (`credentials.workspace`); one from before goes by the project its
`emit:` scopes name. A request done elevated keeps the project its path named (`elevated_did.project`), which
`doors::layer` puts on its answer (`doors::Named`) for the elevated layer outside the router. A workspace whoever
asks is not shown is answered as not there. Asked of none, each route answers as before.

### Every project and channel has a place

- Once somebody owns the factory it always has a workspace, every project is
  in exactly one, and every channel belongs to a project or a workspace.
  Nothing offers, lists or reports a project in none or a channel of nothing.
- The first workspace is made with the factory's owner and named after them
  (its id is a slug of that name and never changes), or `Unnamed workspace`
  (`unnamed-workspace`) for an owner created at first start, until named.
- A project goes where whoever adds it says, otherwise into the usual
  workspace, the earliest that still exists (`Workspaces::usual`). It can be
  moved but never taken out of all (`place_project` with nothing, the route's
  `null` and `mw workspace take` are refused, saying to `put` it elsewhere).
- The last workspace is never removed (the sentence says to rename it). One
  that holds projects or channels is removed only with a destination
  (`remove` with `to`, `--to`): each is moved in the removing write and
  emitted (`project.placed`, `channel.placed`). The caller is checked for each
  of its channels as `place_channel` would (`Channels::may_write`); a channel
  kept from them is not named.
- A channel made for a project belongs to it; one made for none belongs to
  the workspace named, else the usual one, in the write that makes its row.
  `talk` knows no workspace, so it is told how to place a channel at creation
  (`Channels::makes_with`, set by `Workspaces::open`; `Channels::asked_in`), as
  `Projects` is (`Projects::makes_with`, `crate::placed`). Every channel is made
  through `Channels::make`. Saying a channel belongs to nothing is refused
  (`Belongs::Nothing`, `mw channel belongs --nothing`,
  `workspaces::to_nothing`).
- A channel may also be shown under any project by a link in that project's
  outline (`link:channel:<id>`, *A project's outline* in client-panels.md):
  it belongs where it did and nothing of it changes; whoever may not read it
  is handed no link to it.
- A forgotten project leaves its channels to its workspace, in the forgetting
  write (`forget_project`), and its entry in the Trash keeps which (`channels`).
- Given back from the Trash, it takes those channels back in the same write
  (`restore_channels`, card 1483): each still there and no project's is its own
  again. One given to another project stays there. One deleted in between stays in the Trash.
  Restoring the project puts its id back on the channel's saved row and undoes only an archive
  made by removing the project. Restoring that channel later returns it to the project if still there.
- The rule is enforced in one place, `Workspaces::settle` (via
  `Studio::settle`): it makes a missing workspace, puts unplaced projects and
  ownerless channels in the usual one, and emits each as the system; with
  nothing to do it writes nothing. It runs when the factory's owner registers
  and when a node starts (which covers data from earlier versions, copies, and
  interrupted work), nowhere else.
- `project.placed` is on the list the factory's journal keeps for good
  (`journal::HERE`, `Writing::say_here`), whatever journal keeps the project's
  other events, so `project.created` and `project.placed` are in different
  journals and nothing may rely on their order (studio suite
  `workspaces.rs`).
- Something new that makes a project goes through `Projects`, a channel
  through `Channels::make`, and something that takes either out of where it is
  puts it somewhere in the same write. `settled.rs` (API suite) starts on an
  earlier version's file and checks everything ends up placed, emitted once.

## Membership and kept (private) channels

- Whoever posts in a channel is a member, decided in the write that stores
  the message (`comes_in` in `talk::joined`, called by `Channels::saying`). A
  person joins an open channel by posting; an agent must already be in it
  (`docs/working/agents.md`). A channel's row, members and their events are
  one write (`Channels::make`, `join`, `leave`). New posting goes through
  `Channels::saying`.
- A channel may be kept to its members (`talk::kept`: `channels.kept`; its
  display name is `title`, and its `name` is its own id).
- Who reads one is one expression, `reads` in `crates/talk/src/kept.rs`: the
  channels' scope and membership, or the scope and what the factory's owner
  holds while elevated (`elevated:read`, `docs/working/security.md`). A key acts as its maker with its own scopes, so it is a
  member through its maker only where the key holds `channels:read`.
- Three doors differ only in the scope checked first: `Channels::may_read`,
  `may_write`, and `may_find` (no channel scope; for callers that check their
  own: removing a channel, bringing an agent in, `agent.present`). A kept
  channel answers a non-reader exactly as a missing one (`kept::missing`,
  `no_message`, `no_attachment`), but for somebody who reads it once
  elevated (the owner, at rest), who is told so instead (kind `elevate`,
  in `Channels::found`): they would find it once they confirm, so nothing
  is kept from them by the sentence.
- A door returns a `Reader` for that one channel. A `Channel` with members, a
  `Message` and an `Attachment` come only from methods that take a `&Reader`
  or that pass a door themselves (`post_at`, `readable`, `attached`, `remove`,
  `ensure`); a talk suite test reads the source for public methods that break
  this. Daemon-internal reads use `Channels::daemon(why)`, each listed with its
  reason (`READS_AS_THE_DAEMON` in `crates/api/tests/suite/kept/listed.rs`), as
  is every place the node reads messages (`READS_WHAT_WAS_SAID`).
- A route calls a door before anything else. Lists by id for somebody leave
  out `Channels::kept_from` (`Workspaces::shown_to`, `Search::readable`). A
  thread, and the message something answers, are looked up only in the
  channel asked for.
- Every event of a kept channel takes `Channel::takes` (`member:<id>`), and
  who is told is decided at delivery from what `Channels::open` installed
  (`Journal::members_from`), which cannot wait on the database. So membership
  is also in memory (`kept::Memory`), filled from the tables on open, changed
  before the write for somebody leaving and after it for somebody joining, one
  change at a time (`Memory::changing`), restored if the write fails. Whoever
  is removed from every channel in another crate's write is released first
  (`Channels::leaving`, whose `Left` `leave_all` takes). An event that must
  reach somebody who just left, or everyone in a removed channel, names them
  (`member:<id>;<actor>`: `channel.left`, `channel.removed`, `channel.joined`,
  `channel.created`).
- New channel events use `Source::taking(channel.takes(..))`; new reads take a
  `&Reader`; new membership changes update memory on the right side of the
  write, holding the turn.

### The door

- One door (`talk::door`; `agents::door` for the agents in it; routes in
  `crates/channelled/src/kept.rs`; `mw channel create --kept`, `keep`, `open`,
  `add`, `leave`, `alone` in `crates/commanded/src/channels.rs`).
- *Made*: one write with its maker, the people and bots asked for
  (`Asked::members`) and its place; agents asked for are checked first
  (`Agents::could_be_in`) and brought in after (`bring_in`).
- *An open one kept* (`Agents::keep_channel` over `Channels::keep`), by a
  member (`door::may_keep`): its name becomes its title and its name its id.
  Memory is filled before the write; `channel.kept` (taking nothing) tells
  non-members to stop showing it. Refused while an agent in it could not be in
  a kept channel and while a turn of it waits or is in hand. Ended turns are
  marked as the channel's (`turns.kept`) before the write, and agents' program
  memories of it are forgotten. A message is emitted as its channel is in the
  write that stores it (`door::as_it_is`).
- *Opened again* (`Agents::open_channel` over `Channels::open_again`): only by
  the factory's owner (a member is told so first; an owner key needs `admin`).
  It takes a shared name (another if taken); memory forgets it after the
  write; refused while a turn is unfinished.
- *Leaving*: a person by `Channels::step_out`, except the last person of a
  kept channel; an agent is removed by a member who may change agents
  (`Agents::leave_channel`); nobody joins by themselves.
- *Asked nowhere else* (`Agents::hold_alone` over `Channels::hold_alone`):
  held in memory before the write, released after; refused while an agent in
  it is in another kept channel or has unfinished work elsewhere.
- All of it holds the membership turn, plus the turn for giving agents work
  (`Inner::choosing`) where turns are involved. Something new that changes
  whether a channel is kept takes both and has its line in
  `crates/api/tests/suite/kept_door.rs`.
- `channel.ensure` takes `kept` (and `alone`) and is idempotent: an open
  channel is found by name, a kept one as the first kept channel of the same
  project with that title that has whoever applied the blueprint in it
  (`Channels::ensure_as`), looked for and made under a turn of its own
  (`Memory::ensuring`, taken before the membership turn) so that steps
  asking at once for one kept channel are handed one (card 1334: a kept
  channel's name is its id, so nothing unique in the table stops a second;
  `door.rs` of the talk suite). It changes nothing of an existing channel, and
  asking for a kept one where an open one has the name is refused. A name
  that is a channel's id, or its letters as a name is written (`ch_1…`
  said `ch-1…`), is that channel or none (`by_id`): a kept one is found for
  whoever is in it and missing for anybody else, and never made again as
  an open one. No open channel is called the way an id is written
  (`id_shaped` in `create_as`). Checked by `bots.rs` (API suite).
- Not enforced (in the README): what a member's own blueprint emits of what
  it heard, the disk and search index, what was said while open, and agents'
  leftovers.

### Kept channels in the client

- Shown as Private, always by title (`calledOf`, `hashed` in
  the classic client's `src/kept.ts`), with a lock (`signs.lock`) where an open channel has `#`.
- Offers are pure functions (`mayKeep`, `mayOpen`, `mayLeave`, `lastPerson`,
  `mayAdd`), drawn only where they do something; refusals show the daemon's
  sentence (`views/keptdoor.tsx`).
- The page re-reads channels on `channel.kept`, `channel.joined` and
  `channel.left`; a channel no longer listed is forgotten as a removed one
  (`gone`, `forgetChannel`). New code that names a channel uses `hashed`; new
  code that keeps something of a channel is told by `onChannelRemoved`.
  Checked by the classic client's `scripts/kept.mjs`.

## A local root in the project channel

A local root takes the ordinary listener's place for messages naming nobody in the project's own open channel
(`agents::heard`). When it leaves, stops, is removed, is invited again or moves away, the usual listener
answers again. A person chooses the next root (`mw agent root <project> <name>`). The architect finishes work already in hand.
So it is while a root's key waits on a channel or card in the Trash (`Agents::out_of_reach`), and in a
thread whose local agent has gone: a reply there that names nobody asks the usual listener. A local agent
that is stopped or leaving has gone, whatever its slot holds. So has one with neither a place nor a credential.

The write ending the place records `agent.root.ended` in the factory journal. The agents' channel reader
posts once per departure, even on replay (`agents::vacated`). It says who left, whether anyone listens and
the command that chooses the next, with the button beside it for a client that has one. A project put in the Trash ends its places without that event: nobody is left to choose for.
Moving to another project or to none ends the local key permanently. An invitation credential survives a move.

## Archived channels

- `talk::archived`: read, listed and found as before, written by nobody,
  restorable. Stored on its row (`channels.archived`); archive and restore are
  each one write (`channel.archived`, `channel.unarchived`).
- Nothing is posted in one: every message goes through `Channels::saying`,
  which reads the row first (`archived::refused` says how to restore). The bot
  is checked before joining by posting (`post_speaker`). Decisions made
  without the database (`enqueue_chosen`, `dispatch`) use
  `Channels::archived_name`, kept in memory by id and name.
- Nothing in one waits unread: its inbox lines open it but are not counted or
  raised (`unread_of`, `tell_in`; client `count`, `channelsWait`).
- Archiving changes no access. Whoever may write may archive; refused while
  something running posts there (`posts_in`) or a turn of it waits or is in
  hand (`Agents::archive_channel`, under the turn for giving agents work).
- In the client it is under a folded Archived part at the foot of the
  workspace's channels (`views/archivedpart.tsx`); an archived conversation is
  under the inbox's Archived part (`asListed`). Archiving is not removal: it is
  still listed by `/api/channels`, so `onChannelRemoved` is not called and its
  groups, pins and folds stay. Checked by the classic client's `scripts/archived.mjs`.

## Renaming

- One place: `talk::renamed`, `Channels::rename` via `Agents::rename_channel`
  (`PATCH /api/channels/{id}` with `name`, `mw channel rename`, Rename… in the
  row's menu). An open channel changes its name (refused if taken); a kept
  channel or conversation changes its title.
- Row and `channel.renamed` are one write, checked against the row as found.
  Who may: its managers. Refused for an archived channel; while something
  running finds it by name (`named_by_name` in `channelled/src/renamed.rs`, beside
  `posts_in`), since the next `channel.ensure` would recreate the old name;
  and for an open one while a turn of it waits or is in hand.
- Ended turns naming an open channel by name are rewritten to its id first.
  Everything else keeps a channel by id and follows the event where it shows
  the name (search index via `said_in`; the client re-reads). `#name` in
  old messages stays. Something new that keeps a channel by name follows
  `channel.renamed`, or uses the id. Checked by the classic client's `scripts/renamed.mjs`.

## Details and managers

- Managers change a channel's details (`talk::managed`): its name, its
  `topic` (what it is for; one line, `MAX_TOPIC` letters,
  `channel.described`), and its managers (`channel.managers`).
- The rule is one pure function (`managed::manages_as`, checked case for case
  with the client's `manages` in the classic client's `src/managed.ts` against
  `crates/talk/tests/cases/managedcases.json`): whoever may write in channels and holds `admin`
  or manages the channel.
- Managers are people in it (`channel_members.manages`), so leaving ends it:
  the maker (in the creating write) and whoever a manager names
  (`Channels::manage`, `POST /api/channels/{id}/managers`,
  `mw channel manager <channel> <who> [--not]`). Every person in a
  conversation manages it. Agents and bots manage nothing.
- The last manager cannot be removed, but may leave; such a channel, or one
  from before managers existed, is managed by whoever manages the factory.
- Checked beside the channel's door (`Channels::writable`), never instead.
  `PATCH /api/channels/{id}` takes `name`, `topic` or both; `mw channel
  describe` sets the topic. New changes to what a channel is call
  `managed::may_manage`.
- Client: Details in the Channel tab (`views/channeldetails.tsx`), editable
  for whoever `mayChangeDetails`; `ManagerLine` on a member's page; Rename…
  only for managers (`mayRename`). Checked by the classic client's `scripts/details.mjs` and
  `managed.rs` (talk and API suites).

## Tabs pinned to the Tools panel

- The Tools panel's tabs are, in order: its own, the tabs the channel pinned for everybody in it,
  then those the reader pinned there for themselves (`panelTabs` in the classic client's `src/pinned.ts`).
- **Its own tabs begin with those every channel comes with** (card 1178): the list in
  `channels/tools.toml` of the application project (`shaped::tooled`, `GET /api/parts/tools`,
  `part.tools`, `mw part tools`), Docs, Channel and Board as it ships. These have no × and no key
  closes them. A person who wants other tabs on every channel changes that file, for everybody,
  and every open window takes it up at once (`toolstabskept.ts`). One that cannot be read is
  passed over for the tabs as they ship, and says why. After them come the panel's own tabs the
  reader added with the +, which close by their × or Delete (`ownTabs` in the classic client's `src/context.ts`);
  a tab taken out of the file is such a tab. Checked by `toolstabs.mjs` and the API suite's `toolstabs.rs`. A tab shows any page of the factory a workbench tab
  shows that makes sense beside a channel (`kernel::pinned::KINDS`: Activity, Measurements, the API,
  a project's page, board, tables and their views, libraries, Analytics, files and pages, pipelines,
  environments, blueprints, a wiki's page, a run), known by one line, its key (`board:shop`,
  `table:shop:tickets#newest`), checked case for case with the client (`crates/kernel/tests/cases/pinnedcases.json`).
- **The reader's own** (the default) are kept with their account (`people::arranged`: `tabs`, each a
  channel and what it shows; `unseen`, the channel's pins they hid; `tools`, the panel's own tabs they
  keep, which a browser that kept them before hands over once). Nothing in the daemon reads them.
- **The channel's** are rows of `channel_pins` (`talk::pins`, a table step at the end of the channels'
  list), kept, trashed, copied and removed with the channel. A message pinned there is one of them (*Messages
  pinned to a channel*, below). Pinned and unpinned by its managers
  (`managed::may_manage`, the details' rule), refused while archived, at most `MOST`, and only what the
  manager may read (`agents::pins`, `Agents::may_open`: Activity with `blueprints:read`, Measurements
  with `fleet:read`, a project's thing where its project is there and readable, a table by
  `Collection::may_read`, a file by `may_read_path`, a wiki's page as the forum lets them).
  `GET/POST/DELETE /api/channels/{id}/pins`; `mw channel pins|pin|unpin <channel> [<tab>]
  [--everyone]`. Each is listed to a reader only where they may read what it shows, asked each time.
  Each change is one write with `channel.pins` (said as anything of the channel is), which names who
  did what and never what the tab shows; the client reads the channel's pins again on it.
- Client: the + at the end of the row is always there (`views/toolspicker.tsx`), keyboard first,
  narrowed by typing, with what the palette's search finds once something is typed; For me or, for
  managers, For everyone in #x. A pin's tab (`views/toolspinned.tsx`) draws its page as the
  workbench's tab does (`views/drawtab.ts`), a board in the Board tab's compact form; a design and a
  repository's Git page open in a tab and say so. The channel's carry a faint filled pin, "Pinned for
  everyone in #x by Ada"; their × (or Delete on the tab) hides them for the reader alone, brought back from the +; a
  manager unpins one for everybody from its body or its menu. A workbench tab's menu, a page's gear and a
  table's, a library's or a board's Settings offer Pin to #channel (`views/pinto.tsx`), the channel the reader was last
  in by name, and Pin to another channel…, a picker over the page (`views/pinpicker.tsx`, over `pinpick.ts`; card 1107,
  the owner: "I cant really seem to select any channels I want" of a menu of every channel twice): a box to find a
  channel by name, each channel the reader is in once (of a project's page only its workspace's), those of the side
  panel's workspace first and the rest after a rule under Other workspaces, each saying its workspace, with For me and,
  for its managers, For everyone at the end of its line; Up and Down a line, Left and Right between the two, Enter
  pins, a choice pressed pins, Escape pins nothing; `pinpicker.mjs` checks it at 1280 and 390. Checked by the classic client's `scripts/pinned.mjs` and the API suite's
  `pinnedtabs.rs`.

## Messages pinned to a channel (card 707)

- A message is pinned for everybody in its channel by card 705's pins, not by a second system: a row of
  `channel_pins` whose tab is of the kind `message` (`kernel::pinned::KINDS`, `{"kind": "message", "id":
  "msg_…"}`, key `message:<id>`, case for case with `crates/kernel/tests/cases/pinnedcases.json`). So it is pinned and unpinned by
  the channel's managers (`managed::may_manage`), refused while archived, kept, trashed, copied and removed with the
  channel, and said by `channel.pins` (which then names the `message`, since whoever hears it reads the channel)
  exactly as a pinned tab is. What differs: it is counted apart (`talk::pins::MOST_MESSAGES`, 100, beside the tabs'
  `MOST`); it is read as its channel is (`Agents::may_open`: `may_read_message`) and pinned only in the channel it
  was said in (`pin_for_everyone`); it is nobody's own tab (`people::arranged` refuses one in `tabs` or `unseen`);
  and `GET /api/channels/{id}/pins` hands each with the `message` as it reads now (`served::marked::pins`, with
  `seen_all`). `mw channel pin <channel> message:<id>` pins one for everybody with or without `--everyone`.
- Client: the pins of the kind are no tabs (`isMessagePin`, `pinnable`); the Tools panel gathers them into one tab,
  **Pinned**, first of the channel's, while it pins any, hidden by nobody (`panelTabs`, `PINNED_MESSAGES`), and the
  channel's head has a Pinned button with their count that drops the same list down under it
  (`PinnedHead`, `PinnedList` in `views/marked.tsx`); each line opens the message where it was said, in its
  thread where it was said in one (`openMessage`), and a manager unpins it there. A pinned message says Pinned by
  Ada over its words (`PinnedMark`). Checked by the classic client's `scripts/savedpinned.mjs` and the API suite's `savedpinned.rs`.

## A message's actions, and the keys of messages

- What can be done with a message is one component (`MessageActs` in `views/marked.tsx`): Reply in thread (where
  nothing is said under it yet), Add reaction (card 1168), Save (a bookmark, filled while saved; `inbox.md`, *Saved messages*) and, for
  whoever manages the channel, Pin to the channel (filled while pinned). Shown while the message is pointed at or
  has the keyboard; on a phone once it is touched (`picked`), a finger's size. In a thread they are there too.
- A channel's and a thread's messages are worked by keys (the classic client's `src/messagekeys.ts`, the `message` context, kept by
  the daemon in `people::keymap::CONTEXTS`): Tab comes to the newest message (the one row with `tabIndex` 0), j, k
  and the arrows go between them, Home and End (g g, G) to either end, r replies in its thread, s saves, p pins,
  each a command of the registry (`message.*`), rebound in System › Hotkeys.

## Reactions and emoji (card 1168)

- An emoji is written as the characters themselves, from the picker on the composer's bar, or under its "…" where the bar has no room (`EmojiButton`, `ComposerMore`,
  `views/emojipicker.tsx`: found by the words of `crates/emojis/shipped/emoji.ts`, the reader's recent first, kept in the browser)
  or after `:` as a shortcode offered as it is typed, the first of an emoji's words with `_` for its spaces
  (`:thumbs_up:`), closed with its colon made the emoji at once (the classic client's `src/reactions.ts`, `views/composer.tsx`, which
  came out of `views/channel.tsx` at its ceiling). A record's and a page's comment box (`TagBox`) offers the same.
- A reaction is one emoji put on a message by whoever may read it and holds `channels:write` or `react`, a row of
  `message_reactions` (`talk::reacted`, decision 0028), read with the message (`Message::reactions`, each emoji
  with who put it there in their order) and said in its write as `channel.reaction`, heard as the message is.
  Under the message a pill each emoji with its count, pressed where the reader's is there, naming who reacted where
  pointed at; a press puts the reader's on or takes it back; Add reaction is among the message's actions and after
  its pills. A message holds 20 emoji at most; one of an archived channel takes none. It goes into the Trash with
  its channel, and its events are forgotten with the channel's messages. `mw react <message> <emoji>`, `unreact`,
  `reactions`, and `mw read` shows them after each message.
- An agent shows on what it was asked that it is at work on it (⏳, taken off when it is done), and that it took it
  only where it is told an emoji for that (none since card 1312), by reactions of its own, put by the blueprint its slot activates (`std/agent-reactions`, card 1177, *What an agent
  does beyond the hard rules* in `agents.md`); nothing is said under the message of an agent at work on it.
  `mw reactions --mine <emoji>` (`GET /api/reactions`) lists what somebody marked with an emoji and has not taken
  back, messages and comments together.

### The factory's own emoji (card 1253, decision 0030)

- Beside the built-in emoji the factory keeps its own, people's: a row each of `emoji` in the factory's own
  database (`crates/emojis`), its name (2 to 32 lower-case letters, digits, `-` and `_`, never a built-in's
  shortcode, which `emojis::shipped` reads from `crates/emojis/shipped/emoji.ts`, the one list), its picture in the row (a PNG, GIF,
  WebP or SVG told by its bytes, 256 KB at most, `emojis::kind_of`), and who added it and when. Kept factory-wide, as
  the themes offered to everybody are: one name means one picture in every channel, conversation, card and page.
- Written by name, `:shipit:`, and kept as those characters; the client draws it as its picture wherever words are
  drawn (`withOwnEmoji` in `views/ownemoji.tsx`, used by `Prose` in `ui.tsx` and `PathsIn` for a card's comments),
  in a reaction (`EmojiShown`) and in what a shortcode typed offers (`shortcodeFound`, the factory's own first; one
  typed whole with its colons stays as typed, not taken by a built-in found by that word). Whoever cannot see them
  (no `emoji:read`, a published site's reader, `mw read`) and everybody after one was removed reads the name.
- A reaction may be one of them, kept as `:shipit:` (`kernel::emoji::reacted`); put on only while the factory has
  it, asked in the write that puts it on a message (`emojis::refused_in`) and before the write on a comment
  (`Emojis::usable`). Taken back always.
- Seeing them takes `emoji:read`, adding one `emoji:write`; removing one is for whoever added it, or `admin`, with
  `emoji:write`. A member holds the area, an agent nothing of it until given it. Routes (`channelled/src/emojied.rs`):
  `GET /api/emoji` (each with `may_remove`, and `may_add`, `most_bytes`), `GET /api/emoji/{name}` (the picture, inert
  opened by itself: `nosniff` and a sandbox that loads nothing, and fetched by the page's own address with `by`,
  `served::carried`), `POST /api/emoji?name=` (the picture the body), `DELETE /api/emoji/{name}`. `mw emoji list |
  add <name> <file> | remove <name>`.
- Removed into the Trash (`Kind::Emoji`): the row stays, marked with its Trash row in the same write
  (`emoji.removed`), its name held while it is there; given back by whoever could have removed it
  (`emoji.restored`); deleted for good with its row of the Trash (`emojis::forget_in`). Each event is heard by
  `emoji:read`, and the client reads the list once and again as it is told (the classic client's `src/ownemoji.ts`).
- Client: the picker's Custom section first, found by the same search, with Add emoji at its head for whoever may
  (the small form `AddEmoji`: a picture chosen, pasted or dropped, its name made from the file's, how it will look,
  Add), and Remove in the foot while the keys are at one the reader may remove (Moved to Trash, with Undo). The
  arrows move among rows that need not be whole (`movedAmong`). Tests: the API suite's `ownemoji.rs`, the command
  line's `ownemoji.rs`, the classic client's `src/ownemoji.test.ts`, the classic client's `scripts/ownemoji.mjs`.

## A question asked in a message (card 1372)

- A `decide` block in a message's words is a question, read as a page's is (`kernel::topics::decide`: its
  choices, `asks:`, `who:`, `many:`, its question and id), in any channel. It is no conductor's offer: anybody's
  message may ask one, and pressing a choice starts nothing.
- **Kept beside the message, never in it** (`talk::decided`): rows of `message_decided` (the channels' last
  step), one an answer numbered by block: a choice (several where it says `many`), words of the answerer's own, or
  both, with who and when. The last choice is the answer; every row is its history, so a changed answer keeps the
  ones before. The rows go into the Trash with the channel and back, and go for good with it.
- **Who answers**: whoever may read the message and holds `channels:write`, of a channel not archived, held first to
  `who:` as a page's question is (`decide::refused`): an agent never answers a block for people, and words with no
  choice answer nothing, so an agent may reply under any question.
- **One write**: the row, `channel.decided` (heard as the message is, forgotten with the channel's messages) and a
  `decided` line, `why` `message`, about `<message>#<block>`, placed in the channel. Told: its author, whoever
  `asks` names and whoever answered before, never whoever answered, each that may read the channel then. Passed
  over as a line of the channel is once its owner may not read it (`inbox::passed_over`). An external agent hears it.
- **Read** with the message (`Message::decided`, the same shape as a page's blocks) and by `GET
  /api/messages/<message>/decided`; answered by `POST /api/messages/<message>/decide` (`channelled::decided`).
  `mw read` prints each under its message, and `mw decide <message> [<block> <choice>...] [--comment W]` lists and
  answers them (`commanded::answered`).
- **Drawn** as a page's are (`views/decideblock.tsx`): `views/channel.tsx` hands the message's words with each block
  read in its place (`placeAsked`, one in a tab of a tabs block too) and the message through `AskedIn`
  (the classic client's `src/msgdecided.ts`). A block of `many`
  is choices pressed on and off, each press an answer, the last one left kept. `channel.decided` has the message
  read again wherever it is held, and so does `channel.message` of words that may hold a block, so that one said
  while the channel is open is pressable at once. Its inbox line opens the channel at the message. Checked by the API suite's
  `msgdecided.rs`, the CLI suite's `decided.rs`, the kernel's `decide.rs` and the classic client's `scripts/msgdecide.mjs`.
- **Long lists** (cards 1479, 1480): its choices under `group:` headings, as many as the factory's `decide.most`,
  drawn with a box to find one past `decide.find_after`, and the conductor's note to an agent that asks with more
  choices under no heading than `decide.group_after`: *Long lists of choices* in `inbox.md`.

## The Channel tab of the Tools panel

- What is set on a channel is under the Tools panel's Channel tab (`MEMBERS`
  in the classic client's `src/context.ts`, stored as `channel`; an older `members` maps to it,
  `tabNow`), reading Details, Members, Settings and Running here
  (`ChannelSettings` in `views/channelset.tsx`): private or open, leaving,
  archiving, a conversation opened as a channel, Discussions…. Channel and
  conversation heads have no gear. Each settings line is the same one the
  row's menu offers, built by the same function (`doorItems`, `archiveItems`,
  `conversationItems`). Something new set on a channel is a line there.
- Members are read about in one place, the Tools panel's member list
  (`showMember`, `Members` in the classic client's `src/views/context.tsx`; `listed` in
  the classic client's `src/members.ts`): people, agents and bots, each a card
  (`MemberCard`), then the one pressed. Which blueprint had the bot post is
  shown there, never in the channel. A model on an agent's card is the
  provider's name, else the chosen name, else the reported id made readable
  (`readable` in the classic client's `src/modelsaid.ts`). An agent's card says what it is
  doing as a bar of its steps, or a thin one where it listed none (*What an
  agent is doing* in `docs/working/client.md`).
- A person writing in a channel, or a thread of it, is said to everybody
  else there as it is: `POST /api/channels/{id}/typing` (whoever may write
  in it; a person only, never an agent) says `channel.typing`, kept nowhere,
  said as anything of the channel is (`talk::typing`). Archived, nothing is
  said. Played by the API suite's `tasklists.rs`.

### What runs in a channel

- Whether an instance posts in a channel is read from a param or state word
  called `channel` (`posts_in` in `crates/talk/src/bots.rs`). A
  blueprint that names its channel otherwise is not found.
- A message says the project it is about where whoever said it works for
  one (`Message.about`, `messages.about`, `about` of `channel.message`):
  `channel.post` the instance's project, an agent's answer and an agent's
  own post its slot's. Several projects' fleets may report in one channel
  (`fleet.md`, *Where a fleet reports*), and it is what tells their lines
  apart: the client shows it beside who said it where the channel is not
  that project's (the classic client's `src/fleetchannel.ts`; two lines of the bot of
  different projects never read as one), `mw read` too, and an agent is
  shown it in each line. Something new that posts for a project says
  `Place.about`.
- Running here (`RunsIn` in `views/runsin.tsx`, over the classic client's `src/runsin.ts`) lists
  each live instance that posts there, as the daemon reports
  (`GET /api/channels/{id}/running`, `posts_in` over every live instance), to
  whoever reads the channel and holds `blueprints:read`. For whoever may apply,
  an instance with no parent has Settings… (a form from its current blueprint
  in the drawer via `Applying`, the channel param kept, re-applied through
  `/api/apply` with its blueprint, key, project, environment and labels) and
  Stop… behind a confirmation. It is re-read on apply, change or end
  (`heardOf`); nothing polls.

## Discussions

- A channel's agents discuss in threads where the channel enables it
  (`std/discuss`, its params the settings; `docs/discussions.md`). Every
  decision is `kernel::discussed`: whether a message begins one, belongs to
  one or neither (`takes`), whose turn and whether over (`next`), what is
  posted as a stretch ends (`ending`), what an agent is told of the others
  (`brief`).
- The keeper is `talk::discussed` (`discussing` per channel, one row per
  discussion), each change one write with `channel.discussion.*` (on
  `journal::HERE`, scoped as the channel), held in memory.
- Dispatch is the one door (`Agents::handed` in
  `crates/agents/src/discussing.rs`): a message that begins a discussion or
  is in its thread gives no agent its own turn; with a lead, a person naming
  no agent goes to the lead.
- Turns are `agent.task` decided by `std/discussion` (a behaviour, in
  JavaScript: `behaviours/std/discussion.js`), each keyed `turn-<nth>` and
  asked by the word `<root>:<stretch>:<nth>`, bounded by the cap, with
  `thread:<root>`, shown the thread at turn start (never baked into the
  prompt). Its ending posts once (`says` of `discussion.end`).
- A message's kind (a plan, something to discuss) is a mark it is posted with
  (`kernel::discussed::MARKS`, `messages.mark`), never read from its words; an
  agent's answer is marked by the word its turn ends with where the channel
  takes plans (`Agents::plans_in`).
- Outside discussions, agents and bots answering one another start at most
  thirty turns an hour per channel, counted across restarts, then wait for a
  person, who is told (`Agents::may_start`).
- A person ends a discussion without answering (`Channels::end_discussion`,
  one write; the route then stops the stretch).
- New settings are a param of `std/discuss` and a field of `Settings`; new
  decisions are cases of `kernel::discussed`.

## Limits a channel says

What a channel's agents are held to is a setting of the channel, with the
factory's usual where it says nothing and what ships where that says
nothing either (`talk::limited`, card 720):

- `turns_an_hour` (30): how many turns the messages of its agents, and
  apart from them of its bots, may start in an hour before they wait for
  a person, who is told in their inbox (`agents::discussing`'s
  `may_start`). From 0 to 10,000.
- `shown` (12): how many of its earlier messages an agent is shown with a
  new one, or of a thread's, besides the message it hangs from
  (`agents::heard`). From 1 to 500, which is the most read at once.

A channel's own are two columns of its row (`turns_an_hour`, `shown`,
nothing where it says nothing), so a copy, a move and the Trash carry
them with it; the factory's usual is kept in the factory's journal
(`kv`, `talk/limits`). Both are read as each message is heard, so a
change holds from the next message, in every channel it reaches. A
channel's are changed by whoever manages it, the usual by whoever manages
the factory, each with `channel.limits` in the same write:
`GET`/`PUT /api/channels/{id}/limits` (what holds, its own and the
usual), `GET`/`PUT /api/channel-limits`, and `mw channel limits <channel>
[--turns N|usual] [--shown N|usual]`, `mw channel limits --usual …`. A
value said as `null` (`usual`) is said no more.

## The factory's bot

### A project's own: its conductor (card 859, C4)

- **The channel decides who speaks.** In a channel of project P the
  factory's bot is P's conductor: `post_speaker` posts there as
  `conductor:<P>`, named after the project and the bot ("Shop conductor",
  `Speaker::name_in`, `Channels::speaking_in`), and in a channel of no
  project as the factory's own (`bot:<name>`). A message keeps the author
  and name it was said under.
- **Membership is handed over, never taken.** As a project's conductor
  starts (and at every start, for each that runs), the bot's place in each
  of that project's channels, kept ones too, is handed to the conductor
  (`Channels::hand_over`, through the daemon's own reader and under the
  membership turn); where the bot was not a member, the conductor is not
  either, until a member's process posts there. The same done twice does
  nothing. `call_speaker` renames every conductor's member with the bot.
- **What it answers to.** `@<project>-<bot>` (`@shop-conductor`, the slug
  of its name, `Speaker::handle_in`) and `@<bot>` in the project's
  channels reach it, as whoever spoke, held to the bot's ceiling
  (`bidden::answer`). A blueprint's bot may be called neither
  (`channel.join`).
- **Named in code or a quotation, it is shown, not spoken to** (card
  1070). Where a mention addresses the factory's bot (as itself or a
  conductor) it is `talk::channels::addressed`: the message's mentions
  outside a block of code, a span of code and a line beginning with `>`,
  the one rule in `kernel::spoken` (read as the client draws a message,
  `prose.ts` and `codeblocks.ts`; cases in the kernel suite's
  `spoken.rs`). It decides whether the bot hears (`Speaker::heard`),
  which name was called and where the command begins (`commanded::after`),
  and whether an agent leaves the message to the bot (`to_a_bot` in
  `Agents::dispatch`). Every other mention (an agent, a person, a
  blueprint's bot, a council, the inbox, `mentions` on `channel.message`)
  is every `@name`, code or not, as before: unchanged on purpose here.
- **Credits by project, at read.** A record's history and what the bot did
  lately say what the bot did in a project as that project's conductor
  (`Collections::bot_in`, from the record's table, or from its id where
  the row is gone, `Speaker::project_of`); what is stored is as it was. A
  card's Members has `conductor:<project>` on what it moved.
- The project names are told to the bot by `conducting` before anything
  is taken up, and kept as projects come, are renamed and go.
- **A word it could not say is owed, never told.** A project's failures
  are said in the channel named after it, only as a member. Where that
  channel is there and the conductor is no member, `std/conductor` 7
  decides the failure `unsaid` (`process.unsaid`, with why), never `told`.
- Each sweep after, and its being added there (`channel.joined`), says
  what is owed once it may, and decides it `told` over `unsaid`
  (`Store::decide_again`). Its setting `keep_unsaid` (true) turns it off.
  A project with no such channel has nowhere to say it: the inbox line is
  the word, and the failure is told. `owedwords.rs` plays 500 at once.
- **A page at a time.** `std/conductor` 8 asks `process.owed` for at most
  its `page` of failures (50; at most 80), to decide and owed together,
  the oldest first. The rest stay undecided rows. With more owed, it says
  `process.owing` last and hears it, so each page is a run of its own,
  under the 256 decisions a run may make. `owedpages.rs` plays 500.
- **A failed project's conductor is given again at once.** The factory's
  `std/conductor` 9, hearing it fail while the daemon runs, decides the
  failure and gives the project one again (`conductor.ensure`). Past
  `again_most` failures within `again_within` (3 in `10m`) none is made
  until the next start, and why is said (`held`). `conductoragain.rs` plays it.
- The factory's own failing tells its owner and whoever its `told_also`
  names, each `user:<id>` or `agent:<name>` (`conducting::answer`), as the
  kind of notice `conductor.failed` (`docs/working/inbox.md`, *The factory's
  own lines*).

### The factory's conductor's channel, and offers (card 860, C8)

- **`#conductor`** is made by the daemon as the owner as a start takes the
  conductors up (`conducting::greeted`): kept to its members, in the
  product's workspace, with the factory's conductor (`bot:<name>`, the
  bot's own in a channel of no project) brought in by the owner's leave
  under the membership turn. Its id is kept in the factory's `kv`
  (`conductor/channel`), so a channel the owner renames is still it. A
  factory with no owner has none until it has one. Made only where the
  program that runs the factory says so (`Config::greets`, which `serve`
  says unless `--workspace off`): a test's own node has none, as it is
  given no workspace, and nor has a client check's daemon but the
  walkthrough's and `greeting.mjs`'s. What failed of no
  project, and a project's conductor that failed, are said there.
- **Said once ever.** On its first run, and at each start, the factory's
  conductor (`std/conductor` 3 and on) says what `process.owed` says it owes:
  the greeting on a new factory (`conductor/born` is `new`), the note on
  one from before, through `conductor.say` with `once`. The mark
  (`conductor/once:<word>`) is written in the write that posts
  (`talk::Place::once`, `talk::said`), so a start, a changed settings file
  or a new version says neither again. No inbox line, no notice. Its words
  are `prompts/conductor/greeting.md` and `note.md`, with `{owner}`,
  `{product}` and `{projects}` filled as it is said.
- **Offers.** A message may carry `offers` (`messages.offers`, `channels
  20`), and only `conductor.say` puts them there: each `{ key, title,
  says, blueprint, with }`, from `std/conductor`'s `offers` setting. In
  `with`, `{channel}`, `{message}` and `{taker}` are filled as one is
  taken. `GET /api/messages/{id}/offers[/{key}]` says what each begins
  and whether it began it for whoever asks; `POST
  /api/messages/{id}/offers/{key}` takes one: whoever presses must read
  the channel and the message must be a conductor's; the blueprint is
  applied as them through the same door as `POST /api/apply`, under the
  key `offered-<key>-<them>`, so a second press finds it (live, or done)
  and begins nothing; it says `message.offer.taken`. `@` for the message
  is the factory's conductor's greeting or note. `std/conductor` 3 was
  raced against 2 on the same work, each in a factory of its own
  (`Config::conductor_at`, `api`'s suite `conductedraced.rs`): the same
  adopting and telling, and the greeting once besides. `std/conductor` 4
  is 3 that looks again at what it owes once it listens (its own
  `instance.active`, the handler `listening`): its handlers listen only
  from then, and its first run reads what it owes before, so a project
  made between the two (as one made just as a new factory starts is) was
  given no conductor until the next start. Played by `conductors.rs`
  (`Config::conductor_held` holds the factory's first `process.owed`
  while a project is made), and raced against 3 in `conductedraced.rs`.
  Conductors left at 3 are carried to 4 as the daemon starts: the
  factory's is applied again over its own, and its first steps on the
  new text apply each project's again (`conductors.rs`). `mw offer`,
  `mw tour`, `mw begin a project`, and `@conductor tour` / `@conductor start a
  project` are the same. The client draws the buttons under the message
  and says what one begins before it does (the classic client's `src/views/offers.tsx`).
- **What they begin.** `std/tutorial` says each step under the greeting
  and `wait`s for the person who took it to do it (a line in a channel, a
  page, a table, a card, an agent), as them, each wait heard from where
  the one before it heard. `std/starter` is one step, `project.begin`
  (`setup::begun`): a project added and set up as adding one with
  `set_up` does, and refused where its name is taken.

### What blueprints post

- Blueprints post through `channel.post` (`crates/talk/src/actions.rs`): as
  the bot named by `as:`, else as the factory's one bot (`studio::speaker`,
  `Channels::post_speaker`), with the step kept on the message (`said_by`). No
  blueprint names the speaker; one that needs the bot's name gets it from
  `channel.ensure` (`speaker`). The client shows such a message as the bot's
  only, opening only `detail` (a full error). Rust's own posts also use
  `post_speaker`; nothing new is posted as `system`. The bot's name is in the
  journal's `kv` (`speaker`), taken into a copy.
- `channel.post` is idempotent: a re-run step finds its message by run, step
  and execution (`Channels::said_already`, `SaidBy.doing`; `ActionCx::doing`
  distinguishes each try, hook entry and task element). Message, attachments
  and event are one write (`Channels::insert`); a message an earlier version
  wrote but never emitted is announced when found. A post of a run that
  keeps nothing, begun again in the place of one a stop cut, is found by
  the asking instead (`Channels::said_anew`; *Taking up a step* in
  restarts.md).
- Something new an action leaves behind records which step left it and looks
  for that when `ActionCx::again` says it is a re-run; only then may it
  declare `.idempotent()`.
- `record.add`, `board.add` and `record.comment` are found the same way
  (`crates/studio/src/left.rs`): their events carry `doing` (from
  `Through::doing`), and a re-run reads that topic for its run in the
  project's journal (`Journal::said_of`) from a little before its try began
  (`ActionCx::began_at`, `Journal::place_before`). Tables kept as files, by a
  store service or as documents are refused instead (`Studio::left`). Checked
  by `twice.rs`. New record-adding steps emit `doing` (`left::mark`) and look
  with `Studio::left`.
- A failure is reported once, by its innermost reason (`reason` on
  `run.failed`, `instance.failed` and a step; the full chain is
  `kernel::why`). `instance.failed` says which `call` waits on it
  (`called_by`) and whether it may fail (`let_be`), so the fleet's failure
  handlers (`trouble`, `let_be`, `slipped` in `std/fleet`) skip what a step
  will report anyway.

### Who the bot credits on records

- A blueprint step's change to a record is shown as the bot's (`through` on
  `board.item.created` and `record.created`; `board::told_as`,
  `Board::add_through`), by the bot's current name, never as whoever applied
  it, who stays the event's actor and `by`. The blueprint is shown after the
  line (` · via std/lane-round`: `viaOf` in the classic client's `src/journey.ts`).
- A card a board's rule gives an agent is said as the bot's too, in the
  words the step hands the board (`worded.assignee` of `board.item.updated`:
  `assigned it to shop-worker-1 · by the rule for Ready`, from
  `deciding::rules::assigned_words`). A board's rules are said with the
  bot's current name (`served::rules`, `GET /api/board/{project}/rules`).
- Wording is `kernel::worded` (`as_called`), applied when a line is written
  and when read (`Collections::history`); the client uses the name it read
  (`saidNow`, `whoNow`, `addedBy`).
- A step's own `emit` carries no `through`; the history keeper finds the
  blueprint from the emitting instance (`studio::through`,
  `Engine::running_in_hand`, `runs::behaviour_kept`). Checked by `lanes.rs`
  and the studio suite's `stepped.rs`.
- `wrote` (an agent's actor only) names whose work a step adds a record from
  (`kernel::worded::from_what`, `fromWhat`); it grants nothing, and shipped
  blueprints pass only what is known. Checked by `wrote.rs`, `featured.rs`.

### Every bot

- Bots are members too. `GET /api/bots` (`routes/bot.rs` over
  `talk::bots`) hands the factory's own (`speaker`: name, actor, how many
  channels the caller reads it is in) and each other bot of a channel the
  caller reads (`Channels::readable`): its channel and project, what it
  answers to (`@name`), whether it is in the channel yet, and, for whoever
  holds `blueprints:read`, the instance that runs it (shown as instances
  are), its blueprint and whether that runs. A bot is found as a `bot:`
  member; what runs it is the instance that posts there (`posts_in`) under
  that `name`, a live one before one that ended; a live `std/bot` not in
  its channel yet is listed as coming in. Nothing is stored for it.
  Project settings have no bots kind yet (`settings::file::KINDS`): the
  bots a project runs are those applied for it.
- Shown as the Members page's Bots tab (`views/bots.tsx` over
  the classic client's `src/bots.ts`, `/#/members/bots`): the factory's bot first (face,
  name, Rename… for whoever holds `admin` through `POST
  /api/system/speaker`, `BotHolds`, `BotDone`), then each bot of a channel;
  a channel's bot pressed opens its settings (`openSettings` of
  `views/runsin.tsx`) for whoever may apply, else its instance, else its
  page. Read once and again on `HEARD` (`heardOf`: a process changed or
  ended only where it runs a bot listed, since every process of every
  project read them again, a conductor keeping its runs among them as the
  owner's zone was kept); `mw bots` prints the same.
  Checked by `bots.rs` (API and command line suites) and
  the classic client's `scripts/bots.mjs`.

### Councils

- A council is a member of a channel of its own kind (`council:<name>`,
  `talk::channels::taking_part`), beside people, agents and bots: several
  seats asked one thing, what they said counted (`docs/councils.md`, card
  300). It is `std/council` applied to the channel, its params its
  settings (seats, mode, outcome, needed, words, scale, turns, within,
  waits), read and checked as it is applied (`council.seated`, in
  `deciding::council` over `blocks::council`); nothing else is stored for
  it. It joins with `channel.join` `kind: council` and leaves as it stops.
- It is listed with the bots (`talk::bots`, `GET /api/bots`, `mw bots`,
  the Members page's Bots), with `kind: council` and, for whoever reads
  what is applied, its `settings`. A message naming it and no agent is no
  agent's (`to_a_bot` in `Agents::dispatch` takes bots and councils).
- Named by a person, or an agent of its `askers` (none sits on it, so what its seats say never asks it), it starts
  `std/council-session` keyed `council-<name>-<message>`, held in the
  thread of that message (of the thread, where the message was in one):
  it says who is asked (`channel.post` `as` the council, `kind:
  council`); in `discuss`, the agents take turns in the thread
  (`discussion.next`, words `council/discuss.md`) until all agree or the
  turns run out; then every seat is asked at once, an `agent.task` in the
  thread (`thread:<root>`, `channel`) asked by the word
  `<root>:seat-<n>`, which answers there as the agent and works in its
  project's folder; what they said is counted (`council.tally`), said by
  the council in the thread, and told to whoever asked (`inbox.tell`,
  why `council`, a `message` part). The words seats are asked in are
  `behaviours/std/prompts/council.md` and `council/*.md`.
- **Its room** (card 1076, P1 of `docs/design/councils.md`, decision
  0031). `std/council` 6 makes sure, as it is applied, of an open channel
  of its channel's project (or of none) named `<channel>-<name>-room`
  (`channel.ensure`, kept as `kept.room`, handed to each session as
  `room` and `room_name`), so that the council is the one member of it in
  the asking channel. `std/council-session` 4, handed a room, says in the
  asking thread only who it asks (saying the room) and what they came to;
  each agent or person seat is handed a ballot (`ballot-<n>`, a
  `channel.post` with no `as`, so the channel's bot says it: a project's
  conductor), naming the seat and quoting what was asked with every `@`
  made to name nobody (`@` and a zero-width space: what the bot says
  naming a member of the room would ask it), and the seat is asked in its
  thread (`channel` the room, `thread:<ballot>`), answering there as
  itself and brought into the room to answer only (`joined.rs`). A
  person's seat is told in their inbox with the ballot as its part and
  waited for in its thread. In `discuss` the agents talk it over in a
  thread of the room the bot opens (`talk`) and answer in it, with no
  ballots of their own; an agent asked alone in its ballot is told so
  (`council/ballot.md`). Handed no room (a session begun under 3, or one
  of a council of 5 or before not applied again since, both answered by
  these texts: `behaviours::WAS`), it asks in the asking thread as 3 did.
  The client folds what the council came to (`foldOf`,
  `views/councilsaid.tsx`: each seat's line under a button), says on the
  council's card where its seats answer (`roomOf`) and lists its seats
  that are members of the channel from before, each with Remove
  (`seatsIn`, `RemoveAgent`). Checked by `sat.rs`, the simulation's
  `roomed.rs` and the classic client's `scripts/council.mjs`.
- **Its ballots, kept private** (card 1076, P2 of `docs/design/councils.md`).
  `std/council` 7, applied for a channel of a project, declares
  `council-sessions` (Council sessions) and `council-ballots` (Ballots),
  each `reads: private:councils` and `by_hand: false` from its first
  declaration, gives itself its views of them (`council.carried` with no
  table to carry from), keeps them in `kept.tables` and `kept.ballots`, and
  hands its sessions `ballots: true`. Declaring a table kept private takes
  its scope, so applying it takes `private:councils`: refused, it fails
  saying so (`privately` in `council.js`), and a council applied before goes
  on as it was (a failed apply keeps the version before). A council of 6
  or before not applied again since hands no `ballots` and its tables of
  before (`review-councils`), and its sessions do as 4 did.
  `std/council-session` 5, handed `ballots`, reads each seat's word the
  round before as it begins (`before`), writes each seat's ballot as a row
  before it is asked (`ballot-row-<n>`, `record.add`: the session, seat,
  question, format, what was handed, `within`, `word_before`, `status:
  handed`), asks an agent whose answer fits no option once more in the same
  thread (`seat-<n>-again-asks`, words `council/again.md`; `seat-<n>-again`,
  `agent.task` asked by `<root>:seat-<n>:again`; a second miss is no answer,
  "twice it did not end with …"), writes each ballot what its seat came to
  as it ends (`ballot-answered-<n>`, `record.update`: word, reason, status,
  `asked_again`, `program` and `model` from `agent.task`'s outputs of the
  slot, cost, seconds), and ends with `came`, `says` and `figures` only.
  What withholds the session's runs from a reader of blueprints who does
  not hold `private:councils` is general: `api::handed` (`security.md`,
  *A run, by where its steps acted*). The client offers a council's tables
  on its card only where the reader's list of the project's tables holds
  them (`tablesOffered`), the seats' as Ballots. Checked by
  `balloted.rs` (the tables kept private, read by nobody without the
  scope, a ballot written before its seat is asked, a miss asked again
  once, the run withheld, applying refused, raced against 4), `sat.rs`, the
  simulation's `balloted.rs` (stopped at each of 88 places: nothing
  written, handed or asked twice) and `upgraded.rs` (two councils of one
  project, one left on 6 mid-session).
- **Blind seats** (card 1076, P3 of `docs/design/councils.md`). `std/council`
  8 takes `blind`: `yes`, `no`, or empty for its usual. Applied, it reads
  what may keep it from being blind (`apart` in `council.js`): a person's
  seat, `discuss`, a channel of no project, no agent's seat; then
  `channel.may_bring` of its agent seats, which says each `kept_out`
  (no wall, a factory with none, a sign-in not told apart) and whether the
  applier holds `agents:write`. Set `yes`, any of those fails it, in a
  sentence naming the seat and ending "or make the council open (`blind` =
  `no`)"; left to its usual it is blind where none does (`kept.blind`), and
  open otherwise, keeping why where blind was in reach (`kept.open_because`,
  shown on its card); `no` is open, as 7 was. A council of 7 not applied
  again since keeps no `blind` and is open. `std/council-session` 6, handed
  `blind`, makes each agent seat's **seat channel** as its ballot is
  handed (`seat-channel-<n>`, `channel.ensure` with `kept`, named `@review
  in #shop · ann`, found again by that name among the project's kept
  channels its applier is in; two sessions at once make one, since a step
  making sure of a kept channel holds `Memory::ensuring` from the look to
  the making, card 1334), brings the agent in to answer there
  (`seat-in-<n>`, `channel.bring`), has the project's conductor say the
  ballot there (`ballot-<n>`; the conductor joins the channel as it says
  it) and asks the agent in that ballot's thread, so the turn, its answer,
  a miss asked again and what is emitted of them are the channel's
  (`Agents::kept_of`): read by its members, its applier, its agent and the
  conductor. The asking thread says "Each answers in a channel of its own";
  the room holds nothing of the session; a seat channel is no conversation
  and raises no inbox line. Bot seats run as before; person seats are
  refused as it is applied. Checked by `blind.rs` (a seat at work reads
  nothing of another by its own credential; the spike's open council, which
  does; the refusals; the miss asked again in its channel; a person who is
  not the owner making a seat channel; `channel.bring` taking
  `agents:write`), the simulation's `balloted.rs` played blind, and
  `upgraded.rs` (a council left on 7 asks in its room until taken onto 8).
- **Its procedure and formats** (card 1076, P4). `std/council` 9 takes
  `procedure` (the blueprint its sessions `start`; `std/council-session`),
  `memory` (`own`, `fresh`, `all`), and a score's `pass` and `least`, and keeps
  `kept.procedured`, from which it starts its procedure and hands its
  sessions `memory`, and `pass` and `least` where set; a council kept with
  none starts `std/council-session` and hands none. A start that fails says
  so in the asking thread as the council (`unstarted`). `std/council-session`
  7 asks its `questions` in turn (one in the session's format where none is
  said): each question's steps are the first's keys behind `q<n>-`
  (`q2-asks`, `q2-ballot-row-1`, `q2-seat-1`, `q2-tally`), a seat's channel is
  one step for every question (`Steps.decide` decides a key once an
  answer), each ballot row says its `question` and the format it was handed
  with, and `leads[came]` names the next question; the asking thread is told
  each question's count ("Question 1: …"), the session's row and end are the
  last's, and `said.questions` holds each. A seat's memory is
  `seat-<n>-remembers` (`own`, words `council/before-own.md`) or `remembers`
  (`all`, `council/before-all.md`, the reasons in the order of their words),
  of the first question's ballots of the round before (`wordsBefore`), put
  after what every seat is asked. From `std/council-session` 12 (card 1334)
  it is of each question's own ballots of the round before, read by question
  (`beforeOf`; a whether-question's rows, kept with the format `verdict: talk
  or alone`, apart), a question after the first under its own keys
  (`q2-seat-<n>-remembers`, `q2-remembers`), and each ballot's `word_before`
  is its own question's (`procedured.rs`, the session's cases). A score's bar is `blocks::council::Bar`
  (`counted_by`, `council.tally`'s `pass` and `least`). Checked by
  `procedured.rs` (a procedure loaded live runs the next session and one
  under way finishes as it began; a ballot keeps its format; the pass mark;
  memory own, all, fresh), the cases of `deciding`'s `council.rs`, and the
  simulation's `balloted.rs` played with the example of two questions.
- **Talking it over** (card 1076, P5). `std/council` 10 takes `discussion`
  (`none`, `asked`, `always`; empty, as `mode` says) and hands it to its
  sessions where said; asked or always, `council.seated` holds it to two
  agents at least as `discuss`. Blind with a discussion is no longer
  refused. `std/council-session` 8 reads each question's discussion (its
  own, else the session's, else `mode`): `asked` hands each seat a ballot
  of `talk` or `alone` first (`whether`, keys `whether-…` and
  `q2-whether-…`, words `council/whether.md`, rows of Ballots with format
  `verdict: talk or alone`), and where it passes, or where it is `always`,
  its agents talk it over in a thread of the room (`discussed`, keys
  `talk`, `first`, `talk-<n>`, `turn-<n>`, `next-<n>`, behind `q<n>-` for a
  question after the first, its turns asked by `<root>:q<n>-turn-<n>`).
  Open, each votes in that thread; blind, each votes in its own channel, its
  ballot carrying what each turn said there ("What the seats said in #… before
  this vote"). From `std/council-session` 12 (card 1334) that is the room's
  thread as it stood once the talk ended, read whole by `channel.thread`
  (`talk`, `talk-read`: each message after the one it hangs from, as
  `<name>: <body>`), so what a person said in the talk is carried too; 11
  carried the turns' replies alone, the session having no action that read a
  channel. `channel.thread` (talk, `channels:read`, read as whoever applied
  the council) reads any thread its reader may read. The asking thread is told what they chose above each count.
  Checked by `talkedover.rs` (asked: both choose to talk, a split is no
  talk; blind: the talk in the room, each vote's ballot in its own channel
  carrying it; a procedure's second question talked over under its own
  keys), the session's cases, and the simulation's `balloted.rs` played
  talking it over first.
- **A captain** (card 1076, P6). `std/council` 11 takes `reporter` (`bot`, or
  `agent:<name>`), `captain_sees` (`named`, `numbered`) and `report`
  (`reasons`, `count`), each refused in a sentence where it is none of
  these, and hands each to its sessions where it is not its usual; blind,
  its captain is asked of `channel.may_bring` with its seats. `std/council-
  session` 9 (`parts/council-session-captain.js`) asks the captain once
  the last question has closed: the channel's bot posts its ballot
  (`captain-ballot`) in the room or, blind, in its seat channel
  (`seat-channel-captain`, `seat-in-captain`), its words are
  `council/captain.md` handed every ballot of the session (`captain-asks`,
  by name or `Seat <n>`, each question's count and the whether-question's),
  and it is asked in that thread (`captain`, by `<root>:captain`, held to
  `within`). Its words are said in the asking thread under the count ("From
  the captain, cleo (its own words; the count above is the council's)"); a
  failure, a cut or nothing said leaves the count with "The captain, cleo,
  wrote nothing: …". `report = count` leaves each seat's reasons out of the
  asking thread. The session ends saying `captain: wrote` or `wrote
  nothing`, never what. Checked by `captained.rs`, the cases, and the
  simulation's `balloted.rs` played with a captain. From `std/council` 13
  (card 1334) the Council sessions it declares have `captain` and
  `captain_said` (group Captain) and its kept tables say `captains`, so its
  sessions are handed `captain_kept` where it has a captain, and
  `std/council-session` 12 writes the captain's words, or "wrote nothing: …",
  on the session's row (`captain-row`, `record.update`) before the count is
  said; a council of 12 not applied again since hands none, its table lacking
  the fields (`captained.rs`).
- **Seats that rotate** (card 1076, P7). `council.seated` reads `role:<word>`
  and `among:<name> …` beside named agents, counts them as agents for
  `discuss`, and refuses a named agent twice. `std/council` 12 takes `pick`
  (`random`, `first`, `turn`, `least`, `rank`), handed to its sessions where a
  seat is of a role or a list; blind, it asks `channel.may_bring` of its named
  agents only. `std/council-session` 10 draws as it begins, before it says
  anything (`draw`, `agent.draw`, a step, so a stop after it draws nothing
  again, and one inside it draws again, changing nothing), with its captain as
  `not` and `blind`; every question, the talk and the captain's view are of
  the agents drawn. `agent.draw` (`agents`, `drawing.rs`) reads who could take
  work for each seat (`could_take`, in the order `pick` names; `random` by
  `kernel::id::random_below`), passes over, blind, any `kept_out`, under the
  choosing lock, and leaves `deciding::drawn` to draw (never an agent of
  another seat nor one passed over; nobody, and why, where nobody is left); it
  queues nothing. A seat with nobody has not answered, at once, and is handed
  no ballot. Checked by `rotated.rs` (never twice in a session, never the
  captain, too few never waits, named twice refused, blind passing over an
  agent with no wall, two sessions at once both ending), `deciding`'s
  `drawn.rs`, the cases, and the simulation's `balloted.rs` played with drawn
  seats.
- A person's seat is told in their inbox (`inbox.tell`, why `seat`, a
  `message` part opening the thread) and is what they next say in the
  thread, a `wait` for their `channel.message` there held to `waits`; a
  bot's seat is `shell` of its command with what was asked in its
  environment. Their word is read from their words by the tally
  (`reads`, `blocks::council::read`: a last `DECISION:` line, else the
  first word). What a person says naming nobody in a thread whose message
  names a council of the channel goes to no agent (`held_by_a_council` in
  `agents::heard`).
- In the client a council is a member of its own kind (`actorKind`
  `council`, the classic client's `src/council.ts`): offered as A council by Add or invite
  channel member (`views/addcouncil.tsx`, which applies `std/council`
  with the agents that can work where the channel is as seats: its
  project's, and those of no project that work where they are asked, none
  from outside, `seatableOf`; a new one from a template offered in its
  place, `AddAgent`), grouped as Councils under the
  channel, offered after `@`, its messages marked council, and read about
  in the Tools panel with its settings in plain words (`CouncilSeen`,
  from `GET /api/bots`). Checked by the classic client's `scripts/council.mjs`.
- A seat that failed, was not there or ran out of time said nothing, in
  the words of why. Each seat's word, words, cost and time are the
  session's `said` (`seats`), kept with its steps; a stop mid-session
  takes it up as any instance's steps (a seat's turn found again by its
  word). Checked by the API suite's `sat.rs` and `shippedjs.rs`, the
  deciding suite's `council.rs`.
- **Its sessions and seats are tables** (cards 780 and 962;
  `docs/councils.md`). `std/council` 3 declares two in its channel's
  project (`channel.ensure` says a channel's `project`; else the
  instance's; none for a channel that is nobody's) as it is applied, which
  every council of the project shares: `review-councils` (Review councils)
  and `review-council-seats` (Review council seats), `by_hand: false`, the
  seats' `session` a record of the sessions, each row saying its
  `council`, each table a shared view of each council's rows (`@<name>`,
  saved by `council.carried`), kept in `kept.tables` and handed to each
  session as `project`, `sessions`, `seats_table`. A council applied under
  1 (found still in `behaviours::WAS` and answered by what ships now)
  declares them the next time it is asked where the message says a
  project. One of 2, which kept `<channel>-<council>-sessions` and `-seats`
  of its own, has their rows carried into the shared two once
  (`council.carried`, `agents::councilled`), as the daemon starts or as it
  is next asked, and the emptied tables put in the Trash; while one of its
  sessions is under way it keeps writing where that one began
  (`behaviours.md`, *Every council's sessions in one table*).
  `std/council-session` 3 writes its row as it begins (`record.add`, after `council.about`, which reads
  the branch, commit or card named: `talk::councilled`, with its cases),
  counts its round once its row is there (`rows.read` of the sessions
  saying the same `about` and, in the shared tables, its `council`, its place among them in the order made, so two
  asked at once are two rounds), and as it ends a row a seat
  (`record.add`) and the session's outcome, sentence, cost and what changed
  since the round before (`record.update`; the round before read as it is
  then, `record.get`, and its seats, `rows.read`). Each is a step, so the
  row and its event are one write and a session taken up after a stop
  writes none twice; a row that cannot be written (the table taken away)
  is passed by, and the session goes on. Sessions held before are not
  made rows. The client opens the tables from Sessions and Seats on the
  council's card in the Tools panel and beside its line of the Bots
  (`CouncilTablesOpen` of `views/addcouncil.tsx`, `tablesOf` of `council.ts`, from the instance's
  `state.tables`).

### What the bot did lately

- Its page under the Tools panel's members (`views/botdone.tsx` over
  the classic client's `src/botdone.ts`) lists history lines blueprint steps wrote
  (`Collections::done_through`) and what it posted under each name it has
  had, while it had it (`Channels::said_by_the_bot`; the names before are
  kept with when each ended, `kv` `speaker`/`was`, `Speaker::said_as`, so a
  bot later given an old name is not taken for it), newest first by day, served by
  `GET /api/system/speaker/history` (`routes/bot.rs`), filtered by what the
  caller may read. Nothing is stored for it. Checked by `botdone.rs` and
  the classic client's `scripts/botdone.mjs`.

### Commands

- A command calls the daemon's own route as the poster, authenticated as when
  they posted (`talk::bidden`, routes from `api::commands` with `Within`).
  Never infer identity from a message's name. A new command is a line of
  `Command::read` and a request, never a direct call of what the route calls;
  path words go through `part`. Tested in `commanded.rs`.
- Accepted commands are one list (`talk::commanded::TAKES`, also
  `api::commands::TAKES`), which is the help, the client's completion
  (`/api/system/speaker`, `taking` in the classic client's `src/mentions.ts`) and the parser.
  Each line is written exactly as `mw help` writes the command and is the
  grammar (`talk::taken`); of the lines matching the most words, the first
  that parses wins (`Command::read`, cases in `taken.rs`). `bot.rs` (command
  line suite) checks lines against help and flags; `commanded.rs` checks each
  is accepted.
- Words near a command and not it (its words in capitals or with a stop
  after them, its first word a letter or two wrong from five letters, words
  after it that it does not take, or the command said whole after a few
  words of asking) are answered with the command it would take, and the
  words put right where they are one (`talk::nearly`, `Unread::Near`);
  never done. Fewer of the words are offered only where they are the same
  command (`board move` with no card is not offered `board`). Words that
  are a command and cannot be read (a word missing, one too many, a card
  that is no card, the marks of a block of code among them) are answered
  with the one thing wrong, in a sentence, and where `help` is
  (`Unread::Wrong`); only words that are no command and near none are
  answered with the whole list (`Unread::Unknown`). Cases in the talk
  suite's `nearly.rs`; played by the API suite's `quoted.rs`.
- `approve <ask>` and `decline <ask> [--why WORDS]` decide an ask
  (`docs/approvals.md`) by its routes as whoever says them
  (`talk::approving`); the answer says what was given and to whom, and
  not what changed where the record's table is kept private. A refusal for
  elevated access asks to confirm, as the route does; one the ceiling
  causes for an elevated scope says the bot is never given it (`beyond`).
  Played by the API suite's `botasked.rs`.
- Board and agent commands are in `talk::bidden`, the rest in `talk`'s
  `asking`; each route's scopes are a line of `REACHES`. Excluded: workspaces,
  projects, accounts, keys, scopes, secrets, sign-in, the factory itself,
  profiles, copies, extensions. Nothing tells a channel what its members may
  not read (inbox counted not read out, kept channels only from inside,
  private tables not listed, search finds no messages).
- In a project's channel the bot is that project's (`within` in
  `talk::bidden`); the route checks whether the caller may act at all before
  whose the thing is, so a refusal never reveals that something exists.
- In the composer Tab inserts an offered command and Enter always sends.
- The composer's bar is one line at any width, what does not fit under "…", and a table in a message keeps its words
  whole and scrolls across with its first column held (card 1071; client.md, *The composer's Send*).
- A message naming a bot of the channel and no agent is the bot's
  (`Agents::dispatch`). A bot's `@` of an agent gives it a turn, so
  `greeting` in `std/fleet` names agents without `@`. The bot does not hear
  itself.

### The bot's ceiling

- The bot holds nothing itself: a command runs as the poster narrowed to the
  ceiling (`kernel::Principal::within`, in `answer` of `talk::bidden`). Unset,
  the ceiling is everything its commands reach (`commands::REACHES`, handed as
  `reaches` beside `holds` by `/api/system/speaker`).
- Stored with its name (`kv` `speaker`/`holds`), changed by
  `PUT /api/system/speaker/holds` (`Speaker::hold`) by `admin`, giving only
  what they hold, one write with `channel.speaker_held`. A refusal caused by
  the ceiling names it (`beyond`); others keep the route's words.
- What a blueprint posts as the bot is not narrowed (stated on its page,
  `views/botholds.tsx`). A new command route adds its scopes to `REACHES`.
  Bots of `std/bot` take no commands and have no ceiling.

### Commands of the catalogue (card 1636, decision 0051)

- A form of the command line's catalogue (`crates/catalogue`) is defined once
  for `mw` and the bot: its words, its request, how its answer is read. The bot
  takes it only where its mark (`catalogue::Channel`) says a channel may.
- It is read by its line like any (`commanded::takes`, which puts the marked
  forms before `help`) and done by `talk::catalogued`: its request held to the
  channel, sent by `Routes::request`, its answer and refusals said as it says.
- What is asked is the least of three: the poster, the form's `reaches`, and the
  ceiling where set (`bidden::answer`). `commanded::reaches` lists all of it.
- `Speaker::switch` keeps the forms switched off by workspace (`kv`
  `speaker`/`off`, `channel.speaker_switched`), by `admin`, through
  `PUT /api/system/speaker/commands` and `mw bots off|on`. The daemon hands
  `answer` the channel's workspace (`api::commands::workspace_of`, by the
  poster's leave). Where it cannot be told, a lookup that failed included, no
  form that may be switched off is done there: the switch fails closed.
- The request carries the workspace whose switches were read, and the route
  refuses a channel of any other (`only.workspace`).
- A message is answered once however often it is handed on, but only while it
  is among the last 1,024 heard, in memory (`Speaker::first_heard`). Nothing of
  it survives a start. A restore said twice does nothing the second time; a
  form not safe twice must keep its own mark of being done, lastingly.
- A refusal said in a channel is a sentence written for its reason, never the
  route's words. Held by `only`, the route says the reason as `error.reason`:
  `place`, `missing`, `denied`, `whole`, `taken` or `unknown`. An unknown
  reason or outcome is said as "look whether it is there", never as nothing done.
- `trash restore <id>` is said only in a workspace's own channel. Its request
  carries `only` (`kind: project`, the channel, the workspace), and
  `api::trash` holds the restore to a project kept with that workspace
  (`trash::Only`). Anything else answers as not there; a project's channel is
  refused.
- It reaches `projects:read` and `projects:write` alone. Before anything is
  written (`Trash::found_for`), a project that took channels of its own or
  blueprints with it (`removed::took_more`) is refused as `whole`. Its entry
  stays in the Trash and the answer says `mw trash restore <id>` gives it back
  whole. A project that took neither is given back.
- Whatever a restore of a project leaves behind, by any door, is kept with
  the project (`kv` `trash-left`, by its entry) and said in `trash.left`, heard
  by whoever may read projects. Nothing tries it again by itself. The answer
  names the id and "a project", never what it is called. Tests: `saidback.rs`,
  `trashsaid.rs`, `catalogued.rs`. Card 1641 is the follow-up (channels back,
  blueprints kept to be started by name).

## Attachments

### A project's file posted in a channel

- A project file attached in a channel is posted as that file, not a copy:
  the poster sends its whole path (`from` of
  `POST /api/channels/{id}/attachments`; `mw post --attach` unless `--copy`);
  where it is a file of the channel's project (or of the deepest project
  holding it, for a channel of no project), a project they open and a file
  they may read (`Projects::may_read_path`), and the bytes match, the
  attachment names it by project and path (`served::attachments::recognised`,
  `Attachments::add_file`). Anything else is a copy, a file of a project the
  poster does not open among it.
- **Naming a file hands over a place, and who may go there is the project's
  to say** (decision 0012, mythwright-1889). A reader who does not open the
  project is handed the file's own name and `file: {"state": "kept"}`: no
  project, path or size, and not whether it is still there. The message
  itself stays whole. A copy (`--copy`) is everybody's who reads the channel.
- What it is now is read with the message, as the reader may read that file
  (`served::attachments::seen` by `studio::posted::standing`,
  `GET /api/attachments/{id}/seen`): `file.state` is `there`
  with its size, `gone`, or `kept`. Its bytes go through a project file's
  checks (`GET /api/attachments/{id}`, `/view`). `talk` knows no project files.
- Whoever posts one where somebody who can read the channel does not open its
  project is answered `kept_from_some: true` (`Agents::kept_from_some`), which
  `mw post` says in a sentence naming `--copy`. Who they are is never said.
- An event is said once to everybody who hears the channel, so none names the
  file's place: an attachment in `channel.message` says `of_project: true`, and
  `channel.attachment.placed` and `.removed` say the `file_name`. Whoever wants
  more reads the attachment again. An event kept from before is handed out
  without them (`talk::attachments::unnamed`).
- An agent is told such an attachment as the file with the command that reads
  it, or that it is kept from it, each agent as itself (`Agents::files_told`);
  and a copy by `mw attachment <id> --out <file>`, never by a
  device or data-folder path.
- A copy becomes a project file (`POST /api/attachments/{id}/project`):
  `Projects::write_new`, then one write with `channel.attachment.placed`
  (`Channels::placed_file`), then the copy is removed; the message names the
  file from then on, and it is kept from readers who do not open that project.
- Client: a chip (`views/attached.tsx` over the classic client's `src/posted.ts`) opening in the
  Tools panel's Docs tab (`showDoc`); Add to project… for whoever `mayPlace`;
  pages follow `channel.attachment.placed` (`placedFile`).
- New code handing out messages calls `served::attachments::seen_all`; new code serving
  bytes calls `served::attachments::bytes_of`. Checked by `postedfiles.rs`
  (served, talk and agents), `postedkept.rs`, `posted.rs`, `threads.rs`,
  the classic client's `scripts/posted.mjs`.

### Many files at once, and what a draft never sent leaves (card 1184)

- Every place that attaches files (a channel's box, a record's Attachments tab, a page's text and its replies, a
  card's details and a table's cells, a document's pictures put beside it) passes what is pasted, dropped or chosen
  through `toAttach` (the classic client's `src/views/attachmany.tsx` over the classic client's `src/attachmany.ts`): any file larger than the daemon
  takes (`most_attachment_bytes` of `/api/meta`, `studio::attachments::MAX_ATTACHMENT_BYTES`; a document's
  `most_file_bytes`) is named in one toast with its size and never sent, and more files than the reader's setting
  *Ask before attaching* (`attaching` of the appearance, `people::appearance`: 5, 10, 25, 50 or never; 10 as usual)
  are asked about first, Attach by Enter and Cancel by Escape (`AttachAsked`, mounted once by `app.tsx`).
- A channel's box sends through a queue (`useAttachQueue`): every file waiting is a tile at once, greyed, with how much
  of it has gone (`uploading` in `api.ts`, an `XMLHttpRequest` stopped by an `AbortSignal`), one sent at a time, and
  the line over them says "Attaching 4 of 23". A tile's x takes it out and stops its send; Remove all empties the
  queue and takes off what arrived. The queue is kept by the draft (channel or thread), not by the box drawn, so the
  box moved beside the channel goes on with it; nobody showing it (the channel left) or the page going stops it. Send
  waits while anything is on its way, and what is more than a message carries
  (`most_per_message`, `MAX_PER_MESSAGE`, ten) is sent as several messages, the words with the first.
- What was sent for a message never sent waits for it (`message IS NULL`). Taken out of the draft (its x, Remove all,
  or a file that arrived after it was taken out of the queue), it is let go at once by whoever sent it
  (`Attachments::let_go`, `DELETE /api/channels/{id}/attachments/{attachment}`): its row and its file go, with no
  Trash, as nobody but its sender saw it, and with no event, as its sending had none. What is left (a tab closed with
  a draft holding files, which stay in the draft the browser keeps) is taken away by the sweep a day after it was
  sent, at the next start (`UNCLAIMED_FOR_MS`).
- What is attached to a record (a page's pictures, a card's) is attached at once, not drafted: taken out of the text,
  it stays the record's, in its Attachments tab, until it is removed there (into the Trash).
- Tests: `unattached.rs` (API, letting go), `dropped.rs` (the limits in `/api/meta`), `appearance.rs` (people and API),
  the classic client's `src/attachmany.test.ts`, the classic client's `scripts/attachmany.mjs`.

### A file that went, and something taken off a message (card 1067)

- A file of a project a message names that is gone says where it went, never a link that hands
  over nothing: `file.state` `gone`, with `file.trash` (its row of the Trash, the file's or a
  folder's it was in) where the reader may know of it (`Projects::in_trash`) and `file.restores`
  where they may give it back. The client draws it gone in the message (`FileChip`) and in the
  Tools panel's Files and Media (`views/channelattached.tsx`), with Restore, and reads it again as
  files go into the Trash and come back (`filesMoved`, `useSeen` in `views/unattached.tsx`).
- Whoever said a message, or manages its channel, takes something off it
  (`Channels::unattach`, `DELETE /api/messages/{message}/attachments/{id}`,
  `mw attachment remove <message> <id>`; Remove from this message in the message's More actions
  menu and on each line of the panel's Media and Files). The row stays, marked, and the message
  keeps saying what was taken off and by whom (`Message::removed`, `TakenOff`); the mark and
  `channel.attachment.removed` are one write. A file of a project is never touched; a copy goes
  to the Trash (`Kind::Posted`, data.md) and comes back to the message from there
  (`channel.attachment.restored`). A message read hands out only what it carries
  (`Attachments::of`, `get`: `removed IS NULL`).
- Moving a project's file (or folder) to the Trash says first which messages attach it
  (`Channels::attaching`, `GET /api/projects/{id}/attached?path=`): in the question the client
  asks (`views/filehead.tsx`, `attachingSaid`) and in what `mw file remove` prints first (`says`).
- Tests: `unattached.rs` (API), `filed.rs` (CLI), the classic client's `src/unattached.test.ts`,
  the classic client's `scripts/unattached.mjs`.

### Attachments on records

- An attachment is readable by whoever may read what it is attached to. A
  record (a card included) carries attachments (`studio::attaching`), added by
  whoever may change it, read by whoever may read it, at every route:
  `POST`/`GET /api/records/{id}/attachments`, `DELETE …/{attachment}`,
  `GET /api/attachments/{id}` (a `ratt_` id is a record's,
  `attaching::is_of_a_record`), `mw record attach|attachments|detach`,
  `mw attachment`, and the actions `record.attach` and `record.attachments`
  (what is attached to a record, for a blueprint that asks whether a card
  carries its evidence, card 1003).
- Stored like a channel's: a file in the same data folder
  (`snapshot::ATTACHMENTS`; a copy takes it by the ids its databases list,
  `attaching::attached_ids`, `copy::attached`) and a row of
  `record_attachments` (`KEPT_APART`), each change one write with
  `record.attached`/`record.detached` scoped as the record, under the
  record's turn, at most 32 MB a file and `attaching::MOST` per record.
- Kept by record id: a record in the Trash keeps its attachments; deleted for
  good they go with it (`Collections::forget_attached`).
- A removed attachment goes into the Trash (`Records::detach`,
  `Kind::Attachment`): row moved in one write with `record.detached`, then the
  file moved; restore (`trash::attached::restore`) and delete
  (`attached::forget_left`) also check the old place. Without a Trash it goes
  at once.
- Deleting for good also removes attachments of a document or mockup by path
  (`forget_attached_at`, by `kernel::whole::within`) and of a project's records
  (`forget_project_attached`). New code that deletes a record, a record's file
  or a project for good calls one of these.
- An agent working a card is told its attachments in its brief (name, kind,
  size, the command that reads it; `Agents::attached_told`, only after
  `Collections::any_attached` finds any). `std/work`'s prompt asks it to
  attach evidence.
- A topic's pictures are its attachments, named in its text by id (`attachment:<id>`): read as
  the topic is, through revisions and a new title; an attached page is shown by
  `GET /api/attachments/{id}/view` as a channel's is (`attachment_view` takes a `ratt_` id too).
  Tested by `topicpictures.rs`.
- Client: an Attachments tab in a card's and a row's form (`RecordTabs`,
  `views/recordfiles.tsx` over the classic client's `src/recordfiles.ts`): each file a line, a
  small likeness with its name, how big, who and when, Save and Remove.
  Pressed, it opens in the viewer over the window (`views/carousel.tsx` over
  the classic client's `src/carousel.ts`, card 994): as large as it fits, with its name, "n of
  N" and Save, stepped by the buttons at its sides, the arrow keys, Home and
  End, a swipe or a trackpad scrolled sideways, and the strip at its foot; a
  log or a text read in place as a channel's file is peeked at (`PeekBody`,
  its first 256 KB). A text and a table have the window's whole width, what steps at the ends of
  the strip, and a text's long lines are wrapped unless Wrap in the head is
  let go (card 1684). A page attached plays (card 1680,
  `views/attachedpage.tsx`) in the box a channel shows one in, by the keys
  of a page's visual (`visuals.md`), with Full screen and its Source in the
  head; a hand-back's pictures open in the same viewer. A page's pictures open in the same viewer, among the
  page's: one in a reply pressed, one in its text by Open in the bar of the
  picture chosen in its editor (`views/pictured.tsx`, `write/pictured.ts`).
  A card's comments draw no pictures (their words are drawn as words). Escape in it closes it and leaves the drawer under it. Tests:
  `attaching.rs` (studio), `recordfiles.rs`, `snapshots.rs`, `records.rs`,
  `docsed.rs`, the classic client's `scripts/attached.mjs`, `carousel.mjs`, `widetext.mjs` and `attachedpage.mjs`.

## A channel's documents

- A channel's documents (`talk::docs`, table `channel_docs`) are library
  records by id or project files as `<project>/<path>`, shared by its
  members, taken in a copy and into the Trash with the channel (`HELD`).
  Reading is reading the channel; changing is writing there (refused while
  archived), one write each with `channel.docs`.
- What an entry names is resolved above `talk`, as the viewer may read it
  (`agents::docs`: `docs_seen`, `may_add_doc`): `there`, `gone`, or `kept`;
  never left out. An agent asked in the channel is told those it may read, by
  title, place and command, never contents (`Agents::docs_told`).
- An entry of a project the viewer does not open is `kept`, with no title,
  project or path, whether or not it is there. In place of its `doc` it says
  what it is listed as (`Kept::listed`). Adding one is refused as one that is
  not there. `channel.docs` says that the list changed and not which entry.
- `DELETE …/docs?doc=` takes an entry away only by the `doc` it is listed with
  to whoever asks (`Agents::remove_doc`). A name guessed right by somebody shown
  none answers as a wrong one: the list as it is, and nothing said.
- A record's entry whose record is gone is `gone`, by its name, only where a
  library of a project the viewer opens would hold it (`Agents::may_be_named`);
  otherwise it is `kept`, also where that library itself was removed.
- Nothing restricts entries to the channel's workspace; the client offers its
  projects (the classic client's `src/channeldocs.ts`, `views/channeldocs.tsx`). New entry kinds
  are cases of `Doc` and `Agents::look_at`.
- The Docs tab is the first of the tabs every channel comes with (`DEFAULT_TABS`, and the
  factory's `channels/tools.toml`). It took in what was the Media tab (card 850): a kept
  tab named `media` is Docs (`tabNow`), and a tab last shown as Media is shown as Docs
  (`shown`). Checked by `docsed.mjs`, `channel.mjs`.
- Docs is in groups (`DOC_GROUPS` in the classic client's `src/context.ts`), each a head pressed to fold
  or open it, kept by the browser for every channel (`client.docs-folds`, `foldsOf`):
  Documents, those kept to hand with Add a document at its head, always there; then what
  was attached in the channel, newest first, each only where it holds something
  (`groupOf`, `views/channelattached.tsx`): Media (pictures in a grid, opened over the
  page; videos and sounds, played in place), Files (anything else, saved as a copy) and
  Artifacts (pages attached, looked at in place: the visuals, mockups and pages its
  agents made, and any page somebody attached). Checked by `docsgroups.mjs`.
- A document pressed is read in place (`Opened` in `views/channeldocs.tsx`): a picture as
  itself, Markdown as its page, and any other file by the editor its own tab draws it with
  (`CodeEditor`, card 1066): coloured by its language where the editor knows it
  (`editor/language.ts`, fetched as the tab fetches it) and plain where it does not, read only,
  with line numbers, in the theme's colours, and only what is in sight drawn. It is `aside`: the
  keys that find stay the page's, and are the text's own only while the keyboard is in it; where
  it was scrolled to is kept by the file (`kept`). The panel's body gives it the height it has
  left (`.reads-code`). Checked by `docscode.mjs`.
- Add a document, at the head of Documents for whoever may change the list, is a menu
  under it and nothing else (card 835: `views/docadd.tsx` over the classic client's `src/docadding.ts`, a
  `Popover`): a search box first with the keyboard in it; before anything is typed the six
  documents the person opened last (what Recent in the side panel reads, `lately`, files of
  projects, as a library's document by its record where it is one) that are there still
  (the files of their projects read once as the menu opens), less what the channel keeps; as
  words are typed, the documents and files of projects the search finds for them
  (`/api/search`, as Search everything does); both held to the projects of the channel's
  workspace, as pins are, or of the person's workspaces where the channel is of none; then always New document "<words>", which makes
  a document of that title in the channel's project's library (in each library of the
  workspace's projects, said which, where the channel has none), keeps it and opens it. One
  line is lit, by the arrows and the pointer alike, and shown whole; Enter or a press acts on
  it and the menu closes; Escape closes it. Checked by `docadd.mjs` and `docsed.mjs`.

## Removing a channel into the Trash

- `trash::Trash::delete_channel` (route, `mw channel remove`, client), or for
  good where nothing is kept (`Channels::remove`). Its row, members,
  messages, attachments and inbox lines are moved into its Trash row in one
  write (`Channels::trash` by `HELD` in `crates/talk/src/trashed.rs`, read by
  column name); then its files move, its `channel.message` events go
  (`Journal::forget_in_every`), and `channel.removed` (with `trash`) updates
  search and the client (`onChannelRemoved`). Agents forget what they were
  asked there (`Agents::forget_channel`).
- Restored (`Channels::put_back`) in one write (`channel.created` with
  `restored`; inbox lines told again), a kept one with the same members, an
  open one renamed `<name>-2` if taken, agents re-checked
  (`Agents::channel_back`). Deleted for good via `forget_trashed`.
- Seen in the Trash by channel readers and, for a kept one, by its members at
  removal (`Channels::would_read`); restored or deleted by the factory's
  owner. New stores of channel content are a line of `HELD`; `removed.rs`
  searches copies for the words.

## Adding members: the one way in

- The participants list a channel's head opens (the classic client's `src/views/participants.tsx`)
  ends in one line that adds somebody (`lineCalled` in
  the classic client's `src/memberadded.ts`), opening **Add or invite channel member**
  (`AddChannelMember`). The head has no other add button. Checks reach it via
  `openAdding` (the classic client's `scripts/adding.mjs`).
- It is picked, then filled (card 829; the owner chose option C of three):
  first a short list in a narrow dialog, a line for each thing that can be
  added (`linesOffered`: an agent run here, an agent from outside, then under a
  rule a person, a bot and a council), each its mark, title, a line under it
  and a chevron, picked by a press or the figure keys 1 to 5; then the line's
  form in the same dialog under its title, with a way back that keeps what was
  typed (`views/picklines.tsx`: `PickLines`, `FillHead`, `Kept`). With one
  line, or a kind asked for (`opensOn`: a channel with no agent asks for one),
  its form is shown at once. Which kinds are offered is `kindsOffered`, by what
  the daemon would refuse; with none there is no line. Nothing picked is tinted
  or bordered in the accent: only a form's primary button is.
- An agent run here asks its name first, then what runs it two to a row
  (`ProgramFields` with `paired`), its standing instructions and what it may do
  in the channel folded until opened. Its way (`comingOf`,
  `waysOffered` in the classic client's `src/agentadded.ts`) is the line picked; an outside one is invited
  (`InviteFields`, `Invitation`), brought in at once, listed as invited until
  it joins. The existing-agent list is `AgentPick` (`views/agentpick.tsx`:
  `agentLine`, `agentsFound`, `lastLine`, `listPlaced`).
- What may be set of whoever is added is `settingsOf`
  (the classic client's `src/membersettings.ts`, `views/membersettings.tsx`): an agent's scopes
  by area, a person's extra scopes, nothing for a bot. New settings are entries
  there.
- An invitation to register made there names the channel (`api.invite` with
  `channels`; `invitedSaid`): registering adds them to it, or asks them, as
  it says then (*Invitations*, below). The person's button says Add, or
  Invite where the channel asks first (`addCalled` in the classic client's `src/invited.ts`).
  Checked by the classic client's `scripts/addmember.mjs`, the classic client's `scripts/pickfill.mjs` and
  the classic client's `scripts/invited.mjs`.

## Invitations: added straight away, or asked first (card 278)

- The owner, 2026-11-22: somebody added or invited to a channel gets a line in
  their inbox that opens it, and each channel says how its invitations go.
  `talk::invited`; routes in `crates/channelled/src/invitations.rs`; `mw
  channel invite`, `invitations`, `uninvite`, `mw inbox accept|decline` in
  `crates/commanded/src/invited.rs`; decision 0035.
- **The setting** is the channel's (`channels.asks_first`, a step at the end
  of the channels' list; `asks_first` said on a `Channel` only where true):
  Added straight away, as every channel was and is unless said, or Asked
  first. Its managers set it (`managed::may_manage`, `Channels::ask_first`,
  `PATCH /api/channels/{id}` with `asks_first`; row and `channel.invitations`
  one write, under the membership turn).
- **Added** (`POST /api/channels/{id}/members`, `Channels::invite`): the
  member's row, `channel.joined` and a line of their box (kind `invited`, why
  `added`, about and opening the channel, from whoever added them) are one
  write. Nobody is told who added themselves, nor a bot.
- **Asked first**: a row of `channel_invites` (`waiting`, made, expires a week
  on, `invited::INVITED_FOR`), `channel.invited` and a line (why `invited`,
  about the invitation, place the channel) are one write; the route answers
  the channel with `invitation` beside it. Somebody waiting on one already is
  answered it. Accepted (`POST /api/invitations/{id}/accept`, the invitee
  alone, `channels:write`): the row `accepted`, the member's row,
  `channel.joined`, `channel.invitation` and the line read are one write, the
  memory told after it. Declined (`…/decline`) likewise without joining;
  withdrawn (`DELETE /api/invitations/{id}`) by whoever manages the channel,
  or whoever made it while they may still write there (`Channels::may_withdraw`).
  Each is decided once (a conflict that says what it came to); one
  run out (read from the clock as it is answered, nothing looks for it) is
  `expired` and accepted by nobody.
- **Whoever made it is told** (card 1349) where it is declined, or withdrawn by
  somebody else (not where they withdraw it themselves): a line of their box
  (kind `invited`, why `declined` or `withdrawn`, about the invitation, place
  the channel, from whoever decided it, told once by `said_by`), in the write
  that decides it (`invited::tell_maker`). It is quiet: told to them alone,
  nothing said in the channel, asking nothing, headed Declined or Withdrawn
  and opening its page, where what came of it is said; it waits unread as any
  line does. An agent that made one has it in its box; a bot has none.
- **An invitation is the channel's once made** (card 1349). Whoever made it
  has no standing over it beyond what the channel gives them: they read it
  while they read the channel, withdraw it while they may still write there
  (as they could when they made it), and their line of it declined or
  withdrawn is passed over while they cannot read the channel. So one whose
  maker left a channel kept to its members stands, waits, may be accepted,
  and is its managers' to withdraw; in an open channel its maker still writes
  and still withdraws it. Philosophy 0001 (the channel's managers change what
  is the channel's) and the channel's door as the one question
  (`crate::kept`) decide it; no decision of its own. Checked by
  `uninvited.rs` (API suite).
- **Who reads one**: `GET /api/invitations/{id}` its invitee and whoever
  reads the channel; anybody else is answered as nothing there.
  `GET /api/channels/{id}/invitations` (through the channel's door) lists
  those that wait. Events of one take `member:<channel>;<invitee>`, so an
  invitee hears of an invitation to a kept channel they are not in. A line
  that asks is not passed over for want of membership (the invitee is in no
  channel yet); one of being added is, while its owner cannot read the channel,
  as a line of something said there is (`inbox::passed_over`).
- **To a place its invitee does not open** (card 1816): both kinds of line are
  written and hidden until they open the channel's project or workspace, and
  the invitation cannot be read or answered until then. `POST
  /api/channels/{id}/members` answers `unopened`, a sentence, to whoever added
  them (`Channels::unopened_by`), and `mw channel add` and `invite` print it.
- **Agents** are brought in straight away whatever the channel says: an
  agent the factory starts has no inbox, and nothing an agent does anywhere is
  accepting something; the route brings agents in by their own door
  (`Agents::bring_in`).
- **Registering**: an invitation to register keeps what it brings
  (`invites.brings`, a step at the end of `identity`'s list; written by
  `talk::invited::brings`, opaque to `people`). `people::Arriving`, installed
  by `studio` (`arrivals.rs`), reads it in the write that makes the account
  (`Channels::arrive_in`), holding the membership turn from before it; the
  memory follows after (`Channels::arrived`). A channel gone by then is passed
  over. `POST /api/invites` takes `channels` (each one the maker may write
  in) and answers what each is called; `mw invite --channel C`, `mw channel
  invite <channel> [--email E]`.
- **Invitations to register that name a channel** (card 1349,
  `talk::registering`, `people::bringing`, joined in `studio::arrivals`) are
  listed with its waiting ones (`registering` of `GET
  /api/channels/{id}/invitations`): each that nobody has used and that has not
  run out, known by an id made from a digest of its code (`rinv_…`,
  `bringing::id_of`), never the code; the email it is for shown only to
  whoever holds `admin`, who reads people's emails (`for_email` says there is
  one), to anybody else who reads the channel. Remove (`DELETE
  /api/channels/{id}/registering/{invitation}`, `mw channel uninvite <id>
  <channel>`), by whoever may withdraw the channel's invitations
  (`Channels::may_unbring`), takes the channel from what it brings and nothing
  else: one naming other channels, a workspace, projects or groups still lets
  its holder register and brings the rest. One that named this channel alone
  (`alone`) was made for it, and is withdrawn whole: its `expires` is that
  write's time, so it stops working as one run out does (no table step).
  `channel.registering` says it (`made` in the write that makes the
  invitation, through `people::Arriving::invited`; `taken`; `withdrawn`), heard
  as anything of the channel is, with neither email nor code; the invitation
  and its event are one write (`Identity::rebring`, which hands the write to
  `registering::unbring_in`). Making an invitation to register is now a
  journal write (`Identity::invite_bringing`), so that it can say so.
- **Kept with the channel**: `channel_invites` is a line of `HELD` (into the
  Trash and back), deleted where the channel goes for good, and in a copy
  (`studio_copy::TABLES`, `windowed::apart`).
- **Client**: Invitations under a channel's Details in the Channel tab
  (`views/invitations.tsx`: a choice for its managers, words for anybody
  else, each waiting invitation with Remove for its maker and the managers),
  re-read on `channel.invited`, `channel.invitation`, `channel.registering` and
  `channel.joined`; the channels on `channel.invitations`. Under them, Invited
  to register (`.channel-registering`): each by its email, or "Somebody invited
  by email" where none is shown, or "Whoever registers with its code", with
  Remove for its maker and the managers (`mayUnbring`), whose title says
  whether it takes the channel or withdraws the invitation. In the inbox a line that asks is headed Invitation
  and opens its own page, Accept and Decline under its words
  (`InvitationActs`); one of being added is headed Added and opens the
  channel. What each says is the classic client's `src/invited.ts`. Checked by
  `invitations.rs` and `uninvited.rs` (API suite), `invitations.rs` (CLI
  suite), the classic client's `scripts/invited.mjs` and the classic client's `scripts/uninvited.mjs` (Decline
  told to the maker, Remove of both kinds, the section at a narrow width).
