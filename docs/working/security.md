# Security: scopes, keys, secrets and who may see what

This file covers how the factory decides who may do and see what:
scopes and principals, sessions and sign-in, keys, people and groups,
secrets, private tables and what events tell, acting as a deputy, the
factory's bot, devices and links, what the HTTP layer checks before a
route runs, and what the layers built beside the factory may hold (*Across
the layers*, with the review before each release). Read it before you add a route, an action that writes
records, an event, anything that handles a secret, or anything that runs
with more authority than whoever asked for it.

## Principles

- Nothing leaves the machine unasked: no telemetry, no update checks, no
  addresses of ours in the code. The `offline` gate runs the whole
  product with the network cut off and fails if one packet heads outside.
  What a user points it at (an agent's model, a hub, a command in a
  blueprint) is theirs.
- Nobody gets by a deputy what they do not hold. Wherever an instance
  with authority acts on what somebody else may write, what the writer
  holds is checked:
  - a table a blueprint acts on says `takes` (`studio::declared`, and
    `Collection::may_change` wherever a record is changed);
  - an event is emitted with `emit:<topic>`, from a step as from outside;
    what only the factory knows is said by an action as the factory itself
    (`ActionCx::emit_as_the_factory`: `pipeline.due` by `triggers.due`, card
    1573), of the step's instance, so only its own hear it, and asks nothing;
  - what ships, started by the project's own one of what ships, says the events
    its own code declares, of its own project (`runner::declared`, decision
    0060). So a new line in `says` or `starts` is looked at as a grant is
    (`crates/behaviours/tests/suite/fleeted.rs` holds all there are). A part
    of a second board, one applied by hand, one with a setting changed by
    hand, a text of somebody's own whatever its name, and a package's get
    nothing by it. Each is played in the setup suite's `boardsword.rs` and
    the runner suite's `says.rs`;
  - a handler that counts what its own children emit says `scope: own`;
  - a handler or wait that acts on what another part of its own fleet tells
    it says `scope: tree`, or names the instance it started: the topic alone
    lets anybody who may say it stand in for that part (decision 0052; a key
    holding only `emit:pool.granted` had a stage take a card, card 1645);
  - giving an agent work takes holding what it holds
    (`agents::actions::pick`), naming one on a card among it
    (`agents::carded`, `Agents::not_asked`);
  - a blueprint that acts for whoever did something else calls
    `actor.holds` on the event's `source.actor` (`std/pass-by-hand` before
    it merges for whoever moved a card).
  Something new of this kind is checked the same way and has a test that
  tries it with a key with fewer scopes (`crates/api/tests/suite/held.rs`).
- A change is never refused once it is made. A route that changes
  something and then reads for its answer, or makes a second change,
  under another scope either asks everything that takes before the first
  change (the documents a channel keeps, `channelled/src/channeldocs.rs`; an ask
  decided or taken back, `may_be_shown` in `channelled/src/asked.rs`; a page
  followed, `follows::followed`; a card passed from a told line, which is
  approved in the one write of its move or press, after all either asks,
  `told::press` over `Board::move_approved` and `Board::press`; a card changed and moved at
  once, `item_change` in `routes/collab.rs`; an agent given scopes and
  moved at once, `byhand::may_give_and_move`), or answers with what the
  scope it changed with may know (the inbox's marks, `changed` in
  `channelled/src/inbox.rs`: a key with `inbox:write` alone is told the line's id,
  `read` and `away`, and no count). Each has a test in which the second
  part is refused (a key holding only one of the scopes, a column the
  board has not got, work in hand) and nothing is written or said.
  Something new that does both does one of these.
- A conductor (`std/conductor`, `conducting`) runs as a principal of the
  kind `Bot` (`kernel::Principal::conductor`): `conductor:<project>`, or
  `conductor:@` for the factory's, its actor its id whole. It holds only
  `blueprints:run`, `blueprints:read`, `projects:read` and `channels:read`
  (`kernel::CONDUCTOR_SCOPES`), so what it may begin needs nothing more.
  It reads channels to hear what an agent asks (card 1480), and writes in
  none but through its own action, `conductor.reply`, under an agent's
  message of its place:
  every action's capability is asked of what applies it. Unlike `System`
  it is walled like anybody, finds only its own in the Trash and is never
  what an unreadable principal is read as. What it changes is an action
  that declares no capability and refuses every step but the installed
  conductor's of the step's project, read from the rows (`conducting::
  actions`). Its one exception to applying only as itself is
  `conductor.ensure`, the factory's conductor applying a project's as
  that project's: equal scopes, a fixed blueprint, the factory's alone.
  Nobody else may apply `std/conductor`, or anything at the top under the
  key `conductor` (`conducting::answer`, refused in the runner's apply).
- Every described event says who may hear it, with
  `behaviour::events::heard` at the end of its crate's `events.rs`; one
  left out is heard by `admin` only.

## Sign-in and sessions

- A factory started by `serve` (and so `up` and the desktop window) with
  `Config::makes_owner` makes its owner account on first start, before it
  answers anybody, where there is no account at all, in one statement
  (`Identity::make_owner`, `people::opened`, `api::opened`). It is named
  `Unnamed` (`kernel::UNNAMED`) with no email and no password; its
  workspace is `Unnamed workspace` (`workspaces::called_after`, made by
  `Studio::settle`).
- Nothing of the machine or the user running it is taken for a name:
  nothing reads `USER` or the like for one, and nothing new may.
- When the factory's owner is first named (`PUT /api/me/name`, used by
  `mw register` and the Profile page), their workspace, if still called
  `Unnamed workspace`, is renamed after them (`Workspaces::follow_owner`,
  one write emitting `workspace.renamed`). Its id stays
  `unnamed-workspace`: workspace ids never change, because the client
  keys tabs and choices by them.
- The session the first start makes is handed to the program that started
  the daemon (`Node::made`), which keeps it as the command line's session
  (`client::keep_made`) only where the home has no session for that
  address or has one for that same factory, and before it reports that it
  is running.
- A node not told `makes_owner` registers its first account from this
  machine; that is only a test's node. `Identity::register` takes whether
  the request came from this machine; only the route knows, from the
  connection.
