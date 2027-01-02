# Agents

This file covers agents: how one is set up and named, how its turns are
given and answered, the wall its program runs behind and the home it is shown,
the wrapper that starts every agent program and the programs that outlive the
daemon, how git is used by the daemon and by agents, packages installed as
copies, keys handed to agents, agents in kept (private) channels, external
agents, removing an agent, the Members page's Agents tab, the built-in assistant, and
draining the daemon. Read it before changing anything in `crates/agents`,
`crates/extensions`, `kernel::git`, `places`, or the client's agent views.

The test programs the suites start in place of a real agent's program are
the stand-in program (`crates/hosting/standin`).

## Setting an agent up

- Every agent the factory starts is brought in by `std/agent`, whose params
  are its slot's settings (`docs/architecture.md`, *An agent is set up by a
  blueprint*). A role's agents each have one instance under the role; one
  added by hand has one keyed by its name (`api::byhand`, which the routes
  that add and change one call, `POST /api/channels/{id}/agents` among them).
- What brings an agent up is read from what the instances hold and nothing
  else (`Agents::bringing`, `Brought`): an instance keyed by the agent's name
  is its own, and what is above it counts it. Something new that reads whose
  an agent is calls `bringing`, never the instance that holds it alone (for a
  role's agent that is the role's blueprint, not the role).
- Something new that adds an agent by hand, or changes one, goes through
  `byhand`, so that a project's fork of `std/agent` sets it up. A setting new
  to a slot is a param of `std/agent` (with its `description`), a line of
  `byhand::params_of` and `said`, and an argument of `agent.ensure`.
- `Agents::default_model` asks the package for its current list when no model is given.
  A bare `default` names no model. Where the list has no named default the refusal lists
  the choices. A fixed adapter such as the built-in assistant uses its registered name.
- A fleet row records that choice on write. Templates saved through the API can name a
  model and otherwise use the factory's default adapter. A shipped template leaves it
  to the program selected when adding the agent. The permission falls back to `edit`.
- A daemon starting with unnamed slots asks each local package. If it cannot name a model,
  the agent keeps working. An outside agent can give `model` at join and receives an
  `ask` if it leaves the name out. Its permission is `read`.
- Read `model` for the id, `model_name` for display, `needs_model` for missing names
  and `permission_mode` from `GET /api/agents`. Before a turn the daemon checks the remembered list.
  If the model is missing, it asks the program once before refusing the turn.
  The turn keeps the choice in `labels.model` and a reported model takes precedence for cost and measurements.
- An agent's `permission_mode` is its program's own approval mode (card 918), kept as the factory's
  word it stands for (`read`, `edit`, `full`), which a package's `args` start a turn by. It is said in the
  program's words where the package says its `modes` (`extensions::modes`, `docs/extensions.md`), or by
  the word; `agent.ensure` maps one to the other (`word_of`) and refuses a mode the program lacks naming
  the ones it has (`refused`). A fleet row's `permission` is a text that suggests the three words, and
  any other word takes `shell`, as `full` does (`*` in a text's `takes`, `typed::fields::OTHER`).
- A turn is started as its slot says (`permission_mode`, the wall, `web`),
  and nothing else is read: not the row, the stage, nor whoever moved the
  card. The one thing a card says of it is the model its turns there run
  on and how much it may spend there, where the card's Members say
  (`agents::oncard`; `board.md`, *A card's members*). A slot is written by whatever ensures it, and a `call` of a child
  with the params it has runs nothing, so a slot something else wrote over
  stayed so while its row and its own `std/agent` instance said otherwise
  (an earlier build's role, left alive under an arrangement that had
  failed, set a `full` worker back to `edit` and its turns were refused
  every command). Each start compares, for every agent an instance of
  `std/agent` keyed by its name holds, what that instance's params would
  make of the slot (`Agents::would_be`) with the slot, and applies the
  instance again where they differ (`setup::followed`,
  `agent.slot.set_again`). An agent two such instances hold is left as it
  is. After an edit to a fleet row, the API checks the agents of that
  row the same way, even if their individual settings were unchanged.
  The write reports `untaken` if the fleet could not apply the edit.
  Tests are in the API suite's `permitted.rs`, `unasked.rs` and `upgraded.rs`.
- An agent's name is unique in the whole factory (`slots.name`), so the fleet
  names each after its project and row (`shop-worker-1`), and work asked of a
  role never goes to another project's agent (`Agents::available_apart`).
  Anything new that brings agents up for a project names them for it.
- The bot's name is its own: a new agent is refused it where a slot is made
  (`Agents::ensure`), and the bot is refused an agent's name
  (`/api/system/speaker`). An agent that had the name before the bot existed
  is kept: `ensure` refuses only a slot that does not yet exist. Nothing may
  tell the two apart by name; an actor says its kind (`agent:`, `bot:`).
- An agent never changes its own slot, even within what it holds: a slot is
  set by a person or another agent (`own::not_its_own` in `crates/slotted/src/own.rs`).
- A slot made before walls existed has none until told (the column's
  default; `ensure` gives a new one a wall). Do not wall them in a migration:
  their programs were never run behind one.

### Holding nothing until given, and templates (card 870)

- **A new agent added by hand holds nothing** unless it is given scopes or
  made from a template: at `POST /api/agents`, the channel's
  `POST /api/channels/{id}/agents`, `mw agent add` and an invitation (which
  gives an external agent its own `inbox` alone). It answers what it is asked
  all the same: its answers are said on the asker's leave (*Answers and
  posts*). One that is there keeps what it holds where nothing is said, and
  `scopes: []` (`--no-scopes`) takes everything away. Put in groups at the
  door (`groups`, `mw agent add --group`, card 1065; security.md), it holds
  what they hold and nothing of its own unless more is chosen.
- How: `std/agent`'s `usual` (`on` unless said) says whether `holds` left
  empty is what an agent usually holds or nothing, and `agent.ensure` takes it
  as `usual`. `byhand` always says `usual: off`, and `params_of` says it with
  the slot's scopes whole, so an agent holding nothing is applied again as it
  is. **A fleet's row and a blueprint that brings agents up are unchanged**:
  `usual` is `on` for them, so an emptied `holds` cell is still the usual (the
  row is the fleet's template), and every instance from before reads as it did
  (`setup::followed` finds nothing to apply). `Agents::ensure`'s own fallback
  is reached only for slots that are there. `template` is a param for reading
  only, shown as the agent's *Made from*; nothing follows it.
- **Templates** are parts of the application project, `agents/<name>.toml`
  (`shaped::catalog::Kind::Template`); five ship, the texts
  `behaviours/std/agents/*.toml` (`behaviours::TEMPLATES`). One is read by
  `shaped::templates::read`: a template's own keys (`title`, `says`,
  `project` `ask`|`none`, `offered`, `first`, `works`, `groups`: groups its
  agents are put in, by name, asked of whoever adds one as joining is) and the settings of
  `std/agent` it may give many agents; never what the door asks each time
  (name, adapter, channel) nor what lets a program past its wall, at a
  secret or beyond the factory (`wall`, `reads`, `changes`, `outlives`, `web`,
  `secrets`, `signins`, `permission = "full"`), and `holds` only within
  `settings::allowed()` and never what is held only while elevated. An unfit
  one is said once (`part.refused`) and not offered. `works` says where an
  agent of no project made from it works (A3, below).
- A template is used only where its text is vouched for
  (`shaped::templated`, `State::vouched`: the text's hash and who): what ships
  by shipping; one saved by `PUT /api/agent/templates/{name}` (from `text`, or
  `from` an agent's settings) as the saver; one written any other way by
  `POST /api/agent/templates/{name}/vouch`; an upgrade's merge taken
  (`mw part take`) as whoever takes it. Each takes `admin` (the owner and
  whoever manages the factory, security.md), `agents:write` and holding
  every scope it gives, its groups' included; one changed since is refused at every door with what to
  do. The routes are `resources`' (`template_routes`), merged by `api` under
  `/api/agent/templates` behind its caller layer, like the resource types'.
- Applied at a door (`Shaped::from_template`, then `byhand::add`): the template
  fills what the door did not say, its holds always; a template of no project
  says `project: ""`, which is none, the channel's door included. The client's
  add dialog begins on **Start from: None** (no shipped template says
  `first`), and `mw agent add --template` prints what it gives first.
- **Work that hands a folder goes only to an agent that can work in one**:
  `assign`'s `ours` and `freest` leave out an agent of no project this
  factory starts, and a step that hands `cwd` chooses among agents of a
  project, or among agents of no project that work where they are asked
  (`pick`; A3, below).

### Pages and runs of no project (card 870, A2)

- **A run of no project asks agents of no project.** Where a step chooses
  by role or names nobody (`pick` in `crates/agents/src/chosen.rs`), a run
  applied in no project is answered only by agents of no project; a
  project's agent is asked for it only where it is named, or is the
  conversation's holder. A project's run chooses as before: its own first,
  then the factory's. The filter is in `pick`, after `could_take`, which still
  lists every agent that could take work of a project (the dispatch rule's
  route asks it of one, and `filed.rs` reads it across files).
- **Passed over where the asker may not ask it.** Before the factory's
  rule for who work goes to sees anyone (`dispatched`), every agent of the
  role holding a scope whoever applied the step does not, or `full` where
  they lack `shell` (`Principal::lacks_for`), is taken out, and the next one
  is chosen. Where nobody is left, `agent.task` and `agent.consult` with
  `if_available` answer `available: false` with `passed`: each one's
  `agent`, what it `holds` and `why` in a sentence (absent where nobody was
  passed over); without it, the step fails naming them. One named, or a
  conversation's holder, is never passed over: the step fails on it with
  the sentence it always had. Test: the agents suite's `picked.rs`.
- **A page of no project has its visuals made by the factory's agents**
  (`std/visualise` 7, applied in no project, looked after by the factory's
  conductor): its tutor among agents of no project (the template Visual
  maker), or one named, of any project. Such a page has no folder, so the
  page of HTML is attached to the page (`topics::attached`, `Visual::attached`,
  named `visuals/<page>-<n>@<asked at>.html` so that a step asked again
  finds what it attached), made again the one before goes to the Trash, and
  it is played at its view (`?whole=1`). An agent answering a reply on such a
  page is told it may ask for one (`page/visualise-factory.md`). Steps that
  rely on a project's agent are listed in the card (1025). Test: the API
  suite's `factoryvisuals.rs`.

### Agents of no project that work where they are asked (card 870, A3)

- **`works`**, a column of `slots` (`agents` step 26, `own` for every slot
  from before), a param of `std/agent` (`own`|`asked`, empty for as it
  was), `agent.ensure`'s `works`, `POST /api/agents`' `works`, `mw agent add
  --works`, a template's `works` and the client's **Works in** under No
  project (the add dialog, an agent's setup, Works on in its facts). A new
  slot of no project is written `asked` unless said (`ensured.rs`); every
  other is `own`. A slot of a project reads it never.
- **A turn's place** (`TurnRequest::place`) is the project of what it is
  about, read by whoever asks from that thing's row and nowhere else: the
  run's instance for `agent.task`, a council's seats and `agent.consult`
  (`cx.project()`), the card for a card's message (`carded.rs`), the
  channel for a channel's message (`heard.rs`), the page for a page's reply
  (`topical.rs`). No route takes one.
- **Placed** (`crate::placed`): an agent of no project with `asked`, given a
  place it opens (decision 0012) whose folder is there, is the slot with that
  project in `enqueue` (`Agents::placed`, `Slot::placed`), so `queue` writes
  the place as the turn's `project` and keeps it in that project's journal.
  As the turn runs, `attempt` takes the slot at the turn's `project` again
  (`as_placed`), whatever `works` says by then, and refuses it where the agent
  opens the place no longer. Everything that reads the slot's project then
  reads the place: `workdir` (the folder or a card's worktree), `behind`
  (that project's folder, its `.lanes`, its repository as `git` says, what
  its tables keep private from the agent hidden, `kept_from` asked with the
  agent's own principal), `kept_is_held`, the words it is told (its
  `prompts/` first, `brief/place.md`), `MW_PROJECT`. Nothing more is held:
  its scopes are its slot's, `principal_of` opens no more for being placed,
  it works under no environment of the place's (so no keys of one), and it is
  handed no measuring key of it. Its home is its own either way, and a
  conversation held in its own folder is begun afresh in the project's.
- **Who can take a folder** (`Agents::can_work_in`): an agent of the project,
  or one that would be placed there. `pick`'s filter for a step handing
  `cwd`, and `assign`'s `ours`/`freest` for a card, ask it; one of no project
  with `own` is still left out of both.
- **Handed on** (`hand_on`): a turn placed in a project goes only to an
  agent that can work there; the trigger keeps its `project`.
- **The project in the Trash**: a placed turn begun meanwhile is refused as
  its own agents' are ("its project `<id>` is gone"); given back, it works.
  **Deleted for good** (`forget_project`): placed turns waiting are failed
  ("`<id>`, where this was asked, was deleted for good") and those in hand
  stopped (`Agents::placed_in`); what finished there stays.
- Tests: the agents suite's `placed.rs` (a step's worktree, `own`, channels
  of a project and of none, a stop mid-turn, handing on, the Trash, deleting
  for good, the wall with a private table and no measuring key).

### Empty cells

- A cell emptied in the client is kept as empty text; one never filled is
  null. What reads a row of a table a person edits takes both as "nothing
  said": `rows.read` does that once (`said` in `kernel::rows`, through
  `studio::rows`). A blueprint that reads such a row itself writes
  `(x ?? '') != ''`; `??` alone lets an emptied cell through.
- Where a row says nothing of a cell and `fill` names no default, the value
  handed on is empty, and empty is what the agent gets: a row of `agents`
  whose `model` is emptied asks the package for a named default,
  and one whose `told` is emptied tells them nothing of its own beside what
  the fleet adds (`std/arrangement` hands `told` with `also`, never as `""`).
  `agent.ensure` keeps an existing model when given no name for the same program. There
  are no standard role instructions to fall back on, only those the fleet's
  first rows are written with (`first_agents` of `std/fleet`). A value to
  keep when a cell is emptied is a line of `fill`
  (`crates/api/tests/suite/edited.rs` checks both).

## Roles and turns

- The application knows no role. A slot has a `role`, a word, and
  `Agents::available` can be asked for one of a role; that is all. What a
  worker or a reviewer is, is the instructions `std/role` gives its slots and
  the blueprints that give the role work. Nothing in Rust branches on a
  role's name.
- An agent's turn with no agent named goes to whoever holds the conversation
  it names (`Agents::holding`), and a conversation not yet held goes to an
  agent with nothing in hand (`Agents::available`). Nothing keeps which agent
  has a card: the thread `lane:<card>` is what knows.
- Every turn is queued through `enqueue_chosen`; something new that gives an
  agent work goes through it, and something new that chooses among agents
  leaves out those a channel holds alone (`alone_in`, below) and external
  agents (`Slot::external`), but where it gives a seat (`seated.rs`).

### Answers and posts

- An agent's answer is posted where it was asked, by the daemon
  (`turns.rs`), as the agent and on the leave of whoever asked it there:
  `Channels::post_answer` in a channel, `Records::answer` in a topic and on
  a card (`agents::carded`; `docs/working/inbox.md`, *An agent talked with on
  a card*). The
  agent's own scopes are not asked (one with no `channels:write` or
  `records:write` still answers), and it is given nothing: what it posts with
  its own credential is asked of it as ever. An answer that cannot be said
  (too long, a kept channel it is not in) is not dropped: the factory says
  there why ("`<agent>` answered, and its answer could not be said here: …"). What the agent posts for itself with the factory's command (a
  page it made) is its program's doing, and lands in the right place for two
  reasons, both needed: the agent is told (`heard.rs`: which thread, the
  command that posts a file, `--thread` and `--top`, that a file is attached
  rather than named by its path on the device), and what it posts in that
  channel while its turn there is in hand, naming no thread, is put in the
  thread the turn was asked in (`Agents::asked_under`, called by the route
  that takes a message, for agents only). `--top` (`top` to the route) is the
  channel itself.
- An agent with nothing in hand there, a person, the bot and a blueprint's
  own posts land where they say. Something new an agent is given to post
  with calls `asked_under` the same way. Tests: `threaded.rs` (API suite),
  `threads.rs` (command line suite, with the stand-in program running the
  real binary).
- A post made while a turn is in hand names the model that wrote it, as the
  answer does (`Agents::model_in_hand`: what its program last reported, else
  what the slot runs on). The client shows a model by its provider's name
  for it wherever it knows that name (`modelOf` in `views/who.tsx`, over
  the classic client's `src/modelsaid.ts`: the slot's name for the model, which `/api/agents`
  hands with `model_reported`; else the provider's listing of the id, or of
  the name the id's readable form ends with, so that a model somebody typed by
  its whole id is said as its program calls it (`listedAs`, also in `said`
  for what an agent runs on); else the id), both in a message's head and in deciding whether it groups with
  the one before (the classic client's `scripts/modelled.mjs`). The page and the answer are
  still two messages.


### Agents in channels

- Whoever posts in a channel is a member, decided in the write that stores
  the message (`comes_in` in `talk::joined`, via `Channels::saying`). An agent
  posts only in a channel it is in, else it is refused with how to bring it in
  (`not_in`), including its own posts with the factory's command.
- An agent is in a channel to listen, or only to answer what it is asked
  there (`Member::listens`, `channel_members.listens`). Only a listening agent
  is the channel's one agent, to whom messages naming nobody go (`heard.rs`),
  and only listening ones count in `agent.present`. An external agent that
  listens is that agent only where no agent the factory starts listens there
  (*External agents*, below). Where several listen (the
  fleets of several projects share the channel), what names nobody goes to
  the one whose project it names alone, else to nobody (`kernel::shared`;
  `fleet.md`, *Where a fleet reports*), and an agent asked in a channel that
  is not its project's is told it answers there for its own (`whose`). Everybody brought in by a
  door listens (`join`, `bring`, `std/agent`'s `joins`); never the reverse.
- An agent comes in to answer (`Channels::bring_asked`) four ways: a fleet
  brings each agent into the channel it reports in (`reports` of
  `std/arrangement`, through `std/role` and `std/agent` to `agent.ensure`,
  `Agents::reports_in`; a kept channel only where allowed); a step asking it to
  report in an open channel (`ask` in `agents::actions`); a person naming it in
  an open channel (`dispatch`); and its own answer, in the write that posts it
  (`Place::answers`, from `say_answer`), so no answer is lost. A fleet an
  earlier version started brings nobody in until applied again; meanwhile each
  agent is brought in as first asked.
- A stopped agent leaves the channels it was in only to answer (`put_out`);
  one brought in to listen stays; a removed one is in none (`leave_all`).
  Something new that has an agent report in a channel calls `bring_asked`
  first. Tests: `members.rs` (talk), `posting.rs` (API),
  the classic client's `scripts/reported.mjs`.
- An agent is never said to be typing: the line over where one writes says
  which people are (`channel.typing`, *What an agent is doing* in
  `docs/working/client.md`). Beside that line, words count the channel's
  agents at work (`1 agent at work`; nothing at none, card 876) and open to what each does: answering
  (a turn that writes where it was asked, `writesThere` in the classic client's `src/typing.ts`),
  at work on a card (pressed, the card opens), with the bar of its steps.
  Checked by the classic client's `scripts/carried.mjs` and `planbar.mjs`.

### What an agent does beyond the hard rules: the blueprints its slot activates (card 1177)

- Decision 0026: an agent's behaviour is blueprints its slot activates, and the daemon keeps the hard
  rules as actions. Which blueprints is `activates` of `std/agent` (a list: each blueprint by name,
  `usual` for those that ship for every agent, `agents::reacting::BASE`, and `none` alone for nothing;
  empty, the usual), handed to `agent.ensure`, which applies each as a child of what brings the agent up
  (`std/agent`'s instance, or a role's), keyed `activates:<agent>:<blueprint>`, as whoever applied that,
  handed `slot`, the agent's name; one it no longer names is stopped as it is applied again, and all stop
  with it (`Agents::activate`). An agent from before, or one whose instance of it was stopped by hand, is
  given what it activates as the daemon starts (`Agents::activate_owed`, after the agents are set again),
  so a blueprint added to `BASE` reaches every agent at the next start. An agent this factory does not
  start activates nothing: it reacts itself, through `mw react`.
- **Under a loan's limit** (`_shipped_only`, security.md). What is activated is given the labels of what brings
  the agent up, as a `spawn` gives them, so the limit goes down with it (`Agents::activate`). A blueprint somebody
  loaded is refused by `may_activate` before the slot is touched, and an agent at work stays as it was. One that
  runs what ships goes on with that version where somebody loads their own of its name (`reacting::goes_on`).
  At a start, `activate_owed` applies again whatever lacks the limit its parent has. What ships and is activated
  there begins no project, team or interview: those steps are refused under the limit (`begun::not_lent`). Played by
  the agents suite's `loaned.rs`, the setup suite's `limited.rs` and the API suite's `firststeps::loans`.
- **Where it is set and seen (card 1204).** By hand: `POST /api/agents` with `params`
  (`{"params": {"activates": ["none"]}}`), which `mw agent add|set <name> --activates <blueprint>...` sends (`usual`,
  `none`, each said once or with commas; `set` refuses a name that is no agent; `mw help activates`), and the agent's
  setup in the client (What it activates, a line each, with what `usual` stands for). What it names is refused at the
  door before anything of the agent changes (`agents::reacting::may_activate`: `none` beside others, or a name no
  blueprint is found by for its project), and again by `agent.ensure` before the slot is touched; said of an agent
  this factory does not start, or of a fleet's (whose row says it), it is refused with where it is said. A fleet's:
  the `activates` cell of its row of `agents` (a list, empty the usual), filled `[]` by `std/arrangement` and handed
  by `std/role` to each `std/agent` it calls; naming anything takes `blueprints:run` and stands (the fleet applies it
  as its owner), so whoever may change the team without applying blueprints changes none of a row that names any.
  Seen: `GET /api/agents` says each agent's `activates` (`said`, as its slot says it; `blueprints`, what that comes
  to; `running`, each `blueprint` and `instance` alive now, read from the live instances keyed
  `activates:<agent>:<blueprint>`: `Agents::activating`) and, once, `activates_usual` (what `usual` stands for, each
  with its blueprint's description); the answer of `POST /api/agents` says it too. `mw agent list` says it in a few
  words (`activates std/agent-reactions, the usual`, `activates nothing`, and what is not running); the client's
  setup and the agent's details (Activates) say the same (the classic client's `src/activated.ts`). Nothing of it is a column of
  `slots`: what an instance holds is the truth, as whose an agent is is (`bringing`). Played by the API suite's
  `activating.rs`, the CLI's `activated.rs` and the classic client's `scripts/agentactivates.mjs`.
- The one that ships is `std/agent-reactions` (`behaviours/std/agent-reactions.js`): as a turn of its
  agent begins on a message or a comment it puts the agent's ⏳ there (`working`), and as the turn ends,
  however it ends, it takes the ⏳ off; as a turn is queued it puts the agent's `taken` emoji, none since
  version 3 (card 1312; 👍 before). Each is a setting, none where emptied: the agent's own on its instance
  (`mw apply --process`, kept as the agent is brought up again), else the factory's variables
  `reactions_taken` and `reactions_working`, else none and ⏳ (`mw help activates`). It hears `agent.turn.queued`, `.started` and `.finished` of its agent (`scope: fleet`, an
  agent of no project working anywhere), one run at a time in the order they were said, and passes by a
  turn that answers nothing (a card's round). `agent.turn.finished` says `reply_to` for it. Version 2 (card
  1204) also hears `agent.turn.handed` of its agent: a turn waiting for an agent stopped with `hand_on`, given to
  another of its role, has the first agent's 👍 taken off (`agent.react` with `from`, which acts only where the
  journal that keeps the turn says it was handed from that agent: `Agents::handed_from`) and the taker's put on.
  It is heard by the taker's: the agent that was stopped may hear nothing more. `agent.turn.handed` says
  `reply_to`.
- **Whose a reaction is** is the action's, `agent.react` (`agents::reacting`): the agent's own emoji,
  credited to it, on what one of its turns answers (its message, or a card's or a page's comment,
  `<record>#<number>`) and nowhere else. Whoever runs the step holds `agents:write` and everything the
  agent holds, as asking it work takes. It is put on the leave the agent's answer is said on there: as the
  agent, given what reading and reacting there takes beside what its credential holds (an agent added by
  hand holds nothing unless given it), and nothing more.
- **What it marked.** `GET /api/reactions?emoji=⏳&by=<agent or actor>` (whoever asks, where `by` is
  unsaid), `mw reactions --mine ⏳` or `--by <agent> ⏳`, and the action `agent.marked` (`slot`, `emoji`)
  list what carries that emoji of theirs: messages across channels (`talk::Channels::marked`, by the
  index `message_reactions_actor`) and comments across cards and pages (`topics::Comments::marked`, the
  lines of what was said that name the actor, read in each journal), of what whoever asks may read. So an
  agent, after a restart or in a loop, finds the work it began and did not finish.
- **Restarts.** A turn the daemon finds in hand as it starts is said to begin again (`again`), and its ⏳
  is put again, which changes nothing; its end is said whenever it comes, and the blueprint's handlers
  take up what was said while they were not listening, so the ⏳ goes then, after a stop as before one. A
  turn called off, or ended because its agent was stopped, ends saying so as ever, and its ⏳ goes.
- The client says nothing more under a message an agent is at work on: the line "… is on it" is gone
  (the classic client's `src/athand.ts`), and what waits says who has it as before. Played by the API suite's
  `agentreacted.rs` and the classic client's `scripts/agentreactions.mjs`.

### What a turn says as it goes: its words and its steps

- What a turn's program prints is read by its package's rules
  (`extensions::extension::Reading`): `show` is said as it comes
  (`agent.output`, kept as the turn's log, `crate::doing`), and `plan` and
  `task` are its list of tasks (`extensions::planned`): the whole list as the
  program says it, or one task at a time by its id. Each change of the list
  is said whole as `agent.planned`. Package words are scrubbed of handed keys.
- `mw working set`, `doing`, `done` and `clear` act as the authenticated agent.
  The MCP tool accepts these commands too. The package and the agent update the same
  `turns.plan` in the turn’s journal. The last change wins. Its event carries
  `source` (package or agent), `tasks`, `since` and the turn’s context and audience.
- `GET /api/agents/{name}/working` gives live lists. Read `plan` on the agent’s turns
  or `plans` on the card’s path for history. Kept channels retain their audience.
  A line’s `since` comes from the journal clock and survives changes to other lines.
  The response adds `line`, `live` and, during work, `age`, `elapsed_ms` and `stale`.
- An outside agent’s waiting seat counts as its turn. Without a turn the factory keeps
  its list under `agent.plans` in the factory journal, also keyed by card for assignments
  in Doing. A move or reassignment ends that stay. Unattached work ends with `clear`.
- The brief asks for a list for several steps or after `working_after` in `agent.settings`
  (default 5m). `mw working after` reads or sets this interval for prompts and stale lines.
  Each turn reads it anew. These changes send no inbox line and start no turn.
- A slot can also request the program’s own list with `steps` (a
  column of `slots`; `std/agent`'s and `std/role`'s setting, the fleet's
  `agents` row's cell, `--steps` of `mw agent add`, the agent's setup in the
  client). On, the words of `std/prompts/steps.md` (one sentence as it
  ships, `behaviours/std/prompts/steps.md`) are added to its brief, read as
  each turn begins (`Agents::steps_told`): a project's own
  `prompts/steps.md` first, else the factory's, which is its application
  project's `prompts/steps.md` where it changed that part (`shaped`), else
  what ships; changed while the daemon runs, they are told from the next
  turn, and emptied, nothing is; and
  `turn.steps` is true for its package, which turns its program's own list on
  where it keeps one only when told to (the claude package by a variable,
  `env`). Off, which it is unless somebody says so, nothing is added. Played
  by the agents suite's `briefed.rs` and `extensions.rs`, the API suite's
  `tasklists.rs` and the packages' examples (`a-plan`, `a-task-list`).

### What a turn costs

From the first release after 0.5.3, a package declares either the turn's
`cost_usd` or the conversation's `cost_total_usd`. Update Claude Code's
installed package with `mw package update claude`. Earlier rows stay as
written. Open conversations count the next total in full once.

`turns::attempt` passes only the conversation handed to the program to
`work::remembered::turn_cost`. It charges the first total in full, then
the increase, including zero. A missing figure leaves the last total in
place. A lower one starts over. A reset above it is undetectable.

`agent.session` keeps the total, the preceding total and the turn id.
After a stop between saving the session and writing the turn, reading
that turn again uses the preceding total. An answered row already holds
the difference, so `conclude` takes nothing off.

`Failure` carries the program's reply. A failure advances the total only
on the conversation handed to the program. A consult that answered
without choosing keeps its session and its charge.

The turn adds tokens and separate charges across tries. Repeated totals
on the resumed conversation count only the increase since the turn began.
A program stopped before reporting leaves the cost unknown. The agents
suite plays these cases with a stand-in in `costs.rs`.

### The helpers a turn started (card 1324)

- A program that hands pieces of its work to other agents (what some call
  subagents) says so on its lines, and its package's `helper` rules read it
  (`extensions::helped`): a helper is started by a line naming it with what
  it was given to do, and a line naming one already started says what it
  took (`tokens`, its whole so far; `adds`, a part, counted once for each
  value of `once`). A helper's whole, where the program says one, is its
  tokens, never its parts added up as well. The core names no program; a
  package that says no `helper` reports none.
- Kept with the turn: `Reply::helpers`, the turn's row's `helpers` column
  (JSON, the agents' table step after `hears`), `TurnInfo::helpers`, handed
  out with the agent's turns (`GET /api/agents/{name}/turns`, the history
  drawer shows them under each turn and how many at its head) and said on
  `agent.turn.finished`, measured as `agent.helpers_count`. One handed
  without its words keeps how many and what each took, and not what each
  was given to do. The Agent requests table says `helpers` and `helped`;
  a card's cost and measures add them up (`deciding::spent`, `helpers`,
  `helper_tokens`), and the example Card measures contract keeps both.
- A helper's tokens are beside its turn's own, never in them. The claude
  package reads its result's `usage` (its own loop alone, as its
  documentation says) for the turn, and its helpers apart; its
  `total_cost_usd` counts its helpers, and it says no cost of a helper by
  itself. Written from its documentation and not tried against it. Played
  by the claude package's `a-helpers` example, the extensions suite's
  `manifests.rs`, the requested suite's `rows.rs` and the API suite's
  `helpers.rs`.

### Sign-ins and environments on the team

The team's `signins` lists the names or kinds to draw from in order. Setting it takes `secrets:use`.
The team's `environment` names a project environment and takes `environments:secrets` to set.
Leaving it empty keeps the agent under the fleet's environment.

The fleet passes both through the role to each agent. When the fleet runs under no environment,
`agent.ensure` checks entry into the named environment as it writes the slot.
A fleet already under one environment cannot name another.

### What waits for an agent: stopping it, and the order it takes it in

- Two settings of a slot (card 721), each a column of `slots` (`on_stop`,
  `queue_order`; one migration step), a param of `std/agent` and
  `std/role`, a cell of the fleet's `agents` row (`on_stop`, `order`), an
  option of `mw agent add` (`--on-stop`, `--order`) and a choice in the
  agent's setup in the client; words and their cases are
  `kernel::queues`. `mw help queue` says them.
- The team table keeps `hand-on`, `people-first` and `cards-first` as slugs.
  `std/arrangement` passes them to the role as `hand_on`, `people_first` and `cards_first`.
- `on_stop` is what stopping it at once does with the turns waiting for it
  (`crate::stopping`, `Agents::stop_as`, which `deactivate` calls with the
  slot's word): `fail` (the default, what was always done: each fails
  saying its agent was stopped), `keep` (each stays queued; the worker
  takes nothing queued while its slot is stopped, `turns::next`, and is
  woken as the slot is written active again, `ensured`), `hand_on` (each
  is moved, in one write with `agent.turn.handed`, to another active agent
  of the same role and project (for a turn placed in a project, one that
  can work there: `crate::placed`), the one with least in hand first, where
  that one may be asked in its kept channel and has no turn for the same
  message; one nobody may take is kept). `queue` of `DELETE
  /api/agents/{name}`, of `agent.stop` and `mw agent stop --queue` says it
  for one stop. What is in hand is stopped where it is, whichever is said.
  A project forgotten fails all of it, as ever.
- `order` is the order its worker takes what waits: `oldest` (the
  default), `people_first` (a turn a message asked for, `kind` `message`
  asked in no asker's word, before card and task work), `cards_first`.
  The worker reads it, and whether its slot is stopped, from memory
  (`kernel::queues::Held`, loaded as the daemon starts and kept as each
  slot is written), so choosing asks no database more than it did.
- Kept turns are rows of `turns`, so a daemon started meanwhile finds
  them waiting still. Played by the API suite's `stopping.rs`.
- **One turn called off** (card 715, `crate::calledoff`): `POST
  /api/turns/{id}/stop` (`api`'s `routes/calledoff.rs`), `mw agent turn
  stop <turn>` (`mw agent turns <name>` lists the ids), and Stop on an
  agent's line among those at work and Stop turn… in its menu, asked first
  (the classic client's `src/views/turnstop.tsx`, who is offered it in the classic client's `src/turnstop.ts`).
  The agent, its slot and the rest of its queue are kept. One in hand: its
  row is given why it ends (`<name> called it off`) in the write that says
  `agent.turn.called_off` (`by`, the actor), then its `Cancel` is called, so
  its program is stopped where it is, behind its wall, as `agent stop` stops
  one; it ends `failed` as a turn called off (`called_off` on
  `agent.turn.finished`, counted as not failing, `Agents::as_called_off`
  giving it the row's words), said where it was asked as any failed message
  turn is (`<agent> could not answer: Ada called it off`), and its worker
  takes the next. One waiting is ended where it waits
  (`call_off_unbegun`). One that has ended is refused, 409. One whose
  program answered in the instant it was called off ends with that answer:
  the answer is kept over the calling off, which came too late for it.
- Who may, asked in `Agents::call_off` (the route says whether whoever asks
  holds `agents:write`): whoever may stop its agent (`agents:write`, as `DELETE
  /api/agents/{name}` takes), or whoever wrote the channel message the turn
  answers and still reads that channel, who needs `agents:read` and nothing
  more; nobody else (403, saying who may). An agent not shown to whoever
  asks (decision 0012) has no turn there for them (404), and neither is one
  asked in a project they do not open or a channel they do not read
  (`crate::kept::opened`). An agent holds no
  `agents:write` by default, so calls off only what it asked. A card's or a
  page's comment asking an agent is not read for who asked: there it is
  whoever may stop the agent. The client offers it on the same terms, for a
  message it holds. Played by the API suite's `calledoff.rs`, the CLI
  suite's `calledoff.rs` and the client's `turnstop.mjs`.

### Trying a turn again after a file or sign-in failure

- A turn whose program ended within its first seconds saying a file of its
  own is empty or cannot be read, as its package says such a failure reads
  (`agent.retry`, `extensions::retried`), is tried once more after a moment
  (`crate::again`, in `Agents::attempt`'s loop): `agent.turn.again` is said
  in the journal that keeps the turn, with the card its conversation is
  about (`deciding::spent::card_in`), which is a line of the card's history
  (`std/board`'s words). Whatever sign-in it held is given back while it
  waits; one called off while it waits is not tried again. Failed the same
  way again it is left as any failure is. Played by the API suite's
  `rewritten.rs`, with a stand-in that fails so once and then works (card 644).
- A shared sign-in can expire at any point. A failure matching the package's
  `agent.retry.renewal` phrases uses the same single retry, even after the
  file rule's startup window. The new process reads the sign-in again.
  Behind a wall a sign-in that is one file is the file that was there as the
  program started: renewed by a new file put in its place, the running
  program goes on reading the old one, and only a new start is shown the new
  one (`renewed.rs` of the agents suite plays it behind the system's wall).
  A second renewal failure asks a person to sign in again (card 1706).
- A start the wall refused, for something taken away just then, is made again
  at once. No package names that, and it leaves the one try above unused.
  *Repositories and keys* says how it is told apart.

## Walls, homes and what an agent is told

- An agent's program starts behind a wall unless its slot says otherwise
  (`agents::walled`, enforced by `hosting::wall`). A wall that cannot be held
  fails the turn: never start the program in the open instead.
- New code that starts a program for an agent goes through `adapter::command`.
  Anything new an agent's program is shown is declared in `Agents::behind`
  only, including folders it is told it is not shown (`hidden` of
  `agent.task`, other work on the same item): hidden by the wall where there is
  one, reported as shown anyway (`unhidden`) where there is none.
- The factory's own command an agent calls (`<data>/bin/mw`, first on its
  `PATH`) is a link to the program the daemon was started from, put there
  in one step as each daemon starts (`agents::placed`). Behind a wall that
  program is shown at the path it was started from, found once as hosting
  began (`hosting::program`, `Config::program`), never asked of the system
  per turn: once the program is installed again under a running daemon,
  Linux names the daemon's own file `<path> (deleted)`, which is not
  there, and a wall that asked then showed nothing at the path, so its
  agent found the empty file an earlier wall had left in its home to show
  the program over (bubblewrap makes one where it binds a file), and every
  `mw` answered "permission denied" (2026-11-26). So installing while turns
  run is safe: a turn walled before the install goes on with the program
  it was shown (a bind holds the file it was made of), one walled after it
  is shown the new program, whole (an install renames it in), and a
  restart puts the link in again. Played by the agents suite's
  `reinstalled.rs` and by `cargo xtask reinstall`. Anything new that shows
  the program behind a wall asks `hosting::program`.
- The application adds nothing behind a wall by a program's name: what a
  program keeps in its home is its package's to declare (`agent.wall`); what a
  project's work needs, the agent's row's.
- Every turn behind a wall runs in the agent's own home
  (`<data>/slots/<name>/home`). A sign-in is carried as a value (key, token)
  or by the package declaring which of its program's files is the sign-in
  (`agent.wall.signin`, `walled::Needs`); only that is shown from the home of
  whoever runs the daemon, in place, never copied. Only an agent whose sign-in
  cannot be told apart (`kept::Theirs`, also used by `unparted`) is shown what
  its program keeps whole. Never name a program's file in a crate for this.
- `Shown::share_in` resolves a linked sign-in again for each attempt and
  mounts it under the name the package declared. Resolving both ends would
  leave a stale file visible in the agent's home (`homes.rs`). Where it leads
  is checked as the wall is made (`security.md`, *Other rules*).
  `Agents::renewal_error` names the sign-in drawn on the last attempt or
  tells the daemon's user which program to run to sign in again.
- A home is readied right before the start and not as the wall is planned
  (`Behind::readies`, set by `Agents::enters`): only then is all that will be
  shown known, the program among it. It takes links and files left by a wall
  away, makes the folders that will be shown and writes down what this one will
  lay (`laid.rs`), all from a folder held open (`hosting::opened`), never by a
  path. Planning a wall makes the home and changes nothing in it.
  `Behind::cannot` is why a wall that was planned is not to be used after all.
- Settings of the program are declared apart from the sign-in
  (`agent.wall.reads`) and shown to read (`Shown::share_in_to_read`). A folder
  a program is pointed at (a variable, a sign-in that is a folder) is laid out
  as the home is, from `Needs::folder`, `signin_within` and `reads_within`.
  Why, and what holds it, is in `security.md`, *Other rules*.
  Played behind the system's wall by the agents suite's `onlyread.rs`;
  each shipped package lists what it names under both in its
  `examples/shown.json`, which the extensions suite asks for and holds it to,
  so a new package is looked at.
- **An agent on `read` or `edit` writes nothing its own program goes by**
  (`crates/agents/src/goesby.rs`). Its program reads settings in its home and in
  its project as it starts, and it writes in both.
  - Its package has the program read none of them (`agent.args`), and says under
    `agent.held` what is handed over instead: the project's guides, and named
    keys of the person's settings (`extensions::goesby`). A key not listed is
    never handed over, and is named without its value.
  - The keys go in a file made for each start, in
    `<data>/slots/.laid/<agent>/settings/`. `Settings` takes it away as it is
    dropped, `settings_gone` as a turn that went on ends, and `settings_swept`
    as the daemon opens.
  - A command among the keys is held by `Shown::hold_as_it_is`. The agent is not
    started where it could put another in its place.
  - Nor is it started where the settings are come to in a place that an agent
    writes in (`written_by_agents`): an agent's folder, a project, a folder some
    slot has under `changes`. In its own `changes` the file itself, at its name in
    the home, is let through: the wall holds that one.
  - The project's guides are read by the daemon, which has no wall
    (`guides.rs`): each from the top of the place, held open, by no link.
  - What stands in its home at the names its program would read is the person's,
    or an empty one (`lays_empties`). For a program with no such argument that
    is all that holds it. In a folder of the person's given under `changes`
    none is laid, for the holder would leave it there.
  - A try goes by the same (`tried.rs`, `models.ask.held`). Played by the agents
    suite's `goesby.rs`, `guided.rs` and `heldhome.rs`.
- A turn holds a use of its project's folder from before it begins until
  it ends (`projects::using`, in `Agents::run`), so a move of the folder is
  refused while it works there and a turn begun during a move waits for
  it, then works (and is walled) where the folder went. A conversation
  its program kept is kept with the folder it was held in, and one held
  elsewhere is begun again (`agents::remembered`).
- What an agent is told about itself (`Agents::preamble`) is written before
  each turn into the file its package names as standing instructions
  (`agent.wall.instructions`), only where that file is in the agent's own home
  (`Behind::instructions`); the turn is then handed one line ahead of the
  prompt (`Agents::briefed`). Elsewhere the preamble precedes the prompt. New
  things an agent is told go into `preamble`. It is written by no link the agent
  put in its home (`security.md`, *Other rules*; the agents suite's
  `briefed/bylink.rs`). An agent on `read` or `edit` whose package says `held`
  has no such file: the preamble goes whole as `turn.system`, every turn.
- Part of it is what its slot allows, in words (`crates/agents/src/allowed.rs`):
  its scopes by area (`kernel::principal::areas`), what its program may do on
  the device (wall, how many extra places but never which, the web), what it
  signs in with (kind and name, never a value), and that only others set its
  slot. Built from the slot each turn. A brief no turn owns any more is removed
  by the comment it begins with.
- One of a project, shown its repository (behind a wall, `git` not `off`), is
  told the branch its working folder has checked out, or that it has none, and
  the commit (`told::head`, asked once a turn), beside who commits (the `git`
  word), so that it does not ask git. Only where that folder is the top of a
  repository, never one it sits inside. Played by the agents suite's `repositories.rs`.
- What an agent is refused is counted by where it came from
  (`agents::refusals`): `asked` (its program would have asked leave, as its
  package says it tells), `scopes` (the daemon answered its key 403, counted
  in `api::http::measure` by route) and `person` (an ask of a change it may
  not make). Each is an `agent.refused` event and the `agent.refused`
  measurement (`mw metrics agent.refused --by source,adapter,kind`), never with
  what it asked. What a program's own sandbox or the wall refused is not seen
  here for certain, and is not counted. Played by the API suite's
  `refusedcounted.rs`.
- A program's remembered conversation is kept with the kind of home it was
  held in (`home` of `agent.session`, `remembered` in `turns.rs`) and carried
  on only in that kind, and with the program that held it (`program`): an
  agent put on another program begins each afresh, and its handles are
  forgotten as its slot is written so (`write_slot`).
- The kinds are `kernel::remembered::Home`. `in place` is an agent's own folder
  under a sign-in that is a folder: before, that folder itself held the
  conversation and was kept as `own`, so the two are told apart and one from
  before is begun again, once. A turn taken up that a program from before may
  have started there keeps no conversation (`astray` in `turns.rs`).
- What an agent's program is said to see is what the running daemon enforces,
  never only what the slot asks (`agents::allowed::seen`, cases in `seen.rs`;
  `sees` in `/api/agents` and the add answer, `mw agent list`, the classic client's `src/sees.ts`).
- A factory started with `--runs nothing` starts no agent's program
  (`hosting::elsewhere`): a turn on an adapter that starts one
  (`Adapter::starts_a_program`, all but the built-in assistant) fails at
  once with the sentence, as `agent try` does. External agents and the
  built-in assistant work as anywhere. Turns on a linked device are card 1364.
- Test rigs hold no walls (`Walls::Open`). A test of a wall says how it is
  held (a stand-in that records what it was told to show, or the system,
  saying so where unsupported). A client check whose stand-in reads or writes
  outside its project starts the daemon with `--walls off`.

### The words an agent is told are files

- Everything the daemon tells an agent in words of its own, and not in a
  behaviour's (`text.put`), is a file of `behaviours/std/prompts/` with
  blanks (`${name}`), listed in `behaviours::words` and so a part of every
  factory (`prompts/<file>` of its application project, `shaped`). It is
  read each time it is told (`blocks::told::Prompt::told`): a project's own
  `prompts/<file>` among its own files first, then the factory's, else what
  ships. A person edits one while the daemon runs and the next turn is told
  it; nothing is built or started again. Emptied, a file tells nothing.
- What fills a blank is a fact worked out in code (where the agent works,
  what its wall shows it, what it holds, which keys, which files conflict);
  the words around it are the file's. A conditional sentence is a file of
  its own, told where the fact says (`brief/git/read.md` only for an agent
  that may read its repository). The joints between the pieces (a blank
  line before a part that is there) stay in code, so a file says its own
  words and nothing of where it goes.
- A file is held to the blanks it is handed (`Prompt::takes`) and to those
  it must say (`Prompt::needs`): the word for a step and each state of one
  in `finish.md` (`${step}`, `${done}`, `${not_done}`; read back by
  `deciding::finished::said`, which reads the same constants it hands,
  `STEP` and `STATES`), and the decision line of `decision/*.md`
  (`${decision}`, `${options}`; read back by `agents::chosen`, by
  `chosen::DECISION`). One that names a blank it is not handed, or leaves
  out one it must say, is passed over for the next and what ships is told
  (`Prompt::unfit`); the factory's own is refused where the parts are
  looked at, and its owner told why (`part.refused`, `shaped::followed`).
- The files and their blanks (`crates/agents/src/prompts.rs`,
  `crates/deciding/src/prompts.rs`; each crate's `PROMPTS`):

| File | Told | Blanks |
|---|---|---|
| `brief.md` | the brief, every turn (`told.rs`) | `name` `product` `cli` `place` `wall` `keys` `memory` `docs` `allowed` `steps` `standing` `working_after` |
| `brief/place.md`, `brief/place-project.md` | where it works | `cwd` `project`; `project` |
| `brief/keys.md` | the keys it is handed, by variable | `keys` |
| `brief/memory.md` | how much memory what it starts may use, where that is held (`hosting::memory`) | `most` |
| `brief/wall.md` | that it works behind a wall | `git` |
| `brief/git/{off,read,commit,write}.md` | what it may do with git, by its slot's word (`hosting::repository::Git`) | none |
| `brief/git/unheld.md` | what it may only read against that word, and why (`hosting::repository::Unheld`) | `what` `why` |
| `brief/git/{on,unbranched}.md` | where it works as git has it, after that word, where the repository is shown (`told::head`) | `branch` `tip`; `tip` |
| `brief/written.md` | the head of the standing-instructions file, after the fixed beginning the factory finds its own by | none |
| `brief/handed.md` | the one line handed where the brief was written to that file | `name` `product` |
| `brief/guides.md`, `brief/guides/{file,left}.md` | what its project keeps for whoever works in it, after the brief, for one held to `read` or `edit` whose program reads none of it (`guides.rs`) | `guides` `left`; `path` `text`; `left` |
| `working.md` | the list requested of an outside seat | `cli` `after` `turn` |
| `steps.md` | asking it to list its steps (`Slot::steps`) | none |
| `brief/allowed.md` | what its slot lets it do (`allowed.rs`) | `held` `nothing` `groups` `device` `mode` `web` `signin` `cli` |
| `brief/allowed/{nothing,groups,unwalled,walled,shown,mode,web,no-web,signin,drawn,subscription,key,named}.md` | each part of that | `areas`; `scopes`; none; none; `reads` `changes`; `mode` `means`; none; none; none; `draws`; none; none; `signin` |
| `decision/choose.md`, `decision/came.md` | the line a consult, or work that ends more than one way, ends on (`turns.rs`) | `decision` `options` (both needed) |
| `channel/{attach,in,thread,earlier,newest,whose,thread-shown}.md` | where a message asks it (`heard.rs`, `discussing.rs`) | `cli` `channel`; `channel` `attach`; `channel` `cli` `attach` `root`; none; `author` `message`; `agent` `project`; `channel` `said` `asked` |
| `discussion/{lead,advisor,peers,plans,turns}.md` | who else takes part in a channel's discussions (`kernel::discussed::brief` puts them together) | `advisors`; `lead`; `peers`; none; `turns` |
| `docs/{described,kept,file,record,attached,attachment}.md` | the channel's documents and a card's attachments (`docs.rs`) | `topic`; `documents`; `title` `path` `project` `cli`; `title` `doc` `project` `cli`; `card` `attached`; `name` `media` `size` `who` `cli` `id` |
| `card/{in,given,ungiven,labels,due,review,policy,worked,unworked,unsaid,unhappened,uncommented}.md` | what fills `card.md`'s blanks (`carded.rs`) | `status` `columns`; `whose`; none; `labels`; `due`; `cli` `card`; `policy` `cli` `card`; `branch` `commits` `list` `stat` `cli` `card`; none; none; none; none |
| `finish.md` | how work is finished, and how the agent says it (`deciding::finished::told`, `turn.came`'s `checklist`) | `item` `steps` `checked` `step` `done` `later` `not_done` (`step`, `done`, `not_done` needed) |
| `finish/{later,named,cut,cut-plain,cut-told}.md` | what is checked later; what is asked once its time ran out | `later`; `item` `named`; `item` `said`; none; `checklist` |
| `merge/{behind,behind-more,git-said,conflict}.md` | where its branch no longer merges (`deciding::reviews`) | `did` `item` `files` `said`; `files` `more`; `conflict`; `did` `item` `conflict` |
| `merge/{behind-unmarked,unmarked}.md` | where a file that clashed cannot be marked (`deciding::reviews`) | `did` `item` `unmarked` `said`; `files` |
| `judge/{entry,way,unhidden,unsaid,changed,patch}.md` | each entry a judge is shown (`contested::shown`) | `letter` `way` `key` `unhidden` `said` `changed` `patch`; `way`; none; none; `changed`; `patch` |
| `working/regiven.md` | a card given to another agent while one was at it (`std/working`, by `text.put`) | none |
| `page/visualise.md`, `page/visualise/{section,page}.md` | what an agent asked in a reply on a page of a project, which may change records, is told of asking for a picture or a simulation of it, last before the reply (`topics::asked`, `topical.rs`; their `prompt!`s are the topics crate's, listed in agents' `PROMPTS`) | `cli` `page` `title` `on`; `cli` `page` `heading`; `cli` `page` |
| `merge/fix-title.md`, `merge/fix-body.md`, `merge/train-fix-title.md`, `merge/train-fix-body.md` | the card that puts right what a merge or a train broke (`std/merge-each`, `std/merge-train`, by `text.put`) | `item`; `command` `item` `words`; `cards`; `gates` `cards` `onto` `words` |

- The words as they ship say what the code said before they were files,
  byte for byte: the agents suite's `worded.rs` (and `docsed.rs`,
  `briefed.rs`), the deciding suite's `worded.rs`, the work suite's
  `discussed.rs` and the API suite's `talkedon.rs` hold them to
  `tests/suite/told/*.txt` (`WRITE_TOLD=1` writes them again, for a change
  of words meant). A new file the daemon tells is a `prompt!` of its
  crate's `PROMPTS` and a line of `behaviours::words::WORDS`; the shaped
  suite holds the two to each other.

### What takes `shell`

- Removing a wall or showing a program more of the device takes `shell`
  (`Agents::wall_of`; `takes` on those cells of a fleet's row, for `off` alone
  on `wall`). New ways of setting `wall`, `reads` or `changes` ask the same.
  Said at the door a person adds or changes an agent by, it takes
  `elevated:grant` too, held only while elevated (`setup::byhand::past_its_wall`,
  `docs/working/security.md`): a program past its wall can read the data
  folder, and so act as the owner. What brings an agent up again (a fleet's
  row, `std/agent`) asks `shell` alone of whoever applied it.
- So does turning on a program outliving the daemon (`extensions::unasked::outlives`;
  `takes: { on: shell }`), and letting it use the web unasked
  (`extensions::unasked::web`, the slot's `web`), since a wall does not hold the network.
- An agent's program is told by its package that the factory's own command
  needs no permission prompt (`turn.cli`, `turn.cli_path`); that command is
  checked by the slot's key at the factory. Nothing else is allowed on the
  application's say-so; `web` is a word the package maps to its tools. A
  package declares its start command for each kind of wall
  (`examples/starts.json`), checked by a test.
- **The commands it may run unasked** (card 483): a slot's `commands`, a
  list of command prefixes (`npm test`), between `edit` (any command it
  would ask about is refused) and `full` (anything). A column of `slots`
  (JSON), a list param of `std/agent` and `std/role`, a cell of the fleet's
  `agents` row (`takes: shell`, `stands`), `--command`/`--no-commands` of
  `mw agent add`, a box of the agent's setup in the client. Each entry is
  checked where it is said (`extensions::commands::checked`: letters,
  digits, spaces and `-_./=:+@%`, nothing that joins, redirects, quotes,
  expands or matches, not beginning with `-`, 30 at most); naming one the
  slot did not have takes `shell` (`extensions::unasked::commands`), since a command
  that runs the project's code runs whatever the agent wrote there.
  A turn is handed them as `turn.commands` under `edit` alone
  (`extensions::commands::handed`); the package maps them
  (`extensions/<name>/extension.yaml`, `each` or `join`). A package whose
  `args` never read `turn.commands` cannot hold its program to a list, and
  `ensure` refuses a non-empty list for an agent on it (`refused_by`),
  saying the package's sentence (`agent.commands`): never kept to no
  effect, never widened. On `read` or `full` the list is kept and unused,
  and what changing the agent answers (`byhand::came_to`) says so. A
  template never gives them (`shaped::templates::DEVICE`). Tests: the
  extensions suite's `commanded.rs` and each package's `starts.json`, the
  agents suite's `extensions.rs`, the API suite's `unasked.rs`, the CLI
  suite's `allowedrun.rs` and the client's `agentcommands.mjs`.

### Local programs started by the command line

On `edit` and `read`, for packages that use `turn.commands`, the wall mounts
the turn’s origin read-only at `/.factory-turn`. The file names the slot, its
credential file, the daemon address and the original command grant. It contains
no token. Its paths are the real ones, with no link on the way: a wall shows a
file at its real place alone.

Through `mw measure`, an agent on `edit` runs only the commands its slot names,
and one on `read` runs none.

An agent on `full` is held to nothing here (`Agents::turn_client`). It has the
installed CLI, with no origin, no copy and no variable, so it starts a stopped
factory as a person does.

Before starting a local child, the CLI asks that daemon at `POST /api/me/launch`
with the slot credential. The client destination, profile and proxy settings
have no say. The original grant and the current slot must both permit the
launch. The usual HTTP refusal counter records a denial without arguments.

`extensions::commands::permits` compares argument words, including the program,
without shell parsing. Only `measure` takes a child command directly. Programs
whose package uses its own sandbox keep that sandbox’s rules.

The commands of `mw` that start a server or a program, or write files here,
without asking the factory (`mw site`, `mw store`, `mw docs` and the like) take
`full`. They are `HELD` in `crates/manual/src/held.rs`; `FREE` beside it lists
those that are anybody's, each with why.

A command that asks no daemon is in one of the two. The CLI suite's
`documented.rs` reads `main` and fails for one that is in neither. `--help`
starts nothing and is not checked. `up` and `serve` have no such help: they
start with that flag too, and are checked.

A command that asks the daemon and writes its answer where the caller says
(`--out`, `--to`) goes by way of `commanded::written`, asked before anything is
fetched or written. It asks `Origin::here`: one on `read` writes nothing, and one
on `edit` only in the folder its turn works in. The way there is followed link by
link, and no name on it begins with a dot. The file is then written within that
folder held open (`hosting::opened`).

The CLI suite's `writes.rs` reads the sources of `cli` and `commanded` for each
place that writes a file. It fails for one that is neither by that way nor listed
there with why. `login`, `register` and `agent join` are listed: they write a
sign-in where the caller's settings are (mythwright-1967).

A refusal by the slot says to ask a person. A factory that does not answer may
only be starting again, so then the agent is told to try again in a moment.
Nothing runs unconfirmed in either case.

A wall that lets the program change a folder holding the origin is refused
(`Shown::read_at`): by that folder the agent could rewrite its own grant.

A build of the CLI made in the folder the agent works in is not held to the
origin (`Origin::built_there`). On `edit` only a command the slot names can start
one, as `cargo test` does here with a daemon of its own. The turn's own
CLI is told by the file it is, so a link to it stays held.

A command named with no folder is settled once, by the daemon, as the turn
begins (`crates/agents/src/bare.rs`, called by `turn_client`). `Origin::bare`
keeps the `PATH`, and for each name the path it was found at with that file's
device and number. `measure` starts that path, never the file a link leads to:
`cargo` is a link to a program that goes by the name it is called by.

- Behind a wall the `PATH` is made first (`Shown::path_held`): the folders alone
  that are shown to be read, each held and said by where it is shown.
  `Behind::finds` keeps the whole one, by which the agent's own program is found.
- Each program is then held (`Shown::hold_named`, in `wall/asitis.rs`). To hold a
  place is to hold every folder on the way to it, in the agent's home and at the
  wall's own top. The top is a folder of the holder's that the program may write
  in: with `/home` renamed there, another could be made in its place.
- A link that leads to what is not shown has an empty file laid where it leads,
  since the agent could make one there. The next folder of the `PATH` is looked
  in then, as a shell would.
- No start is refused by any of it. A name whose program cannot be held is kept
  with the reason, and is left out of the commands its own program may run.
- One begun by a daemon from before has no `bare`, and goes as it did.
- Played by the CLI suite's `allowedrun/barely.rs`, the agents suite's `bare.rs`
  and the hosting suite's `heldinown.rs`. The guide says what stays open
  (`mw help commands`).

With walls off the supplied CLI runs from a slot-specific directory. On Linux
it also checks ancestor processes for the original directory when PATH changes.
An unwalled program has the owner’s filesystem access. Only the wall protects
the origin against changes by programs running as the owner.

### Repositories and keys

- Behind a wall a repository is shown as far as the slot's `git` says
  (`hosting::repository`: `off`, `read`, `commit`, `write`). Whatever it says,
  what git would run or obey stays read-only (`config`, `hooks`, `modules`,
  `remotes`, `branches`, `config.worktree`, a worktree's `commondir`, `gitdir`
  and `.git` file), because the daemon's next `git` runs with no wall. New such
  files go in `as_it_is` or `part_as_it_is`.
  - So does `.git/lanes`, where `places::branched` writes what a card's branch
    is called when it has a name of its own.
  - Where a repository's settings are is told to the daemon's git
    (`GIT_COMMON_DIR`, `kernel::git::own`), not read from its folder.
  - **On `commit` in a card's worktree the branch comes from the factory**
    (`repository/commits.rs`). It is the name in `.git/lanes/<item>`, else the one
    in the settings (`lane.<item>.branch`), else `lane/<item>`. The worktree's
    `HEAD` is the agent's to write, and is never asked. In a rebase it names none.
  - A worktree outside `.lanes` has no such name, and its repository is only read.
    A build in `.builds` is on no branch, and is given none.
- That holds for a worktree made while the program runs too. A wall says what
  is so of a folder as it is planned, so the folder is held and not each file
  in it: `.git/worktrees` is only read, and the part of the one worktree the
  program works in is given back on top of it (`show_parts`). For a command
  `.lanes` and `.builds` are held the same way (`repository::show_worktrees`).
  Every other lane, build and part is there to read, made before or later.
  - **So what is laid does not grow with the worktrees** (card 2024). The holder
    reads all that is mounted for each thing it lays: with every worktree given
    back, 160 of them took seconds. `ownlane.rs` counts it with 2 and with 20.
  - Two things are still laid for each worktree that has them: a folder a table
    keeps private, and a `config.worktree` that says something, which is covered
    in every part but the program's own. An empty one is passed over: covering
    the program's own leaves one there, so nearly every lane has it. One that is
    filled after the wall was planned can be read by the program behind it.
  - Git still renames a branch that another worktree is on, and then cannot write
    that one's `HEAD`. A commit there would have no parent. So `place.keep`
    refuses it and says how the branch is put back (`places::gone`). In a card's
    worktree it does so whatever git's log says, which may be off or have run out.
    - A card with a worktree and no branch is not taken for one with no work:
      `place.merge` is `stuck` and `place.gather` fails, each with that sentence.
    - `place.merge` replays no branch that shares no commit with the project's.
      Merged, squashed or gathered, git refuses such a branch itself.
  - Git's upkeep cannot write the other worktrees' logs: it says so, packs all
    the same and leaves no `gc.log`. The factory's own trims them.
  - `git worktree add`, `remove` and `prune` are refused behind a wall. The
    daemon does those (`places`), and the program's brief says so.
  - What is laid on a folder or a file goes when somebody outside takes that
    away or puts another in its place. Git takes `.git/worktrees` away with the
    last worktree, so `.git/worktrees/.kept` stays in it. It is a folder with a
    `locked` file and no `gitdir`: git does not list it and does not prune it.
  - What is to be held is made first where it is not there: `.lanes` and
    `.builds` with their `.gitignore`, and the folders above in `.git`, empty
    (`repository::holds`).
  - `.git/commondir` is made too, saying `.`: the repository is where it is.
    Without it a program could write one that leads a person's own git to
    settings of the program's (`leads_nowhere`). Git then passes over
    `core.worktree` and `core.bare` of `.git/config`. So where the settings say
    either, or cannot be read, none is made and the repository is only read.
  - A `.git` folder with no repository in it is hidden, as none is. Neither an
    agent nor a command can make a repository there: a person does, once
    (`security.md`, *A project whose folder is no repository of its own*).
  - Hiding leaves an empty `.git` in the project. So whether a folder is a
    repository is asked of `kernel::git::is_repository`, never by whether `.git`
    is there. A worktree or a submodule has a file of that name, and is one.
- **A link is never taken for what is to be there.** It stays in a folder the
  program may change, and whoever may change that says where it leads. So files
  and folders are asked for with `symlink_metadata`, and what is around a link
  is only read (`repository::Unheld`: what is only read, and why).
  - **Look once, and show by its own name.** A program at work can put a link there
    between two looks, or between the look and the wall. So one answer
    (`repository/seen.rs`, `Seen::at`) decides, and the sentence is made from it.
    What a file says is read by no link (`said_in`), and never by its path again.
  - What was found to be the project's own is then given by `read_within`,
    `change_within`, `shut_within` or `hide_within`. With a link put there since,
    the wall is not made and it is said which. `read`, `change` and `shut` follow
    links, and are for the person's own folders.
  - All of the project, where `.lanes`, `.builds` or `.git` is a link, a
    worktree's `.git`, `commondir`, `gitdir` or `config.worktree` is one, or
    something else in `.git` leads into the project (`none_leads_within`).
    Nothing is made behind a `.git` that is a link.
  - The same goes for what is in those folders. In `.git/lanes` and
    `.git/worktrees` no link is let pass. In `remotes`, `branches` and `info`,
    and in the place of a submodule's `config`, none that leads into the project.
  - The repository alone, where the list of worktrees cannot be held, or
    `hooks`, `config` or another of the names above is a link out of the project.
    For one on `commit`, also where `objects`, the branch's folder, its `logs` or
    the worktree's part is behind a link. In the project itself: `refs/tags`,
    `refs/remotes`, `packed-refs` and `info`.
  - Hooks kept behind a link into the project are a person's to have there, as
    with `core.hooksPath`: what they say is any program's to write that may
    change the project. The daemon's git runs none.
  - An agent is told so in its brief (`brief/git/unheld.md`). A command or a
    service is not started, and its error says why; where the repository alone
    is only read it is started, and its log says why.
- **`places` asks git nothing through a link either** (`led`, from `Place::of`
  and `Place::git_in`, the one place its git is made). An action whose lane or
  build would be behind one fails with that sentence and takes nothing away.
  - Nor in a lane or build whose `.git` file leads to anything but a worktree's
    part of the project's own repository (`repository::is_a_worktree`): git
    would go by the settings of another. That part must lead back there too.
  - Which repository that is, is read as git finds it (`common_of`). A project
    may itself be a worktree or a submodule of another repository, or a folder
    in one, and its lanes' parts are then kept there.
  - A part that is gone, and a lane with no `.git` yet, are left for git to
    speak of. New code that asks git where a card is worked asks
    `repository::may_be_asked` first, as `told::head` does.
- **The daemon's git looks into no repository inside a worktree**, a submodule
  or one an agent made or cloned there. Git asked there goes by the settings of
  that one, which nothing holds, and no one setting keeps it out (card 1893).
  - A `status` and a `diff` are told so as an argument (`kernel::git::outside`,
    through which `Place::run_with` and `seen::asked` ask). A `.gitmodules`
    takes a setting back, and not an argument.
  - `add` takes no such argument. `Place::put_forward` (`places::inside`) names
    each repository inside as left out of `add -A`, and records the commit it is
    at with `update-index`, which reads that and no more. So a submodule moved
    forward is still kept and merged.
  - `commit` with nothing to commit shows a `status` of its own. So ask first
    whether anything is put forward, and never let it get there. A `revert` of
    nothing does the same.
  - A `merge` that is no fast-forward begins by itself with a `git stash create`,
    which looks into each one whose name in `.gitmodules` has an `ignore`. Those
    are answered one by one on the command line (`Place::kept_out`).
  - `.gitmodules` could change between that and the merge where others write.
    So with a repository recorded in the project's own folder, a merge or a
    squash is made in a checkout beside the item's place, which has none in it,
    and the project's branch is then only moved on (`Place::beside`).
  - A `merge`, `rebase` or `revert` looks for commits in one that both sides
    moved, and fetches what is missing as that one says. It is told to fetch
    nothing (`NO_FETCHING`, set there too), but where the project was itself
    cloned in part and has none inside.
  - Git older than 2.45 does not go by that, and says nothing of it. So git is
    asked its version once (`Asking::version`). Where it is older or did not say,
    whatever joins two histories asks `Place::joined_beside` first, and is made
    beside a worktree that holds one. A join that did not ask is refused.
    - A merge that conflicts there is called off, with what is needed said
      (`Place::too_old_for`): there is nobody beside the lane to end it.
    - `mw status` says it from `kernel::git::too_old`. The suite's `oldergit.rs`
      plays it with a stand-in for the version alone (`version_said_by`).
  - The daemon looks, and then asks git. What else writes in the lane in between
    is a limit (`security.md`, card 1927).
  - What a person's own settings would do there is off (`APART_FROM`): recursing
    in a checkout, a fetch or a push, and putting changes away before a merge.
  - The agents suite's `inner.rs` holds each action of `places` to it. A test's
    file has to stay as long as it was, or git asks no filter of it.
- **Work in such a repository is not lost without a word.** Git would keep which
  commit it is at and none of its files. So `place.keep` keeps nothing while one
  is there that the project has not and `.gitmodules` does not name: the card
  goes back as unkept work does (`fleet.md`), named by its folder. `place.clear`
  leaves any place that holds one (`place_kept`), but for `discard`.
  - What `.gitignore` names is passed over, as any other ignored file is.
- `config` is one file, and git puts a new one in its place whenever it writes
  it. So **nothing the daemon asks of git writes the settings**: no `branch -D`,
  `branch -M`, `push -u`, `config` or branch that follows another.
  - `Place::drop_branch` and `rename_branch` stand in for the first two. The
    agents suite's `settled.rs` holds each action of `places` to it.
  - `drop_branch` is told the commit the branch was looked at, and git deletes
    it only there. It writes nothing before. It refuses a branch a worktree has,
    or is rebasing or bisecting: of those two git's `worktreepath` says nothing,
    so they are read in each worktree's part (`branched::under_way`).
  - A card's branch follows none, so git does not count it against the remote's.
    The Git page does, by reading (`kernel::git::held_against`).
  - `config.worktree` is such a file too, in `.git` and in each worktree's part.
    Nothing the daemon asks of git writes one that is there; `settled.rs` holds
    that as well.
  - A person's own `git config` still puts a new file there, and their `git
    config --worktree` a new `config.worktree`, of the project or of the lane
    they are in. An agent that is running with `git: write`, or a command, can
    change it until it ends; `security.md` says what to do.
- `std/lane-round` still commits what an agent left uncommitted. A merge an
  agent's work needs is begun for it outside the wall and ended by that commit
  (`place.merge` with `bring`, `fleet.md`).
- A wall names what it shows when it is planned and is held a moment later: the
  files of the program's own worktree, and the part of each that has settings of
  its own. One taken away in between is not there to be opened, and nothing is
  laid or run. The start is then made again with a new plan, up to three times
  (`hosting::wall::refused::AGAIN`) and with no wait. So is one whose wall was
  not whole with nothing gone: another program was changing something in a
  folder it shows (`Refused::Raced`).
  - It is done only where the program certainly never began. The last thing the
    holder lays is a mark, a folder in the daemon's `run/walls`
    (`Shown::marks`), so no mark means nothing was run.
  - What went is what this plan showed and is not there now (`Marked::refused`).
    The holder's words are not gone by: another version may say it otherwise.
  - An agent's turn says so as `agent.turn.again` with `gone` true, and `file`
    names what went; or with `raced` true. A command of a blueprint says it in
    its step's log.
  - A service is planned anew at each start, so its own `restart` serves it. A
    service told `never`, a health check, a terminal and `mw agent try` still
    fail with what was said, by this program (`wall: `) or by the holder.
  - The names of the holders' private places are of one start and are said
    nowhere: what reads what a program printed takes them out
    (`wall::apart::plain`).
- Never pass over a missing path instead (`--ro-bind-try`). What was to be held
  would then not be, and the program would start all the same. Shutting
  `config.worktree` has the holder make the folder it is in, which it can no
  longer do in `.git/worktrees`, and it starts nothing. Of another worktree half
  taken away as the wall is planned nothing is laid, and it is there to read.
- An agent gets another service's key by being handed a secret the factory
  keeps (`agents::keys`, the slot's `secrets`), read at turn start and
  scrubbed from output (`Keys::unsaid`). The application never says what such
  a key allows, and nothing shows an agent the keys of whoever runs the
  daemon. Environment values marked for agents are handed the same way
  (`Agents::keys_for`; `docs/working/projects.md`).

## The wrapper, and programs that outlive the daemon

- Every agent's program is started by its wrapper on every system
  (`agents::running` over `hosting::kept`), and its answer is read from the
  wrapper's files. The wrapper is outside the wall.
- `outlives` of a slot decides only what a daemon stop does, read when the
  daemon stops (from `running::Outliving`, kept in memory, updated in
  `write_slot` and `remove`). As the daemon halts, a program whose slot does
  not outlive it is ended with its group and marked beside its files
  (`Process::cut`, `.cut`), so the next daemon does not take its leftovers for
  an answer (`running::there_to_take_up`); one that outlives it is taken up.
  After a kill, the next daemon ends a still-running program whose slot does
  not outlive the daemon and restarts (or leaves) the turn; a program that
  finished by itself is taken up with its answer.
- Two cases still use pipes and end with the daemon: a turn handed something
  in no variable, and a program started with no daemon (`Turn::hosting`). New
  code that lets go of a turn's program unstopped goes through `Running`'s
  `drop`; new code writing `outlives` updates `Outliving`.
- A program that outlives the daemon is found again by its wrapper's files
  under the turn id, and by process id only together with start time. The
  files are in the daemon's `run` folder (not copied, readable only by whoever
  runs the daemon), written already scrubbed by the wrapper
  (`hosting::wrapped`, told by `Kept::unsay`). A value that cannot be scrubbed
  means the turn is not kept.
- Files are removed only after the turn's end is stored
  (`hosting::kept::clean`, in `Agents::conclude` after `end`); everything
  before that forgets the group but leaves the files (`Process::forget`).
  Checked by `restarted.rs`.
- The wrapper waits to be told to start: the daemon records the wrapper's start
  time and only then signals it down a private pipe (`kept::KeptProgram::started`,
  `wraps`); a daemon killed between leaves a wrapper that starts nothing. New
  wrapper work goes before that wait.
- Whether such a program can be taken up is decided in one place
  (`kept::KeptProgram::is_there`): alive first, then how it ended.

**What a program may use of memory** (`hosting::memory`, card 1519). Every
program started is placed in a group of its own before it starts anything:
a kept one by its wrapper before it is told to go (`KeptProgram::started`),
any other as it is started, with what it started in that moment. New code
that starts a program calls `Memory::prepare` before launch, then
`Prepared::place` with its number and says whose it is (`Hosting::owns`). `Memory::ended` says why one was ended, for whoever says
how it ended. A service's health check and the factory's own git are not
placed. A turn's brief says its limit (`brief/memory.md`).

## Git

- Git is called in one place, `kernel::git::git`: no hook runs, no program of
  the repository is asked what changed, nobody is prompted. No shipped
  blueprint calls git; lanes use `places` actions (`place.make`,
  `place.keep`, `place.send`, `place.merge`, `place.clear`, `place.changed`,
  `place.take`, `place.follows`). A test fails on a shipped blueprint, or Rust
  outside `kernel::git`, that calls git another way. New git needs are an
  action over `kernel::git`.
- **A git that may write is started through `hosting::written::ready`** (card
  1894), as `Place::run_with` and `shaped::committed` do. It looks for links
  where git keeps its files, and starts git behind a wall that lets it write only
  in the repository and the folder it works in (`security.md`, *Behind its wall
  the daemon's git writes in no file outside the repository*).
  - It is told the project, and goes by the names of the worktree, its part and
    the repository, never by where a link in the place of one leads. Whether
    there is a wall for it at all is `written::can`.
  - It looks at the project's `.git` wherever git is asked, before a wall is
    planned: a link there is seen in no worktree's own file. What only reads is not
    refused for it (`written::has_its_index`).
  - What only reads is listed in `kernel::git` (`READS`). A new word that is not
    there is taken to write.
  - Behind that wall `.git/worktrees`, `.lanes` and `.builds` are only there to
    read, but for a `worktree` or a `maintenance` (`git::lists`). `TMPDIR` is a
    place that goes with it.
  - Git behind the wall is started by its holder, so ending the holder is not
    enough: the group is ended where nobody waits any more (`written::Ends`).
  - The agents suite's `through.rs` leaves a link at each name git writes, and
    plays each action of `places` over it.
- What a blueprint does step by step is a Rust action; steps that only branch
  on a command's answer, or an expression that builds a command line, are a
  missing action.
- Who commits is the repository's setting, then whoever runs the daemon,
  never the daemon's environment: the four author and committer variables
  (`kernel::git::WHO`) are removed where git is called. Whose work it is goes
  in `--author`. An agent with no wall sees the daemon's environment as is;
  behind a wall that lets it commit it is named itself. Each test suite starts
  its own git in one place (`lanes::asking`, `asking` in `keyed.rs`, `git` in
  `repositories.rs`), which removes the same four (checked by `walled.rs`).
- Two gits in one repository do not wait for each other. So: the daemon takes
  no optional locks (`GIT_OPTIONAL_LOCKS=0`, set in `kernel::git::git`), and
  its own gits take turns as narrowly as git allows (card 508; the trials
  and what they found are in `places::asking`):
  - an action on an item's place (making, keeping, clearing, gathering,
    taking one over) takes only that item's turn (`Place::own_turn`), so
    places of different items are made, kept and cleared side by side;
  - what writes in the project's own folder takes the repository's turn
    (`Place::turn`) for only that: a merge into the project's branch (let go
    of while the project's branch is brought into the item's place, and what
    is in the way looked at again when it is taken back), a revert, a branch
    brought forward;
  - a git that writes the repository's list of worktrees, or looks there for
    where a branch is checked out (`worktree add`/`remove`/`move`/`unlock`,
    `branch -f`), is asked through `Place::listed`, one at a time: two such
    gits at once stop reading a worktree the other is half way through adding
    or removing (`failed to read .git/worktrees/<id>/commondir`). None writes
    the settings (*Repositories and keys*). A worktree is added with nothing
    checked out and locked `initializing` in the list, checked out outside
    it, then unlocked (`Place::add_worktree`); a branch made for it is made
    first, apart, and taken away again where the worktree could not be;
  - the list read whole (`worktree list`, before a place is taken away and
    where a branch is brought forward) is asked through `Place::worktrees`,
    with the list held: it writes nothing, but stops the same way at a
    worktree half added or removed, and a place cleared beside one would
    be kept for a person as one whose worktrees could not be listed;
  - git's own upkeep (`git maintenance run --auto`) writes the list too: it
    takes away worktrees it finds unfinished, which one being added is for
    a moment. Git starts it detached after a commit, a merge or a fetch,
    and since git's geometric upkeep became the default (2.56 on the hosted
    machines) it looks for such worktrees each time (card 908). So the
    daemon's gits start none (`maintenance.auto=false` in
    `kernel::git::git`); whatever asked for one of those asks for the
    upkeep after it, with the list held (`Place::upkeep`). Somebody else's
    upkeep (an agent's commit, a person's git) is in no turn of ours: a
    worktree whose part of the list was taken away as it was added
    (`kernel::git::unmade_under`) is added again (`Place::added`);
  - turns are taken item, repository, list, never the other way; no remote
    call is made in any of them;
  - a refused lock is retried for a while (`kernel::git::LOCK_PATIENCE`,
    `Place::ask`) then fails naming whose lock it may be, but a git that
    succeeded is never asked again for what it said of a lock on the side
    (a commit that could not take `packed-refs` to clear `MERGE_HEAD`); a
    failed merge is aborted.
  New git writes take the narrowest of these that holds, and call through
  `ask` or `listed`. Played many cards at once by the API suite's
  `atonce.rs`.
- A stopping daemon asks git nothing more and waits up to ten seconds for
  what is running (`Agents::settle`, from `Node::stop`). What git left half
  done is repaired by the next action, only where it is the factory's own:
  `place.make` removes the item's worktree left locked `initializing` (by
  git, or by `add_worktree` stopped before its files were checked out),
  `place.keep` clears an index lock in the item's own place, `place.merge`
  aborts and redoes a merge of the item's branch. A lock in the project's own
  folder is never cleared. New repository changes say what they leave when cut
  off, and whose it is.
- A place is taken away (`place.clear`, and `place.take` for the item's own)
  only where it is listed among the repository's worktrees with the item's
  own branch checked out at that branch's tip (`places::unbranched`). Git
  removes a clean worktree on no branch without a word, and a commit made
  there (a rebase an agent stopped part way) would be named by nothing. Any
  other place is kept for a person (`place_kept`, with why); `discard` alone
  passes it. Checked by the API suite's `unbranched.rs`.
- `place.gather` merges in a place detached from its branch and moves the
  branch once, at the end, so a failed merge or a stop leaves the branch
  where it was; called again it first restores what a stop left.
  `place.forward` moves only by fast-forward. Checked by `gathered.rs` and
  `landing.rs` (API suite).

## Packages installed as copies

- A package is installed as a copy, and an upgraded installation keeps using
  the copy, so new things a package declares are not seen until its owner
  takes the one that came with the program. Never replace an installed package
  unasked (`came.rs`, `updated.rs` check a start leaves it byte for byte).
- What is reported is that the two differ and where (`Agents::behind_by`, over
  `agents::came::differs`): `mw package list`, `mw status`, the package's
  line and page in the client (the classic client's `src/came.ts`, `views/came.tsx`), and refusal
  messages (`package_note`, `unparted`). Without an `origin.json` (installed
  before card 298) nothing tells a changed copy from an older shipped one, so
  nothing says newer or older.
- Each install keeps where it came from beside the copy (`origin.json`,
  `extensions::origin::Origin`, written by `Agents::add_package_from`): the
  program, a folder, a file, an archive or text, its path, version, SHA-256
  and the manifest as it came. `changed` (the copy differs from that manifest)
  tells an edited copy from an earlier program's; `mw package list` and the
  client say which (`copy_words`, the classic client's `src/came.ts`).
- An archive (`extensions::archived`: tar, gzipped tar, zip, read by hand with
  `flate2`) is sent by `mw` in base64 and installed only with its SHA-256
  (`api` `routes/packaged.rs`); a folder's hash is `origin::files`. Checked by
  the API suite's `provenance.rs`, the CLI suite's `provenance.rs` and the
  extensions suite's `archived.rs`.
- `version` and `requires` (`extensions::versioned`, `kernel::versions`) are
  checked in `add_package_from`, which refuses unmet needs with a conflict,
  and one (new or in place of its name, `take_what_came` included) at a
  version another installed package's `requires` does not take
  (`Versioned::broken_by`); `remove_extension` refuses a package another
  installed one needs.
- Taking the one that came is explicit (`Agents::take_what_came`,
  `POST /api/extensions/<name>/update`, `mw package update <name>|--all`,
  Update in the client): installed through `add_extension` (`admin`, the old
  copy kept once as `extension.was.yaml`, `package.added`, `settle_kept`);
  an identical one writes nothing; one not installed is refused.
- Every install is a step of one or more (`Agents::add_packages_from`;
  `add_package_from` is a step of one). The set is checked by
  `versioned::unmet_together`: each member against the others as if in place,
  and each package left as it is by `broken_by`. All or none.
- On disk a step is `extensions::staged`: new copies written whole under
  `extensions/.staged/new`, decided by `decided.json` renamed into place, then
  each old folder renamed aside and the new one in. `staged::finish` at the
  daemon's start rolls a decided step forward and an undecided one back.
- A step finished at a start says `package.added` with `finished`. The doors
  are `POST /api/packages` with `packages`, `POST /api/packages/update`
  (`take_all_that_came`), `mw package add <a> <b>` and `update --all`.
- `installing`, a lock of `Agents`, holds a step from its check to its last
  rename. The cut part-way is played by the API suite's `onestep.rs`
  (`staged::Stop`), restarting the daemon at each place.

## Making a package: Create extension (card 1123)

- Create extension (the Extensions panel's +, the menu of Factory › Extensions;
  the classic client's `src/views/extensionmade.tsx`) is From a file (`POST /api/packages`, as
  the + always was; `admin`) or With an agent: `POST /api/packages/create`
  (`channelled/src/extending.rs`), which takes `channels:write` and
  `agents:write`, refuses an agent that is not active, is stopping or runs
  elsewhere, and makes `extension-<name>` with the person, brings the agent
  in, and has the factory's conductor (`post_speaker`, the channel being of
  no project) say two messages: `prompts/conductor/extension.md` for the
  person, which names the agent without `@` so that it starts no turn, and
  `prompts/conductor/extension-asked.md`, which names it with `@` and so is
  its first turn. Both are `Prompt`s of `extensions::prompts`
  (`EXTENSION_EXPLAINED`, `EXTENSION_ASKED`), told through
  `Prompt::told`, so the factory's own words are read first.
- The guide it links to is `docs/extensions.md` (`/about#docs/extensions`,
  `mw help extension`), whose *Making one, step by step* ends in a worked
  example that the extensions suite reads as a package
  (`the_guides_worked_example_…`). `mw package check <folder>`
  (`extensions::brought::checked`) reads a folder as installing would, with
  no daemon asked: what an agent without `admin` checks its work with.

## Agents in kept (private) channels

Five rules keep an agent from being a way out of a kept channel
(`crates/agents/src/kept.rs`). They apply to agents the factory starts; an
external agent is in a kept channel as a person is.

- **Its key opens the channel only while a turn asked there is in hand.** A
  turn belongs to a kept channel where its conversation does
  (`Agents::kept_of`), recorded at queue time and never changed
  (`turns.kept`). In-hand turns are remembered (`kept::Hand`), which is the
  agent's half of the read rule, installed into `talk`
  (`Channels::asked_with`). The memory is taken just before the write that
  begins a turn (`Hand::taking`, in `together::begin`) and released before the
  write that ends it, so it may briefly say less than the rows, never more.
  What the factory's owner holds reads nothing for an agent. A turn is
  `answered` while its answer is posted, which counts as in hand.
- **What is emitted of such a turn goes to members only.** `agent.turn.*`
  and `agent.output` take membership (`TurnInfo::takes`). A step continues a
  channel's conversation only as somebody who reads it (`Agents::may_go_on`,
  in `agent.task` and `agent.consult`). Turns leave the daemon through
  `Agents::turns_for`, which drops the words of a turn whose kept channel the
  reader cannot read (`kept_from`); a message's words are handed separately
  (`asked`), read with the reader's own leave (`Channels::said_in`).
- **An agent with no wall is in no kept channel.** `Agents::brought` calls
  `may_be_in` first; agents enter only through `Channels::bring`; one told to
  work with no wall leaves each kept channel, announced by the bot
  (`out_of_kept`); a factory started with no walls gives no turn of one
  (`may_ask`). Tests of agents in kept channels hold a wall (`kept.rs`,
  `kept_agents.rs`).
- **Its program has a home for each kept channel** (`Agents::home_for`,
  `place_for`: `<data>/slots/<name>/kept/<channel>/home`); other turns have
  `kept/` hidden.
- **An agent whose sign-in cannot be told apart is in no kept channel**
  (`Agents::unparted`, evaluated each time with reason and way out: it signs in
  as whoever runs the daemon with no declared `signin`, the daemon's
  environment names a folder for it, or it may be handed a factory folder). It
  is refused at `may_be_in`, gets no kept turn (`may_ask`), and leaves kept
  channels when it becomes so (`out_of_kept`), re-evaluated by
  `Agents::brought` and by `settle_kept` (package taken, sign-in added, agents
  started). New things an agent's standing depends on call `settle_kept`.
- A channel may say its agents are asked nowhere else (`channels.alone`,
  `Channels::create_kept_alone`, `alone_in`): checked where turns are queued
  (`may_ask`) and candidates listed (`could_take`), and such an agent joins no
  second kept channel (`Memory::not_brought`). Refusals name no channel.
- What an agent kept of a channel goes when it leaves (`Agents::leave_channel`,
  or the channel is opened again), when the channel is removed (`forget_kept`,
  from `forget_channel`), with the agent, and after an in-hand turn ends
  (`left_behind`). New per-conversation agent state is forgotten in
  `forget_place`.
- **A blueprint brings an agent in with `channel.bring`** (`seating.rs`, card
  1076 P3): to answer there only (`Channels::bring_asked`), through
  `Agents::seat_in`, which takes `agents:write` of whoever applied it as
  `bring_in` does, writing the channel, and `may_be_in`, refusing where the
  agent may not be in a kept channel (where `reports_in`, for a fleet's
  agents, passes over it). The scope is asked in the door, not as the
  action's capability, so a blueprint that may bring one in only some of the
  time (an open council never does) is applied without it. `channel.may_bring`
  says, changing nothing, which of some agents `kept_out` keeps out (`why`,
  `rule`, `way`) and whether the applier holds `agents:write`: what a blind
  council is refused or left open by (`docs/working/channels.md`, *Blind
  seats*).
- The three shipped packages declare `wall.signin` (`docs/extensions.md`
  says what is unverified). An older installed copy declares nothing until
  updated, and its agents are refused kept channels meanwhile. A fleet whose
  worker is in a kept channel keeps working (`kept_agents.rs`); only `alone`
  stops it.

## External agents

- An external agent (`crates/agents/src/external.rs`) is a program somebody
  runs themselves that works through the factory's command under its own
  name: a slot like any (listed, in channels, given cards, `agent:<name>` with
  its slot's scopes), for which nothing is ever started (no program, wall,
  home, token file or turn).
- It is external because its slot's `adapter` is `agents::EXTERNAL` (no column
  or migration). No package or `--command` may use that name, and
  `add_adapter` adds nothing for it. `ensure` refuses converting between
  external and started (`said_of_external`).
- Every place that gives agents work leaves it out or refuses by name
  (`external::not_given`); new ones check `Slot::external`:
  `Agents::could_take`, `pick` in `actions.rs` (with `if_available` it reports
  `external`, so a round leaves the card in hand for it: `external` of
  `work.worked`), `enqueue_chosen`, `dispatch` (a message naming it starts
  nothing and goes to its inbox where it may read the channel),
  `agent.ensure`, `agent.present`, `try_program_in`. A card given to it is
  left in hand for it. The one exception is a seat (below).
- **What a list says it is doing** (`externalDoing` and `inHand` in the classic client's `src/external.ts`, card 1459): the
  cards given to it in Doing, the column a card is worked in, the one changed last named first (`working
  on shop-9 and 2 more`). Review, Staging and every column after wait on somebody else, so an agent with
  cards only there reads as it stands (`joined · connected`), not working. A board with no Doing counts
  what is past its first column and before its last.
- **What names nobody, where it is the one talked to** (`heard.rs`,
  `Agents::tell_heard` in `external.rs`, card 1373): a person's message
  naming nobody goes to its box where a started agent's would be a turn: in
  a thread, where it spoke last (or the root names it, or it answered there;
  `agent_in_thread` counts external members that are up); in the channel,
  where it listens (brought in by a door: `channel add`, `bring_in`) and no
  agent the factory starts listens there, so a fleet's architect is never
  made one of two. Several external listeners are chosen among as started
  ones are (`kernel::shared`). One brought in by being named listens not.
  The line is `Tell::named` with why `heard` (`external::HEARD`), so `hears`
  `named` delivers it, told once, only where it may read the channel and is
  not in the conversation; the away note follows as for a name. Played by
  the API suite's `listened.rs` and the CLI suite's `waited.rs`.
- **A seat of a review or a council may be an external agent's**
  (`crates/agents/src/seated.rs`, card 1336). Whoever asks for a seat says
  so (`external` of `agent.task` and `agent.draw`; `std/review` 14,
  `std/seat` 2 and `std/council-session` 11 do), and then it is chosen as
  any agent is: by role (`Agents::could_sit`, its slot's `role`, given at
  `invite` or by `PATCH /api/agents/<name>` with `role`, `Agents::sits_as`,
  `mw agent role`, by whoever holds `agents:write` and never itself), from
  a list, or by name. Its turn is queued with `Agents::enqueue_seat` and
  has no worker (`wake` hands an external slot to `waits_outside`): it
  stays `queued`, told by a `told` line in its box (`why: seat`, about the
  turn, opening the card or the channel, said once by the turn,
  `tell_seat`). It answers with `POST /api/agent/seats/<turn>` (`words`,
  `choice`; `mw agent answer`), its own credential alone
  (`answer_seat`): the turn is begun where it is still `queued` (one write
  with `agent.turn.started`, `external: true`) and concluded as a
  program's reply is, `DECISION: <choice>` written in and taken out as
  `run` does. `GET /api/agent/seats` (`mw agent seats`) lists its seats
  waiting. **Its time**: `until` is set for it whatever the step says,
  the least of the step's limit, `within`, and `waits` (`seated::WAITS`, a
  day, where unsaid; a review row's `seat_waits`, a council's `waits`). A
  task on the journal's clock (`timed`, once per turn, in `Inner::timed`)
  calls a seat still waiting off at its end (`call_off_unbegun`, "walls
  did not answer within 2h, ..."), which a council counts as neither.
  Started again, the daemon wakes each slot with turns waiting, an
  external one re-arming its seats' times (a time that passed meanwhile
  ends the seat at once), ending one found `answered` and putting one
  found `running` (stopped as its answer was written) back to `queued`.
  Everything else that ends a seat ends this one: the step let go of
  (`StopOnDrop`), a card moved away, a council decided, the agent stopped
  (`on_stop: fail`). Tests: the agents suite's `seats.rs`, the API suite's
  `seatedout.rs`.
- **Any step's work may be an external agent's, and it is reminded once**
  (card 1421). `agent.task` with `external` and `work` says what the line
  asks in place of a seat (`work step 1 of 3 of Brief, Spec`), as
  `std/guided-step` does. Once three quarters of a seat's time have gone by
  with it still waiting, its agent is reminded in its box
  (`seated::NUDGED_AT`): a line of its own, `why: nudged`, said by the turn
  as `<turn>:nudged`, so a daemon started again past that point says it once.
  A step that ends on a page or a file (`ends` of its row) tells its agent
  with `inbox.tell` and waits for the change, asking no answer. Tests: the
  API suite's `guidedout.rs`.
- **A seat may be kept off the program that did the work**
  (`program_apart` of `agent.task`, `chosen::Apart`, card 1337): the
  worker by name (or `agent:<name>`, as a card's assignee says it), its
  program its slot's `adapter`. Kept out: the worker, and any agent the
  factory starts on that adapter, by role, by name, or as a conversation's
  holder. An external agent's program is its slot's `program` (card
  1346, a column of `slots`): a word given on the invitation (`Invite`'s
  `program`, `invite --program`), or by `PATCH /api/agents/<name>` with
  `program` (`Agents::works_with`, `mw agent program`, whoever holds
  `agents:write`, never itself), or said by the agent as it joins where
  neither did (`join_saying`, `POST /api/agent/join` `program`, `agent join
  --program`; the person's word stands over it, and `Joined` answers what
  is kept). The row and `agent.slot.updated` (`program`) are one write.
  `Slot::program_of` is what `Apart` matches: an external agent's word or
  a started agent's `adapter`, each as a name is written (`slug`), so
  `Pen And Ink` meets `pen-and-ink`. Unsaid, it is on no program: as a
  seat it is on none kept out; as the worker only it is kept out. Shown in
  `agent list` (`works with …`) and the client's agent details (*Works
  with*). Nobody left fails the seat with a sentence naming those kept out.
  `std/review` and `std/seat` pass the card's assignee where the row says
  `another_program` (handed down by `segments::SEATED`).
- **Counted among who reviews** (card 1345): `agent.outside`
  (`crates/agents/src/present.rs`) lists the external agents listed with a
  project that sit in a role, as `could_sit` would offer them (active, not
  leaving, not a kept channel's alone); `std/arrangement` counts each as
  one of its role for a stage that reviews (`docs/working/fleet.md`).
  `agent.slot.stopped` and `agent.slot.removed` say `adapter`, so that the
  project's fleet hears an external agent's going by it.
- Its credential is stored only as a hash. It joins with an invitation
  (`crates/people/src/enrolled.rs`, in `kv` by the secret's hash, not copied):
  `Agents::invite` by whoever may add agents and holds its scopes
  (`external::may_give`), single use, one day by default, fourteen at most;
  `Agents::join` at `POST /api/agent/join` (no session) gives one answer for
  every kind of invalid invitation. The credential is made before the
  invitation is consumed.
- Its scopes are changed on the credential (`Identity::rescope`, wherever an
  external slot's scopes are written), never by replacing it. Stopping
  (`put_out`) and removing withdraw credential and invitation; a new
  invitation re-admits it and replaces a lost token. It gives its own up with
  `Agents::unjoin` (`POST /api/agent/leave`). A copy keeps the slot only.
  Events (`agent.slot.invited`, `.joined`, `.unjoined`) carry no secrets.
- The command line keeps its token in the user's settings, one file per agent
  name and factory address (`crates/commanded/src/joined.rs`); commands run as it by
  `--as` or `AGENT`; a credential flag, `TOKEN_FILE` and `TOKEN` take
  precedence. `agent join` also prints the lines a coding agent's instructions
  file needs (`external::instructions`), which steer it to `mw --as` and
  to waiting with `agent connect --wait 110`, bounded so that a program that
  asks and ends can wait (card 1374).
- The MCP door (`crates/mcp/src/lib.rs`, `mw mcp --as <name>`) is only for an
  app that cannot run commands. Over stdio, no listener; JSON-RPC by hand on
  `serde_json`; both eras (per-request `_meta` version 2026-07-28, and
  `initialize` for 2025-11-25 and before). One tool, `mw`: it starts this same
  program again (`current_exe`, never a shell) with `--as <name> --url <url>`
  and the words, held to two minutes and 60,000 bytes of output, each cut
  said. What it runs is an allow-list (`crates/manual/src/offered.rs`): commands
  that act on the factory; refused with a sentence are the machine's own
  (up, down, open, profiles, docs, ...), credentials (key, invite, secret,
  signin, caller, device, `agent invite|join|leave`), flags that name a local
  file (`--from`, `--out`, `--attach`, `--file`, `--view`, `record attach`,
  `blueprint load`, `design publish --to`) or say who and where (`--as`,
  `--url`, `--token`, `--profile`). A new command is not offered until it is
  listed there. What stays and prints as things happen, which the two minutes
  would cut off unanswered, is refused with what to ask instead (`stays`, card
  1157, E5 of `docs/design/external-agents.md`): any `--follow` (`events`
  names `events --limit 20`, `inbox` names `agent connect --waiting`, the rest
  "ask it without `--follow`"), and `agent connect` without `--waiting` or a
  `--wait` of 110 seconds at most. So an
  agent reached only through the door is connected only while it so waits.
  Played by the CLI suite's `mcp.rs`.
- **Connected or away** (`crates/agents/src/connected.rs`, card 1153, E1 of
  `docs/design/external-agents.md`): connected while at least one
  `/api/events` stream is open under its own credential (its slot external and
  in; a person, a key, the bot and a started agent never are). The events route
  holds what `Agents::connected` answers for as long as the stream lives, so
  it goes however the stream ends: the agent's program closing or killed (found
  at once, by hyper reading the connection), its credential withdrawn (the
  stream ends itself), the daemon stopping. **Its grace** (card 1373): the
  last closing is said away only once the slot's `grace` (`slots.grace`, ms,
  agents step 31; null is `slotted::external::GRACE`, 10 s; at most an hour)
  runs out with none opened again, waited on the journal's clock by a task
  holding `Presence` weakly; `left` is when it closed. Meanwhile it reads
  connected, and `agent.slot.closed` (ephemeral: `since`, `closed`, `until`)
  says so. A stream opened within it says nothing. `0s` is away at once; a
  stopped agent (`put_out`, `Presence::ends_grace`) has none. Set by `PATCH
  /api/agents/<name>` `grace` (`Agents::grace`, `mw agent grace`), whoever
  holds `agents:write`, never itself; row and `agent.slot.updated` one write.
  A machine that goes silent without
  closing reads connected until its system gives the connection up; nothing
  is delivered by presence. The first stream opening and the last closing are
  each one write of the factory's journal through one ordered queue (a guard
  drops where nothing may wait): `kv` `agent.connected`/`<name>` and
  `agent.slot.connected` or `agent.slot.away` (both in `journal::HERE`); the
  away write writes nothing where the slot is gone or not external. A stop in
  order, or a start that fails (`Agents::away_as_it_stops`, right after
  serving stops in `Begun::put_away`), sends one write of every agent still counted through
  the same queue, after what was queued, with `stopping: true`, before
  `system.stopped`, one within its grace as having left when it closed; from
  then on nothing opens or closes. A crash leaves
  `{ since }` with no `left`: read as away, connected until the factory
  stopped (`until_stopped`). `Standing` says `connected`, `last_connected`,
  `until_stopped`; `mw agent list` and the client's line say `joined,
  connected` or `away, last connected …`. Removing forgets the in-memory count
  before the credential goes (so its stream closing writes nothing) and the
  `kv` row in its write; a copy forgets the namespace.
- **Working** (`crates/agents/src/connected.rs`, card 1490, decision 0045): an
  external agent with no stream open is working where it asked anything under
  its own credential within the factory's `agent.active_for` (15 min unless
  said, `0s` for never, a day at most; `kv` `agent.settings`/`active_for`,
  `crates/agents/src/activefor.rs`, `GET`/`PUT
  /api/agents/presence/active-for`, `mw agent active-for`, by whoever holds
  `agents:write` and never an external agent; the row and
  `agent.active_for.set` one write, holding at once). Every request the API
  lets in is counted (`api::state::who` calls `Agents::worked`, memory only);
  the event stream is not (`who_as_is`), opening it being connected. The
  first request of an agent neither connected nor working is one write
  through the same queue: `kv` `agent.worked`/`<name>` `{ since }` and
  `agent.slot.working`. One task per working agent (`Presence::watch`) waits
  on the journal's clock for `agent.active_for` past its last request, again
  from a later one, then writes `{ since, left }` and `agent.slot.away` with
  `worked: true`. A stream opened while it works is connected, the work row
  closed in that write; a last stream whose grace runs out leaves it working
  (`agent.slot.working` with `left`) only where it asked after that stream
  closed (`closed` forgets what it asked while connected). A stop
  in order says it away with the connected; stopping the agent ends it at
  once. `Standing` says `working` (its last request) and `last_worked`; the
  client's `presenceOf`, `isAway`, `markOf` and `agentSaid` and `agent list`
  say `working`. A copy and removing forget `agent.worked`.
- **Said to whoever names it while it is away** (`crates/agents/src/away.rs`,
  card 1156, E4 of `docs/design/external-agents.md`): where `tell_named` has
  just told it a message names it and nothing is connected under its
  credential (`Agents::is_connected`), the channel's speaker (its project's
  conductor, or the factory's bot in a channel of no project) says in the
  message's thread, starting one under a message that has none: `walls is an
  external agent and is away (last connected 3 hours ago): nothing answers for
  it until it connects again, and it sees this then` (`has not connected yet`
  where it never has, `last connected …, until the factory stopped` after a
  stop with no word, `is stopped` where its slot is; the words are
  `slotted::external::away_note`). Once a thread for each time it is away: the
  note's `said_by` is `{ blueprint: away, instance: <agent>, run:
  away:<agent>:<when>, step: <thread> }`, `<when>` being when it last left,
  when it connected where a stop said nothing, or `never`, and
  `said_already` is asked first, as an ask's answer is. So it is only where it
  was told (it may read the channel, not a conversation it is in); only for a
  person's or another agent's message (`user:` or `agent:`), never the
  speaker's, the factory's bot's or a blueprint step's, so an ask decided
  while it is away is said in its thread with no note after it; and only for
  a message said while this daemon has been counting who is connected (its
  `ts` not before `Presence::began`): a message heard again after a stop gets
  none. Nor where it is connected or working, or left (or last worked) after the message was said, or
  was within its grace then (`Presence::there_at`; the listener may come to
  a message a moment after it was said): it was there to be told. The note names it without `@`, so it tells nobody and asks nobody.
  The client says `away` under it in each `@` list (`under`'s `away`,
  `awayNow` in `views/who.tsx`), as at a conversation's head.
- **A card given to it is told** (`crates/agents/src/given.rs`, card 1152, E0
  of `docs/design/external-agents.md`): a `given` line in its box, one a card
  (about and opening the card, from whoever gave it, said by the event's
  number), by whoever gives it one by any door (`board give`, making it the
  card's worker, a board's rule through `agent.assign`), never itself. Its
  words are `Ada gave you shop-12`, or where a blueprint's step gave it the
  card's history words (`shop-12: assigned it to walls · by the rule for
  Ready`). A follower of its own, started before anything resumes
  (`Agents::follow_given`, from `take_up` in `crates/api/src/takeup.rs`), hears
  `board.item.updated` with `assignee` among what changed in every journal
  and asks whether the assignee is an external agent of the keeper's set in
  memory (`Hand::outside`); only one it names is read, to see that it is in.
  The line, `inbox.told` and where it has heard to (`kv` `agents`/`given`) are
  one write; where nothing was kept, where the journals were is kept before
  anything resumes, so a stop before the telling loses nothing. **An agent
  that may not read the board is shown none of these lines** (they are passed
  over as a line of a record it may not read): one invited with `inbox` alone
  is told a card given, a rule's giving among them, and sees it once it is
  given `board:read`. Gaining the scope says no `inbox.told`, so a watcher
  already following prints it at its next start. Give an external agent that
  is to be given cards `board:read` (the `helper` template has `board`).
- **Which kinds of line it is delivered** (`hears`, card 1155, E3 of
  `docs/design/external-agents.md`): a column of its slot (`slots.hears`, the
  `agents` step 28), a JSON list of the inbox's kinds an agent can be told
  (`slotted::hears::KINDS`: `named`, `message`, `commented`, `told`, `given`, `decided`,
  `followed`, `following`; not `notice`), none being every kind, which is what
  a slot from before reads. It is the row's alone: set by `PATCH
  /api/agents/<name>` with `hears` (`Agents::hear`, `mw agent hears <name>
  named,given|every`) by whoever holds `agents:write`, never the agent itself
  (`not_its_own`), of an external agent alone (409 for one the factory
  starts), a kind that is none refused with the kinds there are; the row and
  `agent.slot.updated` (with `hears`) are one `Journal::write`. No text and
  no invitation says it: `SlotSpec` has no `hears`, every write of a slot
  carries the row's (`ensure`, `invite`, `said_of_external`, a move), and an
  agent invited again hears what it heard. It changes nothing told and
  nothing kept: the box keeps every line and `GET /api/inbox` lists every
  line. What hands a box on asks it of each line as it does
  (`Slot::delivered`, `slotted::hears::heard`): `GET /api/inbox?heard=true`,
  which `inbox --follow` asks (`channelled::inbox::heard`), and `GET
  /api/agent/waiting`, whole and `?line=`, which `agent connect` asks (below),
  so a change holds from the next line told, and a kind newly heard is
  printed with the next line told. `agent list` says `delivered only …
  lines` where it is not every kind.
- **Connected, it is first given what waited** (`mw agent connect`, card 1154,
  E2 of `docs/design/external-agents.md`). `GET /api/agent/waiting`
  (`crates/channelled/src/waiting.rs`, a thin route in `api`'s
  `routes/external.rs`) answers only an external agent asking with its own
  credential (a person, a key, a started agent are refused in a sentence naming
  `inbox --follow`), under `inbox:read`: its box read as it is shown it
  (`Channels::inbox_of`, so whatever is passed over there is here), the lines not
  read, not put away and not of an archived channel (`waits`, the one place what
  waits is chosen, which keeps only the kinds its slot `hears`, `Slot::delivered`,
  as below), grouped by `place` with what each is
  `called` (a card by `shop-12 · title`, its comments naming it and its giving
  one place), groups and lines oldest first by `raised`, `more` where the box's
  unread count is larger than what one reading listed (counted before `hears`). Beside each line, read
  now and never kept: a message line's `since` (how many messages its thread has
  after it, and the last one's author, `Channels::thread`); a `given` line's
  `card` (title, column, still `given` to it) and `settled` (given to another, or
  in its board's last column). `?line=<id>` answers that line alone
  (`Channels::inbox_line`, so passed over the same way) where it waits, and
  `line: null` otherwise. It writes nothing. `agent connect` is a second mode of
  `crates/commanded/src/followed.rs`: the same stream (`inbox.told`), place and
  bookkeeping as `inbox --follow`, reading `waiting` whole, a heading a place,
  at connect, on `behind` and once back, and `?line=` for each line told; it
  follows no `agent.*` event, so an agent with `inbox` alone needs nothing more.
  It marks nothing read, so a line printed and not read is printed again at the
  next connect. `agent connect --waiting` (`followed::waiting`, card 1157, E5)
  reads `waiting` whole once, prints it as connecting does, says on its error
  stream how many lines wait (or that nothing does) and ends; it opens no
  stream, so it never makes the agent connected. `--waiting` is read before
  anything is sent (`Heed::check`). It is what the MCP door offers.
  `agent connect --wait <seconds>` (`followed::wait`, card 1373) connects for
  at most that long (1 to 86400): what waited, else the first line told, and
  it ends (`Ended::Came`); nothing told, it says so on its error stream; exit
  0 either way. The door runs it up to `offered::DOOR_WAITS_AT_MOST` (110 s). A mention in a card's comment is printed as any line, live and
  across a restart (`--json` gives a record's line `where` the record, `who`
  and `words` from its history, in `inbox --follow` too). Played by the API
  suite's `waitingfor.rs` and the CLI suite's `agentconnect.rs`.
- Client (the classic client's `src/external.ts`, `views/external.tsx`): invited from the Agents
  tab of Members or a channel's add dialog, invitation shown once; its line says
  `external` and, joined, `connected` or `away, last connected …`
  (`standingOf`, `presenceOf`); its card says what that means
  (`presenceSaid`); a channel's members say `agent (external) · away`
  (`isAway`), and so does each `@` list (`away · external · …`, or
  `agent (external) · away` on a record); what it is doing is the cards given
  to it that are in hand (`inHand`); nothing about a program is shown.
  Checked by the classic client's `scripts/external.mjs`, and the away note and the `@` lists by
  `tagged.mjs` and a conversation's head by `conversed.mjs`.

## Removing an agent

- One place: `Agents::remove` (`crates/agents/src/removed.rs`;
  `POST /api/agents/{name}/remove`, `GET` to preview; `mw agent remove`).
  `DELETE /api/agents/{name}` only stops one.
- Only a person with `agents:write` and `admin`; never an agent, nor the
  daemon, the bot or an action. Blocked, with a sentence saying what to do, by
  something running that holds it (`agent:<name>` in an instance's `holds`,
  which is what marks a fleet's agent) and by work in hand. Removal cancels no
  work.
- What goes: the slot; its credential and token file (withdrawn before the
  write); in one write with `agent.slot.removed` and `channel.left`
  (`Channels::leave_all`), its memberships, inbox (`Inbox::forget_owner`),
  remembered sessions (`agent.session`) and last model; then its folder
  (`slots/<name>`) and in-memory state. What stays names it as text:
  messages, history, turns, measurements, assigned cards.
- A freed name has no heirs: a new slot for a name with turns records the last
  turn before it (`since`), and everything that finds turns by name honours it
  (`holding`, `beside`, `filed::own`, `asked_before`, `turns`). New code
  reading turns by name honours `since`; new per-agent state is removed in
  `remove`. A test that plants an old turn plants its slot too. Not checked:
  what reads a name as "whoever has it now" (assignee, old `actor.holds`,
  measurement labels).
- Client: `Remove…` in the agent's menu (`mayTakeAway`, `views/takenaway.tsx`,
  the daemon asked first); a removed agent is shown as gone (`Who`).

## The Members page's Agents tab

- The second tab of the Members page (the classic client's `src/views/members.tsx`, the tab
  itself `views/agents.tsx`), opened by the Members line's name under Factory
  in the Resources panel; it was a page of its own, and `/agents` and a tab kept
  as `agents` open this tab (`tabAt` in the classic client's `src/tab.ts`, `BECAME` in the classic client's `src/tabskept.ts`). The
  first tab is People (`PeopleTab`): whoever has an account here, each line with
  the Members line's menu (`offeredFor`) and Invite someone as System has it
  (`views/invite.tsx`). Narrowed like Activity and Measurements (`Narrow`, in
  the page's head while the Agents tab shows: the workspace, a project, or All
  workspaces). Bands (`banded` in the classic client's `src/agentbands.ts`):
  projects in panel order, the factory's own last under every narrowing
  (they work for any workspace, card 870), stopped agents last. A check reading every agent picks All
  workspaces (`agentsPage` in the classic client's `scripts/apart.mjs`).
- A project's team is no part of a band (card 1460). A fleet agent's line names the team row it was
  brought up by (`TeamRowLink` in `views/teamrows.tsx`, `teamRowOf` in the classic client's `src/teamcount.ts`), and
  its name opens the row. How many each row asks for is changed in the page's drawer (`views/membersdrawer.tsx`).
- The drawer is opened by the gear at the page's head and by Settings beside Add or invite an agent.
  Its Settings tab has one section, Team: each project's kinds of agent, a line each, with the model,
  how many run of how many are asked, and the count changed in place. A row asking for none is folded.
- What an agent is doing is `doingNow` (the classic client's `src/doing.ts`), from turn events
  read once with `Arriving` and followed after; a kept channel's turn shows
  the agent idle to outsiders.
- Permissions are a summary (`brieflyHeld`) and, pressed, the Tools panel's
  table, read-only.
- Every action is in the menu at the end of the line (`agentActs` in
  `views/agentacts.tsx`, shared with the Members line): Edit… and History
  first, the rest only where allowed. New things shown of an agent fit both
  layouts (`agentlist.css`, by the panel's width).
- **Edit…** opens the whole setup in the drawer (`views/agentedit.tsx` over
  the classic client's `src/agentedit.ts`, chosen by `setupOf`): an agent added by hand gets the
  add dialog's fields (`ProgramFields`, `WhereFields`) plus reach, sign-ins,
  keys, scopes and its fork's extra params, saved as one apply
  (`POST /api/agents` with `params`); a fleet's agent gets its row's form
  (found by `held_by`, never a table name); an external agent its scopes and
  project in one `PATCH`. Closed parts follow what the daemon would refuse
  (`closedOf`). Checked by the classic client's `scripts/agentedit.mjs`.
- **The model picker** (`ModelPicker` in `views/addagent.tsx`, over
  `choices` in the classic client's `src/models.ts`), in the add dialog and an agent's setup:
  saves the program's model id. A default must name a model to be
  saved. Where nothing is chosen
  yet (`fresh`: adding, or another program), the first line is chosen as the
  list is read. A list of more than five shows the first five as the program
  lists them (`shortened`), the one chosen kept in sight beside them where it
  is further down, then See more, which shows the rest in place and opens the
  list again, then Another model; no family or version is guessed. A card's
  Members' model for the card is shortened the same way. Checked by
  the classic client's `scripts/modelpick.mjs`.
- **An agent's details where it is read about** (the Tools panel beside a
  channel, or the drawer: `AgentFacts` in `views/agentfacts.tsx`, its words
  in the classic client's `src/agentchanged.ts`): Runs on (program and model), May do, Sees,
  Works on and The web are each pressed to change them in place by whoever
  may change the agent (`changeable`: one added by hand, as `closedOf` lets
  them; what shows it more of the device only with `shell`; Works on as
  `mayMove`), and are words to anyone else. A change asks once, in a dialog
  that says what it does as the daemon does it: a turn reads its slot as it
  begins, so a change is the next turn's and one in hand goes on as it
  began; another model carries its conversations on (handed again by their
  handle), but on a card whose Members name one; another program begins them
  afresh (what is kept of a conversation names the program that held it, and
  a slot put on another program forgets its handles in the write that puts
  it there: `write_slot`, `agents::remembered`); another project begins those
  held in the old folder afresh; full leave and no wall say what they let it
  do, in `mw help wall`'s words. It sends what the drawer's setup sends (the
  whole setup with the one change, `POST /api/agents`; a move alone,
  `PATCH`). A fleet's agent says its row is its settings, with its setup a
  press away. Checked by the classic client's `scripts/agentfacts.mjs`.
- **Add or invite an agent** is one dialog (`AddOrInviteAgent`), picked then
  filled as the channel's is (card 829): run here or from outside, a line each
  where both are offered, else the one form at once (`waysOffered` in the classic client's `src/agentadded.ts`: applying `std/agent`
  takes `agents:write` and `blueprints:run`; inviting `agents:write`). Run here
  uses the channel dialog's `AddAgent`, asks a project of the workspace and an
  environment where needed, and goes to `POST /api/agents` (new agents only).
- **Move to project…** (`mayMove`, `views/agentmoved.tsx`) for an agent
  nothing running holds, by whoever may change agents and holds its scopes:
  `PATCH /api/agents/<name>` with `project` (`Agents::move_to`,
  `mw agent move`). It keeps its state, scopes and credential, then works
  under no environment until one is set. Refused at once with work in hand.
- **History** (`views/agenthistory.tsx`) is the latest turns (`LATEST`,
  fifty), shown via the classic client's `src/agenthistory.ts` (`totals`, `endedAs` where a
  cancelled turn is no failure, `lengths` relative to the largest, `byDay`),
  in the theme's dimmer text colour. A turn handed without words
  (`kept_from`) opens to nothing. A line opens on the asking words where the
  daemon hands them separately (`asked`), then the answer, the whole prompt
  folded below. The client never extracts words from a prompt: new prompts
  that embed somebody's words hand them separately. Checked by
  the classic client's `scripts/agents.mjs`.

## Agent requests (card 1245)

- **Every ask of an agent is a row** of the factory's own table `@/agent-requests` (`kernel::place::AGENT_REQUESTS`,
  the crate `requested`), declared as every node starts (`Requested::open`, again where an earlier program declared
  it, `DECLARED`), so a new factory has it and one from before is given it as it starts: a channel's message, a reply
  that named nobody and asked the agent it answers, a card's comment, a page's or a document's reply or comment, a
  comment on words of an article read beside a page (`from: article`, the article's address in `article`, card
  1289), a council's seat and a blueprint's step. Its rows are the factory's (`by_hand: false`, written as the system), read
  by whoever holds `agents:read` (`reads`), and each held to whoever opens both where it was asked (its `project` or
  `workspace`) and the agent's own project (`agent_project`; an agent of none is everybody's): `Opens::row_opened`
  and `Collection::placed`, as a page is held to its place (decision 0012, D5).
- **A name said is an event** (`agent.named`, `agents::named`): asked, with its turn, said in the write that queues
  the turn (`Agents::enqueue_named`, `queue`'s `named`), before `agent.turn.queued`; not asked, with why
  (`say_not_asked`): stopped, leaving or from outside (`not_up`), may not read the place (`not_asked_on`, the card's
  `not_asked`), past what a card's Members allow, not in a channel kept to its members, held back as agents that
  answer one another are, refused by the queue, an agent's words on a page, or said on a row of a table that asks
  nobody (`named_on_a_row`). Heard by whoever may read the agents and open both the place and the agent's own project;
  one of a kept channel or a private table takes what hearing it there takes. A name of an agent whoever said it is
  not shown is nobody's: nothing is said of it, and no row is made (*An agent named in words* in `security.md`).
- **Kept from events as they come** (`Requested::follow`, its cursor `agent-requests`/`cursor` in the factory's kv):
  `agent.named`, `agent.turn.queued` (which says its `kind` and `asking` since), `.started`, `.finished`,
  `.called_off`, `.handed` and `.again`. What each comes to is `requested::rows::of`, of the row its key finds (a
  turn's id; `named:<agent>:<where>` for a name that asked nobody), a window read held to the key; its rows are laid
  down with where the following got to in one write (`Records::lay` and its `also`), so a daemon stopped anywhere
  writes each once (the API suite's `agentrequests.rs` stops it anywhere in the asking). Status goes `waiting` →
  `working` → `answered`, `failed` or `called-off`; `not-asked`; `handed` ends a row and begins the next agent's. A
  turn no name asked is from `blueprint`, or `council` where its asking says a seat; where it was is read from its
  conversation (`rows::given_in`). `where` and `answer` are the client's `/resource/<address>`.
- **Words are read, not carried**: `agent.named` says what said the name (`said`, the event's number, and `said_in`,
  the project whose journal keeps it), and the keeper reads the first line from there as it makes the row
  (`Requested::words_of`); so a comment redacted or deleted takes its words out of the rows it made
  (`served::removed` asks `forget_words` by `said_at`, `<record>#<number>`) and a channel taken away out of its rows
  (`Agents::forget_channel`, by `where`), each said as `(removed with what said it)`. The field is `quiet`, so no
  change of it carries what it said, and the rows are not in the search index (`served::indexed`'s `held`): each ask
  is found where it was asked.
- **Left out**: what was said in a channel kept to its members, or on a table kept private (an event with `takes`):
  who may read it is the members or the holders of a scope, which no table's rows are held to.
- **How long rows are kept** is the factory's setting, 90 days unless said (`GET`/`PUT /api/agents/requests/kept`,
  `agents:read` and `agents:write`; 1 to 3,650): as a row is added, at most once an hour, rows last written before
  then go to the Trash a window of a thousand at a time (`Collections::expire`), said `agent.requests.expired`. No
  timer: a factory nobody asks anything keeps its old rows until the next ask.
- **In the client** it is Activity's last tab, Agent requests (`views/agentrequests.tsx`, card 1461), beside Processes,
  Recent runs, Log and History; its address from when it was the Members page's (`/#/members/requests`) opens it there.
  It is the factory's table drawn by `RecordsView` (filter, sort, group, saved views; read only, `byhand.ts`), its views
  All and By agent, each newest first (`sorts` on `asked_at`, down), and how long rows are kept under it, changed in place
  by whoever may change the agents.
- **Asked of it**: each agent's menu (`agentacts.ts`) and where it is read about (`seen.tsx`) open the same table in the
  drawer fixed to that agent (`Fixed` of `RecordsView`): a window and its count are held by the line `agent:"agent:<name>"`
  (`?q=`, which `rows/counted` reads too), and a table read whole is narrowed to the agent's rows in the client.
  `agentrequests.mjs` checks both.

## The built-in assistant

- An agent on the built-in assistant is told the one command that gives it a
  real program (`agents::real`): a fleet's agent by its row
  (`record set shop-agents-2 adapter=<package>`), one added by hand by adding
  it again with `--adapter`. A fleet up before a package was installed keeps
  the assistant until its row says otherwise.
- Whose an agent is comes from what is running (`agent:<name>` in `holds`),
  where the step that asked for work fails (`answered` in `agents::actions`).
  The record is found from the suffixes of the holding instance's key, only if
  it is a record of the agent's project whose table has the cell. New hints
  toward "a real agent" use `real::how`. Checked by `fleets.rs`, `written.rs`.
- Whether it is asked only to choose, and among what, it reads from the
  turn (`kind` and `options` of `extensions::adapter::Turn`), never from the
  words it is asked in, which are the factory's to change
  (`decision/*.md`). Nothing new an adapter does rests on the words of a
  prompt.

## A project's work stopped

Where a project's work is held (decision 0048, `agents::projectheld`; [restarts.md](restarts.md), *One project's work
held*), a turn work asked for is ended and waits, and one queued meanwhile waits too (`turns::next`). A turn that a
person asked for themself goes on: `TurnRequest::person`, said where it is queued from who wrote what it answers
(`heard`, `carded`, `topical`), and never from the words. What an agent wrote for a person under a grant is the agent's.

## Draining the daemon

- `mw down --drain [--within T]` (`/api/system/stop` with `drain`,
  `api::drain`) stops the daemon once work in hand is done. From then nothing
  new begins: `Engine::apply` and `Engine::put_back` refuse; a handler reaching
  an event waits with its place unmoved (`Engine::hold_new_work`, in
  `Handler::start`); a turn no run asked for (`kind` `message`) is not begun
  (`agents::drained`). A turn a running run asks for is begun.
- A handler that goes by the clock waits the same way. A poll asks its source
  nothing, and keeps its last reading. A time of day keeps the time it last
  fired, since that is written only with the run it begins. Each says so once
  (`handler.held`), and the next start comes to what it missed.
- It waits for turns and runs to end, re-checked only on `run.finished` and
  `agent.turn.finished`, under a bound (ten minutes default, a day at most; a
  row of the timers table in `docs/architecture.md`), then stops anyway,
  reporting what was cut (`system.stopping` with `cut`,
  `/api/system/drain?wait=true`). A turn on pipes (`piped`) ends with the
  daemon.
- `mw status` and every client page report it (`draining` of `/api/meta`,
  `system.draining`, `system.stopping`; the classic client's `src/drained.ts`,
  `views/draining.tsx`).
- New code that begins work by itself calls `Engine::holds_new_work` first.
  Tests: `drained.rs` (command line), `signins.rs` (agents),
  the classic client's `scripts/drained.mjs`.