- A link signs somebody in once, within a minute (`LINK_MS`). Its secret
  is kept by hash in process memory only (`opened::Links`, bounded,
  nothing written, nothing emitted). It is made:
  - for whoever asks for themselves with everything they hold
    (`POST /api/auth/once`: a person's session, or a key covering every
    scope its account holds; never an agent or a device, by the one rule
    `Identity::whole`, which setting a password and a name also uses);
  - or for the factory's owner, for whoever proves they can read the data
    folder: `/auth/once/asked` gives a challenge once, `/auth/once/proved`
    takes what the installation's secret derives from it
    (`link::own::Own::proves`). `mw open`, `mw login --here`, and
    `mw register` by the first-start owner do this from a terminal that
    holds no session.
  The link is traded by `POST /api/auth/link`, which takes no session. The
  page reads it from `#once=` in the address and removes it before
  anything else reads it (the classic client's `src/opened.ts`). Something new that signs
  somebody in without a password goes through a link, never through a
  route that makes or names an account by where the request came from.
- A daemon's start prints no link when nobody is at a terminal (a log
  would keep it) and opens a browser only at a terminal (`IsTerminal`) or
  with `--open`, so no test or check opens one. Every daemon a client
  check starts gets settings of its own (the classic client's `scripts/started.ts`), and a
  rig that starts the real program sets `XDG_CONFIG_HOME` as `run_in`
  does. After it prints which program it is, the daemon prints nothing
  until it stops: a rig stops reading there, and writing to a pipe nobody
  reads would end the daemon.
- Somebody a service outside vouches for is signed in to the account of
  that issuer and subject, found by those two and nothing else
  (`Identity::sign_in_external`, `crates/people/src/outside.rs`; stored as
  the pair, `theirs`). An email in the statement finds nobody. An address
  an account has that is not already this issuer's subject refuses the
  sign-in with that account unchanged; two issuers with one subject are
  two accounts. Linking an outside identity to an existing account needs
  that account's own consent and is not built. The one route that reaches
  it is an issuer's statement, below.

## Issuers: signing in from outside

Decision 0038 (card 1362, accepted). An issuer is a service outside that the
factory's owner names, by key, to say who somebody is (`people::issuers`).

- An issuer is a row of `issuers`: a name, one to four Ed25519 public keys
  (two while it changes keys), whom it may vouch for, how long a session it
  opens lasts (a day unless said), and the subjects cut off one by one.
- Naming one, or saying it again, takes `admin` and `elevated:grant`, since
  it lets people in, and a key no other issuer holds. It takes no plan, as
  inviting takes none (decision 0046).
- Removing one and cutting a subject off take `admin` alone, so that access
  is taken back as quickly as it can be. Letting a subject back takes
  `elevated:grant` again.
- A key of small order is nobody's: a signature that checks under one can be
  made up by anybody. `link::signed` takes none as a key (`is_small`), and
  nothing signed under one checks (card 1564). An issuer kept with one
  before that signs nobody in, and its line in `mw issuer list` says why
  (`Issuer::refused`). Named again with its right key, everybody it let in
  has their sessions ended and their keys withdrawn.
- The factory never reaches an issuer. Nothing here names an address of
  ours, and the `offline` gate holds that. The key is checked by aws-lc-rs
  (`link::signed`), and no signature is written here.
- The statement's format is `crates/people/src/stated.rs`, written out for
  whoever writes an issuer in [docs/api.md](../api.md), *Signing in from an
  issuer*, with a statement to check against.
- `POST /api/signin/issued` takes no session. It checks, each refusal one
  sentence: the statement reads as one, a named issuer holds its key, the
  signature is that key's, `aud` is this factory's id, its times hold, the
  issuer may vouch for it, the subject is not cut off, the nonce is unused.
- The factory's id for issuers is the installation's (`Gateway::id`, the
  fingerprint of its link key). A copy makes a secret of its own, so a
  statement for this factory is refused by a copy and by any other.
- A statement lives ten minutes at most (`LIVES_AT_MOST_S`), may say it was
  made a minute ahead of this clock (`AHEAD_S`), and is good once. Its nonce
  is kept in `issued_nonces` until a minute past its expiry.
- The nonce, the account, the session and `identity.issued` are one write.
  A refusal leaves nothing, and an issuer taken away while a statement is
  read is asked again inside that write.
- An account an issuer vouches for is found by issuer and subject alone
  (`outside::theirs_or_made`). One with no address given is written as
  `<digest>@issued.invalid`, an address nobody can be at.
- Such an account is refused a password (`Identity::set_password`), so
  every session it has and every key it made came through its issuer. That
  is what makes taking access back whole.
- Removing an issuer, taking a key from it, narrowing whom it may vouch
  for, or cutting one subject off (`mw issuer cut`) ends every session of
  the accounts it reaches. Their elevations end too.
- In the same act every key those accounts made is withdrawn, with the keys
  made with it, and the route stops what they applied. The accounts stay,
  with what they did.
- A key taken from an issuer reaches all its accounts, since it cannot be
  told which key opened which session, and a key taken away may be stolen.
  So an issuer changes keys by adding the next first.
- What nothing reaches is a statement already made and not yet used, until
  it expires. That is why statements are short-lived: an issuer stops
  vouching for somebody by making them no more statements.
- An issuer's accounts are put `whole` in every workspace, as an invitation
  that names none puts its account (`Membered::made_account`).
- Every event is `identity.issuer.*` or `identity.issued`, heard by `admin`.

## Scopes, people and groups

- A person may be given a scope beyond their role (`people::given`,
  `accounts.given`), one at a time, by whoever holds it and `admin`:
  nobody gives what they do not hold, and the factory's owner, who holds
  every scope, is given nothing. A given scope is one the system checks
  (`kernel::principal::named`: a line of `SCOPES`, an area of them, or
  `private:`, `emit:`, `extensions:` and `run:` with a word), never `*`. It is
  added where a session's scopes are worked out (`Account::principal`),
  so it holds from the next request.
- Taking a given scope away also removes it from the keys that person
  made, in the same write, and whatever was told something because of it
  checks again (`Identity::withdrawn`); what was done with it stays done.
  Each change is one write emitting `identity.given` or `identity.taken`.
  Doors: `PUT`/`DELETE /api/accounts/{id}/given/{scope}`,
  `mw give <email> <scope> [--not]`, and System's People
  (`views/given.tsx`, the classic client's `src/given.ts`), which offers only what the
  daemon would allow (`holds` of `/api/accounts`).
- A group (`people::groups`) is people and agents (`user:<account>`,
  `agent:<name>`, never another group) with scopes its members hold
  beside their own. What a member holds is worked out wherever everything
  somebody holds is, never written into anything else: a session's
  (`Identity::principal_of`, used by `known` and `holder`), an agent
  credential's (`grouped_agent`, so a changed group reaches an agent at
  its next request), and inside a write as that write finds the groups
  (`groups::held_through`, used by `people::held`, `people::named`,
  `given`). `Account::principal` is the role plus given scopes only;
  something new that asks what a person holds now calls `principal_of`.
- A key holds what it was made with and is not widened by a group. Who
  holds less through a group change (taken out, the group narrowed or
  removed) has their keys narrowed in the same write
  (`given::narrow_keys`) and `withdrawn` emitted.
- Groups are changed by `admin`, nobody giving through one what they do
  not hold, and somebody is put in a group only by whoever holds all it
  holds. An agent never changes a group it is in or its own membership
  (`not_its_own`). Groups are held in memory for synchronous checks
  (`Groups`, `Identity::grouped`), changed one at a time and set before
  each write to the union of before and after, and after it to the new
  value (`change_or`), so memory never says more than the rows. Since
  what is said of a change is heard a moment before the memory follows,
  `GET /api/groups` is answered from the rows (`groups_written`), so a page
  that reads on hearing it is never told the group as it was. Events
  are `identity.group.*`; membership is heard as `/people` is read
  (`channels:read`), what a group holds by `admin`. An agent removed
  leaves every group in the same write (`groups::forget_member`, from
  `Agents::remove`).
- Groups are chosen at the door too (card 1065, `people::joined`): an agent
  added (`POST /api/agents`, `/api/channels/{id}/agents`, `/api/agent/invite`,
  `groups` beside what its template names) or a person invited
  (`POST /api/invites`, `groups`). Each group is asked of whoever asks as
  putting somebody in it is (`groups::may_join`: `admin`, elevated,
  holding all it holds, never an agent's own place) and held to the
  board's work (`fleetheld::joining_held`, `invited_held`), every group
  before anything is made (`Identity::may_join_all`), so a refusal makes
  nothing; whoever may add agents but not change groups adds one in none.
  A new agent put in groups and given no scopes holds nothing of its own.
  An invitation keeps each group with what it held when made
  (`invites.groups`); accepted, the person is put in each in the write
  that makes their account, said as done by whoever invited
  (`identity.group.joined`), and one taken away since or holding more
  than it did is passed over (`identity.group.passed`). A template that
  names `groups` is vouched for only by whoever holds what they hold.
  `/api/accounts` says each account's `own` (role and given) beside
  `holds`, so that the client says which group gives each scope
  (the classic client's `src/heldby.ts`).
- Nothing is sent off the factory but by somebody, or something, holding
  `http:send`: a saved request whose path is an address
  (`requests::outside`, which asks it before a byte is sent, by
  `outside::may_send`, whose refusal names the scope and who gives it),
  and a blueprint's `http.request` (its capability). The factory's owner
  holds it without being given it; a member, a key made with no scopes
  said and an agent do not, until given it (`mw give`, an agent's
  `--scope`). Such a request goes straight to its address, with no proxy
  and no redirect followed. Tests send only to a stand-in on loopback
  (the API suite's `checked.rs`). Something new that sends to an address
  outside asks `may_send` first.
- The factory's owner holds `private`; a member does not. A test that
  keeps a table private and reads it as somebody else gives that key the
  scope. What reads a kept channel one is not in is `elevated:read`,
  held only while elevated (*Elevated access*).
- `emoji:read` and `emoji:write` (card 1253, decision 0030): seeing the factory's own emoji and their pictures, and
  adding one and removing one's own; removing another's takes `admin` too. A member holds the area `emoji`; an
  agent, a key made with scopes said and a published site's reader hold neither until given them. Written by name
  (`:shipit:`) an emoji takes nothing, and reacting with one takes what reacting takes. A picture is served inert
  (`nosniff`, a sandbox that loads and runs nothing), since an SVG may hold a script.
- `records:arrange` (card 905, B1b) lets its holder reorder pages and move
  one under another page of its own project or workspace, and nothing
  that changes what a page says: no save, live step, rename, new page,
  `place` to another owner, or move of a library's document (which moves
  its file). `covers` knows no verb that includes another, so
  `records:write` stands in for it at the one check that asks,
  `Collection::may_arrange` (`move_to`'s `arranged_by`), as `board:write`
  does for `records:write` in `may_save`. Standing in gives nobody the
  word: `records:write` alone cannot give `records:arrange`, and giving a
  group the area `records` takes all three of its parts. An arranger also
  needs `records:read`, without which nothing is found. The client offers
  the drag and Move to…'s page lines (`mayArrangeTopic`), never Another
  place. Tests: the API suite's `pageparts.rs`, the people suite's
  `groups.rs`.
- A project's parts have rows of the pages' table (card 905, B3), which
  anyone who reads records may read row by row: so no row and no body
  holds a part's name (a row says its kind alone, `home`, and is called by
  its kind's word; which part it is is kept in `pages.parts`, which no
  route hands out), and a table kept private has no row at all. What a
  reader can still tell is how many parts that are not private a project
  has, and of which kinds, which the side panel lists to them anyway.
  Only the keeper writes or removes one (`Model::holds`), for good and
  never through the Trash, and a number it removes is never given again
  (`records.retired`), so nothing kept under a removed row's id reaches
  another page. Tests: the API suite's `pageparts.rs`.
- Applying one blueprint is `run:<name>` (card 282, decision 0033):
  `kernel::principal::run_scope` names it without its version, and a
  `*` is refused in it (`named`), since it matches one name and no
  pattern. It is a part of another scope beside its area, as
  `files:write` is (below) (`PART_OF`): `covers` holds it for whoever holds `blueprints:run`, so
  that whoever may apply every blueprint gives, and makes keys of, each
  one's, and giving it them is giving what they hold already. `/api/meta`
  says it of the area (`part_of`), so the client's tables of holds offer
  it to whoever holds that and show it held with it (the classic client's `src/holds.ts`).
  It is asked in one place, as every apply is, `Engine::apply_once`
  (`Principal::require_apply`), so the route, `mw apply`, applying a
  process again (`current.rs`, asked by name once the process is read,
  `require_applying` before), a `call` or `start` step
  (`runs::ran::permit_applying`, as whoever applied the step's instance),
  what an agent's slot activates and a fleet's rows start, and what a
  start takes up and applies again are held alike. A refusal names
  `run:<name>`; one who may apply no blueprint is told `blueprints:run`,
  as before. Applying over a running instance as somebody else asks
  `blueprints:run` of its `permissions` by the blueprint's name
  (`may_apply_over`). Applying on somebody's behalf asks each blueprint
  by name too (card 1348, decision 0034): an action that applies for a
  blueprint says so (`ActionSpec::applying`: `project.set_up`,
  `instance.start`, `compare.*`), the runner asking whoever runs it only
  that it may apply some (`runs::ran::permit_action`, `may_use`) and the
  action each it applies, before any; adding a project and setting one up
  ask `std/project` and each row that is on before anything is given
  (`setup::usual::may_set_up`, `given::may_give`), a setup each row it
  names as it is saved or taken away, an agent added by hand `std/agent`
  and what it activates (`byhand::may_apply`), a conductor applied again
  `std/conductor`, an offer what it begins, an environment's Run its
  builder, a comparison (and its shares, rule and end, and a flag's) what
  it is of, each way's blueprint and `also` (a sent text takes
  `blueprints:run`: `comparisons::shaped::may_apply`), a type what keeps
  it. An agent's row's `activates` says `takes: { each: run, ... }`
  (std/fleet 37, `typed::named`): writing `beta` takes `run:beta`, `usual`
  and `none` take `run:std/agent-reactions`, it stands while the row says
  it, and declaring the table again without it takes the whole area
  (`stood::still_named`). Loading, making current, removing one's own,
  stopping (`instance.stop`, the route) and starting a fleet keep
  `blueprints:run`: `run:<name>` applies that one and changes nothing of
  what it is.
  What a blueprint's meta `requires` is asked of whoever applies it after
  its definition is read and before anything is started or changed
  (`runner::asked::required`), the refusal naming each scope lacking and the command that gives it
  (`mw give` to a person, a new key's `--scope`, an agent's `agent set --scope`), and checked as it is loaded and wherever it
  is read (`behaviour::requires_well`: a scope `named`, never one held
  only while elevated). Tests: the API suite's `runnamed.rs` and
  `behalfrun.rs` (with `greeted.rs`, `flags.rs`, `deploys.rs`), the CLI
  suite's `runnamed.rs`, the kernel suite's `scopes.rs`.
- `files:write` (card 1379, decision 0040) writes, makes, moves, brings
  in and removes a project's files and folders, and nothing else of it:
  no settings, no project made, renamed or forgotten. It never writes
  what says how the factory works there: the folder named after the
  product (settings files, the project's own blueprints), however its
  name is cased and through any link, `@blueprints/`, and every file of
  the application project (`shaped` tells `projects` which, `parts_in`).
  Those take `projects:write`, which holds `files:write` (`PART_OF`), so
  every key made before writes files as it did. One check asks it,
  `Projects::may_write_file`, in the file routes and in every `Projects`
  method that writes a file. A library's document written so is changed
  as its file is. Reading stays `projects:read`. Tests: the API suite's
  `fileswrite.rs`, the kernel suite's `scopes.rs`.
- `projects:begin` (card 1422) is a new project's first steps and nothing
  else: a project begun from a brief, its interview started, its team
  proposed and applied, its workspace set up and its first cards made
  ready (`setup::started`). Each step is done as whoever asks, holding for
  that step, in a project they open, what its actions take (`HOLDS`) and
  no more, so the bot's ceiling holds it without `projects:write`.
  Only the shipped `std/guided` and `std/guided-step` pair borrows rights
  for an interview. A project or factory replacement, or another blueprint,
  runs with the caller's rights alone, including `run:<name>` for each
  blueprint started or `blueprints:run` for all.

  The loan covers those two names, declaring the table (`projects:write`),
  reading rows and files, reading and posting to the channel and telling
  an external agent in its inbox. The runner checks each resolved version
  again under the inherited `_shipped_only` label, including after restart.

  Without the caller's own `projects:write`, `steps` must be new or last
  declared by a shipped `std/guided` process of this project. Setup checks
  the recorded process before starting. The declaration checks the exact
  predecessor or the current process again in the database write.

  Naming a `params.table` other than `steps` requires both `records:write`
  and `projects:write` from the caller, since declaring it can change its columns.
  Defaults alone take `records:write`. A channel other than the project's own
  takes `channels:write`. Agent turns still require `agents:write`.

  For `project.brief` and `team.apply`, setup checks `std/project` and
  each selected row before creating anything. A replacement or custom
  blueprint requires the caller's `run:<name>` or `blueprints:run` and
  receives none of the extra scopes. A project the caller does not open
  is not looked into: only the factory's own replacements are asked about,
  so the answer does not tell which blueprints a hidden project has.

  A brief, and `project.begin`, go on only in a project the caller opens.
  A hidden project of the name counts as not found, so making a new one is
  refused as for any taken name, with `anew` or without. What the step
  lends is scopes, never what is opened. The one exception is the project
  this very asking made before it was stopped: its row names this caller
  (a key by its id) and this door, and its maker opens it now. Being a
  member now is not enough alone, since a key held to one project would
  then pass by its person's others.

  A loan carries `_shipped_only` through setup, each row and its children.
  The factory keeps this limit when it refreshes a process as its recorded
  holder, even when it forces the steps to run again at startup or after
  a row changes. Only a person or key with its own `blueprints:run` and
  the required rights can lift the limit by applying the process again
  with `mw apply --process <id> --force` or the equivalent process API.
  The process and the children it reapplies then run with that caller's
  rights. A failed update restores the previous holder and restriction.
  What they do not name keeps the limit: the role of a row taken away, an
  agent no longer counted, and a card's round already under way, until it
  ends. Each is let out when it is named again.

  What an agent's slot activates carries the limit too, both as the agent
  is brought up and as the daemon starts. A blueprint somebody loaded, named
  in `activates` under the limit, is refused before the agent is set up or
  changed, and the refusal says how the limit is lifted. What already runs
  goes on with the version that ships where somebody loads their own of its
  name. Lifting the limit lifts it from what is activated as well.

  A step under the limit begins no project, team or interview. The steps
  `project.begin`, `project.brief`, `interview.start`, `team.propose`,
  `team.apply` and `workspace.set_up` are refused there before anything is
  read or written (`begun::not_lent`), since what they begin would keep the
  lent rights and lose the limit. The refusal says how the limit is lifted.
  `build.start` is let through: it moves cards and begins nothing itself.
  Somebody who asks at a door is under no limit.

  Before resuming work, the factory checks each journal that had live
  processes when it was upgraded. It does this once. Journals created
  after the upgrade skip this check.
  If a live project setup, usual setup row or guided interview recorded
  `blueprints:run` and its current holder lacks that right, the process
  and its live descendants are limited to shipped blueprints. A missing
  key or account holds nothing. When a hub started a process on a linked
  device, the device recorded a person it does not know. That person
  counts as holding nothing, so the same limit applies. The command
  above lifts it there too. The check covers fallback definitions
  and the versions unfinished handlers use. A project blueprint already
  running on the loan stops. The project channel names the blueprint
  and gives the command above for the highest surviving limited process.
  If that process ended, start it anew with the required rights.

  Applying a team requires the caller's own `agents:write` before the
  step borrows anything. The fleet and its arrangement require it too.
  Following settings files and application blueprints never grants it,
  since the writer is unknown. Before resuming, the daemon checks the
  versions made current by the application folder. A version that fails
  the check loses its current selection. An owner can review the file
  and use `mw blueprint load` to select it explicitly.
  For a team row, `written_by` records the authority for its cells, including
  the key or the approver of an ask. A comment changes only the edit stamp.
  Applying an unchanged team row replaces its writer only when missing
  or no longer authorized. Restoring a row checks its cells and records
  the restorer as its writer. The rules of the factory's watcher keep
  their writers the same way (`studio::watcher_rules`, decision 0058). A
  row changed while its table keeps no writer has none.
  On upgrade, the latest creation or update supplies the approver, key
  or actor. Without that history, only an unchanged row can use its creator.
  Some older creates and writes through steps recorded only the key's
  maker. Without a key in that history the maker remains the writer,
  so withdrawing the key cannot invalidate those rows. Review the team
  and run `mw settings apply <project> team` to confirm its writers.
  Before fleets resume, the daemon removes borrowed agent write access
  from recorded holders who lack it, checking a key separately from its maker.
  A child or interview may already be running under an older grant.
  At `agent.ensure`, the starter must still hold `agents:write` through
  the original key or account, or through the agent's current credential.
  System and conductor steps keep their usual checks. Work on existing
  agents can finish. To give a standing process a new starter, someone
  with the required scopes runs `mw apply --process <id> --force`. That
  runs all of it again with what they hold, so they read its blueprint
  and its parameters first.
  What a hub sends to a linked device comes as a person of the hub's, whom
  the device's factory does not know. Nobody there can say what they hold
  now, so `agent.ensure` refuses it.
  Making an environment and applying a pipelines file run commands, and
  take what they take by hand. Tests: the API suite's `firststeps.rs`.
- `projects:stop`, `projects:start` and `projects:quiet` (decision 0048)
  stop a project's work, start it again, and turn it down, and do nothing
  else. Each is held by its name alone, as `projects:remove` is: no agent or
  key that holds `projects` gained it. One that may stop may not start by it.
- `projects:remove` (card 1463) removes a project whole: what runs for it
  stopped, its agents taken away, its channels archived, the project in the
  Trash. It is held by its name alone (`BY_NAME_ONLY`): holding `projects`,
  which every agent does unless its slot says otherwise, does not hold it;
  `*` does. `/api/meta` says so of the verb (`by_name`), and the client's
  `covers` asks the same. Tests: the API suite's `projectremoved.rs`.
- `gates:write` (card 1550, decision 0047) has fewer people asked: a project's
  mode away from Guided or to Agent decides, a step's `gate` off, what it
  `asks` cleared, and such a row or its table taken away. Members hold it
  (`MEMBER_SCOPES`), no agent does unless given it by name. A field says which
  way it goes (`eases`, `typed::eased`), asked wherever a cell is written
  (`fields::may_set`), a row or a table removed, or a table declared again.
  Asking more takes what changing the row does. Not closed by it: a project's
  own blueprint standing in for `std/guided-step`, which `projects:write`
  writes. Tests: the API suite's `gatesopened.rs`.
- An agent holds no `blueprints:run` unless its slot says so
  (`AGENT_SCOPES`). A test that has an agent apply gives it `blueprints`.
- A new agent added by hand holds nothing until it is given something or
  made from a template (card 870; agents.md, *Holding nothing until given,
  and templates*), and an invited one its own `inbox` alone. A test whose
  agent acts on the factory with its own credential says what it holds, or
  names a template. A fleet's row and a blueprint that brings agents up
  still give `AGENT_SCOPES` where they say nothing (`usual`).
- A template is written by one hand and applied by another, so it never
  gives what a file heard saved may not be applied with (`settings::allowed`)
  nor what lets a program past its wall, and one whose text nobody holding
  all it gives vouched for is refused at every door (`shaped::templated`): an
  agent that may write the application project's files cannot have the next
  person who adds from a template give what they did not read. Applying one
  is applying as whoever adds the agent, every check of `Agents::ensure`
  included. Scopes stay factory-wide whatever project an agent works in.
  Saving a template (`PUT /api/agent/templates/{name}`, Save as template…)
  and vouching for one take `admin` besides `agents:write` and holding all
  it gives: only the factory's owner and whoever manages it (the owner's
  word, card 870). A template is where every agent made from it starts,
  for whoever adds one later, so it is held as the factory's own settings
  are, not as one agent is; a member who may add agents makes one from a
  template as it is, and the client offers them no Save as template….
  Tests: the API suite's `templated.rs`.
- An agent's answer to what it was asked in a channel, a topic or on a card is said
  by the daemon as the agent, on the leave of whoever asked it there
  (`Channels::post_answer`, `Records::answer`): its own scopes are not
  asked and nothing is given to it. Nothing an agent does with its own
  credential reaches either; something new said for an agent goes through
  them only where somebody who could say it there asked for it.
- **What an agent may have the factory's bot say.** An agent without
  `channels:write` has it say one thing: what came of an ask, in
  `told_back`'s fixed sentence (`crates/told/src/asks.rs`), naming the agent,
  which gives it a turn.
  - *Where*: only the channel and thread of the turn it asked in. They are
    read from the turn's row (`Agents::asking_in`), never from what it says,
    and kept as `own` in the ask's place (`channelled::asked::place_of`).
    Another channel or thread takes `channels:write`, refused before
    anything is kept.
  - *When*: as things stand when the ask is approved, declined or expired
    (`told::whence`, `Channels::may_be_told`). The agent can act, is in the
    channel and opens its project, and the channel is not archived.
    Otherwise its inbox is told.
  - *Not for what it takes back itself, nor for an ask that went stale*,
    whoever changed the record: its inbox is told. It could otherwise give
    itself turns, by asking and then taking back or changing the record. The
    turns the bot's words begin in a channel are held to so many an hour
    besides (`Agents::may_start`).
  - Tests: `ownturn.rs` (`told`), `toldback.rs` (`talk`), `askedinturn.rs`
    (API).
- An agent never changes its own slot, even within what it holds
  (`agents::own`). Its own route refuses it before anything is read
  (`own::not_its_own` in `ensure`, `give`, `move_to` and an invitation),
  and a row of a table whose rows give agents what they hold (a field with
  `takes: each`) is refused to the agent that row brings up
  (`Collections::not_its_own`, checked in `Records::update` and `remove`,
  answered from what `own::install` registered, with the engine held
  weakly through `runner::Downgraded`). Something new that changes a
  slot, or writes such a row, checks the same; tests in the API suite's
  `slotted.rs`.

## Who opens which project

Decision 0012 (card 934). Beside what a principal may do (its scopes) is
what it may do it to: `Principal.opens`, `Every` or `Only { projects,
workspaces }` (`kernel::Opens`). Membership gives nobody a scope; a scope
gives nothing in a project not opened.

- Who is a member of what is kept in two tables of the factory's
  (`people::membered`): a project's named members, and a workspace's
  members with their reach, `whole` (every project of it open to it) or
  `named` (only those named on). A project may be closed to its workspace.
  A row naming somebody directly decides their reach over a group's. Every
  change is one write with its `identity.member.*` event, heard by `admin`,
  and says `withdrawn`, so that an open stream asks again.
- An agent opens no more than whoever made it (card 1517). An ordinary slot is
  `whole` where its maker is (`Opener::whole_of`, `people::heldto`), and where they do not
  open everything that is kept (`heldto::HELD`), so that a workspace made
  later takes it in only with them. Who opens less than an agent does not
  invite it again (`may_invite_again`).
- A held agent given a workspace by hand gets that workspace and no later one
  (card 1809). `Membered::made_workspace` leaves every agent with a held row
  out of what `new_workspaces_open` gathers, and `heldto::joins` alone says
  which come in: those whose maker does. One held to its project alone
  follows nobody. An agent that makes a workspace is `whole` in it.
- A group is gathered as a group, whoever is in it. So a held agent in a
  group that is `whole` somewhere opens a later workspace through the group.
- Before card 1809 a held agent given one workspace came into each made
  after it. Those are not taken away, for nothing tells them from ones given
  by hand. `mw member` lists who is in each workspace, and
  `mw member take <workspace> agent:<name>` takes one back.
- An agent from before that is left as it is: `GET /api/members/wider` and
  `agent wider` list those that open more than their maker.
- `admin` changes it (`/api/members`, `/api/projects/{id}/members`,
  `/api/workspaces/{id}/members`, the `reach` routes). Admins are no
  boundary: they may name themselves anywhere, and each change says who.
- What each principal opens is worked out where it is made, and `Every`
  is never a default in Rust: the owner by role; an account, an agent and
  a group from their rows; a key from its maker's, and a device from
  whoever linked it, at each request; a project's conductor its own
  project. Kept in memory with the rows, as groups are.
- What is made after the upgrade is given its rows in the write that
  makes it (a project's maker named, a workspace's maker `whole`, a slot
  named on its project and `whole` everywhere, an account invited `whole`
  everywhere, in its own write); moving a project or removing a workspace
  into another takes `admin` and says who gains and loses it
  (`identity.member.moved`).
- **Doors.** A route whose path names a project (`{project}`, or the `{id}`
  after `/projects`) answers whoever does not open it as for a project that
  is not there, one layer before its handler (`api::doors`, D1); a form's
  route (`/forms/{project}/…`) in the form's one sentence for a miss, so
  that a project not opened, a project not there and a form not there are
  never told apart (card 926, S6). The lists
  hand out what is opened (D8): projects, processes, agents and their turns,
  workspaces (listed to their members and to whoever opens a project in
  them, with those projects). Every route is classified by how it is held
  (`classified.rs` in the API suite), and a route added later fails there
  until it says so.
- **A workspace somebody asks for** is found by `Workspaces::asked` and by
  nothing else, before anything of it is read or changed (card 1872). One they
  are not shown is refused as one nobody has, in the word it was asked by,
  since its id beside its name would say that it is there. `Workspaces::get`
  asks nobody, and is for what the daemon looks up itself.
  - One somebody is only shown, because they open a project of it, hands them
    nothing of its own: no page in its graph, and in its tree no folder in
    which they may see nothing, nor its links that are gone for good.
  - Arranging, renaming and removing one is for whoever opens it
    (`Workspaces::asked_to_change`). Whoever is only shown it is refused
    plainly, before the operation is read, so that a folder they guess answers
    as one there is not.
  - A name is the whole factory's, so that one is taken is said to anybody.
    Which workspace has it, and what that one is called now, is said only to
    whoever is shown it.
  - A link of its tree that is gone for good can be followed by nobody, and is
    unlinked by whoever may arrange the tree. One that is there and hidden from
    them is still nothing there.
  - Tests: `hiddenspaces.rs` in the API suite, `hidden.rs` in the suites of
    `studio`, `resources` and `analytics`, and `graphed.rs` in that of `topics`.
- **A place named in a body** is not seen by that layer, so the route asks
  itself, before it makes or moves anything and before any other answer that
  could tell a hidden place from a missing one. All ask one question,
  `studio::whereto::opened` (cards 1847 and 1854).
  - A channel: `POST /api/channels`, `PUT /api/channels/{id}/belongs`,
    `POST /api/inbox/conversations/{id}/channel` and `POST /api/packages/create`.
  - A page: `POST /api/pages` and `POST /api/pages/{id}/place`. The keeper of
    the pages asks it (`Topics::place_said`), so a blueprint's `page.make` is
    held by it too.
  - A project: `POST /api/projects` and `PUT /api/projects/{id}/workspace`, of
    the `workspace` each says. Moving one takes `admin`, which is asked first:
    whoever lacks it is told so, whatever workspace they name.
  - What is in a workspace that is removed: `DELETE /api/workspaces/{id}`, of
    `to`, once the workspace itself has been asked for (card 1872).
- **What it answers.** A project or a workspace is to be opened, and one that
  is hidden is refused as one nobody has, in the words it was asked by. A
  workspace somebody sees only because they open a project of it is not opened
  (`Opens::workspace_opened`): it is refused plainly, since they know it is there.
- **With no place said**, the same is asked of where a channel or a page would
  go (`whereto::unsaid`): the usual workspace, or what a conversation belongs
  to already. The refusal does not name it. A project with no workspace said
  is not asked: it goes to the usual one, whoever makes it.
- `Workspaces::place_channel` does not ask it: it asks only who may write in
  the channel. Tests in the API suite's `outsideplaces.rs`, and in the suites
  of `studio` (`whereto.rs`) and `topics` (`outside.rs`).
- **A file being connected and an agent written to** are named in a query, a
  body or by an instance's id, and their doors ask the same (card 1888).
  `sources::Connects` answers for a project not opened as for one nobody has,
  before it looks for the file, and for a connect of it as for an instance
  nobody has (`Engine::process_for`). Whoever asked for a connect decides it
  only while they open its project. `Agents::converse_on` writes to an agent
  only where it is shown to whoever writes. Tests: `outside.rs` in `sources`,
  `external.rs` in `agents`, and the API suite's `outsideconnects.rs`.
- **An agent named by somebody** is looked for by one finder,
  `agents::found`, handed whoever asks: `slot_for` and `find_for` one by its
  name, `slots_for` all they are shown, `somebody` a word as a card's
  assignee is found, `may_name` the agent of work about to begin. One they
  are not shown (`Slot::shown_to`) answers as a name nobody has, and no
  refusal lists it. A name it shares with a person is the person's.
- `talk` knows no slot, so it is handed the same rule (`telling::Hides`):
  `Channels::whom` and `tell` leave such an agent out before a word is
  matched, for automations, buttons and a behaviour's own telling.
  `Channels::hides_agent` answers for one asked by name.
- **An agent named in words** (`@name`, card 1904) is looked up as whoever
  wrote them, by the same finder: `unshown`, asked by each listener (`heard`,
  `topical`, `carded`, `named_on_a_row`) before it does anything with a name.
  One they are not shown is taken for no name. It is not brought in, asked or
  told, nothing is said back, and no `agent.named` is said of it. What a
  behaviour's step says is looked up as whoever the step runs as.
- **One whose name they read there is still named**: an agent in the channel
  already, or whose message theirs answers; and on a page or a card, one that
  did something there or that somebody who is shown it put there
  (`studio::done::there`). The box of an agent from outside asks the same
  (`talk::commented`, `Comment::writer` and `there`).
- **That is read from a history that has caught up** (`Agents::lines_of`, by
  `Studio::record_history`): its keeper writes a line a moment after the event.
  Read sooner, an agent given a card just before it was named there was a name
  nobody has, and nobody was told (card 1948). Tests: `lateheard.rs` in `agents`.
- **A name in a history is not the agent's doing**, unless the journal's actor
  is the agent and no step said it. A step's `decided`, a question it asks in
  an agent's name, and a round said to be worked (`card.worked`, which anybody
  with `emit` may say) put the agent there as whoever said it, for a step as
  whoever it runs as.
- **An agent is asked only by whoever opens every project it opens**
  (`Agents::may_be_asked`; decision 0012, §3), since it answers with what it
  reads itself. A message, a comment on a page and one on a card ask it, the
  last since card 1920. On a card it goes for a name, a reply and a comment
  that names nobody. Who asks is whoever the words are looked up as: a key's
  maker, or whoever a step runs as. The factory and a conductor are not held to it.
- **What is written on a card is read by whoever works it.** The words of
  somebody who may not ask an agent stay on the card, and the agent reads them
  when it next works there. So an agent given a card of another project reads
  what people write there who do not open its own. That is the card's content
  and no ask: whoever gives such a card decides it.
- **A refusal names no project** (`Agents::may_be_asked`): what the agent opens
  beyond its asker is "projects you do not open", in the same words of an agent
  that opens everything, so that nobody reads from it how far one reaches. On
  a card, what it holds is named only to somebody who is shown it. Tests:
  `cardasked.rs` in `agents` and in the API suite.
- **`agent.named` is heard** only by whoever opens the agent's own project
  beside the place it was said in (`journal::told`), as its row in Agent
  requests is read.
- **What a card shows of an agent** is asked as whoever reads the card
  (`agents::seenon`). Given to one they are not shown, a card's Members, path
  and lead answer as for a name nobody has. Where the agent had a turn there,
  did something there, or was put there by somebody who is shown it, its
  readers see its name, what it does there and what it spent there. They do not
  see its program, its model, the models offered, what it holds, or what its
  program printed (`turn_log`).
- **Where those two part, what is true wins**: a card its owner gave to such an
  agent never reads as nobody's, so a reader learns that an agent of that name
  is there. Tests: `namedinwords.rs` in `agents`, `commented.rs` in `talk`,
  `told.rs` in `journal`, and the API suite's `namedhidden.rs`.
- **Nothing is hidden at a door that takes `admin`**, which uses
  `somebody_of_all` (the members of a project, a workspace and a group) or
  `whom_of_all` (whom the factory's notices go to). A new door uses
  `Agents::slot` or `slots` only for what the factory does by itself. Tests:
  `found.rs` in `agents`, `telling.rs` in `talk`, `hiddenagents.rs` in
  `automations`, and `outsideconnects.rs`.
- **Rows** (D2, D5). A table of a project not opened is answered as one
  that is not there (`Collection::open_to`). The pages are rows of the
  factory's own table at `@`, each held to its place: a window of them is
  read with the place held beside the view (`studio::window`), a list,
  a count of what was said and who said it leave out what is not opened,
  and a card, a record or a page named by a route's path is answered as
  not there by the same layer as a project (`api::doors`). The pages'
  Analytics name every page, and are answered as not there to anybody who
  opens less than everything. The search holds every hit to its project,
  and a workspace's own page to its place (`Rows::row_opened`). The leak
  suite (`leaks.rs`) asks every route classified as handing out rows, as a
  member given one project, of another's card and page.
- **Processes and runs** (D7). Starting a process takes opening its project
  and holding what applying its blueprint requires. Applying over one takes
  opening the running process’s own project, whatever the new parameters say.
  That check comes before asking another person to approve a take.
  Stopping or labelling takes the same opening and `blueprints:run`.
- Reading a process, its versions, steps, runs or logs takes that opening
  and `blueprints:read`. Runs and logs also keep their checks on what the
  run heard and did. Lists omit unopened projects before limiting the results.
  A process with no project keeps the same scope checks without a membership check.
- Reading a service log takes `fleet:read`. Service names can be reused.
  Each new line records its project, or that the service belongs to the factory.
  Only readers who open every project can see older lines without that information
  or a log whose service is gone.
- The runner checks the caller too. A recorded applier is asked for with
  what they open now (`Engine::recorded_now`, `Engine::holder_now`), never
  with what was recorded of them. That holds for what a process calls,
  starts, attaches and stops, and when following a change.
  Use `Engine::stop_by` for a caller’s stop.
  The engine’s own teardown and withdrawal of a key can still end work
  after the applier has lost access.
- A handler or a `wait` hears by the same rule (`Engine::hears`): a project
  its applier was given since is heard, and one they were taken off is not,
  whatever scope it names. What was said meanwhile is not heard later.
  Where that is the process's own project it would go quiet with no step to
  fail, so the first event it is kept from says so once, as the first step
  does (`instance.unopened`). A step or an event that finds the project open
  again forgets it, so losing it another time is said another time. One given
  back and lost with nothing heard or stepped between is not.
- A project named in `params.project` must also be open to the applier.
  Initial setup adds only the newly created project to the caller's reach.
  Comparison names are shared across the factory. A name already taken
  cannot be used again, even where the existing comparison is hidden.
- On a linked device the gateway limits a command to the scopes the device
  allowed and marks its principal as coming from the hub. The process
  keeps that mark and the projects the command opens across restarts.
  Processes started by a hub before this upgrade were saved as local people.
  The device cannot distinguish them from a removed local account. Where
  the hub actor has no local membership, start those processes again from
  the hub to record their origin.
  A local account with no membership record opens nothing, including
  after removal. A missing account never establishes hub authority.
- **Events and history** (D6). Event streams and recent events check each
  event and omit unopened projects from the cursor. What an event is of
  is read in one place (`Journal::whose`). An event of a channel is asked
  for as its channel is now, project's or workspace's, from memory
  (`journal::channels`); an agent's turn that answers in one is asked for
  as its project and its channel both. An event that says no project,
  channel or workspace is its process's project's, or the factory's own
  where `journal::FACTORYS` lists it with its reason. One kept to those who
  are of something (`member:`, somebody's inbox among them) is told to them;
  a line of what is said in a channel only while they open the channel, but
  for an invitation to it.
  What is not listed is told only to whoever opens everything
  (`channeltold.rs` holds every described event to this). Nothing kept is
  written again for it: an event from before is asked for as it is read.
  History checks each
  table and limits the factory’s pages to places the reader opens.
  When a returning reader now opens a journal their cursor omitted,
  the stream asks them to refresh everything once (`behind` with `all`).
  Recent events report `behind: true` for the same cursor. The next
  cursor includes the journal. A number alone carries no membership history.
  A reader granted access while connected hears new events immediately.
- **An id in a body or a query** is not seen by that layer, which reads
  only the path. A route that takes one is to find its row for whoever asks,
  before it asks anything of the row, writes, or looks at the pages under it:
  `Collections::record_for(id, by)`, or `row_for` and `rows_for` within one
  table (`studio::opened`). `Collections::record` asks nobody. A row not
  opened is answered word for word as an id nobody has. The finder asks the
  row's place and what its table is kept private under; the scope to read or
  to change it is asked beside it. Several rows done to at once
  (`studio::batch`) and a window about a row or of rows named (`around` and
  `ids`, `studio::window`) are found so. No gate asks it of a route added
  later yet (mythwright-1850). Tests: the studio suite's `byplace.rs`, and
  `leaks.rs`.
- **What is attached, named, counted or tried** goes by the same rule. A file
  attached to a record is there where its record is
  (`Collections::record_opened`), and a field that names a row takes none its
  writer does not open. The rows that name a record, how many rows a table
  has, a table's Analytics, everything's history and what an automation is
  tried on leave out rows not opened. So does a row's address (`resources`).
  An automation or a button tells of a row only those of its recipients who
  open it (`Automations::opening`). An ask that names a card its asker may not
  read is refused as one that names a card nobody has, before it is said
  whether the row holds it already (`Collections::names_only_seen`).
  Tests: `hiddenrows.rs` in the suites of `studio`, `analytics`,
  `automations`, `resources`, `served`, `told` and `api`.
- **A project's file a message names, or a channel keeps to hand**, is read by
  exactly those who could read it in the project. `Projects::may_read_path`
  asks only whether a folder is kept from somebody, never whether they open
  the project. Code that takes a project from anything but the path of a route
  under `/api` asks `who.opens(project)` first (mythwright-1889). Somebody who
  does not open it is told `kept` and the file's own name; a copy is how a file
  is handed to everybody (*Attachments* in [channels.md](channels.md)). Tests:
  `postedfiles.rs` in the suites of `talk`, `agents` and `served`, and the API
  suite's `postedkept.rs`.
- **A file for a record is read after the record is asked for.** `record.attach`
  asks `Records::may_attach` before it looks at the file, so a hidden record is
  refused as a missing one whatever file is named. Test: `attaching.rs` of the
  `agents` suite.
- **Channels, addresses, the Trash, pins and what is told** (D4, D9 to
  D11). A project's channel is there for whoever opens the project, and a
  workspace's own channel for the workspace's members; a conversation is
  its people's wherever it is listed (`talk::kept`: one channel, the lists,
  and what is kept from somebody, which the workspaces and the search's
  message hits leave out). An address of something of a project not
  opened resolves to nothing, a page's by its place (`resources`). The
  Trash lists nothing of a project not opened, nor what may be another
  project's of the same id (`projects::Twice`), and a page deleted from the
  factory's own place, which says no place any more, only to whoever opens
  everything; a pin of a project not opened is not there. A told line, or
  a notice, of a project or a channel is told only to whoever opens it
  (`served::told`).
- The inbox and following ask what their owner opens now, even for an
  external agent's box (`talk::box_access`, `Journal::opens_now`). A scope
  alone gives no access to a project's lines, change lists or follow titles.
  A channel's lines and follows are asked for by its project or its workspace.
  The leak suite asks a project's channel, a workspace's own channel, the
  inbox and the Trash, and the inbox and following again after project
  access ends.
- A channel of no project and no workspace is there only for whoever opens
  everything (`journal::Placed`, `kept::own_there`). A factory with no owner yet
  has such channels; `Workspaces::settle` places them once it has one.
- Whoever adds somebody to a channel they do not open is told so
  (`Channels::unopened_by`, `unopened` in the answer). It says one thing of the
  one person they named, and who opens what stays `admin`'s to list.
- An ask is of its project before it is of any scope (`told::opened`): a
  change of a record, a run that waits for a go-ahead and an agent's take.
  Whoever does not open the project is not asked, and is answered as for an
  ask that never was. A run's asks (`/api/asked?run=`) are then none.
  An ask of no project, a run of the factory's own, is held by its scopes.
- `POST /api/asked` names a record in its body, which the layer of the paths
  does not see. So the row's own place is asked there first
  (`told::opened::reads_row`), a page's and an agent request's among them,
  and one not opened answers as a number nobody has. Whoever is told, shown,
  approves or withdraws such an ask is asked the same. A change is not made
  as an asker who no longer opens the place.
- What names a project in a query or a body is not seen by the layer of the
  paths, so its handler asks. Following a board, a library or a table, and
  the notice kinds and choices of a project, ask it before any scope, and
  answer as for a project that is not there.

## Elevated access: what the owner holds for minutes

The factory's owner holds every scope (`Account::principal_with`), and
whoever can read the data folder signs in as them (`/auth/once/asked`,
`/auth/once/proved`). That stays: on a program run on somebody's own
machine, whoever holds the machine holds the data, and a role that said
otherwise would be a promise nothing keeps. What is closed is the rest of
what makes such a power dangerous: holding it all the time, handing it to
programs, and doing it where nobody can see (card 700).

### What is held only while elevated

The scopes in `elevated` (`kernel::principal::ELEVATED`) cover actions
a person takes directly.

- **`elevated:terminal`** lets a person with `shell` [open a terminal](#personal-terminals)
  after confirming their identity.
- **`elevated:read`: reading what is kept from you.** A kept channel one is
  not in (`talk::kept::EVERYTHING`, which was `private`). Other people's
  drafts and private views are not here because nobody reaches them at
  all, the owner included (*Views kept to whoever made them*).
- **`elevated:grant`: handing power on.** Giving and taking a scope
  (`Identity::give`, `take`), making, changing and removing a group and who
  is in it (`people::groups`), trusting a project's own files to stand in
  for the blueprints that ship (`Projects::trust`, trusting only), letting
  an agent's program past its wall (no wall where it had one, or a place of
  the device shown to it that was not: `setup::byhand::past_its_wall`, at
  the door a person adds or changes an agent by), and how long elevation
  lasts.
- **`elevated:erase`: what cannot be put back.** Deleting from the Trash for
  good (`Trash::forget`), saying the Trash keeps things for fewer days than
  it does (nought among them; `projects::trashed::keep_for`), removing a
  channel for good (`Channels::remove`), starting a profile over
  (`/profiles/{name}/reset`).

The owner holds the area by role. For anyone else, `elevated:terminal`
comes with `shell`. The other parts must be given by an elevated person
who holds them. Each becomes available when the recipient confirms their identity.

Deliberately not on the list:

- *A table of a type* (card 865, G4; `data.md`, *Typed tables*): its
  owner is `type:<name>`, and nothing but its type's door declares it
  again (`studio::typedrule`), so no blueprint or key that wrote another
  table takes it over; it is always written by hand (`by_hand: false` is
  refused), its blueprint writing rows with its applier's
  `records:write`. Using a type takes `projects:write`, and applying the
  blueprint it names (`run:<name>` or `blueprints:run`), asked before anything is
  written; keeping one takes `admin` or `projects:write`, reading one
  `projects:read`.
- *Tables kept private* (`private`, `private:<word>`): the owner reads them
  by their role, as the scope says; a table has no owner of its own to keep
  it from them, and a step-up would not keep them from whoever holds the
  machine. For hosted teams the answer is per-person encryption (below).
- *Secrets* (`environments:secrets`, `secrets:use`): nothing reads a secret
  back, from any route, command or page (*Secrets*). Setting one is not
  reading it.
- *`http:send`, `admin`, `shell`*: day-to-day work (saved requests,
  packages, devices, sign-ins, a fleet's steps). The parts of `admin` that
  are dangerous are asked as `elevated:*` besides; the rest stays `admin`.
  `shell` is the owner's by their role and nobody else's until given it
  (*Commands run for somebody*).
- *Removing an agent* (`Agents::remove`): its slot goes, nothing of
  people's work does, and it is added again in one command.
- *A copy of the factory written out* (`factory.snapshot`) and *a project
  taken up from a folder elsewhere*: both stay on the machine whose holder
  is root anyway; the data folder and the command line's settings home are
  refused as a project (`Projects::outside_the_factory`).
- *What a terminal does to the data folder directly* (`mw profile`'s
  copies, `mw up --walls off`): the machine's holder, not a request.

Something new that is dangerous in the same way asks an `elevated:*` scope
besides what it asked; a new kind of danger is a new line of that area,
said here.

### Held at rest, raised by proving again

- What a credential holds is worked out where it always was
  (`Identity::known`, `Identity::holder`), by one rule
  (`Principal::at_rest`, `for_later`): every `elevated:*` scope is out of
  `scopes`, unless the credential is a person's session that is elevated
  now. A person's session at rest keeps it in `held_back`, so that a
  refusal says to confirm; a key, an agent's credential, and any actor
  `holder` finds (what a blueprint's `actor.holds` asks) are told nothing
  of it.
- A session is elevated by proving again, by `POST /api/me/elevate`
  (`people::elevated`, `api::routes::elevated`):
  - with the account's password, counted against wrong tries as signing in
    is, apart from it (`MAX_ATTEMPTS`);
  - or, for the owner, by the data folder (`nonce` from `/auth/once/asked`,
    `proof` by `link::own::Own::proves`): what a terminal on this machine
    can do;
  - or, for a page that can do neither, from a terminal: the page asks for
    a code (`POST /api/me/elevate/asked`, good for two minutes, in memory),
    shows it, and the terminal answers `mw elevate <code>` with the data
    folder's proof; the page's session is elevated.
- It lasts the factory's minutes (`elevation.minutes` in the journal's
  `kv`, ten unless said, from 1 to 60; `PUT /api/system/elevation`, which
  takes `elevated:grant`) from when it was proved, and is not stretched by
  use.
- It ends when that time comes (`Identity::expire_elevations`, one task the
  node keeps, asleep on the journal's clock until the first ends: a row of
  *Being told, not looking* in `docs/architecture.md`), when the
  person ends it (`DELETE /api/me/elevate`, `mw elevate --end`, End), when
  the session signs out, when it is elevated again, and when the daemon
  stops: which sessions are elevated is kept in process memory alone, as
  links are, and a start closes in the record what the daemon before left
  (`close_left`). Each end tells whatever goes on answering the session to
  ask again (`Identity::withdrawn`), so a stream of events stops hearing
  what it heard by being elevated.
- One request is elevated by itself with the header `x-elevate:
  <nonce>.<proof>` beside the owner's session, never a key
  (`api::routes::elevated::layer`, read by `state::who` as `Once`): how
  `mw` does a dangerous command without leaving the terminal's session
  elevated, and how the API suite's rig does (`Rig::sent`).
- A route asks `require("elevated:erase")` as it asks any scope. A refusal
  for a scope held back is its own kind (`ErrorKind::Elevate`, `403`,
  `"kind": "elevate"`), in a sentence that says to confirm (your password,
  or the command line's `elevate` in a terminal on this machine) and ask
  again. A key or an agent is told it never holds it.
- Reads asked together (`GET /api/together`, `api::routes::together`) are
  each asked at rest, since the record writes a read by its own address
  and one asked inside another has none. A kept channel asked there is
  refused in the elevate kind, and asked alone, where it is written down
  (API suite `elevated.rs`).

### Never handed to a program

- A key, an agent, a group with an agent in it, the bot's ceiling and a
  list a table gives to agents (`takes: each`) never hold an `elevated:*`
  scope: refused where it would be kept, by one rule
  (`kernel::principal::refuse_kept`, asked by `Identity::issue_with`,
  `Agents::said`, `groups` where a member is an agent, `Speaker::hold`,
  `fields::may_set`), and stripped wherever a credential is read
  (`at_rest`), so a row from anywhere holds nothing more. A key made with
  no scopes said holds what its maker holds at rest.
- What the runner applies with is at rest (`Engine::apply_once` and
  `apply_again` call `Principal::for_later`, and
  `runs::store::principal_text` writes it so; a comparison keeps what its
  starter held at rest): an instance applied by somebody elevated runs with
  what they hold at rest. A dangerous act is never something a blueprint
  does.
- A key that carries elevation (made inside one, named, expiring) is not
  made: a key is a bearer token that leaves the person's hands (a script, a
  log, another machine), and one that carried elevation would be an
  elevation anybody holding it could use. A script on this machine is
  elevated as its terminal is; a script elsewhere does nothing dangerous.
- An agent's take of what somebody else applied (`told::taken`,
  `behaviour::taking`) is never made on the agent's authority: it is asked of
  whoever applied it (a person, who alone approves the take of their own;
  for the factory, a conductor or another agent, a person who holds all
  that holds now), and approved, each instance is applied again with the
  version asked for (`Engine::apply_again_to`, no version loaded since) as
  whoever applied it, holding what they hold now: never as the agent and
  never as the approver. The take is credited to the agent with the
  approver named (`blueprint.taken`). An agent's own instances it takes as
  itself. API suite `takeasked.rs`.
- An agent's approved ask (`told::asks`) stays one change made as the agent
  with every check asked of the approver: where the change takes an
  `elevated:*` scope the approver is asked it as they approve (their
  principal, elevated or not), and nothing of it outlives that write.
  A cell whose `takes` names an `elevated:*` scope refuses a person who
  holds it at rest in the elevate kind, asking them to confirm
  (`typed::Takes::refusal`), so `mw approve` and the conductor's
  `approve` are asked again elevated as any route is.

### The record

- Elevations are kept, with what was done in them, in two tables of the
  factory's own (`people::elevated::STEP`): `elevations` (who, the session
  by a short digest of its digest, how it was proved, what asked for it,
  when it began, until when, how and when it ended) and `elevated_did`
  (the elevation, when, the method, the path, the answer's status). Every
  request made elevated is written down by the layer around every route
  after it is answered: every change, and the first read of each path.
  Nothing changes a row of either but filling in once how an elevation
  ended, and nothing removes one: not a route, a command, a page, the
  journal's housekeeping, *keep logs* days, or a channel removed for good.
  A test reads the source for any statement that does
  (`crates/api/tests/suite/elevated.rs`).
- Events `identity.elevation.began` and `identity.elevation.ended` are heard
  by the person they are about (`member:own:<actor>`); every change made
  elevated, and so every dangerous act, is said as
  `identity.elevation.did` (who, the method, the route as it is written,
  the answer: never the address, which may name what `admin` may not
  read), heard by `admin`, in the write that keeps it in the record; and
  each act says
  what it always said besides (`identity.given`, `identity.group.*`,
  `project.trusted`, `trash.gone`, ...).
- The record is read by `GET /api/elevations`, by a person signed in and
  never with a key (`all=true` takes `admin`; otherwise one's own),
  `mw elevations`, and System, *Elevated access*, in the client: a plain
  table, with the addresses asked at.
- What the API can do to history: no route deletes or rewrites an event or
  a record's history line, but for the one exception below. Events go only
  by the daemon's housekeeping (older than 14 days once a journal keeps more
  than 50,000), the owner's *keep logs* days (the runner's step detail, never
  how a run ended), and a channel removed for good (its messages' events, so
  that a copy does not carry what nobody can open).
- **The exception: a comment redacted or deleted** (`topics::comments`,
  `PATCH` and `DELETE /api/records/{id}/comments/{seq}`). A person (never an
  agent, a key or a blueprint: the principal's kind is asked, and
  `elevated:erase`, which only a person's elevated session holds) who holds
  `admin` has the words of a comment, anybody's, removed. Its history line is
  rewritten (who said it and when stay; `changes` keeps each change, by whom,
  when and the note), and the texts of the events that carried the words are
  cleared by `Writing::clear_words`, which keeps an event's number, time,
  topic and who. Nothing else calls it (API suite `removedwords.rs` reads the
  source), and nothing else rewrites an event. Each removal is recorded: in
  `changes`, as `comment.redacted` or `comment.deleted` (which say none of the
  words) in the same write, and in the record of elevated access. A comment's
  author edits their own: its line's words only, its event staying as it was.
  What else holds the words is in *Comments and replies* of data.md.
- **A removal keeps the words it erases until it is settled.** Housekeeping
  may take the events that said them before every run that copied them is
  cleared, so the write that takes the words from the line keeps them in the
  removal's owed row (`comments.owed`, `erase`: the words, the fields that
  held them, the runs found holding them), and clearing reads only that.
  Only `topics::comments` and `served::removed` read the row, and a copy of
  the factory carries it (`folders::studio_copy`; API suite `erased.rs`
  reads the source). No route, event, log, search index or blueprint is
  handed it. It is forgotten in the write that says `comment.settled`, and
  overwritten on the disk there (below); a copy made while it is owed is
  sealed, and its daemon does what is owed as it starts, so lets it go too.
- Databases overwrite what is deleted (`PRAGMA secure_delete`, `Db::open_as`)
  and the search index drops its words as they go (FTS5's `secure-delete`),
  so removed words are in no file once the log is put away. SQLite's own
  overwriting misses one place: a page rebuilt as its table grows keeps, in
  its unused middle, the bytes of the rows it moved to the page beside it
  (`rebuildPage`), so a row cleared later is still in the file as it was
  before it moved. A removal has those copies written over before it is
  settled (`journal::scrubbed`, read and written a page at a time through
  `sqlite_dbpage`, which `LIBSQLITE3_FLAGS` builds in): every journal's
  pages, where what no row uses holds a piece of its words, and in the
  settling write the `kv` table's, where its owed row was. What a row says
  stays. A journal of more than 2^25 pages (64 GB at 2 KB pages), or kept
  with `auto_vacuum`, is passed over, since a page's first byte no longer
  says for certain what it is; `words.scrubbed` is measured as failing then.
  The search index's own file is not yet written over so.

### What the client and the terminal show

- `/api/me` says `elevation` (until when, how proved) or nothing, and the
  principal's `held_back`. The client offers what `scopes` and `held_back`
  cover together (`heldOnce` in the classic client's `src/elevate.ts`), so a dangerous action
  is offered to whoever could do it once elevated.
- A refusal of kind `elevate` is answered in one place (`call` in
  the classic client's `src/api.ts`): *Confirm it's you* (the classic client's `src/views/elevated.tsx`), with
  the password where the account has one and the terminal's code
  otherwise, then the request once more. Closed, nothing is done.
- While elevated, a quiet line over the side panel's foot, in neutral
  colours (*Elevated · 8 min*, End), the palette's *End elevated access*,
  and Profile's *Confirm it's you* to elevate before anything asks.
- `mw` answers a refusal of kind `elevate` itself: where this terminal can
  read the data folder of the factory it asks, the one request is sent
  again with `x-elevate` and says so on standard error; else, at a
  terminal, it asks for the password; else it prints the daemon's
  sentence. `mw elevate`, `mw elevate <code>`, `mw elevate --end`,
  `mw elevations`; `mw whoami` says how long is left.

### Honest limits

- **Whoever holds the machine is root.** Whoever can read the data folder
  reads every table, message and kept secret, can elevate as the owner and
  can change the record. Elevation keeps a session, a key, an agent and a
  person's mistake from the dangerous acts; it does not keep the factory
  from the machine.
- **So is whatever runs unwalled as the user that runs the daemon**: an
  agent whose wall is off (every agent on Windows and macOS, which hold no
  wall); the owner's commands and services where their project's setting
  says `wall = "off"` or no wall can be held (Windows, macOS, a Linux
  without bubblewrap); the factory's own upkeep, the daemon's git and a
  package's own program for its declared actions; and everybody's in a
  factory started with `--walls off`. Every other command, the owner's
  included since card 759, is walled (*Commands run for somebody*,
  below).
- **Per-person encryption** of what is kept private (tables, kept channels,
  drafts) is the later answer for hosted teams, where the machine's holder
  is not the people whose things are kept. It is not built.

## Grants: an agent says something for a person

Decision 0029 (card 1192). A person gives an agent a **grant**: leave to
post words in one channel, addressed to one member of it, for them, for
as long as they say (`people::granted`, `api::routes::granted`, `mw grant`,
Settings › Grants).

- **Given** only by a person signed in themselves (`granted::not_given_by`:
  never a key, an agent or a device) and never under `commands::Within`
  (the bot, a saved request), who may write in the channel; its agent is a
  member there and `naming` is another member. Said in the channel by its
  speaker. **Withdrawn** by its giver or `admin`. Each is one write with its
  event (`grant.given`, `.withdrawn`, `.ended`, `.used`), heard by the
  giver, the agent and whoever holds `admin` alone
  (`kernel::principal::own_by`, answered by `journal::told` with
  `principal::owns`), and read by the same three.
- **How long:** seven days unless said (`grants.usual_days` in `kv`,
  `PUT /api/grants/usual`, nought for never), any length, or no end. Nothing
  caps it, on the owner's word. A grant also ends after its uses, or when its
  giver, agent or channel goes, or a card or record it names reaches a value
  (`ends_when`, which the giver may read as they give it). Each is worked
  out where the grant is read (`api::granted::settled`), and a condition
  also as its card or record changes (`api::granted::watch`, following
  `record.updated` and the board's items), and latched in `ended`: a card
  done ends it, and back from done it stays ended. The agent is told only
  "by its condition", never what the condition was.
- **Used** by its agent alone, with its own credential, naming the grant in
  `x-grant` on `POST /api/channels/{id}/messages` and nothing else. One layer
  in front of every route, beside the one that elevates a request and
  outside the doors (`api::granted::layer`), reads the header and the bearer
  itself and refuses before any route: another path (a `route_service` or
  `nest_service` one, or no route of the API, matched on the path as it
  came), a session, a key or a device, a request the daemon asks of itself
  (`commands::Within`: the bot, a saved request), `x-elevate`, a grant not
  the agent's or no longer live, and a second request while one is under
  way. It puts a `people::Voucher` on the request's extensions beside who
  is asking, **never on the principal**: nothing that clones, narrows, keeps
  or serializes a principal (what the bot hears, an instance's stored
  principal) carries it, and every check that reads who someone is sees the
  agent. The message route alone takes it (`channelled::vouched`), and lets
  the message through only in the grant's channel, the agent a member
  there, words alone, naming exactly `naming` by `talk::channels::mentions`
  (so no bot or council beside it), the giver holding, at rest and now,
  what writing there takes (`Identity::holder`). A use is counted then,
  before the message is written, one write with `grant.used`; a refusal is
  written down under the grant and not counted; a use cut by a stop is
  closed `stopped` as grants open again, still counted.
- **Read** as the agent's act: the message's author and its event's actor
  are the agent; `vouched` (`for`, `for_name`, `grant`) on the message and
  `for`, `for_name`, `grant`, `naming` on `channel.message` say for whom.
  The client and `mw read` show the person first, "Ada · through helper".

## Personal terminals

A person needs `shell` and access to the chosen project to open a terminal.
The owner holds `shell` by role. Anyone else given it needs a working wall
and a starting folder that resolves inside the project. The owner's login
shell runs without a wall, with the daemon account's access to the machine.

By default the daemon checks for `elevated:terminal` each time a page
opens a shell. One confirmation covers several terminals while it lasts.
The factory can instead remember proof for the session (`Proof::Session`).
The default limit is eight live terminals per opening session.

The cookie and `x-page-key` together identify the opening page. Only that
pair can open its shells, send input, resize them or read their shared stream.
A personal session with `shell` can list and close its person's terminals
across pages. Keys, agents and devices cannot use the terminal routes.

On Unix the daemon gives each shell a private token file for `mw`.
Each use checks the opening session and `shell` again and carries no elevated
access. The token cannot manage terminals. Ending elevation leaves the shell
running. Ending the terminal invalidates the token and removes its file.

The daemon ends a terminal on close, shell exit, shutdown, expiry or loss
of the opening session, or loss of `shell`. The daemon also takes two time
limits from the factory settings when the terminal opens.

- After 30 minutes by default without input or output, the daemon closes
  the terminal. It warns the page one minute beforehand.
- If the stream drops or falls behind, the page normally has 30 seconds
  to reconnect. The same limit applies while waiting for the first stream.
  On reconnect the daemon replays up to the last 256 KiB per live terminal.

The journal records `terminal.opened` and `terminal.closed` with the
project, folder and whether a wall was used. Neither event contains
keystrokes or output. See [decision 0055](../decisions/0055-one-terminal-stream-per-page.md).

## Commands run for somebody

Cards 701 and 759. Everything the daemon starts runs as whoever runs it, and with
no wall reads what they can: the data folder, whose `installation.secret`
proves the folder and signs in as the owner (`/auth/once`), and the
settings home (`~/.config/<brand>`), where the owner's terminal keeps its
session. So whoever could have a command run could be the owner.

- **What runs commands.** The `shell` action (a blueprint's step; a
  pipeline's steps, which run as whoever applied `std/pipeline`; a
  fleet's segment `command`, `after` and `gates`; a deploy's build;
  `std/run`'s steps), `service.start` and a service's health
  check `cmd`, and a step a hub sends to this device (`gateway::member`,
  run by `Engine::run_remote` as the shell action). Apart from those:
  an agent's program (walled since before, `agents::walled`), a page's
  block of code (`ran`, walled and offline), a package's own program for
  one of its declared actions (`extensions::performed`: that one program,
  with the arguments its manifest writes, as the person's sign-in to it;
  an environment of its own takes `shell`), and git asked by the daemon
  (`kernel::git`, no hooks, no `fsmonitor`; `places`' actions take `shell`
  and ask git so, never a command of anybody's). Nothing else starts a
  program for somebody.
- **Who is walled** (`hosting::fenced`, told by `setup::fenced` as the node
  starts): every command but the factory's own (`system`), the owner's
  too (card 759): a fleet's `command`, `after` and `gates`, a pipeline's
  steps and a deploy's build run on code that others wrote into the
  project (an agent's or a member's `build.rs`, Makefile, tests, npm
  scripts), which with no wall would run as whoever runs the daemon with
  the data folder in reach. A key of the owner's is walled as anybody's.
  A hub's principal names an account of the hub's, and is walled on the
  device. Unsaid who the owner is, hosting walls everybody but the
  factory.
- **What the wall shows** (`Hosting::held`): the system and the folders on
  the path to read; the toolchains found as the factory started
  (`hosting::toolchains`: rustup's, cargo's, nvm's, volta's, bun's, deno's,
  pyenv's homes and `GOPATH`, each by its variable or where it usually is,
  and the folder `node` on the path was installed in, where it is in the
  home), to read, without a file that is a credential by its name, and
  told the variables that said where each is; what the project's setting
  adds (below); the program `$FACTORY_CLI` names, to read, with no
  credential; the step's project folder to change (or, for a step of no
  project, its home), its repository with what git goes by there to read
  only (`config`, `hooks`, `modules` and the rest that `agents.md`,
  *Repositories and keys*, names: the daemon's git and the owner's terminal
  run what is there with no wall), and the worktree of a card or a build that
  it works in, or in a folder of, to change but for its `.git` file, with that
  one's part of the repository. `.lanes`, `.builds` and `.git/worktrees`
  themselves are only read, and so is every other worktree, made before or
  while the command runs (card 2024); a home of its own
  (`<data>/run/homes/<actor>`) where the home of whoever runs the daemon
  is, which is where a build's caches go (`~/.npm`, `~/.cache`); nothing
  of the data folder, that home or the settings home, which
  `Shown::never` refuses to show whole. What a table of the project keeps
  private from them is hidden, in the project and each worktree, and the
  repository then is not there, as for an agent. It inherits nothing of
  the daemon's environment but `wall::INHERITED`, and is told its home. The
  network is the device's, as before. A toolchain is shown to read so that
  nothing a step writes reaches what the owner's own builds run (a crate's
  source in `~/.cargo/registry`): a build that fetches something new fails
  there until the setting shows where it goes.
- **The project's setting** (`kernel::fenced`, the one row of its table
  `command-wall`, model `command-wall` in `typed::models`, given beside
  the board by `setup::fenced::follow_boards`, mirrored in its `commands`
  settings file; a project with no board has none, and is as the row
  first given says): `toolchains` (on unless said), `reads` and `changes`
  (folders written from the top or `~`, checked by the model), and `wall`
  (`on` unless said). Each that shows more takes `shell` and stands while
  the row says it, as an agent's `reads` and `wall` do. A folder that is,
  holds or is in the data folder or the settings home, or holds the home,
  is refused as the command is started, in a sentence (`fenced::shown_of`):
  never shown, whatever is said. `wall = "off"` counts only for the owner
  in person and only where the owner said it (`wall_by`, which the factory
  writes as `wall` is written, `typed::fields::stamp`): a member given
  `shell` who says it walls nobody less, and the owner's step's log then
  says it does not count. A step the owner's `off` lets run with no wall
  says so in its log, and why (`Fence::walled`). A record changed to what
  it says already is no change and stamps nobody: the owner says `on`,
  then `off`.
- **Where a command says that it works shows it nothing** (card 1912). A `cwd`
  is a folder in the project's, or in one that the project's setting names, and
  is shown as that says: one under `reads` is only read there too. Links and
  `..` are followed before it is asked.
  - Anywhere else the command is not started, and the sentence names the folder
    and says that somebody with `shell` can add it to the setting. Up to card
    1912 a folder written from the top was shown to change, wherever it was:
    another project's, one in the home, one in the factory's data.
  - No setting can name a folder in the factory's data, and the sentence says so
    there. Projects the factory made are in it (`<data>/projects`) unless
    `--projects` says elsewhere.
  - It is asked in one place, `fenced::works_in`, as each wall is planned: for a
    `shell` step, for a service at every start and at each health check, for a
    terminal, and for a step a hub sent to this device.
  - A step of no project works in its home and nowhere outside it. So does one
    of a project this device does not have, which a hub may send: the folder the
    daemon was started in is nobody's to be shown.
  - The owner's walled command is held the same. One with no wall is not, as
    nothing else here holds it.
- **A repository's settings are held until somebody outside writes them.**
  Nothing the daemon asks of git does. A person's own `git config`, `git push
  -u` or `git branch -d` there puts a new `.git/config` in place of the one
  the wall holds. `git config --worktree` does the same with `config.worktree`.
  - From then on, what is already running in that project may change the
    settings: an agent whose `git` is `write`, or `commit` in the project
    itself, and any command or service. The next start of each holds them again.
  - So change a repository's settings while nothing of its project runs. If
    something did run, start it again, and read `git config --local --list`
    before you go on.
- **What git goes by is held only where it is a folder or a file of the
  project's own.** Where `.lanes` or `.builds` is a link, or a link is in a
  worktree in the place of what git goes by, no lane or build is made, no
  command of the project is started, and agents only read the project. Whoever
  is stopped is told what is in the way (`agents.md`, *Repositories and keys*).
  - The same is so where a lane's `.git` file leads into the project, to a
    repository that a program could have made there. One that leads anywhere
    else than to the project's own repository is asked nothing by the daemon.
    Your own git goes by it: look at that file before you use git in the lane.
  - To have the lanes on another disk, mount a folder of that disk at `.lanes`
    (`mount --bind`) instead of linking to it.
  - Where `.git/hooks` is a link, agents and commands only read the repository.
    Hooks you keep in the project itself are any program's to change that may
    change the project, whether by a link or by `core.hooksPath`.
- **A person's own git is not told where the repository is,** as the daemon's
  is. `.git/commondir` says it, and is made and held as a program is started.
  With it git passes over `core.worktree` and `core.bare`; a repository that
  sets either, or whose settings cannot be read, is only read behind a wall
  instead.
- **A project whose folder is no repository of its own is given none by what
  runs in it** (card 1896). Whoever writes a repository's settings can have git
  run a command, and the daemon asks git with no wall. So the wall shows a
  command, a service, a terminal and an agent an empty `.git`, only to read.
  - A person makes the repository once, with `git init` in the project's folder,
    in a terminal of the machine. It is heard with no restart, and the next
    command commits in it. What was running still sees none until it is started
    again.
  - A step that failed for it says so in its log, with what to do
    (`hosting::without`). It is known by what the command printed: the project's
    `.git`, or that there is no repository. A service and a terminal say it as
    they start.
  - The empty `.git` stays in the project's folder. It is no repository to
    anything that asks (`kernel::git::is_repository`): one has a `HEAD`, or is a
    worktree or a submodule, whose `.git` is a file.
  - Where that folder cannot be made, the whole project is only there to read,
    and the log says why.
  - A command may make or clone a repository in a folder inside the project, in
    its scratch folder, and in the home of a step with no project.
  - It does not hold a command with no wall: the owner's, where the project's
    setting says `wall = "off"` or no wall can be held, and everybody's under
    `--walls off`. What such a command makes there, the daemon goes by.
- **A repository inside a project is not looked into by the daemon's git** (card
  1893): a submodule, or one that an agent or a command made in a folder there.
  Its settings are whoever made it's, and git run in it goes by them
  (`agents.md`, *Repositories and keys*).
  - Your own git does look into it. `git status` in a lane is enough, and so are
    most editors that show what changed. Before you use git in a lane that holds
    one you did not make, read its `.git/config`, or take its `.git` away.
  - The daemon does not fetch, push or check out submodules with the project,
    whatever your settings say. Push a submodule's commits yourself, and update
    it in the project's folder (`git submodule update`) after a merge moved it.
  - It says that a submodule is at another commit, and no longer that files in
    it were changed and not committed.
  - A project that was cloned in part (`git clone --filter`) and has a submodule
    checked out is merged with nothing fetched. A merge that lacks a file stops
    and says so: merge that one yourself, or clone the project whole.
  - Git older than 2.45 cannot be told to fetch nothing as it merges. `mw status`
    says so in a line where git here is older, or did not say which it is.
    - It holds there too. What would be merged, replayed or taken back in a
      worktree that holds such a repository is done in a checkout beside it.
    - A merge that conflicts there is not left for the agent to put right. The
      card is left for a person, and what is said names the git that is needed.
    - Then install git 2.45 or newer and start the daemon again. Or, once the
      submodule's commits are pushed, empty its folder in the worktree, leave the
      folder there, and merge again. Where git keeps something of it among its own
      files, what is said names that folder too: take it away.
    - A worktree that holds none is merged in as with any other git.
  - **What else writes in the worktree at that moment is a limit** (card 1927
    closes it). The daemon looks for such repositories, and then asks git. One
    that is put there or recorded in between, or a `.gitmodules` changed in
    between, can still have git look into it. That is so as a card's work is
    kept, and as something is merged in its worktree.
    - An agent behind a wall cannot: its program is ended before either, with all
      it started. An agent with no wall can, and so can a service, a command or a
      terminal of the project that runs in the worktree.
    - So run no service of a project you do not trust in a card's worktree, and
      keep its agents behind their walls.
- **What one turn leaves in the repository does not say what the next is shown**
  (card 1973). An agent on `git: commit` writes its worktree's `HEAD`, and the
  folder of the branch that named was shown to the next turn to change. With `..`
  in the name, or a link among the branches, that was any folder of the person's.
  With `ref: refs/heads/main` it was every branch, the project's own among them.
  - The branch's name comes from the factory: from `.git/lanes/<item>`, else from
    the settings, else `lane/<item>`. No program behind a wall may write any of the
    three, but one that works with no wall may.
  - That folder, its `logs`, `objects` and the worktree's own part are shown by
    their own names. With a link anywhere on the way the repository is only read.
    A person's link cannot be told from a program's, so theirs stops it too.
  - A name in the settings that git would have to read, such as one in quotation
    marks, is not guessed at. The repository is only read, and it is said how to
    write the name.
  - **A branch with no folder in its name is a limit.** A template may call one
    `card-12`. Its folder is `refs/heads`, so its agent can move every branch of the
    project. Have a template name a folder: `card/12`.
  - **Other cards' branches are a limit too.** The folder shown is `refs/heads/lane`,
    where every card's branch is. An agent on `commit` can move those, and a review
    by agents doesn't name the commit it looked at. mythwright-1978 has it.
  - Something else put in a place between the look and the wall has the wall not
    made. The factory's own git that only reads has no wall and goes by the path:
    a link put in the place of a worktree's `.git` after the look is still
    followed by it, at that very moment.
- **Behind its wall the daemon's git writes in no file outside the repository**
  (card 1894). Git keeps files of its own in `.git` and in each worktree's part of
  it, and follows a link there. Whatever may commit may write there too.
  - **A git that writes is started behind a wall of its own**
    (`hosting::written`), but for those said below. It reads the whole device, and
    may change only the repository and the folder it works in. The settings, the
    hooks and the other worktrees are only there to read. A link put there while
    git runs leads it nowhere else.
  - That wall is made by the door every wall is
    (`Walls::held_over_the_device`, by `Walls::held_as`). A link put in the place
    of the worktree, its part or the repository, before the start or as the wall is
    made, has git not asked, and the step says so. Raced for real, 4,500 starts
    changed nothing outside (29 December 2026).
  - **The places git writes are looked at just before.** A link where git keeps a
    file of its own is taken away, and the work goes on. The step's log says
    where, and the card does (`place.unlinked`).
  - A link that a person may have made is left, and git is not asked: `objects`,
    `refs`, `logs`, `rr-cache`, `packed-refs`, `shallow` and a worktree's
    `index`. The step fails with what to do. To keep such a folder on another
    disk, mount it there (`mount --bind`) and do not link it. A repository kept
    elsewhere as a whole (`--separate-git-dir`) is no way round: a program behind
    its wall is not shown it, and cannot commit.
  - `.git/worktrees` is looked at the same way, and so is the part in it that git
    would write in or take away: that of the worktree it is asked in, or that a
    `worktree` command names, and every part for a `prune` and for git's upkeep.
    Git empties the folder such a link leads to as it takes the part away.
    - A disk is not mounted for one part. Its folder is put back in its place.
      Where that is gone, the worktree and the link are both taken away, and the
      factory makes a card's worktree again on its branch.
  - A project whose `.git` itself is a link is read as ever, and nothing is written
    there, wherever git is asked (card 1957). A worktree's own `.git` is a file that
    may name where the link leads, so the project's is looked at too.
    - The step says to put the folder itself in its place, and then to run
      `git worktree repair` in the project: a worktree made meanwhile still names
      the old place. While the link is there, that command refuses.
  - A `.git` file that names a link to the repository's folder is refused too, in
    the project and in its worktrees. The step says the line the file is to have.
    `git worktree repair` does not help there: git takes such a file for right.
    - A project that is itself a worktree of another repository, and whose file
      names the folder itself, goes on where that repository's `.git` is a link.
  - **Three things have the look alone**, and no wall:
    - a fetch, a pull or a push, since your ssh and what keeps your passwords
      write in your home;
    - a commit that your settings have signed (`commit.gpgSign`), also one made by
      a merge, a rebase, a revert or a cherry-pick, since what signs may have to
      start a program that writes there;
    - any git where the system holds no such wall, or under `--walls off`.
  - **A system may hold an agent's wall and not this one.** This one shows every
    mount of the device only to read. bubblewrap from 0.12.0 on starts nothing
    where one of them cannot be made so. It is tried as the daemon starts, by
    trying and by no version (`hosting::written::can`). `mw status` says when the
    daemon's git has no wall, and why, and so does a step's log.
  - **It is tried again where a git was refused its wall**
    (`hosting::written::never_asked`, card 1954): a disk mounted since the start
    can be one that cannot be shown so. This trial gives nothing of the
    repository to be changed.
    - It holds: something in the repository was in the way. Where that is a link
      which is still there, the step names it and what has to be in its place.
      Otherwise the step says to ask again.
    - The holder says that a mount cannot be shown only to read: that is kept,
      and `mw status` says it with the mount. The git that met it fails once and
      says why. What is asked after it has the look alone, until the factory is
      started again without that mount.
    - It fails for anything else: nothing is kept, and git is not asked. **A
      program at work must not be able to take git's wall away.** It could use up
      what the system allows, or move the folder a mount is in just then. So only
      a refusal that is the system's own counts, by its words, and none for a
      mount in the project or its repository. The step says to ask again, and to
      start the factory again where that does not help.
    - **A mount elsewhere that an agent may change is a limit** (card 1968 mends
      it). One in another project's folder, or in a folder that a slot names for
      its agent to change, does count, and an agent there might bring such a
      refusal about at the right moment.
    - No real mount was played (29 December 2026): a holder that refuses stood in.
      Where a holder says it in words not known here, nothing is kept.
  - **With the look alone, what still runs at that moment is a limit.** It can put
    a link back between the look and git, and have git write in a file outside.
    So it is of a folder in `objects` or `refs`: a link that was seen there is
    refused, and one put there after the look is not seen.
    - A card's own agent cannot once its turn is over: its program is ended
      first, with all it started.
    - **Two that are behind a wall of their own still can**: an agent with
      `git: write` at work in the project's own folder; and, on a system that
      holds an agent's wall and not this one, whatever of the project may write in
      its repository, as any git here writes.
    - A command, a service or a terminal of the project that may commit can as
      the first can.
    - So let none of a project you do not trust run while it is fetched or
      pushed, or while your signed commits are made. Where `mw status` says that
      git has no wall, let none run while a card is kept or merged.
    - What runs with no wall can write your files by itself, and nothing here
      holds it.
  - Behind the wall, such a program can still make that git fail, or have it write
    elsewhere in the same repository.
  - Your own filters and merge drivers run behind that wall too. One that writes
    outside the repository, such as a store of large files kept in another folder,
    is refused with `Read-only file system`.
    - What to set instead is said after git's own words: in the step's error, or
      in its log where git ended well. Keep its store in the repository.
  - **A file that a filter was to change, and could not, is not committed as it
    is**, whatever the filter failed for, with the wall and with the look alone.
    Git by itself goes on there, and a secret the filter takes out would be in
    the history (`kernel::git::filtered`, card 1956).
    - Each git of the daemon's that takes files in is told that a filter is
      `required`, where the settings do not say. It is so for a card's work, a
      new project's first commit and the application project. What else takes
      files in is named in `takes_in`.
    - Git has to stop by itself. Looked at afterwards the file is in the index as
      it is, and the next try commits it: git asks no filter of a file it takes
      for unchanged.
    - The step fails, and the card is left for a person and not given back to its
      agent, since which way on it is to be is theirs to say. There are three:
      mend the filter, take it out of `.gitattributes`, or set
      `required = false`.
    - Where the settings say `required = false`, git goes on without the filter,
      and a wall's refusal is said in the step's log alone.
    - A filter with a `smudge` and no `clean` is left alone. One run as a
      `process` cannot be told from outside to work only on the way out, and
      stops too: such a one needs `required = false`.
  - **What an agent's own git took in is asked about before a card is kept**
    (`Place::all_went_through` in `places`, card 1964). That git runs behind the
    agent's wall and may have gone on without the filter; the daemon's then finds
    the file unchanged.
    - Each file the card changed that names a filter is worked out again
      (`git hash-object`), also where nothing is left to commit. Where the filter
      fails there, the card stops with the three ways above.
    - A filter that encrypts comes out different each time. So a file counts as
      unfiltered only where it is what git makes of it with that filter off.
    - One that is only put forward is put forward again through its filter, and
      the card goes on.
    - One that a commit of the branch has as it is stops the card with the file,
      the filter and the commit. The factory rewrites no commit: a person writes
      that one again, or begins the branch anew.
    - The branch's last commit is asked about by itself for that. Git looks again
      into a file written in the same moment as its index, and may by then have
      put it forward filtered over the commit that has it as it is.
    - **A filter that `.gitattributes` names and the settings do not have stops
      the card too.** Git by itself takes such a name for none. A new project's
      first commit and the application project are not asked about it.
    - A merge or a rebase puts each side through its filters again only where
      `merge.renormalize` is on. The filters are required of it there alone,
      since a required filter also stops git where its `smudge` fails. A rebase is
      then made beside the card's worktree, as git cannot take back one that
      stops midway.
    - **What is left:** an older commit of the branch that has the file as it was,
      where the file was changed again later. Only what the branch comes to is
      asked about. A file left out of the worktree (a sparse checkout) is not
      asked about either.
  - A merge in a project that was cloned in part fetches what it lacks behind the
    wall. Where your ssh has to write in your home for that, it fails: fetch the
    project first, or clone it whole.
  - Your own git is not held. Before you commit in a card's worktree by hand, look
    for links in its part of `.git/worktrees`.
  - Two gits are asked with neither: the first commit of a project the factory
    has just made, before anything runs in it, and `worktree repair` once a
    project's folder was moved, which writes only what a wall holds anyway
    (`projects`).
  - It costs some 40 ms for each git that writes: a commit takes 46 ms and not 4
    (measured 29 December 2026, a debug build). Three holders each lay the whole
    device.
- **What still runs with no wall** (from a clean environment all the same,
  below): the factory's own upkeep (`system`),
  which runs what the program says and nothing a project wrote; the
  daemon's git where it only reads, and the few that write without one, said
  above (`kernel::git`, no hooks, no `fsmonitor`); a package's own
  program for its declared actions (`extensions::performed`); an agent
  told `--no-wall`; the owner's commands where their project's setting
  says `wall = "off"` or no wall can be held; everybody's under `--walls
  off`. Where the owner's runs with none by the setting or for want of a
  wall, the step's log says so.
- **A service** keeps its wall in its spec (`ServiceSpec::walled`), and is
  started behind it every time, its health check too.
- **What a command is handed** (card 1182): never the daemon's own
  environment, walled or not, whoever it is for (the factory's own
  included). Whoever started the daemon may have kept a session's token in
  their shell, and it reached every service, step and build run with no
  wall. A program started for a project (`proc::Launch`: every `shell`
  step, so a pipeline's, a fleet's, a deploy's build and a builder's; every
  service; a hub's step on this device) and a service's health check start
  from a clean environment: behind a wall `Held::dress`, with none
  `proc::clean` (`hosting::clean_env`: what any program needs to run at
  all, `SystemRoot` and the rest on Windows, `wall::INHERITED`, the `XDG_`
  folders and the toolchains' variables, places and never a credential).
  Then what the application tells it (`proc::dress`: `FACTORY_CLI`,
  `FACTORY_URL`, `FACTORY_PROFILE`), and then exactly what its step and
  its environment hand it: the variables its blueprint says, `FACTORY_ENVIRONMENT`
  and the secrets it names. A step's `clear_env` is still the almost empty
  one (`cleared_env`). A page's block of code clears its own (`ran`).
  What a program needs beyond that its environment hands it, as a
  variable or a secret. Agents' programs keep their own rule (`agents.md`).
  A package's own program for its declared actions (`extensions::performed`,
  card 1188) starts from the same clean environment, then what the
  application tells it and what its step hands it (the key the factory
  keeps), and of the daemon's own environment only the variables its
  manifest declares (`variables`, read in `extensions::variables`, kept by
  `hosting::clean_keeping`), said where the package is added and listed: a
  package somebody else wrote does not receive every secret of whoever
  installed it. A name the application sets itself, or one that names no
  variable, is refused as the manifest is read. Its sign-in kept in its own
  folder under the home still works, since `HOME` is kept. Every
  place the program starts another is listed, with whom it is for, by the
  hosting suite's `spawned.rs`: a new one fails there until it is said;
  the API suite's `cleanstart.rs` plants a variable in the daemon's
  environment and finds it in nothing a project's step, pipeline,
  service, health check or builder is handed.
- **Where no wall can be held** (no `bwrap`, a system that refuses one;
  Windows and macOS always): the owner's command runs with none, as the
  owner chose to run the factory there, and its log says so; a command for
  anybody else is not started, and the step fails with `fenced::refused`'s
  sentence, which says that only the owner runs commands with none and
  that `mw up --walls off` runs everybody's in the open. `--walls off` is
  the owner's choice and walls nothing (`mw status` says so; no step's
  log does).
- **Who holds `shell`.** The owner, by their role. Not a member
  (`MEMBER_SCOPES`): a fleet's `command`, `after`, `gates` and a pipeline
  row's `with` take `shell`, and are run by whoever applied the fleet,
  often the owner: behind the wall since card 759, but a member holding
  `shell` could have the owner's fleet run their command, and show it
  more of the machine (the project's `command-wall` setting). So it is
  given by name (`mw give <email> shell`, which takes `elevated:grant`),
  to somebody trusted with that. A key holds it only asked for by name. A member's key made before
  this held it as members did; the identity step 7 takes it away from every
  key of an account that is not the owner and was not given it (what a
  group gives is not looked at: such a person makes a key again).
- **Tests**: the API suite's `fenced.rs` (a member's step and pipeline,
  the owner's step, a key made with no scopes, a factory where no wall can
  be held) and `ownwalled.rs` (the owner's step and pipeline, a toolchain
  found, what the setting adds and refuses, `wall = "off"` said by the
  owner and by a member, the owner's step where no wall can be held); the
  other suites hold no walls (`Walls::Open` in each rig).

## Local place keys

A signed-in person's Allow gives a local program a key for one project, channel or card. Only the local place route accepts it, outside ordinary sign-in. Like an invitation made in a person's session, it stands if that person's rights change.

Allow names the agent on its project alone. It joins no workspace, including those created later, even when the owner approves. A later invitation keeps that limit.

A new invitation, stopping or removing the agent, its own `leave`, or putting its project in the Trash ends the key permanently. Moving it to another project or to none ends the key in the same write, even if it later returns. Trashing its channel or card suspends the key until restoration. Deleting either for good ends the key.

Only the agent itself, or whoever may change agents and opens its project, changes, moves, stops, removes or invites again an agent from outside. Anybody else is answered as for a name that is nobody's. What changes its slot or ends its place asks it under the routes, holding the turn at choosing (`agents::external::may_change`), and a new door that does so asks it there. `hears`, `role`, `program` and `grace` are asked at the route alone. The factory stopping or forgetting an agent by itself asks nothing (`Agents::deactivate`, `forget_project`).

A route that changes, stops or tries an agent asks for the right first (`agents:write`), and then whether the agent may be seen (`visible_slot` in `agented.rs`). One that is hidden and one that is not there are refused by the same line. In any other order the status, or a sentence said on the way, tells somebody that a hidden agent exists. Reading what an agent is at (`working`) or its turns goes the same way for every agent; the turns of a hidden one are listed as a missing one's are.

The three routes that add an agent (`POST /api/agents`, `POST /api/channels/{id}/agents` and `POST /api/agent/invite`) ask the right first too, and then whether an agent of that name may be seen (`visible_if_there`, beside `visible_slot`). Only then do they ask about its project and groups, since those refusals name projects and people. Inviting says that an agent is one the factory starts only after that as well, so a hidden one is refused alike, whichever sort it is. A hidden agent's name is refused as not found, where a name nobody has is added. So adding still says that a name is taken, since names are the whole factory's, and says nothing else of the agent. `setup::byhand::add` and `Agents::invite` ask both again, for whoever else calls them.

Each of an agent's turns is shown only to whoever opens the project it was asked for, also once the agent was moved or taken away, and to anybody else it is not there (`agents::kept::opened`). Its list of turns, what it has in hand, what it is at (`working`) and stopping a turn all ask that. An agent not shown to whoever asks is to its list of turns as a name nobody has.

A turn of no project goes by the channel it was asked in: it is there for whoever reads that channel, and once the channel is gone, for whoever opens every project. That is asked by the channel's id, which a turn keeps: an older turn that keeps a name is there only for whoever opens every project, since another channel may have the name by now. One asked in no channel goes by its agent, and once that is gone it takes opening every project. One of a channel kept to its members also goes by its agent, and is without its words to somebody who does not read the channel.

A turn that is not there for somebody is not theirs to stop. `POST /api/turns/{id}/stop` answers "there is no turn", as for an id nobody has, before it says anything of rights or of the turn having ended.

The names of projects are the whole factory's too. Making a project, or calling one something else, says to whoever does not open the project that has the name only that it is taken (`projects::created::only_taken`). Its id, its maker and that the name is an id it had are said to whoever opens it. The `projects` crate asks it of whoever does it, so a loan of scopes changes nothing of it.

What is kept for a project that was taken away is given to nobody by its name. Its id and its folder make no other project while it is in the Trash, whoever asks. That it is there is said to whoever opens everything; anybody else is told only that the name is taken. A folder left on the disk is taken up only with `admin`, by a name as by a path. A door that gives a project an id or a folder goes through `Projects::create_given`, or asks `projects::claimed` itself.

An id does not say whose something in the Trash is where two projects have had it. There, who opens the id decides nothing, and only whoever opens everything is shown it (`projects::Twice::others`). Anything new that asks who may see an entry of the Trash asks that too.

## Keys

- What a key is for, how a service carries it and what each route takes
  is written for an outside reader in [docs/api.md](../api.md) and
  [docs/api/routes.md](../api/routes.md). A route added or changed in
  what it takes is changed there too; the API suite's `routed.rs` fails
  on a route served and not written down.
- A key made with no scopes holds its maker's at rest but `shell`
  (`Principal::unasked`, `kernel::principal::ASKED_BY_NAME`): a key that
  runs commands is made asking for `shell` by name. A test that wants a
  member's key asks for `MEMBER_SCOPES`.
- An agent let in by an invitation made with a key goes with the key, as a
  key made with it does: its credential keeps the key (`made_with`), and an
  invitation that waits is taken away in the same write (card 1517). One let
  in before that was kept names no key and is left.
- A withdrawn key stops what it applied (`people::keys`, then
  `Engine::applied_with` and `stop_withdrawn`) unless told to leave it
  (`leave`; `?leave=true`, `--leave`), and withdraws every key made with
  it, all the way down, in the same write (`made_with`). A rolled key
  keeps its id and scopes, so what it applied goes on.
- What runs with a key's authority is found by `Principal::key` and
  nothing else: something new that keeps a key's authority for later
  keeps the key's id in its principal, or a withdrawal will not find it.
- Who may withdraw or roll a key is `people::keys::theirs` (the key's
  maker, `admin`, or a key rolling itself), not the route.
- `actor.holds` answers for the actor it is given, so the actor must say
  who acted with what. A card moved, added or changed with a key names
  the key (`api::state::Said`, `Board::move_said`, `Board::add_said`,
  `update_said`; `by` on `board.item.*`), and so does a comment on a
  record (`Records::comment`, `source.actor` and `by`), because a key may
  hold less than its account. This holds for the board's routes, the
  command line with a key's token, and the bot acting for a message sent
  with a key (`Said` uses `Principal::key`). Removing a card, and
  anything else a key does to a non-card record, still names the account.
  A blueprint step names whoever applied it; an agent's own credential is
  not a key and names the agent. Before a blueprint calls `actor.holds`
  on another kind of event, the route that emits it must name the key
  too.

## Events from outside and callers

- How a service says an event, with a key or as a caller, is written for
  it in [docs/api.md](../api.md), *Saying events from outside*.

- An event emitted from outside (`api::routes::outside`) needs a key with
  `emit:<topic>`, and never one of the system's own topics. A key in an
  address (`/in/<key>/<topic>`) is accepted only if emitting events is
  all it holds: addresses end up in logs.
- A caller (`/in/<name>`, `people::callers`, offered as `api::callers`)
  is let in by its signature and nothing else, checked over the bytes as
  they arrived, before anything is parsed, with the `hmac` crate. A
  caller description whose signature would not cover the body, or that
  reads an unsigned time, is refused when it is configured
  (`Caller::refused`); never loosen the check itself.
- Whose a call is, is the caller's `project`, which only `admin` says, and
  only for a project they open. The route puts it in `event.data.project`
  (`Of::placed`), where the journal and the runner read whose an event is.
- What the service wrote as `project` moves to `event.data.sent.project`, and
  decides nothing. Only a caller of no project may have its body name one.
- A caller keeps its project's id and when that project was made
  (`project_made`). An id change is followed (`folders::renamed::kept`), and
  a new project under an old id is another one.
- A call of a project in the Trash, or deleted, is taken and says `@` with no
  place. Only whoever opens every project hears that.
- `caller.set` does not say the project: more may hear it than may read
  callers. An owner is told once of callers with no project
  (`conducting::unplaced`), in words that name none of them.
- A signed call that was taken is kept in the write that says its event
  (`Journal::emit_once`, the journal's table `taken_once`), in whichever
  journal keeps that event. So it is known again after a restart (card 1555).
  Every journal is asked, since the caller's project may have changed between.
- It is kept until its signature stops being good: `within` after it was
  signed, not after it came. Nothing else lets it go, neither how many came
  after it nor its caller described again. It goes as the next call is
  taken, or within the hour (`journal::housekept`).
- `within` is a day at most. Made longer, what was too old by then stays
  so (`Caller::not_before`), since nothing remembers it any more.
- Two callers are never checked with one secret, by one name or two. A
  signature does not cover whom it was sent to, so each would take the
  other's calls. The second is refused as it is described.
- A service that sends again with a new signature is not known by this:
  that takes the service's own id of what it sends, which is not built.
- Who emitted an event is `source.actor` (`user:`, `key:<id>`,
  `caller:<name>`), set by the route and never by what was sent. A key is
  named by its id, since its name is chosen by its maker.
- A project's telemetry key (`otel-<project>`) holds its three
  `otel.<signal>.<project>` topics and sends as any service. A service key
  (card 1121, `resources::servicekeys`) holds the same three narrowed to one
  `service.name` (`emit:otel.spans.shop/checkout`): a topic has no `/`, so it
  says nothing through `/api/emit`, and the OTLP route takes it only where
  every item a request keeps says that service, refusing the whole request
  otherwise (403). What it holds is what says it is one, kept nowhere else,
  so it cannot be found unnarrowed after a failed write. It is made only by
  a signed-in person holding the project's signals or the service's (a key
  holds no more than its maker), only while telemetry is on, and is
  withdrawn as any key is (`theirs`); telemetry switched off withdraws it
  with the project's key, and the project's key withdrawn leaves it. Its
  list (`GET /api/projects/{id}/telemetry`, `services`) is given to whoever
  may read the project, never a key.

## Fields, rows and deputies

- A table whose rows are written by what keeps it (`by_hand: false`,
  `typed::kept`) refuses a row added, changed or taken away by a person,
  an agent or a key, whatever else they hold: only what keeps it writes
  it. Mending a wrong one by hand (`?override=true`, `--override`) takes
  `columns`, which no agent holds unless somebody gave it that, and is
  recorded as whoever did it (`mended`, and their name on the line). A
  new path that writes a row goes through `Records::add`, `keep`,
  `write_also` or `removing`, which ask it (API suite `keptrows.rs`).
- Naming a record takes being able to read it (`Collections::may_name`,
  checked before `pointed` wherever a record is added or changed),
  because whatever reads the row follows the reference with its own
  authority. It is checked on what the write names, never on what a row
  already named, and answers the same whether or not the record exists.
  A new path that writes a record's fields checks it beside `may_set`
  (API suite `scoped.rs`).
- A field of pages (`of: ['@pages']`) names a page anywhere; naming one takes reading it
  (`Collections::may_name_page`, asked of each page newly named in `may_name`): a wiki's page as
  records are read, a library's document as its library and its file are (`may_read_path`). A page
  that is not there and one kept from the writer are refused in one sentence. The client says a page
  the reader may not read as a hidden page from the pages it was handed, and never asks for it by id
  (API suite `pagerelations.rs`).
- A field may say what setting it takes (`takes`, `fields::may_set`) or
  what setting one of its values takes (`takes: { on: shell }`,
  `Field::takes_of`, for a choice or a flag). Either is one scope or a
  list, all of which are checked (`studio::Takes`), and a refusal names
  every scope it takes and which are missing (`Takes::refused`). A value
  that is two things at once (a command or a secret's name) says both. A
  new path that writes fields checks it with the values. Re-declaring a
  table with less asked of a field takes each scope that was asked
  (`fields::still_guarded`).
- A list of scopes that something with more authority then gives to
  somebody says `takes: each` (`Field::takes_each`; `holds` of a fleet's
  `agents`). Whoever adds the record, or changes any cell of it, must
  hold every scope the list then says (`kernel::principal::covers`),
  checked against the whole record as written, because other cells (what
  an agent is told, how many there are) change what the scopes are used
  for. This matches `Agents::ensure`: an agent never has more than
  whoever changes it. A row that leaves the list unsaid is held to the
  table's `unsaid` (`AGENT_SCOPES` in `std/fleet`). Removing the word or
  widening `unsaid` on re-declaration takes `admin`. Never check one
  table's name in Rust instead.
- A table whose rows say what is done with another table's rows says
  `steers` (`Collections::steered`; `stages` steers `agents`). A row of
  it is added or changed only by whoever could write each row of the
  steered table as it stands (`fields::may_set` of each), at every way a
  record is written (`Collections::add`, `Records::update`, a card's
  change and move under the card's turn). Removing a row is not checked;
  re-declaring so it steers nothing takes `admin`. Tests: `scoped.rs`,
  the studio suite's `steered.rs`, `snapshots.rs`.
- A cell of an agent row that gives its program more says what that value
  takes (`permission: full` says `takes: { full: shell }`).
- A cell whose value lets something with more authority do more beside
  cells that say what that does says `stands` (`Field::stands`,
  `crates/typed/src/stood.rs`): while the record says that value, adding
  it or changing any cell of it takes what the value took, checked on the
  record as written in `fields::may_set`, so every door that writes cells
  asks it. In `std/fleet`: an agent's `wall`, `permission`, `reads`,
  `changes` and `secrets` (as `Agents::ensure` asks of anything said of
  such a slot; `outlives` and `web` it asks only on turning on, so they do
  not stand), a stage's `title` (`board:write`: a stage moves its cards as
  whoever applied the fleet) and `merge` (`projects:write`), and a
  segment's `command`, `with` and `record_to`. An ask shows such a scope as
  `Of::Standing`. Declaring a field again so that it does not stand takes
  holding what it took. Tests: API suite `deputised.rs`, `asked.rs`; the
  studio suite's `stood.rs`.
- A cell whose value becomes a param of a blueprint run as whoever
  applied the fleet is guarded at least as the param's own cell:
  `with` of `segments` takes `shell` and `secrets:use`, and may never set
  a cell of the row's own or what its stage says of itself (`fitted` in
  `deciding::segments`). An old `with` row is checked the next time it is
  written and refused when its card comes if it says what is not its own
  (`crates/api/tests/suite/steering.rs`). A cell that only names the
  blueprint a stage runs (`does`, `review`, `proposal`) takes what the
  row takes: a project's own blueprint runs only as somebody who may
  load it loaded it.
- A field may record who last wrote another field (`writer_of: <field>`,
  `fields::stamp`), written by the factory at the doors every write of a
  record's cells goes through (`Collections::add_numbered`,
  `Records::checked`, `Board::change`), as an actor (a key as itself),
  never by the writer; a change of it alone is refused. It lets something
  with more authority check whether the writer may have it act (the
  environment a triggers row runs its pipeline under). Such a field is
  `quiet` and `hidden`. Something new that writes a record's cells goes
  through one of those doors.
- A project's own blueprint runs only once somebody holding
  `blueprints:run`, and what it uses (`Engine::needs_of`), loaded it
  (`mw blueprint load --project`), or a file saved as
  `<product>/blueprints/<name>.js` was loaded as whoever follows the
  project's files (`crates/api/src/filed.rs`). Whoever loads, reads,
  tries, switches or takes one away opens the project too: the request
  says it in its query or its body, so the routes ask it first
  (`routes::behaved::held`) and answer as for a project that is not
  there. A kept version is there for whoever opens a project that runs
  it, ran it or first loaded it, and for everybody where the factory
  keeps it or ever ran it. To anybody else it is a version nobody has, in
  every list, count and refusal (`modules::known`). A test that changes it
  under a running instance loads it so and applies again with `take`; a
  file written with `std::fs` where nothing follows the files is not
  taken up. Something new that has an instance start another by name
  calls as that instance (`Engine::apply_within`, or `apply_from` with the
  step), never `Engine::apply`, which is somebody asking.
- Where a person or an agent names a version (`recipe@soup-1`) to begin
  it, the version is asked for them (card 1865). One that is not there
  for them is answered as one nobody has, in the same words, before
  anything else is said of it. `Behaviours::hidden_from` says it, and
  `Engine::hides` and `Engine::source_named_by` ask it. Every apply comes
  to one check, `Engine::may_name`, called in `apply_once`.
- What is begun by another way than an apply asks for itself: a
  comparison's `of` and each way (`comparisons::compared`), an
  environment's deploy (`deployed::deploys`), and what an agent activates
  (`agents::reacting::may_activate`). The settings a new project's setup
  shows leave a hidden version's out (`setup::usual::settings`).
- A row is begun later by the factory, which asks nobody, so the version
  is asked of whoever writes the row (`Collections::may_begin`), in the
  cells `typed::begins` lists. Settings files ask the same
  (`settings::named`). For somebody who does not open every project, a
  hidden version and one nobody has are refused alike. A new cell that
  names a blueprint to begin says `offers: blueprints`, or is added to
  that list.
- What the points below say of a loaded text's step **narrows the hole and
  does not close it**, until mythwright-1805 is in. Such a step may still
  write a hidden name into a row, or give it to an agent (`record.set`,
  `agent.ensure`), and is asked nothing there. What begins it from the row
  is what ships, which is asked nothing either.
- A **step** that names a version is asked by whose text it is of (card
  1892, `Names::Step` in `reach.rs`). A step of what ships names what a
  row or a setting says, whose writer was asked, and is asked nothing. A
  step of a text somebody loaded finds what both of these find, whoever it
  runs as (`Engine::finder`): somebody who opens the project its instance
  runs in and no other, and the one it runs as, by what they open now. The
  owner, the factory and a conductor are held to it too: a loaded text is
  not the factory's own.
- So a text loaded in one project cannot begin another project's version
  by its number, also where one person opens both, and also where a
  project's own copy of a shipped blueprint takes the number from a row.
  Load that version in the project that uses it. The refusal says only
  that there is no such blueprint, never this.
- **What that stops is listed for the owner alone** (card 1918, `api`'s
  `stopped`, `mw blueprint list --stopped`). `Conducting::owners` refuses
  everybody else before anything is looked at, an elevated member, one who
  holds `admin` and a key of the owner's among them. Its words do not say
  whether there is anything on it.
- The line in the inbox (`update.left`) names nothing on the list and does
  not say how long it is, since a kind's `whom` may give it to somebody
  else. No event says any of it. A look is measured
  (`update.looked.blueprints`): that it ran, how long it took and whether it
  failed, for whoever holds `fleet:read`.
- **Its commands widen no more than they say.** Each makes the version
  current in the one project that is refused it, and then gives the name back
  what it found. The version stays there for that project alone, as one it
  ran (`modules`' `Rows::leaving`). Only for a process in no project are they
  the factory's, and the list says that everybody may then read that text.
- The list asks `Engine::refused_to` of each name it finds, which is what
  the step itself is asked. An action that newly begins a blueprint by a
  name goes in `modules::begins::BEGINS`; a cell that one more shipped
  blueprint begins goes in `conducting::stopped::takes`.
- What such a step asked for before and is under way goes on
  (`Engine::in_hand`): a step a stop cut short is let on to that very
  child, and begins nothing.
- `call`, `start`, `instance.start` and what is attached all come to
  `may_name`. An action that applies as somebody would (`Engine::apply`)
  asks for its step first, by `Engine::may_begin_for`: `project.set_up`,
  `project.begin`, `interview.start` and `compare.start`. A new action
  that begins a blueprint by a name it is handed does the same, or goes
  through `apply_within`.
- **A name with no version** hides nothing by itself (`Engine::hides`): it
  finds what the project it is begun in has. In the step's own project it
  goes on, there or not yet. `interview.start` and `project.begin` may
  begin it in another project, where that project's own comes first. So
  `may_begin_for` asks there of what is found, both what is to be begun
  and what is handed over, and refuses a name nobody has in the same words.
  What ships and what the factory keeps are found by their names alone.
- Where that project has its own copy of a blueprint that ships, a loaded
  text from outside is refused the name. The one that ships is not begun
  in its place, since the project chose its own. That one thing is told.
- A row left out so names nothing from then on (`given::may_begin`): what
  needs it would else be given only where the project runs it already.
- `call`, `start`, `instance.start`, `project.set_up` and `compare.start`
  begin only in the project of their step, whatever they are told.
- A setting may name blueprints too, which what takes it begins and asks
  nobody. Such a setting says `offers: "blueprints"` (`Setting::offers`):
  `activates` of `std/agent` and `std/role`, `review` and `proposal` of
  `std/fleet` and `std/arrangement`, `procedure` of `std/council`.
- One handed a row, or a list of them, whole says which cells of a row
  name some (`offers_in: ["does"]`, `Setting::offers_in`): a stage's `row`
  and `segments`, a fleet's first rows, the `rows` of `std/project`,
  `set_up` of `std/starter`, `test` of `std/contended`. What a row hands
  the blueprint it names (`with`) is read by that one's own marks, however
  deep (`Engine::named_in`).
- A word said there for something else is listed with the mark
  (`Setting::words`): `plan`, `work` and `review` in a stage's `does`,
  `usual` and `none` in `activates`. It is never looked up, so nothing is
  asked of it. A mark that leaves one out has it refused as no blueprint
  where it is handed over in another project.
- Each version named so is asked of whoever hands it, somebody or a step,
  before anything is made (`Engine::may_name_in`, `may_hand`). A
  comparison's way asks the same of its `with`, and so does a row of a
  table that has both cells, as it is written. A name that setting has
  already goes on. A setting that names a blueprint and has no mark is
  not asked; the shaped suite's `catalog.rs` lists those that have one.
- An agent is brought in by a text that may be a project's own, with more
  marked settings than the one that ships: `setup::byhand::add` asks what
  is newly said of all of them. What the agent activates is handed on with
  its source, since it was asked as it was written
  (`agents::reacting::activate`).
- A change somebody asks for and another approves is written as whoever
  asked, so what its cells name is asked of the asker twice: as it is
  asked, before anybody else's rights are (`told::Asks::ask`), and as it
  is approved (`Asks::decide`). A check of the row as the approver answers
  for the approver alone. Refused at the approval, the ask goes on waiting
  and can be declined.
- A settings file heard changed is applied as whoever follows the files
  (`settings::followed`), but nobody can say who saved it. So a version it
  newly names is asked for as of somebody who opens that project alone
  (`Principal::opening_alone`, `Records::from_the_folder`), though the
  owner follows the files. All else of the file is still the follower's.
  `mw settings apply` by hand asks whoever applies. A blueprint's own file
  names no version as it is loaded; its steps are asked as they run.
- **What an event hands over** is asked of whoever said the event (card
  1917, `Engine::may_hand_said`). A pipeline asked for by hand
  (`pipeline.asked`) is handed settings by whoever asks, and what begins it
  is what ships, which is asked nothing. So `triggers.fired` asks them, by
  what they open now, before the run is due. One who is gone opens nothing.
  What the row says is not asked again, since its writer was.
- Where a step said the event, it is asked as that step is. One of a loaded
  text finds what its own project finds and what whoever it runs as opens,
  by the text its run began on. In another project a name with no version
  is asked there too. The event's `source` says the step, which nothing a
  sender writes can set.
- What an instance hears as its own (`scope: own`) is said by all it
  started too, the loaded texts among them. `std/pipeline` (11) begins a
  run by `pipeline.fired` only where it said that itself, or a pipeline
  could name what nobody was asked of. A shipped blueprint that begins what
  an event names does one of the two: it asks, or it looks who said it.
- What names a version already goes on, whoever has it begun: an instance
  that runs, a row or a setting written before, a row given back from the
  Trash. Such a door hands the apply its source, found by the factory
  (`Engine::source_written`). The factory's own programs are asked
  nothing.
- Tests: the API suite's `ownbegun.rs`, `ownstepped.rs` and `ownhanded.rs`, and the small
  suites of `runner` (`named.rs`, `ownstep.rs`), `behaviour`
  (`naming.rs`), `setup` (`ownstep.rs`), `comparisons` (`asked.rs`),
  `modules`, `studio` (`begins.rs`) and `told` (`names.rs`).

## A block's hidden tests

- A block's hidden tests (`ran::tested`, card 750) are kept beside its page (`code_tests`), never in
  its words, so the page's many doors (its record, revisions, history lines, events, live writing,
  search, a site, a document's file and repository) carry nothing of them. One door reads and writes
  them, `Ran::tests` and `set_tests`, which asks the right to change the page (`Ran::may_change`: a
  topic's as the topics' records are written, a document's as its project's files); `code.tests`
  says they changed and nothing of what they are. What is kept of a run is read by every reader of
  the page, so a run with them keeps what it printed with every line that shows a line of them
  hidden (`tested::hidden`), and its `code` is the block alone. A block run with tests somebody else
  kept is asked of once per text of them (`theirs`). They run in one program with the block, so code
  written to read its own file reads them: hidden from every door, not from the code run with them.
  API suite `hiddentests.rs`.

## What a blueprint's step does: the factory's bot

- What a blueprint's step does to a record is shown as the factory's
  bot, never as whoever applied it, who stays the event's actor and `by`:
  who holds what is unchanged. `board.add`, `record.add` and `rows.start`
  set `through` (`board::told_as`, `Board::add_through`), and the history
  line shows the bot's current name with the blueprint after it
  (`· via std/lane-round`; `viaOf` in the classic client's `src/journey.ts`). Wording is
  `kernel::worded::as_called`, applied when a line is written and again
  when a history is read.
- An event a step emits itself (`emit`) carries no `through`; the history
  keeper finds the blueprint from the emitting instance (`studio::through`,
  `Engine::running_in_hand`, else `runs::behaviour_kept`) without waiting.
  Checked by `lanes.rs` and the studio suite's `stepped.rs`.
- Where a step is told whose work it records (`wrote`, an agent's actor
  only), the event and line name the agent (`kernel::worded::from_what`).
  `wrote` grants nothing; shipped blueprints pass only what is known, never
  a guess. Tests: `wrote.rs`, `featured.rs`.
- What the bot did lately (`GET /api/system/speaker/history`,
  `routes/bot.rs`, `views/botdone.tsx`) is read from history lines a step
  wrote (`Collections::done_through`) and what the bot said under its
  current name (`Channels::said_by_the_bot`), each filtered by what the
  reader may read (`Collection::may_read`, `Channels::readable`); nothing
  is kept for it. Tests: `botdone.rs`, `kept.rs`.
- What the bot may do is a ceiling. It holds nothing of its own: a command
  runs as whoever sent the message, narrowed to the ceiling
  (`kernel::Principal::within`, in `answer` of `talk::bidden`). By default
  the ceiling is everything its commands reach (`commands::REACHES`). It
  is kept in the journal's `kv` (`speaker`/`holds`) and changed by
  `PUT /api/system/speaker/holds` (`Speaker::hold`) by `admin`, giving
  only what they hold, in one write emitting `channel.speaker_held`. A
  refusal for a scope the asker has and the ceiling lacks names the
  ceiling (`beyond`). What a blueprint says as the bot runs as whoever
  applied it and is not narrowed. A new route the bot calls adds its
  scopes to `REACHES`. Bots of `std/bot` take no commands and have no
  ceiling. Tests: `commanded.rs`, the classic client's `scripts/botdone.mjs`.
- A form of the command line's catalogue said to the bot (decision 0051)
  is held to the least of the poster, the most its mark reaches
  (`catalogue::Channel::reaches`) and the ceiling. `trash restore <id>`
  reaches `projects:read` and `projects:write`, for a project of the
  channel's workspace, which the restore route confirms (`trash::Only`).
  A workspace's switch only narrows, and is `admin`'s. Tests: `saidback.rs`.

## Private tables and who is told events

- A table may be private (`reads`, `studio::closed`), enforced at every
  way of reading. Something new that hands out a record calls
  `Collection::may_read`; a project file, `Projects::may_read_path`
  (follows links; `is_kept_from` is for listings). A new place a table
  keeps records as files is a case of `Collection::folder`.
- A table removed into the Trash whole (`trash::tabled`) is read by
  nothing while it is there: its row leaves `collections`, and every door
  to a row asks its table first, a search's hits included
  (`served::indexed::may_read`, which answers no for a table that is not
  there). It is listed in the Trash to whoever may read its rows (its
  `reads` kept on the Trash's row), said in `collection.removed` and
  `collection.restored` as taking what its rows take, and a table of its
  name refused to whoever may not read it in words that say nothing of it
  (`projects::trashed::not_trashed`). Removing it and giving it back take
  `projects:write`, `records:write`, `columns` and what changing its rows
  takes (`takes`).
- What is published is read as whoever will read it, never as whoever
  publishes it (card 911): a site (`design.publish`, `served::sites`, and
  the files handed to the command line) and a library written out as
  pages (`library.export`, `std/site`) are read as
  `Principal::public()`, which holds `PUBLIC_SCOPES` (reading what any
  member reads) and nothing a table, a field or a folder is kept private
  under, and as the publisher too: nobody publishes what they may not read
  themselves. A private table draws no records, a page of a private library
  and a file of a folder kept private are not written, a library kept
  private is not written out at all, and the answer names each the
  publisher may read in `left_out`. The design itself is the publisher's,
  and is what they publish. `docs.export` writes the program's own pages
  and reads nothing of a factory.
- A form (card 926; decisions 0001 and 0002) opens writing a row of a
  table, never reading it, to whoever its view's `senders` let in: a
  person in a session only (no key, however narrowed, nor an agent, a
  device or a caller), named by `members`, `user:<id>` or a `group:<id>`
  they are in, while whoever said so (`granted_by`) may change the table
  still; whoever may change the table sends it anyway. A send writes only
  what the form asks: an answer to any other field is refused and nothing
  is written. It goes through the add path past its gate
  (`studio::Records::added`), so `record.created` keeps to the table's
  `reads`, and `form.sent` is told to the sender alone; no answer says a
  row's id. Every miss (no such project, table or form, not shared, not
  theirs, broken since it was saved, a lapsed leave) is one sentence and
  one status (`forms::not_here`). Which form it is, who may send it and
  who let them in are never read from what is sent or declared, and left
  out of what a table type writes. What a sender sent (card 1028, F9,
  `forms::sent`) is read from their own `form.sent`, kept to them alone
  (`member:own:<actor>`) and asked of `Journal::may_tell` as the stream
  asks it, never from the rows: through the form's own
  door, a miss the one sentence, and only the asker's own sends, so the
  owner and whoever may change the table read nobody else's there, as
  they are told nobody else's `form.sent` on the stream.
- A card's Waits on may name a card of another board (card 1079), whose
  id names its project: something new that hands out a board's rows hands
  them through `Collections::withheld` (`withheld_rows`, `Board::seen_by`,
  `list_for`, `get_for`), which takes out what the reader may not read and
  counts it (card 1119, *What a card waits on* in board.md).
- An event about a private record or file is emitted with
  `Source::taking`, and whatever hands an event to somebody calls
  `App::may_hear` or `Engine::hears`, never the topic alone. What an event
  takes is decided in one place, `Journal::may_tell`
  (`crates/journal/src/told.rs`): a scope, or `member:<what>` for
  something kept to its members, which no scope holds, `*` included
  (`kernel::principal::covers`), answered by what was installed
  (`Journal::members_with`, or `members_from`); nobody is told where
  nothing was installed.
- A run keeps the whole event that triggered it and what each step
  returned, so a run leaves the daemon only through `api::handed`: whole
  to whoever may be told that event, otherwise without the event's data,
  outputs and failure reasons (`kept_from`), its step logs refused as for
  a missing run. A step still in hand keeps its whole decision, `with`
  included (a prompt, what it read of the event), which is what it is
  taken up as after a stop; to such a reader it is cut to its key and
  action, as every step is once it has ended (`runs::asked::key_and_action`;
  card 906, `toldinhand.rs`).
- A run handed whole is handed without the place of a project's file, or the
  name of a channel's document, that an event it kept from before says: what set
  it off and what a `wait` heard are put through
  `studio::attachments::unnamed`, as the event routes do, for every reader
  (`runs::handed::retold`). The rows are not written again.
- A run of a pipeline that fills a table (`std/fill`) keeps the rows it
  wrote (its diff, the row its key named), and one of a file connected
  (`std/connect`) what it read of the file and the agent's proposal. Such
  a run is whole only to whoever may also read the table it fills
  (`settings::fills::reads_rounds`), or, for a file, whoever opens its
  project and may read the file, and of them the person who asked and whoever
  may read records and the table made of it (`sources::reads_whole`; a key of
  the asker that may not read the file is not the asker): `Inner::tells_of` asks both, so a public
  event that set a round off tells nobody what went into a private table.
  The Pipelines page (`/api/fills`) says a round's counts, what it left
  out and why it failed by the same two questions, and a connect is
  neither listed nor shown (`/api/connect`) to whoever may not read it.
  A round of a file kept in sync (card 821) is an instance of
  `std/connect` too, of the file's path, so the same rule holds of what it
  read, planned, wrote and took away, and of the rows it lists waiting
  past its guard; where the table is kept private its windows' events and
  its run say counts and ids alone.
  `/pipelines/ran` says of each run only its id, how it went and when,
  and `/pipelines/begun` only the id of a run `tells_of` lets the reader
  read, both to `blueprints:read`.
- **A run, by where its steps acted** (card 1076, P2; decision 0031). A
  run whose steps said something or asked an agent in a channel kept to its
  members, or wrote or read rows of a table kept private (`reads`), is
  whole only to whoever reads each such channel and table, beside the two
  questions above, whatever blueprint it is of and however public what set
  it off was; anybody else is handed it as a run kept from them. A step
  acted where it ended well, is in hand or gave something however it
  ended; one refused before it gave anything acted nowhere, so whoever
  applied it still reads why. Where they acted is read from each step's
  decision (`channel`, `thread` as
  `channel:<id>` or `thread:<message>`, the latter's channel read once a
  list, `collection` and `project`, the instance's where none is said) and
  from what a step gave (a row's `project` and `collection`, a message's
  `channel`, each beside an `id`): `runs::handed::places`. A step that has ended keeps those names whole in
  its row however little of what it was handed is kept, nought included
  (`runs::received::ACTED_IN`): they are names, never what was said or
  written. A run listed comes without its steps, so where they acted is
  read for the whole list at once, one read for each instance's runs
  (`Engine::places`, `runs::actedin`), with what an instance that keeps
  nothing as it goes holds not yet written, and a packed run read whole.
  A council's session that writes its ballots is held so, and so is a
  blueprint of anybody's own (`balloted.rs`). A channel named to a step
  by its name is known by the message the step says it said there, which
  gives its channel's id (`channel.post`, found again after a stop too).
- **A run, by what its steps waited for** (card 1845). A `wait` with an
  `event` gives the whole event it heard, heard as whoever applied the
  blueprint. So a run is whole only to whoever may be told each such event
  (`App::may_hear`), beside the questions above; anybody else is handed it as
  a run kept from them. One that timed out heard nothing and is kept from
  nobody by it. An event that cannot be read is not taken for nothing heard:
  its run is kept from everybody, the owner elevated too (`Places::unread`).
  Its words are in the steps, and nothing says whose they are.
  - `runs::handed::places` finds what was heard: by the step's action, in
    each output of a `wait` done for a list, and among the decisions done for
    each of a list (`each`), where it goes by what only a wait gives. Another
    action's own field called `event` is that action's word, and is not asked.
  - A list of runs reads what such a step gave whole, and of any other step
    still only the names of its places (`Store::acted_in`).
  - What a blueprint hands on by its own words (its outputs, an event, a
    message, a row) is its applier's to have said, and so is what a wait for
    children (`ended`) gives of theirs. `toldwaited.rs` plays it.
  - A wait whose `where` cannot be tested of what it heard fails, and keeps
    no event by which its reader could be asked (card 1855). So its error
    names the event, by topic and number, and quotes neither the expression's
    own error, which may hold a word of it, nor the `where`.
- **A run whose steps cannot be read** (card 1855). A packed run whose part
  of the archive does not read back says neither where it acted nor what it
  heard. That is never taken for nothing (`Places::why`): it is kept from
  everybody, its owner too, and its logs with it.
  - Whoever may read the project's runs still reads why
    (`archived.unread`), alone and in a list. One such run marks itself
    alone, and the rest of the list is answered.
  - What is left of it (what it came to, why it failed, its logs) is shown to
    a person's session that is elevated now, holds every scope there is and
    opens everything (`Principal::holds_all`). Every scope, since which
    private tables it touched cannot be read either. What set it off is
    still asked.
  - That is the owner alone. A member may be given `elevated:read`, and opens
    no more by it. A key, an agent and a read asked inside another
    (`/together`) are never elevated.
  - What is left may hold words a step heard from somebody's own inbox, which
    elevation does not open otherwise. Nothing can tell once the steps cannot
    be read.
  - To the owner at rest the run says so in `once_elevated`, and its logs are
    refused in the elevate kind.
  - Nothing is deleted: once its part reads again, so does the run, whole.
- **A packed run in a list** (card 1869). Packing takes the data out of the
  event a run's row keeps, and that data says whose the event was.
  `Journal::whose` cannot answer from the row: it goes by the process that
  said the event, or by nothing.
  - So a packed run is judged by the event as its archive keeps it, which
    `Engine::places` has in hand and carries (`Places::event`). `api::handed`
    asks `Places::whole_for`, and never the row.
  - The answer of a list still says no more of that event than that there
    was one.
  - A list reads its rows first and its steps after. `Store::acted_in` reads
    each run's steps together with whether the run is there and not packed.
    One packed since is read from the archive. One deleted since says so
    (`Places::why`), and is kept as one whose steps cannot be read.
  - `packedtold.rs` plays the first of these over the routes, and the
    runner's `partgone.rs` the rest.
  - The rounds of a pipeline (`/api/fills`, card 1909) are held to this too.
    `settings::fills` hands those it shows, and no others, to one question
    (`fills::Told`, which is `handed::ToldRounds`). A page names the twenty
    latest and at most twenty that failed, and a window of its Runs holds
    200 at most.
  - Only the event is asked for there, not where the round's steps acted. A
    round whose part cannot be read is said to everybody as one that is kept:
    when it was and how it went. `packedrounds.rs` plays it.
  - Packed runs that are together in the archive are read from it once
    (`Store::acted_in_packed`). One that is not found so is read alone, which
    looks for it again and says why where it does not read.
- **Bringing an agent into a channel from a blueprint** (`channel.bring`,
  card 1076 P3) takes `agents:write` of whoever applied it, as the route
  that brings one in does (`Agents::bring_in`, `POST
  /api/channels/{id}/agents`), beside writing the channel; asked as it
  brings one in, so an applier without it is refused there in the words of
  `Principal::require` (`blind.rs`). Into a kept channel only an agent
  `may_be_in` lets in, never passed over in silence. A blind council's seat
  channels are kept to whoever applied it, the seat's agent and the
  project's conductor, which joins as it hands the ballot: no other seat's
  agent reads one by any door, turns' words, events, runs or search
  included, which `blind.rs` reads with a seat's own credential while it is
  at work.
- Every line of every crate but the runner's own (`runner`, `runs`)
  and of the desktop window that reads a run or a step's log from the
  runner (`engine.run(`, `engine.runs(`, `.recent_runs(`, `.wait_run(`,
  `.step_log(`, a run's type) hands it out through `handed::run` or
  `handed::runs` on that line, or is listed with why nothing of it
  leaves the daemon unasked (`READ_AND_NOT_HANDED_THERE` in
  `crates/api/tests/suite/told.rs`). The crates are read from `crates/`,
  so a new one is read without being named.
- What the runner emits about such a run (started, each step's start,
  end, failure, retry, skip, each log line, a failed hook, how it ended)
  takes what the triggering event took, through `RunCx::about`
  (`crates/runner/src/run.rs`), read once from the stored event
  (`run::took`, `run::Fired`), so a run resumed after a restart, or ended
  by a conductor, emits the same. `RunCx::source` and `ActionCx::source`
  take nothing and are for what a blueprint has its run emit (`emit`, an
  action's own event, what a step starts). A step on another device uses
  `ActionCx::about`. Something new the runner emits about a step or run
  uses `about`.
- Tests read the source for readings of `takes`, for runs handed out
  past `api::handed`, and for runner sources that take nothing, each
  against a list with reasons (`crates/api/tests/suite/told.rs`); the
  runner suite's `plays/handlers.rs` covers resumed and left runs, and the API
  suite's `filledkept.rs` and `connected.rs` a private table filled and a
  private file connected. What any other handler does with what it heard
  (a step's output of a private record it read for an open event) is its
  applier's to have said and is not checked.

## Members of a project's environments

- A project's environments, and each of them, may be kept to members
  (`environments::members`; `docs/working/projects.md`). Open by default.
  Kept, whoever is not a member is refused the page with a sentence and
  does not find a kept environment at all (answered as missing, left out
  of every list), and nothing is started under one for them, an agent's
  turn under one does not start, and an agent's instance reads nothing of
  it.
- Whoever holds `environments:secrets` manages them: sees every one and
  says who the members are, as they say its rules. Membership only keeps
  things from people and agents and gives nobody more than their scopes,
  so it is not `elevated:grant`, and the owner sees them by their role as
  they read tables kept private (*Elevated access*, deliberately not on
  the list).
- Not kept: the events of a kept environment (`project.environment.*`)
  name it, never with a value, to whoever may read the project, since what
  decides who is told (`Journal::members_with`) answers for kept channels
  alone.

## Views kept to whoever made them, and drafts

- A view of a table is shared or private (`typed::whose`). A private one is its owner's alone:
  whoever asks is handed only the views they see, by every route that hands a table out
  (`api::routes::views::seen`, `one`), a window of rows by a view they cannot see is refused as
  missing, and what says one was saved, renamed or taken away takes being its owner
  (`member:own:<actor>`), so nobody else hears even its name. Nobody's scope reaches another's
  private view, `admin` and the factory's owner included, and an agent's actor is never an owner.
  A name only somebody else's private view has is made free rather than refused (so is a name only
  private channels' heading has, *No two headings* in client-panels.md). Something new
  that hands a table out goes through `seen`.
- What somebody changed of a shared view and keeps to themselves (`people::drafted`) is a row of
  the factory's own, under their account, as their arrangement of the side panel is: handed to
  them alone, heard by them alone (`drafted.kept`), kept for a person only (an agent or a device
  keeps none). Keeping one takes reading the table; saving it for everybody takes what saving the
  view takes. Private means private from the factory's other people, not from whoever runs the
  machine: the data folder holds every view and draft.
- API suite `ownviews.rs`.

## Private notes on members

- A private note (`people::noted`, card 1279) is what a person or an agent keeps about a member, a
  person or an agent: one row of the factory's own `notes` per writer and member, the writer being
  `Principal::actor` of whoever asks (a key's maker for a key). No route names a writer: every one
  (`/api/notes`, `/api/notes/{member}`, `mw note`) answers the asker's own, so nobody's scope reaches
  another's note, `admin` and the factory's owner included, and the member is never told of it. One
  that is not kept and one that is somebody else's are answered alike (`note: null`, `nth: 0`), so a
  reader learns not even that one is there. Reading takes `notes:read`, keeping and clearing
  `notes:write`: a member holds both, an agent neither until it is given them.
- `note.kept` takes `member:own:<writer>` and carries the member and whether one is kept, never the
  words, so the journal, which keeps events for days and goes into a copy, holds none of them.
- Cleared, a note is deleted in the write and not put in the Trash: it is a field of the writer's
  own saved as typed, as a draft of a view is, and a Trash row would keep its words where the Trash's
  own rules, not the writer's alone, say who lists them. An agent taken away takes the notes it kept
  and those kept on it (`noted::forget_actor`, in the write that removes it). A copy of the factory
  keeps them, as it keeps accounts. Private means from the factory's other people, not from whoever
  runs the machine: the data folder holds them.
- API suite `privatenotes.rs`, CLI suite `privatenotes.rs`.

## Secrets

- The installation's secret (`<data>/installation.secret`) is in no
  event, log, error or copy. A key is derived from it for one purpose
  named in the derivation (`Own::derive`); a new use is a new purpose.
  What the factory keeps secret on disk (a blueprint's secrets, agents'
  sign-ins) is sealed with `Own::at_rest` (`link::kept`) under the name it
  is kept as; anything new that keeps a value a program is handed seals
  it the same way.
- A secret's value is in one file (`hosting::secrets`) and in the
  environment of a program as it is started (`Hosting::hand_over`), and
  nowhere else: not `ActionCx::env`, not a service's spec (which keeps the
  name), not an argument, event or error. A blueprint names one only in
  `env`, as `{ secret: <name> }` (`runs::model::secret_named`); the name may be an
  expression, and an empty name sets nothing. Something new that starts a
  program for a step reads `cx.secrets()` at the start and keeps nothing
  (a package's program too: `Hosting::dress_handed`). A step sent to
  another device carries names only (`RunCommand.secrets`); the device
  hands over what it keeps where it allows its hub (`secrets:use` and
  `shell`, checked in `Member::perform`).
- Output of a program handed a secret is written with the secret's name
  in its place, by one rule (`hosting::unsaid`), before it reaches disk.
  For a program whose output goes to files (`proc::Launch`, steps and
  services) the wrapper does it, reading the values from its own
  environment, never an argument (`Launch::handed`,
  `wrapped::Asked::unsay`). For output read over pipes (a package's
  program, git as a key) `Hosting::dress_handed` gives what to remove from
  each line. Something new that starts a program with something handed
  does one of the two and has a test that prints the value and searches
  every file. Where this program cannot say where it is, a program handed
  a secret is not started. A step handed a secret that leaves something
  holding its output is over only when that is.
- What a project's telemetry receives (card 1122, O8) is redacted as it
  is decoded, before any of it is an item, an event, a run or a row
  (`received::redact`): every value its environments keep is masked as
  `‹secret›` wherever it appears in a text (one shorter than 6 bytes is
  not sought), and bearer tokens, `Authorization` and `Cookie` headers by
  their keys, private key blocks, Luhn-checked card numbers and emails
  each as its mark unless the project turns that pattern off. An
  attribute's name is masked as its value is (card 1542). A project
  may keep only the attribute keys it names, and keep those it groups by
  as an HMAC-SHA-256 with a key of its own, sealed beside the secrets and
  carried by no copy, never the value. What is counted is how many values
  each rule met, never what. The values are read for each request and
  held only while it is read; nothing of them is kept or said. A test
  plants each kind, sends it, and searches every file of the data folder,
  what the daemon printed and what it said on its error stream
  (`redacted.rs`, `unredacted.rs`); something new that keeps what is
  received does so through `Redacting`.
- A project's captured exports (card 1120, O6) are kept only as
  `Redacting` left them: what a decoder read, written again as OTLP's
  JSON, so that nothing a decoder passes over (a log record's
  attributes, a span's links) is ever on disk, and nothing the project's
  rules mask. Off unless the project says, 7 days and 64 MiB a day unless
  it says; its attributes still carry what an application sent, which
  the client says where it is switched on. A window is downloaded by
  whoever holds `records:read` and opens the project, and read again by
  whoever holds `records:write`; its address is one a page's browser
  fetches by itself (`by`, `served::carried::shown`), since a page saves
  it as a file. Its files are the owner's alone (0600, 0700), never said
  in an event or a channel, carried by no copy of the factory, deleted by
  the project's night past their days (not through the Trash: a window
  the project chose, as events past 14 days are) and with the project.
  The API suite's `telemetried/captured.rs` plants each kind of secret,
  captures it, and searches every file of the data folder, gzip files
  inflated (`found_in`).
- No route, command or page reads a secret back. Listed are the name, when
  it was set and by whom (`secret.set`), and for `admin` where it is named
  (`/api/secrets?named=true`), read from agents' rows, services' specs and
  live instances' texts (`names_in` in `crates/deployed/src/secrets.rs`).
  A new place a secret can be named is added there.
- A saved request of the API (`requests`) names an environment's secret
  as `{{name}}`; the daemon fills it into the request it hands its own
  routes (`requests::sent`) and nowhere else. What came back, what was
  sent, and the row of `responses` it is kept as write the value as its
  name (`environments::filled::hidden`), and no event says it. Filling one
  takes `secrets:use`; an agent is filled only with what is marked for
  agents. A saved request never says `Authorization` or `Cookie`: it is
  sent as whoever sends it or a key of theirs by its id, which only the
  key's maker, signed in, or the key itself sends as (anybody else sends
  as themselves), so no token is kept to send one.
- Git at a remote as a key (`key` of `std/fleet`, passed to
  `std/lane-round`) is told, in this order, that it has no credential
  helper (`-c credential.helper=`, which shuts out the daemon user's own)
  and then that this program is the helper (`cli::credential`), both only
  in `kernel::git::git_as_key`. The step names the key in `env`
  (`FACTORY_REMOTE_KEY: { secret: ... }`); the action hands it only to the
  command that talks to the remote (`Lane::ask_remote` in `places`), and
  the helper gives it only to that remote's address (`FACTORY_REMOTE`).
  Something new that talks to a remote goes through `ask_remote` and
  refuses a remote that takes no key (`kernel::git::takes_a_key`). Tested
  with the real binary (`crates/cli/tests/suite/keyed.rs`).

## HTTP and the client

- **A request a proxy brings is not from this machine** (card 1509, `served::came`). What stands in
  front of the daemon asks from 127.0.0.1 for somebody who may be anywhere. A request is from here
  only where its connection is, no forwarding header is there (`folders::reached::FORWARDING`), and it
  was asked at a local address or `localhost`.
- A route takes `Came` and never reads the connection's address itself; the API suite's `proxied.rs`
  reads the sources for it. It decides whose count a wrong password is in, whether the data folder is
  told, who may make the first account or stop a factory nobody owns, and which place a refused
  device is put off by.
- A proxy that says nothing of itself and names the daemon by its local address cannot be told from a
  program here. So being here opens nothing more than the above.
- Over HTTPS (`over_https`, as the proxy or the browser's `Origin` says) the session's cookie is
  `Secure`.

- A request is answered only when addressed to an IP address,
  `localhost`, or a name the daemon was told (`crates/served/src/guard.rs`).
  A test that uses another name registers it first (`/api/system/names`).
- What a request sent beyond what its route accepts is read to its end
  and discarded before the refusal is sent (`crates/served/src/sent.rs`,
  around every route), so the client can read the `413`. A route that
  refuses for size answers `413`; something new that takes bytes declares
  its limit as the attach route does. Reading on stops at `READ_THROUGH`
  times what the route had read. Tested by a hand-written client
  (`crates/api/tests/suite/sent.rs`) that controls when each part is sent;
  write such tests that way, never with a client that sends the body at
  once.
- A browser's session counts only with the key its page keeps
  (`x-page-key`, `studio::Came`). A check that calls the daemon from inside
  the page sends it (`localStorage['page-key']`). What the browser fetches
  by itself and only reads (a picture, an attachment, the event stream, a
  library's pages and a mockup's address opened in a tab of their own)
  cannot send a header, and counts with what its address carries beside
  the cookie (`by`, `shown` in the classic client's `src/api.ts`): a new address of that kind
  is made with `shown` and added to `served::carried::shown`, and only if it reads.
  A picture or a font the factory's own stylesheet names
  (`/api/parts/style/file`) is one: the daemon writes the `by` the page
  asked for the sheet with into each such address it makes (`shaped::sheet`).
  The cookie alone reads nothing. A cookie is sent to every port of the
  machine.
- A page the browser opens at its address and then follows the links of
  (a library's) takes `api::through::Opened`, not `Auth`: what the address
  said beside the cookie comes with who asked, and every link the page is
  written with that leads somewhere on the daemon says it again
  (`kernel::addressed::saying`; `served::library` for a page served, never
  for one written out). Opened where it says nothing that counts (typed,
  kept from before), it is sent to the client's page (`/?to=...`), which
  adds what it shows and sends the browser on, signing in whoever is not
  first (the classic client's `src/senton.ts`, which sends on only to such pages). Anything
  other than a browser opening a page is told to sign in, as anywhere.
  Tested in `crates/api/tests/suite/alone.rs`.
- An SVG attached is handed over to be drawn (`image/svg+xml`, inline): an `<img>` runs nothing
  in it, and opened by itself it is held by the policy every attachment is sent with
  (`sandbox; default-src 'none'`). A picture in somebody's words at an address elsewhere is drawn
  as a link and never fetched (the classic client's `src/pictures.ts`).
- A link opened beside a page (card 1019) is framed only where the factory
  found, as it fetched the page once, that it lets itself be framed
  elsewhere (its `X-Frame-Options` and `frame-ancestors`,
  `kernel::sites::framed`), and never in the client's own page, whose
  policy frames only the daemon: it is framed by a page of the daemon's
  (`GET /api/bookmarks/framed`), held to a policy of its own
  (`kernel::sites::FRAMING_POLICY`: no script, frames over http or https,
  framed by the daemon's pages alone) and sandboxed without
  `allow-top-navigation` (`FRAMED_MAY`), so the site runs as itself and
  cannot send the client's page anywhere; told nothing of where it was
  framed from (`no-referrer`). Asking the site for it is the reader's
  browser, as a tab of it would be: the factory fetches nothing as a page
  is viewed.
- An address pasted into a page and chosen as a bookmark, a mention or
  an embed (card 1217) has its page fetched as it is chosen
  (`POST /api/bookmarks`, `paging::bookmarked`), by whoever may write the
  page (`records:write` and the page's table's `may_change`), never by a
  reader: writing the address would have it fetched all the same. It is
  the same fetch as a bookmark written (`fetched::Fetcher`: once a key,
  however many ask at once, behind the setting, said to whoever may read
  the page), and nothing is fetched as the menu is shown or the page is
  viewed. An embed is the factory's framing page above, in a frame of
  the page, only where the page let itself be framed.
- The row a link of a page is (card 1048, `GET /api/pages/{id}/rowed`,
  `topics::rowlinked`) is asked only of an address the page says, by
  whoever may read the page, and answered only with rows of tables of the
  page's project they may read, each a row they may read
  (`studio::Records::holding`: the table's `may_read`, the row's
  `may_read_row` and where it is opened); a table they may not read says
  nothing, as if it held nothing. Its fields are set through the record as
  anywhere, the row's permissions holding.
- The client's page itself may hold a factory's own loading screen
  (`start/booting.svg` and `start/booting.css`, `shaped::booted`), written
  into it by the daemon as it is served to anybody, signed in or not. The
  page's policy names no `script-src`, so what goes in is read and written
  again from an allow-list (`shaped::cleaned`): elements that draw, group,
  paint, filter and animate and their attributes, never `on...`, a
  `<script>`, a `<foreignObject>`, an `<a>`, a link out of the picture or
  an animation of a link or a handler; every name written again from the
  list and every value and text escaped, the sheet unable to end its
  `<style>`, an escaped letter outside a string refused (it can hide a
  `url(`); what they name beside them put in the page as `data:` (a file
  of the daemon's would need a credential the page has not yet sent), any
  other `url()` taken out. The ids the page has of its own are not given.
  Played by `crates/shaped/tests/suite/cleaned.rs` and the API suite's
  `booting.rs`.
- The client's page fetches only from its own daemon
  (`served::client::CLIENT_POLICY`); something from another address is
  fetched by the daemon and served, or not shown. Besides the daemon it
  may read (`connect-src`) only `blob:` and `data:`, which are already in
  the page and reach nothing: the model viewer (the classic client's `src/model/drawing.ts`)
  reads a picture a binary glTF holds as a `blob:` its loader made, and a
  buffer or picture a glTF holds in its address as `data:`. Nothing else
  was widened for it. The policy names no `script-src` or `worker-src`, so
  the decoders of compressed glTF run as they are written to, each in a
  worker made from a `blob:` of what was read and compiling WebAssembly
  there: Draco's and Basis Universal's are served beside the client
  (`/lib/draco/`, `/lib/basis/`, put there by the classic client's `build.mjs` from three's
  own copies), meshopt's is built into the viewer's part, and none is ever
  fetched from elsewhere. A glTF that names a file at an address elsewhere,
  or out of the project, is refused before anything is read
  (the classic client's `src/model/known.ts`), and the viewer's loaders hand any address it
  did not find in the project nothing. A model is read as bytes from
  `/raw` and drawn: nothing in it runs. Should a `script-src` ever be set,
  it needs `'wasm-unsafe-eval'` and `worker-src blob:` for the decoders,
  and the classic client's `scripts/models.mjs` fails on any refusal of the policy.
- A library page is somebody's document and is sent with a policy that
  lets nothing in it run (`served::library::PAGE_POLICY`). Anything else
  served from a project's files needs the same thought.
- A project's file handed over as it is (`GET /api/projects/{id}/raw`)
  is the kind its name says (`kernel::brought::media_of`), `nosniff`, and
  sandboxed, with one exception: a PDF is sent without `sandbox` (still
  `default-src 'none'` and `frame-ancestors 'self'`), since the browser's
  own viewer opens none that is sandboxed, and it is that viewer, apart
  from the page's origin, that runs anything the PDF holds. A file
  brought in (`POST /api/projects/{id}/files`) is named by the daemon and
  never written over anything (`Projects::bring`); an SVG with script is
  only ever a file there (`kernel::brought::holds_script`, the rule a
  library written out uses too). What it is put in is asked as writing
  any file of the project is, so a folder a table keeps private is not
  written in by whoever may not read it (`crates/api/tests/suite/dropped.rs`).
- A mockup's page runs scripts and is never served as one of the daemon's
  own pages: everything under a way in (`served::mockups`) is sent with
  `sandbox` in its policy and sources limited to that way in. A way in
  (`/mockups/in/<name>/`) is not a credential and must never become one:
  it reads one folder for a while, checked only by `Ways::leads`.
- A project's page (`.html`) runs scripts the same way, under a way in
  to its project's pages (`/pages/in/<name>/`, `served::pages`, the
  machinery in `served::ways`), sent with the same policy. That way in is
  its reader's: it holds who asked, every file read through it is asked
  of `Projects::may_read_path` as them, and nothing hidden or in a folder
  never listed (`kernel::walked::IGNORED_DIRS`) is served, as written or
  as a link leads (`ways::listed`). One reader is never handed another's.
  A page shown under one has it kept on before it runs out
  (`Ways::kept_on`): only by its reader, asking as a new one is asked
  for and naming it, only while it lasts (one that ran out is never
  brought back), and for no longer than a new one would last.
  It is no credential either: tested in `crates/api/tests/suite/livepages.rs`
  and, in a browser, by the classic client's `scripts/livepages.mjs` (the page's own
  `fetch('/api/me')` is refused before it is sent).
- **A live page, a site and a page's code ask who opens the project first**
  (decision 0012, mythwright-1900). The project is named in a body, a query
  or an address outside `/api`, where the layer before the routes
  (`api::doors`) does not see it, and `Projects::may_read_path` never asks.
  So `served::pages::open`, `served::sites::design_of` and `Ran::page` ask
  `Projects::dir_for` before anything is read, written or looked for. A
  project not opened is answered as one that is not there. A file a site
  runs in a frame or draws as a model is asked the same of its own project
  (`sitetopics::framed`), and a mockup is found as any row is
  (`Collections::record_for`).
- **A site names no page whoever draws it does not open** (mythwright-1900).
  `sitetopics::wiki_of` reads a wiki's tree of the pages its reader opens
  by place (`Collection::opens_row`), and a published one of those both its
  publisher and the public may read. A page left out answers at its address
  as one that is not there, and pages under it go with it. A route that
  names one stays, with no title. Tests: `sitetitles.rs` in the suite of
  `served`.
- **A way in already open may last out its hour** (`ways::LASTS_MS`). It
  holds its reader as they were when it was opened, so somebody taken out of
  the project may read through it, and send a live site's forms, until then.
  Asked to be kept on, it is
  asked for as a new one is, and refused. Tests: `unopened.rs` in the suites
  of `served` and `ran`, and the API suite's `liveopened.rs`.
- The program's own model viewer (`_app/model/index.html`, card 910, C8)
  is the one page under a way in whose policy differs from a frame's
  (`ways::policy_viewer`): framed by anything, as a frame's page is, and
  reading the `blob:` and `data:` addresses three makes of a model's
  pictures and buffers beside its own way in. Neither reaches another
  address, and it still makes no worker (`worker-src 'none'`). What it
  draws is a file of a project, under `assets/_files/<project>/`, read as
  a frame's file is (`sitetopics::framed`: `may_read_path`, nothing
  hidden or unlisted); the address after its `#` is held to an ordinary
  path there.
## Files of this machine outside every project

- A text column may say its words name a file (`file` of its declaration,
  `file_chosen` of whoever may save a view: `typed::Field::opens_file`),
  and its cells then open the file in a tab. A file of a project's folder
  is the project's, read as any of its files is. Anything else is read by
  `hosting::machine` alone, and only from a folder the factory was told of
  (`machine`/`folders` in the factory journal's `kv`), never from a path
  the request names by itself: the daemon reads whatever its user can.
- Each folder says who reads its files: a scope, or `group:<id>` for a
  group's members (found by `Groups::of` as the request is answered, so a
  member taken out reads no more at once); whoever holds `admin` reads
  every one. Saying a folder or its reader takes `admin` and
  `elevated:grant`, since it shows a place of the machine to people who
  did not see it; taking one off takes `admin` alone. Each change is one
  write emitting `system.folders`, heard by `admin`. A folder that holds,
  or is inside, the data folder or the command line's settings home is
  refused, as a project there is (`kept_apart`), and so is a file found
  there.
- A path is refused before the disk is asked anything where it is not
  whole, goes up by `..`, is in no folder of the list, or in none its
  reader reads, with the same sentence whether or not anything is there
  (`machine::found`). Then every link on the way is followed
  (`kernel::whole`) and where it leads must still be in a folder its
  reader reads: a link in a log's folder is no way out of it. Only a
  regular file is opened (never a pipe or a device, which would wait).
- What is sent is a window: the last 64 KB, beginning with a whole line,
  or a range, a megabyte at most, as words (`kernel::text::whole_part`
  cuts it where a letter ends); one with a nought in it is said to be no
  text and none of it is sent. Read off the async runtime.
- What follows a file (`GET /api/machine/follow`, a stream the browser
  opens by itself and so an address made with `shown`) says only its size,
  asked of `hosting::Watch` (`machine::Followed`, no timer where the system
  says). It asks `found` again at each change and as anything that let
  somebody in is withdrawn (`Identity::withdrawn`), and ends where the
  file is no longer read by whoever follows or is gone. The words are read
  by the window route, asked as any read is.
- API suite `logfiles.rs`; CLI suite `folders.rs`.

## Devices and links

- A device has no credential but the key it proves. Its link is a Noise
  handshake and sealed frames (`link::sealed`); nothing a device sends is
  taken in the clear and no route takes a device's word. The handshake and
  ciphers are the `snow` crate's; nothing here is a cipher of its own.
  Version 2 of the link (card 969, decision 0010) is
  `Noise_IKpsk2_25519_ChaChaPoly_BLAKE2s` with a psk made of an ML-KEM-768
  exchange inside the handshake (aws-lc-rs, C and assembly that TLS builds
  already): `SHA-256("a device and its hub, version 2, psk" ‖ K ‖ ct)`, set
  in snow's slot 2 before the answer is written and read, so that what is
  said needs X25519 and ML-KEM both broken to be read. Hubs say they have
  it in invitations and sealed answers; a device told keeps to it, and a
  hub keeps a member that shook hands in it to it (`Member::link`): a 404
  at `/api/gateway/hello2` is then a failure, never a fall-back, and only
  `mw device hub --link 1` at the device lets it back. Whatever carries
  links (a relay, a proxy) passes `/api/gateway/hello2` before a hub of
  this program says it has version 2 to devices behind it. The
  curve and ciphers are built optimised in the dev profile (root
  `Cargo.toml`), which tests that make many handshakes rely on.
- What a link is made of is the `link` crate, standing on nothing else;
  `gateway::own` and `gateway::sealed` re-export it. A pair other than a
  device and its hub handshakes under its own words
  (`sealed::offer_for`, `hear_for`), never `DEVICE_AND_HUB`.
- What a link says and keeps is pinned as bytes in `link`'s suite
  (`crates/link/tests/suite/pinned/`): both versions' transcripts, a frame,
  the keys made from a seed, a value kept sealed. Those files are never
  written again: a change of format comes as a new version beside the old.
- A session counts once the device has spoken in it (`Door::proved`): the
  first handshake message can be replayed by anyone, so ending a session
  on a handshake alone would let a stranger end it.
- A first handshake message carries a number above every earlier one
  (`link::own::Said`); the hub refuses one that is not, before anything
  else. A test that handshakes by hand counts up from above the time and
  within what a clock reaches (`ByHand::at`, `Said::sensible`).
- The hub's door handles one device at a time, from finding it to keeping
  its session (`Door::hello` holds `one_at_a_time` throughout), so a
  device being removed cannot keep a session.
- Refusals at the hub's door are counted against their source; a member's
  new first message and an invitation the hub holds never are. A test
  that sends many refusals uses many addresses or expects `Shut::Later`
  after five.
- A member runs what its hub sends with no more than it allows
  (`Member::within`): the command's principal is narrowed before anything
  runs, and what it starts inherits that. Never pass `command.principal`
  on as it came.
- What a member reads before the hub has proved itself is bounded and
  steers nothing (`gateway::http`): a maximum size on every read, no
  redirects, at most a minute for a wait asked in the clear.
- `device.pick` (`gateway::place`) chooses by what each device last
  reported and counts what it picked against that device for two
  heartbeats (`FRESH`); it is not a reservation. The rule is
  `place::choose`, a function of figures, tested as one.
- A member's `retry_at` is set only while it waits; during an attempt it
  is none, and a test's clock stays still then (`Rig::until`). Asking for
  the link is given `SILENCE` on the journal's clock.
- Link tests go through a `Carrier` (the gateway suite's wire, the API
  suite's `Recorder`), which neither reads nor reorders what it carries.
  Nothing in this repository relays traffic between two other
  installations; that is a hosted service and is not here.

## A factory that runs nothing itself

- A factory started with `--runs nothing` starts no program on its own
  machine (`hosting::elsewhere`, decision 0037). What it was told is kept
  in its journal, so a start that says nothing keeps it.
- Each place that would start one asks `Hosting::may_start` first: `shell`,
  `service.start` and a service started again, a page's block (`ran`), a
  package's program (`extensions::performed`), an agent's turn and `agent
  try` (`Adapter::starts_a_program`). New code that starts a program asks it.
- A step sent to a device by the factory's rule (`gateway::programs`) asks
  nothing more of whoever applied it than its action's own capability. The
  owner chose the device, and `Member::within` still holds the step there.
- Naming that device takes `admin`, as inviting a device does. It must be
  a device of the fleet, and never this one.

## Other rules

- Nothing is started under an instance that is stopping or gone
  (`Engine::apply_from`, `Store::insert_process`): a stop cancels first
  and counts children after, and a child is written only where the
  cancel has not happened. A test that reads what an instance started
  waits for that to be emitted, not for the request to return.
- A page is made one way (`studio::pages`); served and exported pages
  differ only in where links lead (`pages::body_with`). An export replaces
  only a folder it wrote (`.exported` lists it); `studio::site::put` never
  deletes anything not on that list, and a test that writes into an
  exported folder expects the next export to be refused.
- An agent signed in as whoever runs the daemon is shown, of their home, the
  entries its package names as its sign-in, to change (`Shown::share_in`).
  An entry that is a link is shown as what it leads to, looked up anew at
  each start. Whoever named the entry did not say where that is, so it is
  checked as the wall is made (`Shown::leads_to_what_is_never`,
  `Shown::led_astray` in `crates/hosting/src/wall/led.rs`):
  - Refused: what is, holds or is in the factory's data folder or the
    settings home, there yet or not; and what is or holds the home.
  - Refused: a second link on the way, settings that are only read included.
    The first is the person's. What it leads to may be in a project an agent
    changes, which could put a link to a key of the person's there.
  - A link only the system's owner could have made is not counted: `/home` is
    one on some systems. It and its folder are that owner's, and nobody else
    may write there (`only_the_systems`). A daemon run as that owner counts all.
  - Refused for a sign-in, which is shown to be changed: a link that is in, or
    leads into, a folder this wall gives to change (its work, its row's
    `changes`); and one that leads to what this wall shows only to be read, or
    hides (the installed program, the agent's key, its row's `reads`, `/usr`).
  - Shown: any other file or folder, in the home or outside it, linked once.
  - A home kept inside the data folder, as a test's is, counts as a home.
  - The turn ends with a sentence that names the link, where it leads and what
    to do with it, and never that the agent could work with no wall. Nothing
    was started, and it is not tried again.
- Where such a link leads is asked twice: as the wall is planned, and right
  before its holder is started (`Walls::behind`). A start is refused where the
  two differ. What it led to is then opened by no link and handed to the holder
  held open (`hosting::wall::opens`), so another put there since is not shown.
  - **A first link an agent made itself is left open.** One given the very
    folder the sign-in is in to change (`~/.tool` under `changes`) can put a
    link in the file's place. Its own next start is refused. Another agent's is
    not: it finds one link, as a person makes. Give no agent that folder.
- The settings of the person's own program are only read behind a wall
  (`agent.wall.reads`, `Shown::share_in_to_read`). They can name commands,
  and the person's own starts of the program go by them with no wall. A
  package names nothing under `signin` but what a sign-in is renewed in.
  - In a home of an agent's own, the file is bound there to be read. What an
    agent makes at that name some other way is its own home's.
  - In a folder a slot adds under `changes`, the file is covered where it is.
    Each folder on the way to it is bound over itself
    (`Shown::ways_to_what_is_read`): a folder that only holds something bound
    can be renamed, and one that is bound itself cannot. One that is not
    there yet can be made.
  - A link on that way ends the turn. The wall covers what a link leads to,
    never the link, which an agent could replace. It could also make one
    itself, at a name that is not there yet, to be shown what it leads to.
- **An agent on `read` or `edit` must not write what its own program goes by at
  the next start**, or it gives itself more than its slot does. Its home and its
  project both hold such files. How that is held is in `agents.md`, *Walls, homes
  and what an agent is told*.
  - In its home, what is only read is held as it is in a folder under `changes`
    (`Shown::holds_in_its_own`): each folder on the way is bound over itself.
  - A new package says how its program is held (`agent.held`, or
    `agent.wall.empties`), or that agent can still do it.
  - What `mw` writes at its word is held too (`commanded::written`): `mw` is
    started unasked, and the program's own rules do not reach it.
  - A named command that runs what the agent wrote (`cargo test`) can still do
    whatever the wall allows. So can an agent with no wall (mythwright-1967).
- To lay a file over an agent's own home, the wall's holder makes an empty one
  there that nobody may write (0444), and leaves it. Before a program is
  started, each one that nothing is laid on this time is taken away
  (`crates/agents/src/laid.rs`), or the program could not make its own.
  - Only one the factory wrote down is taken away. An empty file of the same
    mode that a program made itself is its own, and stays.
  - It is written down before the holder is started, so a daemon stopped in
    between has written down too much and never too little. A line goes with its
    file, and also once a program has made the file its own.
  - Each home has a record: the ordinary one and each kept channel's
    (`<data>/slots/.laid/<agent>/home.json`, `kept/<channel>.json`). A folder
    shown in place of one a program is pointed at is a folder of that home, and
    in its record. No agent is shown one: what it says, the daemon takes away.
  - A home from before there were records has none until its next start. Every
    such file in the folders its package names is written down then, once.
  - Never while a program of that agent is at work in that home, a turn taken
    up or a try included (`crates/agents/src/cleared.rs`). What is laid on the
    file would go from that program's view with it: its sign-in, say.
  - Never by way of a link, which the agent may have put there and which may
    lead into the person's home. Never one with anything in it.
- The holder follows a link in the place of what it lays something on. What it
  could reach by one is held from it (*A wall is made by three holders*, below),
  so a link left there only stops the start. So each link on the way to such a
  place is taken away before one
  (`Folder::without_links`), that name included. Also while another program of
  the agent is at work there: what was laid in its view is on the file, and not
  on the link. The same goes for the home of a person's or a key's commands
  (`<data>/run/homes`), which is kept from one command to the next, and for the
  one that building a page's block and running it share (`Shown::readied`).
- **Nothing is looked at or changed in a home by its path** while a wall is
  readied (`hosting::opened`). A program at work there can put a link in a
  folder's place between two things the daemon does. By a path the second was
  then done in the person's folder: their own sign-in was taken away so.
  - Each folder on the way is opened within the one before, by no link
    (`openat`, `O_NOFOLLOW`). What is taken away, made or given another mode is
    a name in the folder held open, or that folder.
  - It begins at a folder no program behind a wall can put another in the place
    of: the ordinary home, which is bound in every view, or the agent's own
    folder. New code that changes something in a home begins there too.
  - A link that is back each time it is taken away ends the start after a few
    tries, with a sentence.
  - While another program of the agent is at work there, links are taken away
    and folders made, and no more. No file is taken away and no mode changed. A
    start that needs a folder opened, which the agent shut against writing, is
    refused until that program has ended.
- **Whatever else the daemon writes, reads or takes away where an agent may
  change something goes the same way**: `Folder::write`, `Folder::read` and
  `Folder::take_away_whole`. A file is made beside what is there and given its
  name in the folder held open. Only a plain file is read, never by a link.
  - An agent's standing instructions (`crates/agents/src/told.rs`). By a path, a
    link in the place of its program's folder had the person's own written over
    before every turn. A link on the way is now taken away and a folder made.
    Where that cannot be, the agent is told in the turn's words.
  - What says where they were last written is `home.briefed` or
    `kept/<channel>.briefed` beside the records above. The `briefed` that a
    factory from before kept beside the home is read once and goes.
  - An agent's key (`token`): one that is a link is made anew.
  - What an agent had for a kept channel, when it leaves it. An agent of no
    project could make `kept` a link to another agent's.
  - Git is not asked where an agent of no project works: it could lead its own
    folder to a repository of the person's, and was told that one's branch and
    commit in its brief (`Agents::attempt`).
- The agent's own key is shown by its own name in the agent's folder and by no
  link (`Shown::read_within`): with a link there nothing is started. Links on
  the way to that folder are followed, which no agent may change.
- One read by a path is left, open only to a program at work in that very
  moment. The count of what is on disk (`storage::walked`) lists a folder some
  time after it saw that it was one. What a link leads to is then counted: a
  size, and no name.
- **A wall is made by three holders, one inside another**
  (`crates/hosting/src/wall/apart.rs`), whoever is behind it: an agent's turn or
  try, a command, a service and its check, a terminal, a page's code. The holder
  runs as the person and, to lay something on a place, makes that place where it
  is not, by way of a link and emptying what is there (`creat`). One holder had
  the whole device within reach as it did so. A program at work that put a link
  there in that moment had any file of the person's emptied: 441 of 500 starts
  in a folder two agents share (29 December 2026).
  - `Walls::held` is the one door. `Walls::behind` plans what one holder would
    be told; it is read by tests and never started. This program, started with
    `wraps --wall`, reads the plan, opens each path by no link, and becomes the
    first holder. The daemon never has those open for others to inherit.
    `Walls::held_as` is the same door for a wall `Shown` cannot say: one that
    shows the whole device to read, and a few folders to change
    (`wall/device.rs`). No source outside `crates/hosting/src/wall` says a word of
    a holder's; `threefold.rs` looks for one.
  - **The first** shows the system and what this wall gives, each at a private
    place, and nothing else of the device. **The second** puts each folder that
    something is laid in together by itself. **The third** makes the wall of
    those, and leaves the mark last.
  - **Each private place has a secret name of its own**, right below `/given` and
    `/put`. With one name for all and a number for each, a link such as
    `../14/x` led from one folder into another.
  - **The system's folders and the devices are laid last**, over whatever a link in
    a shared folder had laid there. Else another's files could lie over
    `/usr/bin`, and the program behind the wall would run them. They are taken from
    private places too. Where a link leads to the top of the view, an empty folder
    laid before is gone, and the holder stops.
  - **What is put together apart follows from the plan** (`Plan::apart`): each
    folder with anything laid inside it, given to be changed or only read, and
    each that is given to be changed. A word of the plan that is not known stops
    the start. The hosting suite's `threefold.rs` reads every file the wall is made
    in for methods that change a `Shown` or answer one, and fails on one it does
    not know until it is said there what it gives.
  - The homes, and what of the person's may be written, are laid after all that
    has nothing to do with them. A link in a shared folder then has nothing of
    them to lead to.
  - A device is given by its name in each holder (`--dev-bind`): handed held
    open it would not open as a device.
  - `Walls::can` tries this very shape once, as the daemon starts, by trying and
    by no version. Where the holder cannot be handed anything, or the system
    allows no wall within a wall, nothing is started and it says which. It is
    never made with fewer.
  - bubblewrap 0.12.0 mends one part of this itself (CVE-2026-87766). Many
    systems have an older one, it cannot be told from outside, and a link inside
    the new wall still leads to what else is laid there.
- **What stays open there:**
  - A program that races can keep others from starting. In a folder two agents
    share, 54 of 5,000 starts got going beside one that did nothing else. A start
    is made again three times, and then says so.
  - A file hidden from one agent, in a folder another may change, can be
    uncovered by that other: it moves the file and puts a copy there.
  - Where two folders this wall gives are both in a folder that somebody else
    may change, a link there can have an empty folder made in the one that was
    laid first. No file is made or emptied.
  - Where a project lies below the home, the same can be done in the starting
    agent's **own** home: an empty folder made in it, and a folder of the shared
    project shown there. In general a folder laid in a shared one can come to lie
    over another place in that one view, but for the system's and the devices.
- An agent of no project works in the folder that its kept channels' homes are
  in (`kept`). At each start that is not of such a channel that folder is
  hidden, and made first where it is not there. Otherwise the agent could make
  it, and leave something for a channel to come. What one left in a real folder
  there before this rule stays.
- A folder a program is pointed at in place of its usual one is shown as the
  home is (`pointed_at` in `crates/agents/src/walled.rs`,
  `Shown::put_in_place_of`). It is one a variable names to the daemon, or one
  handed out as a sign-in.
  - At its path is a folder of the agent's home, and in that only the real
    one's sign-in, to change, and its settings, to read. So no file an agent
    makes there is found by the person's program or by another agent.
  - The agent may put a link where that folder of its home is. Bound from the
    device, it would show whatever it leads to. So a link on the way is taken
    away and the folder made right before each start (`Folder::folder`), also
    where the agent shut its home against writing. Where it cannot be, nothing
    is started. The path is planned as it is written, and never looked up in the
    home. Whatever else is bound from an agent's home needs the same.
  - Being in the home is no reason to refuse where a link there leads, as for
    the home itself (`Shown::leads_to_what_is_never`).
- Only an agent on a package that names no `signin`, or whose `signin` is the
  whole folder, is shown such a folder whole. Nothing here stops it from
  changing the program's settings, which the person's own program then goes
  by, or from leaving words there that another agent finds. A package that
  names `reads` and no `signin` is refused, since that could not be held; so
  is one whose `reads` lies in a folder its `signin` names.
- What an agent is given to change stays so. Settings that are a link into a
  project it works on, or into a folder its slot adds under `changes`, are
  changed there, at their own place.
- A page's block of code (`ran`) runs as whoever asked, behind a wall
  that reaches no network (`Shown::offline`: not the daemon either) and
  shows neither the factory's data nor the home of whoever runs the
  daemon; held to limits of its own on memory, the processor and a
  file's size, and stopped by the daemon at its time. Running one takes
  `extensions:<package>` of the package that says the runners, and
  reading the page; a run is heard by whoever may read the page, or by
  who ran it alone where its project keeps runs so (`code.ran`). Where no
  wall can be held on Linux nothing runs; with none held at all a person
  is asked once (`open`), and an agent is refused. The GPU's devices are
  given only to a runner that says `gpu`, after the person allowed it
  once. New ways of running somebody's code go through `ran`.
- What is said on words of an article read beside a page (card 1272) is
  the page's comment (`anchor.part` `article:<key>`), so it is read, said
  and resolved under the page's own rules and nothing of its own; a part
  naming an article the page says no link to is refused. An agent named
  there is asked only where it may read the page and whoever names it
  opens all it opens, as on any of the page's words, and is handed the
  article as the factory keeps it, the words and their thread, never the
  page's own words or the pages round it (`topics::onarticle`): it learns
  nothing of the page it could not read already, and is offered no command.

- A column a gate guards is passed only as its row says (`kernel::guarded`,
  asked in the board's move and add; `board.md`, *Columns a gate guards*).
  A card's own agent cannot move it past its tests, and neither can a
  person whom the row does not name. The step's word that it went through
  the stage's list is believed only of the program's own round and review
  stage. Writing the row takes what writing `segments` takes
  (`agents:write`), which a fleet's agents do not hold.
- What checks a card past a gate runs as the project's conductor, holding
  beside its own only `kernel::principal::CHECKING_SCOPES` (reading the
  board and tables, moving and commenting on a card, saying `card.left`).
  Which blueprint is a row's `ready` cell, and writing it takes
  `blueprints:run`.

## Across the layers

Decision 0043. Mythwright is the only authority: it alone decides who may
do what to which resource. Other layers are built beside it, each in a
repository of its own, and hold no authority of their own. Each such
repository's `AGENTS.md` has a *Security* section that says the same of it.

Deciding who may do what is apart from proving who is calling. A local
host, such as an app's panel server or a compute layer's native helper,
proves its caller with a secret made for its own process. It keeps no rule
of who may do what: that is asked of the factory, with a key it granted.

### What each kind of layer is exposed to, and what guards it

- **The runtime (this repository).** It is exposed to every request, every
  program it starts and every file a project holds. Everything above
  guards it: scopes, membership, walls, policies and the gates.
- **A drawing kit.** It is exposed to what it is handed to draw: words,
  pictures and layouts written by people and agents. It holds no
  credential and opens no connection, so its worst is script run in the
  page using it. Guarded by drawing text as text, never as markup, and by
  that page's own policy.
- **A compute layer.** It is exposed to files from anywhere: pictures,
  documents, media and fonts. It holds nothing and fetches nothing.
  Guarded by isolation, limits, an allowlist of formats and fuzzing
  (*Untrusted files read by engines*).
- **An app on the runtime.** It is exposed to requests to its own server
  and to what its agent sends. It holds one key the factory granted,
  with only the scopes it needs. Guarded by its panel's credential, its
  agent's credential, and the factory refusing anything past the key.
- **A client served from the factory's origin.** It holds the person's
  session with its page key, and is exposed to everything it shows. The
  client's policy (`served::client::CLIENT_POLICY`) fetches only from the
  daemon, and whatever it shows that runs is framed apart (below).
- **An embedded component.** It holds nothing, and is exposed to whatever
  made it, often an agent's code. Guarded by a frame of no origin, a
  policy that fetches nothing, and a grant only its host holds (below).
- **A desktop window.** It holds the session of the daemon it shows, and
  is exposed to every page it loads. Guarded by navigation held to that
  daemon, and messages that reach its chrome alone (below).
- **Hosted services.** They vouch for people only as an issuer the owner
  names (*Issuers*), or act with a key granted as an app's is. They carry
  links they cannot read (`link`), and a free installation reaches none
  (`offline`).

### Untrusted files read by engines

A parser is where an attack lands: a length that lies, an offset past the
end, a count that asks for all memory, nesting that never ends. Every
picture, document, font and media file from outside is hostile.

- **Isolation.** A codec written in C, or reached through a foreign
  interface, is isolated for good, never only until it is fuzzed. It is
  compiled to WebAssembly and run under wasmtime, capped by default in
  memory, fuel and time.
- The system's own media codecs and hardware decoding cannot become
  WebAssembly. They run only in a helper process the system sandboxes:
  seccomp and rlimits on Linux, a Job Object or AppContainer on Windows,
  Seatbelt on macOS. Input is handed to it as file descriptors.
- **Limits.** What a file decodes to is limited before anything is
  allocated: pixels, layers, frames, tiles, decompressed bytes, the
  complexity of a colour profile, and time on the processor. A file past
  one is refused in a sentence, never half read.
- Every read is bounded: a size is checked against what remains, and each
  format declares its limits of memory, depth and time.
- **Formats.** Only formats on an explicit allowlist are read. Each is
  known by its magic bytes, never by its extension or media type, and
  none is guessed at by probing.
- SVG and metadata are stripped of anything active before they are kept
  or shown: scripts, external entities and addresses.
- **Fuzzing.** Every parser of our own is fuzzed from its first commit,
  with its corpus kept beside it. Every crash found becomes a test, and a
  parser not yet fuzzed never reads a file from outside.
- What the compiler cannot hold to being sound stays out of our own
  parsers, as the `unsafe` gate keeps it out of this repository.
- **Measurement.** What WebAssembly costs in speed is measured for each
  codec, and weighed. It is never a reason to run one unwalled.
- Where the factory runs an engine, it is a step, walled as every step is
  (*Commands run for somebody*). In a browser it runs in a worker, apart
  from the page that holds the session.

### Local servers and native helpers

Some work is too heavy for a page, so a server or helper is started
beside a window on the same machine. Loopback is no wall: every program on
the machine, and every page in a browser, can send to it.

- `Host` and `Origin` checks stop a browser's page, never another program
  of the machine. A server that holds an app's key and asks no credential
  lends that key to any of them, as a confused deputy.
- So every local server asks a credential on every request, even on
  127.0.0.1. It is a random secret made as the process starts, compared
  in constant time, and never put in an address.
- **An app's panel** signs its page in as `mw open` does: a link that
  works once, traded for an `HttpOnly` cookie, and a page key sent on
  every request (*Sign-in and sessions*, and `x-page-key` above).
- It still listens on 127.0.0.1 alone, answers only a `Host` of
  127.0.0.1 or `localhost` with its own port, and refuses an `Origin` other
  than its own. The daemon's own guard is `served::guard`.
- **A native helper** listens on a Unix socket only the person may open
  (mode 0600), or on Windows on a named pipe whose access list names only
  its owner. It is handed its secret by its starter, never by an address.
- Neither holds authority of the factory's. It does what its starter
  asks, and whatever needs the factory is asked with the app's key.
- **Each desktop app** has a web view profile and cookie store of its
  own, so a cookie one app is given is never sent by another
  (mythwright-1392).

### Desktop windows

- A window's IPC is for its own chrome alone: a page may ask it to drag,
  resize, minimise, maximise or close the window (`desktop::Ask`). Anything
  else a page sends is ignored.
- No verb reads or writes a file, runs a program, opens a shell or makes
  a token, ever. What needs any of that is asked of the daemon, which
  decides as for any request.
- The window shows the daemon it was opened for and nothing else. A page
  of anywhere else goes to the system's browser (`desktop::open_outside`),
  which holds no session of this daemon's.

### Embedded components

A component shown inside another layer (a prototype, a visual, a page's
sandbox, a template's preview) may run code an agent wrote.

- It runs in a frame with `sandbox` and without `allow-same-origin`. Its
  origin is none, so it reads no cookie, no storage and nothing of the
  page around it.
- Its policy fetches nothing (`default-src 'none'`), and lets only its host
  frame it (`frame-ancestors`).
- It talks to its host by `postMessage` alone. The host's dispatcher
  checks `event.source` is that frame, refuses a verb it does not know,
  and checks the shape of each message (the protocol in `visuals.md`).
- It holds nothing: never a key, a session, a page key or an address that
  carries one (`by`). It is handed data to show, or asks its host to act.
- **The host acts for it with a grant.** The host asks the factory for a
  grant narrowed from the session: this person, this component, narrow
  scopes, one project or resource. Each act is recorded as "person,
  through component X".
- The grant is held by the host alone and never passed into the frame.
  The dispatcher checks every resource a message names against it.
- It is made for each load of the frame and lasts 10 to 15 minutes. The
  host renews it only while the frame is mounted and the session is
  valid.
- The host revokes it, as best it can, when the frame is unmounted and on
  `pagehide` (with `keepalive`). Signing out, the session running out and
  a scope dropped revoke it in cascade.
- It is bound to its session, capped in number per session, and never
  inherits elevated scopes. The route that makes one is
  mythwright-1393; until then a component is handed data alone.
- The factory's own are mockups, a project's pages under a way in, the
  model viewer and visuals (*HTTP and the client*, and `visuals.md`).

### The review before each release

Before a version is tagged, somebody reads the diff since the last
release against this list, item by item. What they found is written where
the release is reviewed. An item found holds the release until it is
fixed, or written down as a known gap with where it is queued.

1. **Surface diff since the last release.** List every new HTTP route,
   `postMessage` verb, desktop IPC variant, command of `mw` and
   environment variable. Each has a test that a key with fewer scopes,
   or a deputy, is refused (`held.rs`, `leaks.rs`). Where it listens, it
   checks host, origin and a credential (`classified.rs`, `routed.rs`).
2. **Dangerous sinks and traversal, in every repository.** Search for
   `innerHTML` and its kin, `eval` and `new Function`, `unsafe`, a shell
   started with a command, and any `sandbox` with both `allow-scripts` and
   `allow-same-origin`. Each static file server canonicalises symlinks
   before it serves a path.
3. **Credential hygiene.** Nothing outside Mythwright reads the session
   file. Key and session files are mode 0600. No secret is in an address,
   an argument, a log or an error. A secret scan of the open repositories
   finds none.
4. **Lockfile and pin diff.** Every dependency added or bumped, and every
   pin changed, is read for what it does as it builds and runs, and
   `THIRD-PARTY-NOTICES.md` says it. The `offline` gate passed. The
   advisory scan runs once the owner approves fetching its database
   (mythwright-1006).
5. **Known gaps.** Each one still open, here and in every repository
   beside it, is written down with where it is queued (below).

### Known gaps

- **mythwright-1390.** The desktop window's top-level navigation is to be
  held to its daemon and `about:blank` only.
- **mythwright-1391.** What `desktop::open_outside` hands the system checks
  its scheme alone today. It is to be parsed and validated whole first.
- **mythwright-1392.** Desktop apps share a web view profile; each is to
  have its own profile and cookie store.
- **mythwright-1393.** The route that makes an embedded component's grant
  is not built, so no component acts through one yet.
- **The drawing kit's desktop window.** It needs the fixes this window
  needs, queued first in its own repository's `docs/queue.md`.
- **An app's panel credential.** An app's panel server asks no credential
  yet, beyond its host and origin checks. Signing its page in as
  `mw open` does is queued with its key in that app's `docs/queue.md`.
