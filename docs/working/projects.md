# Projects: setup, pipelines, environments and flags

This file covers the factory's own workspace and its parts, what a project is given when it is added (`std/project` and
setups), its folder moved on the disk, what can be given to it later, how a project's pipelines are run by
the rows of its `triggers` table, a project's environments and their secrets,
feature flags, and the application's own experiments. Read it before changing
how a project is set up, how a pipeline is triggered, or anything an
environment holds.

## The factory's own workspace and its parts

- A new factory (one whose owner its start made: `Node::start`'s `made`)
  is given, as it starts and before `system.started`, a workspace named
  after the product (`brand::DISPLAY`; one of that name is used where there
  is one) holding two projects (`shaped::given`): the **application
  project** (`<DISPLAY>`, a number after it where that is taken), with a
  board and a library, its folder in the factory's place for projects and
  holding each part the factory runs as a file, in its first commit; and
  the **internal project** (`<DISPLAY> internal`), a board and a library
  whose `docs/overview.md` says what the two are for. Each step is kept as
  done (`Standing::Giving`), so a start stopped half way gives the rest.
  `Config::gives_workspace`, said by `serve.rs` unless `--workspace off`
  (`<PREFIX>_WORKSPACE=off`); a test's node gives nothing. The CLI suite's
  commands and every client check but `walkthrough.mjs` and `shaped.mjs`
  start their factories with it off.
- **A factory from before** (an owner, and nothing kept of the parts) is
  offered it once (`shaped::offered`): `part.offered`, a told line in its
  owner's inbox whose place is `settings`, which the client opens as
  Settings, and the Settings panel (`views/partspanel.tsx`); yes
  (`POST /api/parts/workspace` `set_up: true`, `mw part set-up`) gives it,
  no is kept (`part.declined`). Both take `admin`. The offer says what it
  would make (`shaped::given::would_make`, `makes` of `GET /api/parts`, the
  inbox line, `mw part`): the two projects' names, and the projects already
  of the internal project's kind (`given::internal_kind`: called as it is,
  a number after it or not), of which Settings chooses the first at first.
  Yes with `internal` (`mw part set-up --internal <project>`, Settings'
  Internal project) takes that project as the internal one in place of
  making one: put in the workspace, and nothing of it changed (card 633).
- **The parts** (`shaped::catalog`): `blueprints/std/<name>.js` (each of
  `behaviours::SCRIPTS`, its `version` line taken out so that a changed one
  loads as the factory's own, whose version is its hash), `prompts/<name>.md`
  (`std/prompts/<name>.md` as a behaviour names them), `packages/<folder>/
  extension.yaml` (each that came with the installation, `Config::
  packages_dir`), `themes/<id>.json` (the client's three, held to
  the classic client's `src/themes.ts` by the crate's suite), and `settings/std/<name>.toml`
  (each Rust behaviour that takes settings, a line a setting with its
  sentence above it, one with no default as a remark).
- **What ships, kept beside**: each part as it was last written from what
  ships, in the factory's place for the application project's own
  (`<data>/blueprints/projects/<project>/shipped/<path>`), out of the
  repository, so no branch of an agent's changes it. A file that differs
  is the factory's own (`Shaped::own`), and is read in place of what ships
  wherever a part is read: words (`shaped::words::Found::shipped`, through
  which the runner and `agents::carded` find every word), what came of the
  packages (`Agents::came_with`: `mw package list` then says the installed
  copy is not what came, and `mw package update` installs it; nothing
  installs it unasked), the themes offered to everybody (`GET /api/themes`,
  each `part-<id>` with `stands_for` where it is one that ships, which the
  client wears in its place), and what a behaviour is applied with unless
  told (`runner::words::Defaults`, filled in `Engine::read` for a
  setting the request does not say, checked against the behaviour's kinds
  by `shaped::words::fitted`). A file holding the marks of a merge is not
  read.
- **Loaded live** (`shaped::followed`): the application project's folders
  are followed (`hosting::Watch`, and `project.file.changed` of the
  project), and each `blueprints/**/*.js` the factory changed is loaded as
  the factory's own (`modules::Kept::load_in`, no project) as whom the
  parts were given to, within `settings::allowed()`: one that may run a
  command or use a secret is refused, said once, and is loaded by hand.
  Put back as it ships, what was loaded is taken away
  (`blueprint.removed`) and what ships is found again. A part that cannot
  be used as it is (a setting of another kind, a theme that does not read,
  a manifest that does not check, a file still marked) is said once in
  the owner's inbox and as `part.refused`.
- **An upgrade** (`shaped::upgraded`, as the node starts, after
  `take_up`): a part whose file is as it was written is written again as
  it ships, and committed as the factory (`committed`), all said once as
  `part.updated`; a file taken away is left away; one changed here to what
  ships now is only kept beside; one changed here and left
  (`State::left`) is left; any other changed here whose shipped version
  changed is left as it is and waits (`part.waiting`, `State::waiting`):
  a card on the application project's board (`Merge the new <path>`,
  raised where an earlier version had one) whose body is the diff of what
  ships now against what it began from, the diff of the file against the
  same, and the two put together a line at a time (`shaped::merged`,
  diff3 by the base's lines neither side changed, a place both changed
  marked between `<<<<<<< yours` and `>>>>>>> as it ships now`), and a
  line in the owner's inbox. What becomes of it (`POST
  /api/parts/settle`, `mw part take|keep|leave|hand`, Settings), each
  `admin`, each then keeping what ships beside: `take` writes the merge;
  `keep` leaves the file; `leave` leaves it and offers no new version of
  it again; `hand` writes the merge, marks and all, commits it, gives the
  project the usual fleet where it has none and puts the card in `ready`.
  Played by the API suite's `shaped.rs`, which makes an earlier program's
  shipped text by writing what is kept beside while the node is stopped,
  and by the classic client's `scripts/shaped.mjs`.
- **The factory's own stylesheet** (`shaped::styled`): `styles/custom.css`
  of the application project, which is no part that ships (never written,
  merged or refused). `styles/` is followed with the other folders; as the
  file's text changes (its hash kept as `State::style`), and as it is
  switched (`State::style_off`, `PUT /api/parts/css`, `mw part css
  on|off`, `admin`), `part.style` is said, heard by `themes:read`, and every
  page wears it again. Served by `GET /api/parts/style`; what it names beside
  it by `GET /api/parts/style/file`. The client's side is *The factory's own
  stylesheet* in `client.md`; played by the API suite's `ownstyle.rs` and
  the classic client's `scripts/ownstyle.mjs`.
- **The factory's own loading screen** (`shaped::booted`, card 1205):
  `start/booting.svg` and `start/booting.css` of the application project,
  no part that ships either, read as the client's page is served and
  written into it (`served::client::worn`), cleaned of anything that could
  run (`shaped::cleaned`), what they name beside them put in the page as
  `data:` addresses, one that moves by its own animations put in as an
  image of its own (`cleaned::as_image`); switched with the stylesheet
  (`State::style_off`). How
  it stands is `GET /api/parts/booting` (`mw part booting`). The client's
  side is *Starting, and the daemon away* in `client.md`; played by the API
  suite's `booting.rs`, the crate's `cleaned.rs` and
  the classic client's `scripts/ownbooting.mjs`.

## A project's library and records

- A library's records are files as they are (`studio::documents`). A
  document's id is where its file is (`shop-docs:guides:install`), not a
  number, so nothing may split a record's id at its last `-`.
  `Collection::owns` says whether an id belongs to a collection.
- A mockup is known by where it is (`shop-mockups:pricing`), like a document;
  `Collections::record` tries mockups, then documents, for an id with a `:`.
- A new project is given `docs/architecture.md` and `docs/overview.md`,
  unless whoever added it said what it starts with and left its library out
  (`Projects::create_with`). A test of a library clears the folder first, or
  counts those two files.
- A project the factory makes a folder for (an empty one, or none said) is a
  repository from the start, and the files it was started with (`README.md`,
  and the library's two where it has one) are its first commit, made as it is
  made, on `main` (`projects::first`, card 477). Without it the first card had
  no branch and was worked in the project's folder, and where a person then
  made a first commit of their own the starting files were still untracked
  there: the first approved branch that changed `README.md` could not be
  merged over them. It is committed as the fleet commits a card's work
  (`place.keep`): the factory as author, at an address nobody has
  (`<product> <cli>@factory.invalid`), and whoever git says commits there
  as committer; only as somebody git was told about (`user.useConfigOnly`),
  never one it makes up from the machine's names. Where git knows nobody,
  nothing is committed, the files are left added to the index, and the
  answer says so in the fleet's words (`kernel::git::TELL_WHO`). What came
  of it is `first_commit` in the answer to `POST /api/projects` (`commit`,
  `files`, `named`, `says`) and `committed` on `project.created`; `mw project
  create` prints `says`.
- A folder that has anything in it, a repository or not, with history or
  none, is taken up as it is: nothing is written there and nothing of it is
  committed. A folder with files of a person's own and no commit is theirs
  to commit; until they do, its cards are worked in the folder itself, as in
  a folder that is no repository.
- Only a program that runs a factory makes the first commit
  (`Config::commits_first`, said in `serve.rs`). A test's own node does not:
  its projects are repositories with no commit, as the API suite's lanes
  tests expect to begin from, and who git commits as there would be whoever
  runs the suite. The first commit is played by the real program with a
  home of its own (`begun.rs` in the CLI suite).
- A file written through the factory is said once, by whoever wrote it. It
  is held (`projects::writing`) from before it is on the disk until it is
  written down as the project's, and a look over the folder
  (`Projects::scan`) says nothing of a held file: one between the two said
  a plan was the system's, and its cards named no agent (card 475,
  `looked.rs` in the studio suite). Something new that writes a project's
  file through the factory holds it the same way.

## Where a project is drawn

- `mw project place`, `POST /api/projects/{id}/place` (`projects::under`,
  card 1476): under another project, in a named group, or at the top, for
  everybody, whatever its folder. Kept by the project's id in the factory's
  durable state (`project.drawn`), in one write with the event of that name.
- It is never under itself or one under it, checked inside the write. A
  project forgotten takes its own place with it and leaves what was under
  it at the top; one given another id keeps both.
- A reader who does not open the project above is not told of it
  (`Project::seen_by`), so the event says only what kind of place it is.

## A project's folder moved

- `mw project move <project> <dir>`, `POST /api/projects/{id}/move` with
  `to`, *Move folder…* on the project's row (`projectLines` in
  the classic client's `src/views/outline.tsx`). The folder itself becomes `<dir>`, which is
  not there or is empty; refused inside the project, inside the factory's
  data, onto another project's path, or where the folder above cannot be
  made. Into the factory's own place for projects it takes
  `projects:write`, anywhere else `admin` (`Projects::destination`).
- Where a project's folder is, is asked of its row each time
  (`Projects::dir_of`): the runner's steps (`Engine::workdir`), an agent's
  turn and its wall (`Agents::workdir`, `walled`), places, the library,
  documents, mockups, the Git page, the Trash. Nothing keeps a project's
  path but its row: a turn's `cwd` and a lane's `.lanes/<card>` are said
  from the top of the project. What follows a folder by its path follows
  it again on `project.moved`: the settings files (`Settings::follow`),
  the project's own behaviours' files (`api::filed`), the libraries
  (`served::library::follow`) and the repository (`api::routes::git::follow`,
  which follows its branches too). Something new that follows a project's
  folder hears `project.moved`; something new that keeps a project's path
  keeps it relative to the project, or is changed in `settle_move`.
- Nothing is moved from under what works in the folder: whatever starts
  work there holds a use of it (`projects::using`). A turn (`Agents::run`),
  a `shell` step, a package's action (`ActionCx::workdir_in_use`) hold one
  that a move is refused for, naming it; git for a place (`place.*`), a
  service being started, a file written, removed or put in the Trash
  through the factory and a look over the files hold a brief one
  (`Projects::briefly`, `ActionCx::workdir_briefly`), which a move waits
  for, thirty seconds at most (`using::PATIENCE`). A running service is
  refused for by `folders::project_folder` (it holds no use once started),
  as is a turn in hand not yet given to its agent. Once a move has begun
  every new use waits for it, then finds the folder where it went.
  Something new that works in a project's folder takes a use: `using` if
  it may take long, `briefly` if it is over in a moment.
- It is one note and one write, with the disk between
  (`projects::moving`): the note of what is to be done (`MOVING` in the
  factory's `kv`, with `project.moving`), then the folder renamed, or
  copied beside its new place under a name of its own and put there by
  one rename, then the old one removed (`projects::shifted`); then the
  repository told (`git worktree repair` with the new place of each
  worktree that was inside, `shifted::repair`); then the row, the note
  taken away and `project.moved` in one write, with what is owed to the
  project's channel (`OWED`), said by `folders::project_folder` and taken
  away. A start finishes every note before anything is taken up
  (`Projects::finish_moves`, first in `api::take_up`), going by what is on
  the disk (`shifted::finish`); one that cannot be finished is taken away
  with `project.unmoved`. A copy of the factory takes neither note.
  Played stopped at each place (`Stop`) by the API suite's `shifted.rs`.
- An agent's program keeps a conversation by its folder, so one kept in
  the old place is begun again (`agents::remembered`, `at` beside what is
  kept of it).

## A project's id changed (card 1326)

- `mw project rename <project> [<name>] --id <new-id> [--move-folder]`,
  `PATCH /api/projects/{id}` with `id` (and `move_folder`), *Change id…*
  beside *Rename…* in the project's gear and row (`projectRename` in
  the classic client's `src/views/outline.tsx`, shown to whoever holds `admin`). The
  factory owner's (`admin`): every run stops with the daemon to carry it,
  and every key and script that says the id comes to say the new one.
  Refused before anything is done where the id is not what a name comes to
  (`kernel::text::slug`), is the factory's own (`kernel::paths`), another
  project's, an id another project had (for good: below), a project's in
  the Trash, while another change waits, and while anything works in the
  project (what holds a use of its folder, its services, its turns in
  hand), naming each (`Projects::new_id_refused`, `note_new_id`,
  `folders::renamed::change_id`).
- **Carried as the daemon starts, never under one at work.** What a
  running daemon holds in memory is held by the id (a project's journal,
  its conductor, its instances, its folders), so the route writes a note
  (`projects::newid::RENAMING` in the factory's `kv`, with
  `project.id.changing`) and asks the daemon to start again at once
  where something keeps it running (`Restarting::ask`: `mw up`, the
  desktop app); otherwise the answer says it is carried at the next start.
  `folders::renamed::carry` runs before `Journal::open`, as `repack`'s
  leftovers are cleared, on the files as files: the project's own journal,
  `search.db`, the files beside them, and the factory's database last, in
  the write that marks the note carried. Then `renamed::take_up` (first in
  `api::take_up`, beside the folders' moves) makes the old id an alias,
  takes the note away and says `project.id.changed`, one write
  (`Projects::finish_new_ids`), and the channel is told
  (`projects::newid::OWED`). Each step finds what it did when it is done
  again; the API suite's `reidentified.rs` plays a stop after the note,
  after the project's journal, after every file but the factory's, and
  before the alias (`renamed::Stop`).
- **What is carried.** Every column called `project` of every table but
  `events` (so a new table is carried without a word here: name the
  column `project`); `projects.id`; the project's row in the Trash; what
  `kv` keeps of it (next); the channel named after it where it is the
  project's and no channel has the new name (else it keeps its name, said
  as `channel_kept` and told there with why, card 1441); `emit:` scopes of keys, people, grants and slots whose
  topic has the id as a word, and the names of the keys the factory made
  for it (`otel-<id>`, `measure-<id>`); a pipeline's contract's `topic`
  and `std/fill`'s, by the same rule; what instances were applied with
  and hold, and what a step or run under way was handed: a `project` that
  is the id, `projects` lists (what a principal opens), its conductor
  (`conductor:<id>`), a `topic` with the id as a word, a `channel` that
  was renamed; the conductor as a member of channels, projects and
  workspaces; what follows, an inbox line or a message is about. The
  guards that keep a row's project from changing (`runs::schema`'s
  `BEFORE UPDATE` triggers) are let go of in that write and made again
  word for word before it is kept. Beside the databases: the factory's
  place for its own files (`projects::own::kept_at`), its environments'
  secrets and telemetry key, sealed again under the names that say the
  new id (`Secrets::carry_project`), its measuring key for agents, and its
  settings files (`<brand>/<kind>/<id>.toml`).
- **What `kv` keeps of it** (`folders::renamed::kept`). Only the kinds
  written down there are carried. Nothing is guessed from how a key reads:
  a project may be called `std`, `cursor` or what its workspace is.
  - `KEYED` lists the kinds a project is the key of, each with how its keys
    say it: the id alone, or the id and a `/`, a line break or a space.
  - `SAYS` lists the kinds that say a project in what they keep, such as
    the versions of blueprints it loaded or ran (`behaviours`).
  - A new kind is on neither, and is lost to a project given another id.
    So `crates/folders/tests/suite/kinds.rs` reads the source for every
    kind there is, and fails until yours is in `KEYED` or in its `OTHERS`.
  - Every kind of `KEYED` is played in `renamed.rs` beside it (`by_key`).
- **What is not, and why.** Events are kept as they were said. Cards and
  rows keep their ids, which begin with the old id, with their branches
  and worktrees: every reference to them (relations, histories, instance
  keys such as `role-shop-agents-1`, comments, links) would otherwise have
  to change with them. So an id a project had is known for good
  (`project_aliases`, the last step of the projects' list): a record's id
  is found through it (`Projects::former`, `Collections::rows`,
  `Collection::formers`, filled where tables are read), and no other
  project is ever given it. New records are numbered on under the new id.
  Agents keep their names, pools and instance keys theirs, and the
  project's journal its name and file (`journals.name`, never shown), so
  that every handler's place stays where it was. So a journal's name says
  the id its project had when it was made, and whose it is, is what its
  row says (`Journal::project_named`, which `Engine::whose_heard` asks):
  read from the name (`journal::project_of`), what was said in the
  project's journal was nobody's to its own instances, and its fleet took
  no change of its team (card 1356; `reidentified.rs` plays a team
  applied after the change and a card worked, stopped anywhere). The next
  arrangement names the agents it brings up for the new id
  (`<new-id>-<row>-1`), and those of the old leave as they finish, as for
  a row called something else. A key's secret is hashed,
  but its scopes are not: the key is the same key and needs no making
  again. The folder moves only with `--move-folder`, by the move a folder
  always moves by, before the note.
- **The old id answers for a while** (`projects::aliases`): in commands,
  the API and links, for as many days as the factory keeps an alias
  (`DAYS`, 30, unless the owner says: `mw project aliases --days N`,
  `PUT /api/project-aliases`, kept in `kv` as `projects.aliases`, and
  worked out from when the id was changed each time, so it holds at once).
  The doors ask it before any route is matched (`api::aliased`, wrapped
  around the router: a layer of the router runs after matching): the part
  after `/api/<family>/` that is a `{project}`, `?project=`, a JSON body's
  `project`, a topic a script says (`/api/emit/…`, `/in/<key>/…`); a link
  of the client's, a library's, page's or site's is sent on (308). While
  no alias answers nothing of a request is read. Past it the old id is
  refused, saying the new (`Projects::missing`).

## What a project starts with: `std/project`

- What a new project may start with is settings: rows, never a text.
  Setting a project up is the Rust behaviour `std/project` (version 3,
  `crates/behaviours/src/project.rs`), applied for it as whoever adds it
  (`usual::give`; the apply is waited for and its run's outputs are returned
  in the answer). It is one step, `project.set_up`, kept as it goes, so a
  project the daemon stopped half set up is set up the rest of the way when
  it is back. Its rows are what the project starts with.
- Each row is a blueprint (one that ships, a package's, or somebody's own) and
  what it is handed. The shipped default is that behaviour's own `rows`
  (`usual::shipped`): a board, a fleet, a library, and A/B tests,
  pipelines, environments, flags and a design library, the last five given
  only where asked for. Card times are no row: every card's are on it
  (`board.md`, *How long a card took*). Features are no longer a row: they are cards of the board
  (`board.md`, *Kinds and parts*), and a row of a retired behaviour a
  factory kept in a setup of its own is left out (`usual::RETIRED`). A new factory's new project runs no text at all (`setups.rs`,
  `simulated::made`). A row has: a name; what it is called where a person chooses it (Board,
  Fleet, Docs: `title`); how it is said in a sentence (`said`); a description;
  its blueprint or behaviour; whether it is on unless said; what it cannot be had without;
  which of its blueprint's params are told the project; and the table it
  gives.
- The table a row gives lets `usual::lacking` tell somebody who asks for a
  record of that table, in a project that has none, the one command that
  gives it.
- What a row is and what is decided about rows are plain functions with their
  cases (`deciding::setups`, tested by the deciding suite's `setups.rs`):
  `rows` reads them; `chosen` works out what a request asks for (it hands
  every row on, those not asked for switched off, so that what one row needs
  is said by the row that gives it); `came` says what a row evaluates to as it
  is reached: already there, left out with a reason, or given.
- The applying is `std/project`'s one action, `project.set_up`
  (`setup::given`). It calls `came` for each row in turn and applies what is
  to be given through the runner as somebody asking (`Engine::apply`), as
  whoever applied `std/project`, at the top level (not under `std/project`),
  under no environment, and waits for it. So what a project starts with is
  exactly what that person could have applied by hand, and `std/project`
  itself is over once its run is.
- The fleet's row is `std/fleet`, the behaviour, applied for the project told
  its project and its channel; nothing is written into the project's folder
  for it. A row of `fleet` (a setup a factory kept from when a project's own
  fleet text was written for it) gives the same. A folder that came with a
  fleet text of its own is given none (`setups::theirs`), and its text is
  never applied by adding the folder. `mw fleet init` gives a project the
  fleet that ships as this row does, and writes nothing; `mw apply fleet`
  for a project is `std/fleet` told its project and channel
  (`given::named`). A project's own fleet text from before is no longer
  run (*As built: nothing runs a text by default, and an upgrade
  carries what runs*, `behaviours.md`).
- A project may be made with its fleet reporting in a channel there is
  (`channel` of `POST /api/projects`, `project create --channel`, the
  dialog's *Its fleet reports in*): the fleet row is handed the channel's
  id in place of being told the project's, so no channel of the project's
  is made (`fleet.md`, *Where a fleet reports*). Checked before the
  project is made; refused where no fleet is asked for.
- `std/project` applies each row as whoever asked and makes nothing itself.
  Somebody who may not apply a blueprint is given the project alone and told
  why. A row left out for lack of what it needs (a fleet with no board) is
  reported and is not an error.
- A list param's default is not taken as the name of a blueprint where the
  side panel's two levels are worked out: what
  `std/project`'s rows name stays at the top level, where somebody applies it.

## Asking for a setup

- A project starts with what whoever adds it asks (`set_up`), and with the
  default setup's rows that are on where the request says nothing (card 1358).
  `set_up` is `true` (every row that is on), a list of the default's rows by
  name, each optionally with what it is handed
  (`{ "name": "board", "with": { "columns": [...] } }`), rows of the
  request's own (a row that says its `blueprint`), or
  `{ "setup": "<name>", "rows": [...] }`. `mw project create --setup <name>`.
- A request that says nothing is set up as `true`: the API, the command line
  and the client give the same project for the same ask, and what that is is
  the factory's default setup, which its owner changes (philosophy 0001).
- `false` adds the project alone, with its first two documents. An empty list
  also adds it alone, and gives no documents.
- The answer always says what was set up (`set_up`): each row given, by its
  name, with its instance; `left` and `there` where any; `{}` for nothing.
- A test of the API suite that only needs a project to be there says
  `"set_up": false`, so that no fleet is started for it.
- The command line and the client's dialog ask for the usual rows unless told
  not to (`--bare`, a switch). A test, a check or a package's example that adds
  a project through the command line says `--bare` unless what the project
  starts with is the subject.
- The command line leaves a row out by name (`--without`); neither it nor the
  client names a blueprint.
- A row's `with` is refused where it names something the row is told of the
  project (`told`: the fleet is told its project and channel, which its
  blueprint says itself), and a param its blueprint does not take is left out
  and reported in its apply's message.
- What each row takes is `GET /api/starts` (`?setup=<name>` for a setup's
  rows; `usual::settings`): its behaviour's settings as its `Meta` says
  them, less what it is told (a package's or somebody's own blueprint, as
  its text says them); a row of `fleet` is `std/fleet`'s. The dialog that adds a project draws them under
  each row, folded, as the apply drawer draws a blueprint's params
  (`ParamField`), and hands on only what somebody wrote (`askedOf` in
  the classic client's `src/startset.ts`). Nothing in the client names a param.

## Setups a factory keeps

- A factory may keep setups of its own (`setup::setups`, in its small durable
  state under `project.setups`, which a copy takes): named ones, saved by
  whoever may add projects and apply (`projects:write`, `blueprints:run`), and
  one default for new projects (`default`, saved by whoever holds `admin`).
  The default is then what `set_up: true` means and what the client is handed
  (`usual::the_usual`).
- Each save or removal is one write with its event (`project.setup.saved`,
  `project.setup.removed`, kept by the factory's journal for good).
- `GET /api/setups` lists them with what ships and which is the default;
  `PUT` and `DELETE /api/setups/{name}` save and remove.

## Starts offered in the client, and given later

- The client is handed the rows (`project_starts` of `/api/meta`) and draws a
  switch for each. Each row says where it is offered (`offered`): `adding`, in
  the dialog that adds a project (`offeredAt` in the classic client's `src/starts.ts`), or the
  name of something it needs, on whose page it is offered (A/B testing: `board`,
  first in the Details of the Tools panel beside the board, `startDetails` in
  the classic client's `src/views/starts.tsx`).
- `offered` only decides where a switch is drawn. By name, any row can be
  given while adding (`--with ab`, `set_up`) or to an existing project
  (`POST /api/projects/{id}/starts` with `names`, `usual::give_later`): the
  same asking of the same blueprints as the caller, refused whole without
  `blueprints:run` (checked before anything about the project is revealed),
  rows left out with their reason where they lack what they need, idempotent.
- What a project has is what is alive in it of a start's blueprint (`used`,
  the project's list of blueprints; `hasOf` in the client), never "a table
  exists", since a table outlives what looks after it. So the board page's
  line turns on and not off: stopping the instance (under Activity) keeps its
  table and records, and the line then gives it back over what was kept.
- While a start is being given it is asked for once (`giving` in
  `starts.tsx`); on, it is closed; lacking what it needs, closed with why; for
  somebody who may not apply, no line while off and a sentence while on.
  Checked by the classic client's `scripts/detailswitch.mjs`.
- Something new a project starts with is a row of `std/project` and nothing in
  the client; something new offered on a page is that page handing its
  Details `startDetails` (the `lead` of `TableDetails`).
- The design row (`std/design-library`, `--with design`, `mw design init`) writes
  the design library that ships into the project's `design` folder where its
  files are not there (`design.init`; [design.md](design.md)).
- The insights row (`std/insights`, `--with insights`, card 864) is off unless
  chosen, and makes no table and sets no pipeline: it puts the `insights` thing
  in the project's outline (`outline.put`), a line drawn only where an outline
  puts it, which opens a one-screen guide (`views/insights.tsx`). There a
  starting point (Build times, Deployments, Merge trains, from
  `examples/insights`' contracts with their shaping left out, or a blank one)
  is set as a pipeline that fills a table (`PUT /fills/<project>`), a key that
  says its topic and nothing else is made and shown once, and the one line a
  script runs is shown to copy; the table appears with its first row. Nothing a
  factory or a project is made with fills Insights. The project's New… offers
  it later (applying `std/insights`). The full guide is `docs/recording.md`,
  carried as the guide `recording`.
- The environments row (`std/environments`) makes `dev` and `prod` with no
  variables unless its `names` says others (action `environment.ensure` of
  `blocks`, as whoever adds the project). It is off unless asked for, because
  a project with several environments has every apply name one
  (`environments::held::must_choose`), which would refuse the first-run notes'
  commands (`written.rs`). What the project has of it is its environments
  (`has`), not a live instance.
- What a project starts with is applied under no environment, by the empty
  environment name, which no request may say.

## Applying what a project lacks, and forgetting a project

- A start applied by hand to a project that lacks what it works on (a fleet
  and no board) is not refused. The apply's `said` names the command that
  gives the missing piece (`usual::lacks`); the command line prints it and the
  client shows it. A fleet that is up before its board works the board once
  it is there. The built-in assistant offers the board before the fleet, and
  says the same where it is asked for a fleet first.
- Forgetting a project stops nothing of what was applied for it and is not
  refused for what runs (a project can be let go of and taken up again with
  its fleet). Only the factory's own go with it, as it is forgotten: its
  conductor and the process that keeps its runs (card 1378). The answer
  lists what is alive that was applied for it, its agents that are up and its
  channels (`still_running` in `crates/api/src/routes/work.rs`), each kind
  only to whoever may read it, and the command line prints the command that
  ends each.

## Who made a project, and a name that is taken (card 1462)

- A project's row keeps who made it (`made_by`: a person, an agent, a key by its id as `key:<id>`, or a conductor)
  and through which door (`made_through`), both said by `project.created` as `by` and `through`.
- The doors are `the client` (its cookie), `the command line` (which sends `x-door`), `the bot`, `the API`
  (anything else), `blueprint <name>` (`project.begin` in a step) and the factory's own (`api::state::Door`).
- The project's page says it under its name (`projectmade.ts`), and `mw project list --who` lists it. A project
  made before this keeps neither, and says so.
- A name that is a project's already, by its id or its name whatever its capitals, is refused by every door.
  Whoever opens that project is told which it is and who made it (`Projects::taken`).
- Anybody else is told "`Shop` is taken: call this one something else", and nothing more (`created::only_taken`).
  It is one sentence and one status for a hidden project's name, its id, an id it had and a folder held for it.
- Calling a project something else says the same of a name another project has (`Projects::rename`). Both ask
  `opens` of whoever asks inside the `projects` crate, so a route, a step and the built-in assistant all have it.
- Nothing is made as `name 2`: `project.begin`'s `anew` means a new project or none.

## What is kept for a project that was taken away (card 1875)

- **An id or a folder kept by an entry in the Trash makes no new project**, by its name or its path, whoever asks
  (`projects::claimed`). It is asked in `Projects::taken`, and again in the write that makes the row.
- Whoever opens everything is told it is in the Trash, with the commands that give it back or delete it for good.
  Anybody else is told `only_taken`, and so is somebody who opens the id, which may be another project's by now.
- **A folder with something in it, at the place a new project would get, takes `admin`**, as one named by its path
  does. That is what stays on the disk of a project deleted for good.
- **A making cut off is finished by its maker alone.** Who makes which id, and where, is written down before the
  folder is made (`kv` `project.making`) and taken away in the write that makes the row.
- While an id or a folder is being made, given back or deleted for good, nobody else begins on it
  (`Projects::hold`). Two who make one name at once are one project and one refusal.
- A making cut off in a factory from before has no such note. Its folder takes `admin`, or is moved away.
- What chooses a name by itself asks `Projects::is_free` first, as the factory's own two projects do.

**Two projects of one id** (`projects::Twice`) are what a factory may have from before: one made over another that is
in the Trash. What is kept under the id is both's, and nothing tells it apart.

- Nothing of either is changed. `mixed` on `GET /api/projects` and `mw project list --who` say it to whoever opens
  everything, and to nobody else.
- The first's entry, and what was deleted from it, is listed to and given back by whoever opens everything alone.
  So are both entries once the second is in the Trash too.
- One of the two deleted for good, by hand or by its days, takes its entry and nothing else
  (`Trash::project_gone`). The last of them takes everything.

## Removing a project whole (card 1463)

- `mw project remove` and the client's Remove… (`removeproject.tsx`) say first what goes
  (`GET /api/projects/{id}/remove`), then stop what runs for it and take its agents away
  (`Agents::forget_project`), archive its channels and forget it into the Trash (`crates/api/src/removed.rs`).
- What was applied for it (but its conductor and what keeps its runs) and the channels archived are kept with
  its Trash entry (`removed`). Given back, its channels are given back and each is applied again, as whoever
  gives it back, so its fleet brings its agents up again.
- It takes `projects:remove`, which the owner holds and may give; whoever holds it holds, while removing, what
  each part takes. Forgetting a project (below) still stops nothing.

## A new project's first steps (card 1422)

Six narrow actions carry a new project from its brief to building, each
under `projects:begin` (spec @-topics-1377, decision 0044). They are
registered by `setup::started` and done by the runner as whoever asks.

| Action | What it does | Done by |
|---|---|---|
| `project.brief` | A project with its board, library and channel, no fleet; the brief its page. One of the name that whoever asks opens is given what it had not | `project.begin`, `channel.ensure`, `page.make` |
| `interview.start` | Its interview begun once (`std/guided` unless named), keyed `interview` | `Engine::apply` |
| `team.propose` | The team file written as a draft (`<product>/drafts/teams/`), changing nothing | the project's files |
| `team.apply` | Its fleet given where it has none, then the draft applied as its team file | `std/project`'s `fleet`, `Settings::apply` |
| `workspace.set_up` | Environments, a pipelines file and pages, from a list or a TOML file | `environment.ensure`, `Settings::apply`, `page.make` |
| `build.start` | The first column's cards that wait on nothing still open moved to `ready`; of one `release` where it says | `board.list`, `board.move` |

**A brief goes on only in a project whoever asks opens**
(`setup::begun::goes_on`), and so does `project.begin`. A project of the
name that they do not open is refused as every taken name is, in the same
words with `anew` and without. It is asked before anything is made or
applied, and nothing is written there.

One other project is gone on in: the one this asking made before it was
stopped. Its row says so (`made_by` is this very caller, key and all, and
`made_through` this door or blueprint), and its maker opens it now. The
rest of the step is then held to that project too (`usual::maker`), as it
is where the step has just made one.

Applying a team also takes `agents:write` from whoever asked, before the
step borrows anything or gives the project a fleet.

The interview borrows rights only when both `std/guided` and
`std/guided-step` resolve to the versions that ship. Another blueprint
or a replacement runs with the caller's rights alone. Each blueprint
they start needs its own `run:<name>` or the caller's `blueprints:run`.

Without `projects:write`, the interview can create `steps` or reuse one
declared by a shipped `std/guided` process in this project. Older versions
and columns added by hand are fine. If the declaring process cannot be
verified, ask someone with `projects:write` to start the interview.

For a `params.table` other than `steps`, the caller needs both
`records:write` and `projects:write` because the interview declares that table.
Any `params.defaults`, even an empty list, takes `records:write`.
A different channel takes `channels:write` and an agent turn takes `agents:write`.

A brief or a team can borrow rights only for shipped setup blueprints.
Before making anything, the factory checks `std/project` and each selected
row. A replacement or custom row runs as the caller and requires
`run:<name>` or `blueprints:run` plus the rights its steps use.

A fleet started with borrowed rights cannot call a custom stage. Someone
with `blueprints:run` and the fleet's required rights can take it over
with `mw apply --process <id> --force`. The fleet and the children it
applies then run with that person's rights, including after a restart.
Until then none of its steps begins a project, a team or an interview:
each of these steps but `build.start` is refused there (security.md).

**Every door is one path.** A blueprint's step calls the action; the API's
`POST /api/begin/<step>`, the command line's `project brief|interview|team|
workspace|build` and the bot's same lines ask `Engine::act`, which does the
action as a step would, with no run around it (`runner`'s `door.rs`).

**Each step is credited to whoever asked** (decision 0024), said once as
`project.begin.step` with `action`, `project` and `by`. An action done by
others asks them through `ActionCx::call`, as whoever asked, holding what the
step needs. `std/conductor` is not changed: it stays a supervisor.

**Tested** by the API suite's `firststeps.rs` and the CLI suite's
`firststeps.rs`.

## How a project's work is run (card 1426)

A project runs its work in one of four modes, Autopilot until it is said
(spec @-topics-1377). It is the one row of its table `run-mode`, given as
it is first said, and the record is kept in every mode.

| Mode | Who decides the next step |
|---|---|
| `guided` | A guided process, and a person approves each gate |
| `autopilot` | A guided process; a gate passes as its checks pass, and a person is asked when rounds run out, or for spending, publishing or deleting |
| `agent` | The agent, by its own judgment, with `mw` as its tools |
| `direct` | The person, step by step in the channel |

It is changed at every door alike: the palette's *How its work is run*
(the classic client's `src/views/runmode.tsx`), `mw project mode <project> <mode>`,
`PUT /api/projects/<project>/run-mode`, a cell, and its `process` settings
file. The conductor keeps nothing of it. `interview.start` begins nothing
under `agent` or `direct`, and a page's simulation is made by
`std/simulate` under the first two and by `std/visualise`, in one turn of
its agent, under the last two (`topics::visuals::maker`).

Having fewer people asked takes `gates:write` (decision 0047): from `guided`
to any other mode, and from any to `agent`. The rest takes `projects:write`.

**Tested** by the API suite's `runmode.rs` and `gatesopened.rs`.

## Pipelines and triggers

- A pipeline's steps run behind the wall, as whoever applied
  `std/pipeline`, the owner too (card 759); what they are shown besides
  the project's folder is the project's `command-wall` setting, given
  beside its board and kept in its `commands` settings file
  (`docs/working/security.md`, *Commands run for somebody*).
- What runs a project's pipelines, and its flags, are behaviours that ship
  as JavaScript (`behaviours/std/pipeline.js`, `pipeline-at.js`,
  `flags.js`; `docs/working/behaviours.md`, *As built: hosting, flags
  and pipelines*), standing in for the texts of the same names, which are kept by
  their versions until texts go. Their handlers are heard in the order
  their meta says them (`on.heard-1`, …): a run's turn is `on.heard-9` of
  `std/pipeline@5`. What is said below of a text's steps is what the
  behaviour decides, step for step.

- A project's pipelines are its own blueprints (`pipelines/<name>`), run as
  the rows of its `triggers` table say (`std/pipeline` declares the table;
  *Pipelines and triggers*, above): by hand (`pipeline.asked`,
  emitted from outside as whoever asks), as a branch moves
  (`project.branch.moved`, said only where a trigger asks), as a card comes to a column, a set time after it
  last ran (`every`), and at a time of day with its zone (`at`).
- Its fields read plainly (`std/pipeline` 7, card 1092): each declares a `label` and a
  `description` (`on` is headed Runs, its options By hand, As a branch moves, As a card comes to a
  column, Every…, At a time of day; `with` is Handed to it, each `name=value`), `branch`, `column`,
  `every` and `at` are shown in a row's form only where `on` says their way (`shown_if`), the
  fields are grouped How it runs and What it runs, and `pipeline` offers the project's blueprints
  (`offers`). The table is declared again as the instance comes up (`instance.active`), so a
  project's triggers from before read so too; an instance on 6 is answered by 7 (`behaviours::WAS`).
- Whoever applies `std/pipeline` is asked as they apply it for what it and its children say as them,
  each topic by its name (`std/pipeline` 9, cards 1570, 1573): `emit:pipeline.fired`, `.refused`,
  `emit:pool.asked` and the rest its pool says, `emit:later.over`, and `inbox:write`. A key holding
  just those is let in; one without one is refused at once, naming each and the command that gives it.
- A run's place is taken only from the pipeline's own pool (`std/pipeline` 10, card 1645, decision 0052):
  its wait for `pool.granted` says `scope: tree`, and the pool is started under the pipeline. A key that
  starts pipelines holds `emit:pool.granted`, and what it says of a place is acted on by no fleet.
- That a row's time of day came is the factory's own saying (`triggers.due`, `settings::due`, asked by
  `std/pipeline-at` 4): `pipeline.due` is said as `system`, of the step's instance, so only what started
  it hears it (`scope: own`), and asks no `emit` of anybody. What the pipeline then runs is still held
  to what whoever applied the triggers may do, and its own topics are theirs to hold.
- A row of the clock that comes due and runs nothing is told in the inbox of whoever applied
  `std/pipeline` (why `missed`): one whose pipeline cannot be run, about its row; and a failed run
  of what keeps the clock's rows (`std/pipeline-at`, `std/later`, its own `due`, `waited`, `first`,
  `started` and `changed`), about the process, heard as `run.failed` of its own (`slipped`).
- What it holds for what it calls names `secrets:use`, a scope there is (8). An instance on 7 or 8
  is answered by 9, one of `std/pipeline-at` 3 by 4. Tested by the API suite's `pipelinesheld.rs`
  and `shippedjs.rs` (what every shipped blueprint holds or requires, the owner holds; what each
  says in its cases, it requires).
- They are rows and not handlers each pipeline writes, because a pipeline run
  again is applied over, which ends its own handlers.
- Which rows fire, under which key and handed what, and which go by the clock,
  is a block's (`deciding::triggered`: `triggers.fired`, `triggers.timed`,
  with their cases). A run is handed only what its pipeline declares it takes;
  a name asked by hand that it does not take is refused. A row runs its
  pipeline as whoever applied `std/pipeline`.
- A row says what more its pipeline is handed in `with` (`name=value`, each
  read as its param's kind, as a row of `segments` does). The cell takes
  `shell` and `secrets:use` beside `blueprints:run`, since a value may reach a
  command or name a secret of whoever applied `std/pipeline`. Writing any row
  takes `blueprints:run` (each cell says so).
- Every run is a `call` of the pipeline under its key by a handler that takes
  turns by that key (`go`). A run asked for while one under the same key is
  going waits for it, in the order asked, and is taken up after a stop. Inside
  its turn it asks the project's pipeline pool for a place by its key
  (`std/pool`, `<project>/pipelines`, `at_once`) and gives it back however the
  run ended. The turn, not the pool, keeps one key's runs apart: two requests
  for one name in a pool cannot be told apart.
- A row that names no key runs under the pipeline's name and the
  environment's (`pipelines-deploy-prod`), since an instance is under one
  environment for its life.
- Somebody who asks by hand is checked first for `blueprints:run` and for what
  the pipeline says it runs with (`actor.holds` with `scopes`; `admin` where
  the pipeline says nothing, since it then runs with everything whoever
  applied `std/pipeline` holds). A refusal is emitted (`pipeline.refused`,
  with what they lack) and told to them in their inbox (`inbox.tell`, in the
  sentence `triggers.refused` makes).
- A version of a blueprint that what they hand over names is asked of them
  first (`std/pipeline` 11, card 1917): one of a project they do not open is
  refused as one nobody has. `security.md` says how, under *What an event
  hands over*. An instance on 10 is answered by 11.
- What goes by the clock is `std/pipeline`'s own: `std/later` for each
  `every` row, begun again each time it ends, and a `std/pipeline-at`
  child for each `at` row.
- Branches are followed only for a project something asked for
  (`branches.follow`, `places::branches`, kept in memory and asked again on
  `system.started`), with `hosting::Watch` on `refs/heads` and `packed-refs`,
  by the one follower of the repository its Git page uses too
  (`api::routes::git::follow`). What each branch was last reported to be is
  kept in the project's journal in the write that emits the moves
  (`places::branches::said`), so a move made while the daemon was away is
  emitted once it is back.
- The simulation plays a run asked by hand, stopped at every point and
  restarted (`crates/api/tests/suite/triggering.rs`).
- A pipeline checks an API with the action `requests.run` (`folder`, and
  `environment`): every saved request of that folder sent in turn, each
  answer kept with what came of its checks, the step failing where one
  failed (`failing: false` says not to), and what it came to measured
  and said as `requests.ran` (passed, failed, how long). One request to
  an address outside the factory is `http.request`, which takes
  `http:send` of whoever applied the triggers (`crates/requests`;
  played in the API suite's `checked.rs`).
- A pipeline publishes the project's site with the action `design.publish`
  (`to`: a folder of the project, `site` unless said; `served::sites`,
  `docs/working/design.md`, *Websites*), as whoever the run is: a step like
  any other, before a step that copies the folder where it is served.

### Pipelines that fill a table

- A project's pipelines are listed together on its Pipelines page as rows
  of one table, each said by what it does, what sets it off and what it
  writes or runs (card 901: `build.ran → Build times`, `as main moves →
  gates`), with no kind beside: those that run (above: its own
  blueprints, run as its triggers say) and those that fill a table (card
  805; `compare/target/connect/PIPELINES.md` is the design). `mw pipeline
  list` lists both so (`settings::printed::runs` for the triggers'). One that
  fills is a **contract**: a row of the project's `fills` (model `fill`:
  `title`, `contract`, the contract as TOML, and `on`), said in its
  pipelines settings file beside the triggers (`settings::file::KINDS`).
  The contract is read and checked by `typed::contract` (a pure reader, its
  cases in the studio suite's `contracts.rs`), at every door that writes
  the row (the model's `fits`); `source.kind` other than `event` and `when`
  other than `each` are read and refused as not yet done, so the format is
  fixed for what comes later.
- Its versions are the row's history: each change of `contract` is a line
  with who made it, its text before kept in `record_earlier`; the version
  is one more than those lines (`Fills::show`).
- What runs them is two blueprints that ship as JavaScript: `std/fills`
  (labelled `keeper`, called "Keeps the pipelines that fill", card 901),
  one a project, applied as whoever sets the first contract
  (`settings::Fills::set`, as `automations` applies `std/automations`),
  declares `fills` and keeps a child `std/fill` going for each contract
  that is on and can run (`as: fill-<row id>`, given the project, the
  pipeline by its name and its topic; its process is called by that name,
  `process_name`), and since 3 a `std/synced` given the pipeline by its
  name and its row as `row` (2 gave it the row as `pipeline`, which an
  instance begun so keeps), keeps it paused when paused, stops it when
  removed and starts it again when the contract changes. A `std/fill` hears its contract's topic
  (`on: "${params.topic}"`, `outside: true`: the runner fills a setting in
  what an outside handler hears, `runner`'s `trigger/heard.rs`, and
  only to a topic that may be said from outside). A door's write of `fills`
  is answered once the keeper took it and the child it started has begun
  to listen, so what is said next is heard.
- **Paused, a fill keeps its place** (card 1637; `std/fills` 5, `std/fill`
  6). The keeper applies a paused pipeline's `std/fill` again with
  `paused: true` rather than stopping it (`fill.contracts` says `paused`).
  Its handler says `paused: "params.paused"`, so it takes nothing and its
  place stays (`runner`'s `trigger/paused.rs`). Turned on, it is applied
  again without it, and its rounds take what was said meanwhile, in order.
  A pipeline removed is stopped; set again, it is another, begun from then.
  A paused fill does not hold its table: one whose every handler is paused
  (`Engine::is_paused`) is passed over as a table is removed. The list and detail
  of event pipelines report this as `at_rest`. Follow `handler.paused` for the
  fill instance and read again then, since `instance.updated` can come before
  the handler reaches its pause. Turned on with
  that table in the Trash, it is refused and stays paused (`may_fill_again`):
  given back, it fills it; deleted for good, its next round makes it again.
  `std/fill` 6 is `carried`: a round under way as it is paused ends before
  its handler goes over, and is never cut short. Turned on before that pause
  landed, the later asking stands (`carry::carried_elsewhere`).
  Turned on with its place behind what its journal took out, it is said
  possibly incomplete (`fills::incomplete`, the answer's `incomplete` and
  the page's), never by how much. One paused by
  `std/fills` 4 has nothing filling it and no place: after an upgrade it
  stays so until turned on, then fills from then and says so (`unkept`).
  Either is said in the `record.updated` of the very write that turns it on
  (`contract::INCOMPLETE`, beside what changed): with the switch or not at
  all; the page reads it from the row's history (`incomplete::shown`). `Engine::is_paused` holds only where every
  handler has found itself paused and is at rest (`Live::paused`) and no
  run of it of any flow is under way (`Store::under_way_count`); trash holds
  a table whose writer cannot be read (`trash::writer_holds`).
  The API suite's `filledpaused.rs` plays these; `runner`'s `plays/paused.rs`
  stops it anywhere; `filledpausedraced.rs` races `std/fills` 5 against 4.
- **Who said it**: a field may say `event = "actor"` in place of `from`
  (`typed::contract::EVENT_PARTS`). `fill.shape` reads it from the event
  the round's run began with (`settings::fills::recorded`), never from
  what it was handed, so an event cannot say its own sayer. Only a round
  of one event has it; a contract of `items` is refused it.
- A **round** is one run of a `std/fill` (`on.heard`): `fill.contract`
  (the contract, checked against the table it fills: each field there
  and of its kind, `contract::fits_table`; as it is set, `Fills::set`,
  also each value a choice may be offered by the table's column,
  `contract::unoffered`, and each column the table needs written by a
  field, `contract::unwritten` (a shape blueprint is not asked: what it
  gives back is read only through the fields), refused naming them, the
  table never changed for it, while a column changed after is held to value by value as below;
  but a table only pipelines write (`by_hand: false`) is first grown by the contract's fields
  where the setter holds `columns` (`Collections::grow_told`, card 1093): a column it lacks is
  added, and words the contract now says are a `date` are made one where every row's words are
  a date, else stay words (a `date` field writes into words, as a `record` one does), each said
  in the set's answer (`said`) and nothing owed to the next start;
  and, once it fits, shown as the contract's `[[views]]` say where they say any (card 1097,
  `settings::fills::shown`): each declared view in place of the one of its name declared before,
  one somebody saved standing where it is and those declared before and no longer said taken
  away (`whose::kept_over`, as a blueprint's table declared again keeps them), said in `said`;
  what each view draws and goes by is held to the contract's fields as it is set, so a chart
  of a column that cannot colour it is refused then and not at the table's first round;
  and the table declared with `by_hand: false` where the project has none), the
  contract's shape blueprint where it names one (`call`, handed `data`
  and `with`, giving back `data` or `none`), `fill.shape` (what came made
  into the row's fields by the closed list of changes, a value that does
  not fit left out and said; a choice matched by its slug and kept as one,
  as every table keeps a choice (`daemon with a page` is `daemon-with-a-page`,
  card 996: it was left out as no option of the column the contract had
  declared), a contract whose options come to the same slug or to none
  refused as it is read; and a value the table would refuse, asked of
  each field as its write asks (`typed::fields::fits`, and a record it
  names readable and there: `Collections::may_name`, `pointed`), left out
  and said the same way, so a round fails only for what loses a row), and
  `rows.keyed` by the key (the rows whose key cell says it, read a window at a time as a filtered
  view is, through an index made on the column where the table is large; never the table whole,
  which stopped every round of `std/fill` 2 once its rows came to more than a round may hold,
  64 MB: card 843) and `record.update` of the fields that differ, or `record.add`. What it came
  to is the run's `said`: `added`, `changed`, `removed`, `refused` and,
  with `history = true`, its `diff` (each row with its fields, or each
  field's `was` and `now`). Nothing new is kept beside runs.
- **A round of many items** (`std/fill` 4, card 951 O3): where the contract
  says `[source] items = "items"`, the event carries a list of rows (what
  the OpenTelemetry routes say of a project, `otel.<signal>.<project>`)
  and the round is `fill.contract` and one step, `fill.items`
  (`sources::items`). It reads the items from the event its run began with
  (never handed to the step, which would keep them twice), shapes each by
  the fields and asks each value of the table, refuses and counts in
  `over` those past `typed::contract::MOST_ITEMS` (1,000: the cap is held
  where the rows are written, however the event came, `/api/emit`
  included), finds the rows already kept with one keyed read of every
  key (a filter `any` of the key's column, gathered by its index), and
  writes adds and changes as one `Records::lay`, which says
  `project.fill.items` in the same write. A step done again after a stop
  finds that event said by it and writes nothing; one stopped before it
  finds the table as it was. A contract with `items` takes no `[shape]`.
  Version 3 stays answered by 4 (`behaviours::WAS`); the race of 4
  against 3 is the API suite's `filledraced.rs`.
- **Which items a table keeps** (card 1206, T1;
  `docs/design/telemetry-tables.md` §2.3): a contract of items may say
  `[source] where`, conditions each a field (named as `from` names one)
  and one word, `is`, `in`, `not`, `starts`, `at_least` or `at_most` (a
  number, or a log level by `received::severity_of_text`; card 1219: a
  field the contract reads into a number column is refused anything but a
  number, in a sentence), every one to hold
  (`typed::contract::picked`, its cases the studio suite's `picked.rs`).
  Conditions join in groups as a view's filter does (card 1227,
  `windowed::window::grouped::Clause` of a contract's `Condition`):
  `{ any = [...] }` or `{ all = [...] }`, three deep and twenty conditions
  at most, a group written whole on its line; a flat list reads as before.
  A log level a group says is no floor for the project's logs
  (`level_of` reads only conditions every item is held to).
  `fill.items` passes over an item that does not pass before shaping it,
  counting it in `filtered`, which is worked out again from the event
  wherever the step is asked and so said by no event; an event none of
  whose items pass writes nothing. `std/fill` 5 says `filtered` in what a
  round came to; 4 stays answered by 5, and the race of 5 against 4 (the
  same rows, by the same steps) is in `filledraced.rs`. So any number of
  tables may hear one signal, each its own pipeline and its own round of
  each event (the API suite's `telemetried/tabled.rs`).
- **Telemetry tables** (card 951, O3): `shaped::telemetry::TELEMETRY`, the
  contracts of a project's Spans, Metrics and Logs (`telemetry/<table>.toml`,
  parts of the kind an insight's are), each keyed by `id` with
  `history = false`, apart from `insights::SHIPPED`. Nothing sets them by
  itself: a project has them only where its telemetry is turned on, for
  now by setting the three contracts (`telemetried.rs` does so); O4 adds
  the switch, the key and the rows' retention. A row is called by the
  contract's first field where that is text (`settings::fills::declared`
  says it `calls`, as a file's table does): a span and a point by `name`, a
  log by `body`, a build by `name` (card 1183: Spans opened at Error, Builds
  at its branch, the first words by their letters). A table made before
  keeps what it was declared with. Their times (a span's `start`, a point's
  `time` and `start`, a log's `time`) are dates with their time, made from
  the items' milliseconds by the change `moment-from-ms`
  (`kernel::clock::rfc3339`, UTC to the millisecond, which sorts as words),
  so a chart runs along them, ruled down to seconds (`charttime.ts`); the
  items keep their numbers (card 1183). A project whose telemetry was on
  before keeps its contracts, numbers and all, until they are set again.
- **The Telemetry switch and rows kept for so many days** (card 951, O4;
  `docs/design/otel.md` §6): `PUT /api/projects/{id}/telemetry`
  (`resources::telemetry`) sets the three pipelines from their parts and
  makes the key `otel-<project>`, holding only `received::way::scopes`,
  answered once and kept nowhere but as every key is; off withdraws it
  first, then pauses the three. A contract's `[keep] days` (and
  `trash_days`) has each project's night (`std/runs-kept` 3, raced against
  2 in `runskeptraced.rs`) ask `fill.expire` (`settings::expiring`,
  registered by `conducting` and refused to all but that night), which
  sends a window of rows not written since to the Trash as one entry
  (`studio::expired`: the first row, the rest in `with`, `kept.days` read
  by the Trash's emptying), each window one write saying
  `project.fill.expired`. A table written by hand is passed over, and a row
  mended by hand (`mended` in its history) is kept. The API suite's
  `telemetried/kept.rs`.
- **Service keys** (card 1121, O7; `docs/design/otel.md` §6.7): beside the
  project's one key, `POST /api/projects/{id}/telemetry/keys`
  (`{ "service" }`) makes `otel-<project>/<service>`, holding the three
  scopes narrowed to that service (`resources::servicekeys`), answered once;
  `DELETE …/keys/{service}` withdraws it alone. The switch's `GET` lists
  them as `services` (who made each, when, and `used`, which the OTLP route
  notes in the kv of the journal it says the request's events in, `otlp.used`,
  in that same write; the project's key says `used` too). A request it sends
  with an item of another service, or of none, is refused whole (403, said
  as the per-minute refusal is); off withdraws them with the project's key.
  The client lists them under Service keys in the project's Settings, at
  Telemetry (`views/telemetrykeys.tsx`): New service key… asks the name and
  shows the key once with `OTEL_SERVICE_NAME` among its exporter's lines;
  Withdraw asks first. The API suite's `telemetried/services.rs`, the CLI
  suite's `telemetrykeys.rs`, the client's `servicekeys.mjs`.
- **Telemetry in the client** (card 951, O5; card 1100; card 1191): `views/telemetry.tsx`.
  No page's head holds a switch for it or for the ready-made Builds, Test
  runs and Deploys. Builds, tests and deploys is offered by the Pipelines
  table's New while it is off, switched on at once (`views/pipelinenew.tsx`).
  Telemetry is no pipeline a person makes but something the project has
  (the owner, 2026-12-08: "it should be set from the settings icon"): it is
  set up in the project's Settings, the panel the gear of its Pipelines page
  opens (`PipelinesDetails`), whose Project settings line Telemetry (On or
  Off) opens it in the list's place (`TelemetrySettings`, a part of the
  panel's own, `parts` of `TableTools`); the gear of the project's own page
  has a line Telemetry that opens the same (`openTelemetrySettings`). There:
  at its head one switch labelled Telemetry, the client's own as a flag's
  (card 1196, never a button), turned off only after a confirmation that the
  key stops working at once, and on until that is answered; off, what
  switching on makes; switched on, the key shown once, held by that part
  alone and never read again, with the three addresses and an exporter's
  lines (broken only after a slash, an `=` or a `%20`, card 1194), until
  Done; on, that the key is out and since when, its tables, its service keys,
  what each signal may send, redaction and captured exports. Off and on, what
  the log level leaves out is said by name (`logsLeftOut`, card 1183: info
  logs were dropped at the default `warn` with nothing said). Beside a key
  shown once (the project's and a service's), Keep it there keeps it in one
  of the project's environments (`views/telemetrykept.tsx`,
  `keptInEnvironment`): a secret `otel-exporter-headers` (a service's with
  its name after) marked for the environment's builder as
  `OTEL_EXPORTER_OTLP_HEADERS`, then `OTEL_EXPORTER_OTLP_ENDPOINT`,
  `OTEL_EXPORTER_OTLP_PROTOCOL` (and `OTEL_SERVICE_NAME`) as its variables,
  through the environment's own routes and so held to what they take
  (card 1183). New offers no
  Telemetry, and nothing in its place: the gear beside it holds it. Once on,
  its pipelines are rows like any other. A row's gear opens its details
  (`views/pipelinedetails.tsx`): for one of Builds, Test runs and Deploys,
  Take them away… (asked first: paused, the measuring key withdrawn, their
  rows kept); for Spans, Metrics or Logs, a link to Telemetry in Settings
  (`TelemetryLink`). It reads `/api/projects/<project>/telemetry` and
  `/api/otlp/<project>` (`telemetry.ts`, `telemetrycalls.ts`). What each
  switch does at the daemon is unchanged. The tables' views are the parts'
  (`[[views]]` of a contract, `typed::contract::looked`: Latest, and Traces
  (the latest trace first, card 1195), Streams or Levels), declared with the table by its pipeline. A contract's
  view may be laid out as a list, a gallery or a chart (`layout`, and what a
  chart draws as a view's `chart` says it, card 1097); its views are listed
  by their names, as every declared table's are (`serde_json` keeps a map
  by its keys), so the one a table opens at is the first of them by name.
- **Telemetry set where it is kept** (card 1206; `docs/design/telemetry-tables.md`; the owner,
  2026-12-09, "I imagined it being a table setting"). The project keeps who may send: the
  switch, its key and service keys, the address, what each signal may send, captures and
  redaction (decision 0021: before anything is kept). Each table keeps what it keeps: any table
  may fill from a signal, each its own pipeline (a contract on `otel.<signal>.<project>`) and a
  round of every event the signal says. `settings::fills::telemetried` lists them
  (`Fills::telemetry_tables`) and holds them as a contract is set: at most
  `tables_per_signal` a signal (`received::setting`, 5 unless said, 1 to 50, changed by
  `PUT /api/otlp/<project>` as the rates are), refused past it in a sentence naming each; a
  set again of one already on the signal is no table more; and a table people write by hand is
  not filled from telemetry (§9 of the design: rows an application sends beside rows people
  write want a design of their own). `GET /api/projects/<id>/telemetry` lists every table that
  fills from it (`tables`: the three it is switched on with, set or not, `shipped`, then any
  other), each with `keeps` (each part of its `where` in words, a group whole) and `days`, and
  `tables_per_signal`. `PUT /api/fills/<project>` takes the contract as its pipeline is shown
  (an object) as well as its TOML, and writes it as TOML (`typed::contract::render`), which
  is what a table's gear sends. The API suite's `telemetried/tabled.rs`.
- **Attributes as columns** (card 1206, T4): every item carries its attributes as an object,
  `attributes` (`received::items`, at most `MOST_ATTRIBUTES` 64 keys, each key and text cut to
  `most_text`, a value that is no text, number or flag in its written form; past them counted
  as `cut`), after the redaction as every text is, so a masked value is never a column's. A log
  record's attributes are read now (`attributes` = 6; redacted and captured as a span's are). A
  point keeps `attrs`, its attributes written as one text, beside the object, so a contract
  reading it reads the same. A contract's `from` (and a `where`'s `field`) reads a key with dots
  inside an object: at each dot from the left what is before it is stepped into and what is
  after it tried whole first (`typed::contract` `at`), so `attributes.http.method` is found.
  Each signal's last request keeps the keys that came (`received::keys_of`, keys only), which
  `GET /api/otlp/<project>` says as `redacted.<signal>.keys` and a table's Telemetry offers as
  columns. Items are larger by their attributes, so fewer fit an event of 64 KiB.
- **Log levels per table** (card 1206, T5): a logs table keeps what its `where` of
  `severity` `at_least` says; the route keeps as it receives the lowest any logs table that is
  on asks (`received::setting::floor`, its cases in `received`'s `attributed.rs`), one that
  asks none asking what the project keeps, and never under the project's own `level`, which is
  now said only where somebody said it (`null` lets it go; a table cannot go under it). The
  floor is worked out from the logs tables' contracts as a request comes
  (`Fills::logs_floor`), where the design had it kept as a contract is set: kept apart, a
  stop between a contract's write and the floor's would leave it stale, and the read is of a
  few rows. `GET /api/otlp/<project>` says it as `floor`; reading captures again uses it too.
  A logs contract set that lowers it says, for each other logs table that asks no level of
  its own, that it keeps the lower logs from now too. The Logs the switch makes asks none,
  as before.
- **Masked and hashed columns** (card 1206, T6): `change = "mask"` keeps a text column as
  `‹masked›` (`typed::contract::MASKED`), `change = "hash"` as the keyed hash the project's
  redaction makes (`received::redact::hashed`, HMAC-SHA-256 with the project's telemetry key,
  `hash:` and 16 hex digits), handed to `fill.items` from the factory's secrets
  (`Secrets::telemetry_key`, read off the runtime's threads only where a field is hashed). A
  hash is for a contract of items, and either is of a text field; a factory that keeps no
  secrets leaves a hashed value out, said. The project's redaction runs first, so a table
  hashes what it left.
- **A table's Telemetry and New table from telemetry in the client** (card 1206, T2, T3, T7):
  a table its pipeline fills from telemetry has a line Telemetry first among its Table settings
  (`Spans · 1 filter · 7 days`, `telemetryHint`), opening a part of its panel
  (`views/tabletelemetry.tsx`, over the classic client's `src/telemetrytables.ts` with cases): Fills from (the
  signal), Services, Keeps only (the client's filter builder, `views/telemetryfilter.tsx`, card
  1227: rules joined by And or Or, in groups, each a field, a word and a value; a rule not yet
  one holds Save back; the words is, is not, starts with, is one of, is at least and is at most, the last two
  given a number, or a log level, a number field of the signal such as `ms` only a number and
  `severity` only a level, refused in a sentence otherwise, card 1219), Log levels for a logs table, Columns (each with what it is read from, kept As it
  comes, Masked or Hashed, a column no longer written by its ×, + Attribute adding
  `attributes.<key>`), Keep rows in days, and Costs (a round each batch, at most
  `events_per_minute` × 1,440 a day, and its rounds, rows added and changed today, read from its
  pipeline). Save sends the contract whole, which holds from the next batch. The project's
  Telemetry lists Tables that fill from it, each opening its table at that part, and New table
  from telemetry (`views/telemetrynew.tsx`): a name, the signal, services, rules as in its gear, the log
  level of a logs table, its columns and days, made by setting its pipeline, then opened at its
  Telemetry; at the most a signal may have it says so and makes none. New table in the side
  panel offers it too where the project's telemetry is on. The project's section is who may
  send (T7): its head says so, its setting part says the floor logs come in at and Tables a
  signal beside the rates, and the project's own level only where it says one, with Let each
  table say; saving the rates no longer sets a level. The client's `tabletelemetry.mjs` and
  `viewgroups.mjs`.
- **Telemetry's rounds are bounded in number** (card 951, O3): each event
  a signal says is a run of its `std/fill`, kept until the runs kept
  delete it (`docs/design/runs-kept.md` §2: a run of the one long-lived
  instance, never its latest main run, so held by nothing). Bytes alone
  leave how many events unbounded, so beside the bytes written and
  received each signal has a third bucket, of events a minute
  (`received::way::Rates::events`, `EVENTS_PER_MINUTE` 60 unless the
  project's `events_per_minute` says), let in while any are left and
  counted once said; a request held back by it is answered 429 saying so.
- **What telemetry receives is redacted before anything is kept** (card
  1122, O8; `docs/design/otel.md` §10): `received::redact`, a `Sink` in
  front of the one that makes items (`Redacting`), so a decoder's every
  text and attribute is redacted before an item, an event, a run or a row
  is made of it, and an item's digests are of what was redacted. The
  route reads the project's rules (its setting's `redaction`, kept with
  the rates in `otlp.setting`), every value its environments keep
  (`Secrets::values_of`) and, where it hashes, its key
  (`Secrets::telemetry_key`: sealed under `@telemetry/<project>` beside the
  secrets, made the first time, taken away with the project), all off the
  runtime's threads with the decoding (`hosting::secrets::redaction`).
  Each request's first event says `redacted`, and the same write keeps it
  as the signal's last (`otlp.redacted`, `<project>/<signal>`, read back
  by `GET /api/otlp/<project>`). What is said on an `otel.` topic through
  `/api/emit` has its texts masked by the same rules
  (`otlp::redact_said`, `Redaction::json`). O6 keeps what was received
  through the same `Redacting` (below). The cases:
  `received`'s `redacted.rs`, the API suite's `redacted.rs` (each rule on
  rows, events and counts, and every file of the data folder searched for
  the planted values once the node is stopped) and the CLI suite's
  `unredacted.rs` (the daemon as a process: what it printed and said on
  its error stream too). The settings are in the project's Settings, at
  Telemetry (`views/telemetryredaction.tsx`).
- **Captured exports** (card 1120, O6; `docs/design/otel.md` §11): where
  a project's setting says `capture.on` (`received::setting`, kept in
  `otlp.setting` beside the rates), each request its route takes is kept,
  once its events are, as what was decoded and redacted written again as
  OTLP's JSON (`received::redacted_captured`, the sink `Capturing` behind
  `Redacting`), never the bytes that came, which hold what no decoder
  reads. `received::archived::Captures` keeps them in
  `archive/otlp/<project>/<day>.<signal>.jsonl.gz`, a gzip member a
  request, its time the member's `MTIME`, held to the project's bytes a
  day (compressed, its three signals together). `GET /api/otlp/<project>`
  says `captured`. `resources::captured` downloads a signal's window as
  `application/x-ndjson`, streamed (`records:read`), and reads a window
  again in the background (`records:write`): each request made into items
  by the setting as it is now, its hashing aside, and said again on its
  topic with `again`, its events one write, for the pipelines to lay rows
  by their keys; `otlp.captured.read` says when it ends. The project's
  night deletes whole days past `capture.days` first thing in
  `fill.expire` (`otlp.captured.trimmed`), and `trash::project_gone`
  removes the folder with the project. The cases: `received`'s
  `captured.rs`, the API suite's `telemetried/captured.rs`, the CLI
  suite's `captured.rs`, the client's `capturedpanel.mjs`
  (`views/telemetrycaptured.tsx`).
- An event said with `mw emit --from <name>` (`?from=` of the emit
  addresses) keeps the name as `source.from` (the journal's `sender`
  column), and is said on the device whose credential said it, else on
  this one. A pipeline's first step shows both (`Fills::list`).
- The doors: `/api/fills` (`?project=&since=`: each with its steps and
  what they came to since then; the rows written and values refused are
  counted to whoever may read the table, though the events are not theirs
  to hear, card 1000, and where the table is not theirs the rounds are
  `writes.kept`, said as kept from them, never as nothing written), `/api/fills/{project}` (PUT a contract),
  `/api/fills/{project}/{name}` (GET, DELETE), `/{name}/on` (PUT),
  `/{name}/rounds` (`?limit=&after=<run>`: a window of its rounds, the
  latest first, each as the list says it with who said what began it and
  `wrote`, the rows it wrote: added with their values, changed with their
  values now and `before`, removed with their key; said whole only where
  the reader reads the table and hears what set it off, card 1099,
  `settings::fills::rounds`);
  `mw pipeline list|show|set|on|pause|remove`, `mw pipeline round <run>`
  (printed by `settings::printed`). What each pipeline that runs came
  to (when it last began, how often and how many failed since a moment,
  its latest runs) is `/api/pipelines/ran?project=&since=&name=…`
  (`settings::ran`, as far as 500 runs of each, as a fill's steps are
  counted). The client's Pipelines page is one table of both
  (card 809; `pipelinerows.ts`, `views/pipelines.tsx`; *Lists that are
  no table* in client-tables.md), each row opening the pipeline in the
  drawer (`views/pipelinedrawer.tsx`: its steps, Pause or Resume, Edit,
  Runs, Run; its Runs one table of what each round wrote, a row for each
  row with the filled table's own values, a round of several rows a line
  with them under it folded past three, Diff and Run its actions, its
  Source who said what began it and from where, or what began a round
  that began by itself or by Sync now (`sourceOf`: As the file changed,
  On its timer, ...), read a window at a time and again as the page reads the pipeline again, card
  1099, `fillruns.ts`, `views/fillruns.tsx`), its Actions Sync now, Pause or Resume and a gear for its
  details, its settings a line each and its contract as kept (card 1100,
  `views/pipelinedetails.tsx`); a table's Automations name the process that fills it,
  by its name alone, opening its page (`views/rowsource.tsx`, card 904). Its Edit, and New
  pipeline that fills a table, open its contract as a Form beside its Text (card 1292,
  `views/contractform.tsx`): the Form reads the text (`contracttoml.ts`, the TOML contracts are
  written in, no library) into the parts a person sets (`contractform.ts`) and writes back only the
  lines whose values changed, every comment and every part it does not show kept and counted;
  it is saved as the text by the one route, and each sentence the daemon refuses with is put at
  the part it names. Its words for a field's kinds and `[sync]` are the daemon's, held to
  `typed::contract` by its unit test. API suite `filled.rs`
  and `outside.rs` (the insights example as four contracts), client checks
  `filled.mjs` and `contractform.mjs`.

### Smart connect: a file made a table once (card 808)

- A file of a project (CSV/TSV, JSON, JSON Lines; 50,000 rows and 16 MB
  at most) is made a table by `std/connect` 1 (`behaviours/std/connect.js`,
  its cases in its meta), applied as whoever asks by the door
  (`sources::Connects`, `POST /api/connect`, `mw connect`), keyed
  `connect-<path>` so one file is connected one at a time. The door reads
  the file first, so what cannot be is refused at once in a sentence; one
  a pipeline already came from is refused (take that pipeline away first).
- Its stages are keyed decisions, each a Rust action of `sources`:
  `source.read` (what it is, guessed: letters, format, separator, header;
  each column with its kind guessed by `typed::guessed::kind_of`; a sample
  of 20 rows cut to 200 letters a value, none with `names_only` or where a
  table keeps the file private; its fingerprint), `connect.floor` (the
  contract that guess comes to: `guessed::floor`), one agent turn in the
  words of `prompts/connect.md` (`agent.task`, `if_available`, the file in
  `hidden`; the path in no word sent: the floor is shown with its source
  stripped), `connect.check` (its block of TOML, its source held to the
  file's: `contract::read_held`, then `guessed::for_file`), once more with
  what was wrong (`connect/again.md`), else the floor, said so;
  `connect.shown` (says `project.connect.proposed`, giving the place the
  wait goes on from), the asker told (`inbox.tell`, its line opening
  `connect:<instance>`), and a `wait` for `project.connect.decided` of
  this instance after that place, for seven days.
- **The decision** is the door's: only whoever asked, or one holding
  `admin`, and a person, never an agent; only while the `decided` step is
  in hand; the text (as changed, or the proposal's) checked as the agent's
  was, refused in a sentence; then the project's `std/fills` is applied
  where it is not (`Fills::ready`), and the decision said. Topics are
  under `project.`, so nobody says one from outside.
- **Approved**: checked again (`connect.check` with the text),
  `connect.make` (the table declared anew by the instance, `by_hand`
  true, as private as the file: `reads` of the folder's table; its
  columns in the contract's order, and a row known by the contract's
  first field where that is text, declared `calls: 1`, so that its bold
  first column is the file's first and a row is named by it wherever it
  is named: `sources::actions::declared`, sources suite `declared.rs`;
  the client's `titleField` takes a text field that calls a row first),
  and
  `source.load`: windows of 1,000 rows or 4 MB, each `Records::lay` with
  `project.connect.loaded` said in the same write (`whole::Also`); a value
  the contract or the table refuses is left out and said with its row, a
  row whose key a row before said is left out whole, a row the table
  refuses whole is taken out of its window and the rest laid. Done again
  after a stop it goes on after the last window it finds said by its run,
  step and doing (as `studio::left` finds what a step left). The contract
  is kept as a row of `fills` (`record.add`), which runs nothing
  (`fill.contracts`: a file's pipeline does not run and says nothing
  wrong; `Fills::set` refuses a file source, which smart connect makes);
  its one round is the run that connected it (`settings::connected`), and
  `/api/fills` says it with `origin: connect`. What it came to is the
  run's `said` (`came`, `added`, `refused`, `refused_count`, `diff`).
- Nothing is migrated: no table step. API suite `connected.rs` (with the
  simulation stopping the daemon at each place), studio suite
  `connects.rs` (`typed::guessed`), sources suite `read.rs`.

### Smart connect: a file kept in sync (card 821)

- **The contract**: a file's `[sync] when` is `once` or `asked` (read
  again each time somebody asks: Sync now), or by itself (card 822, below).
  Any but `once` needs a `key`: a contract with none only adds rows, and is
  read once (`contract::check`).
  `approve` (`shape`, the default, or `every`) and `deletes` (`trash`, the
  default, or `keep`) are read for a file kept in sync.
- **Connecting kept in sync**: `std/connect` 2's `sync` (the door's
  `sync`, `mw connect --sync`, the drawer's Keep in sync): the floor guesses
  a key (`typed::reshaped::kept_in_sync`: a column every row says and none
  shares, one named as a key is first), the agent is asked in
  `connect/synced.md`'s words, its answer held to `when = "asked"`, and the
  table is declared `by_hand: false`, described as kept in sync with the
  file by its key (`sources::actions::declared`).
- **A round** is an instance of `std/connect` 2 of its own, keyed
  `sync-<row>-<n>`, its `pipeline` the row of `fills`, applied by the door
  as whoever presses Sync now (`Connects::sync`, `POST
  /api/fills/<project>/<name>/sync`, `mw pipeline sync`; a person, refused
  where the pipeline is paused, connected once, or a round of it is under
  way). Its steps (`sources::sync`): `sync.contract` (the contract in
  force; from the rounds before, found by the file and the row: the
  fingerprint of the last that left nothing undone, the columns as the
  version in force was approved with them, when the last ended);
  `source.read` with `empty` (a file of no rows read as none); the same
  fingerprint ends `same`, writing nothing; `sync.shape`
  (`typed::reshaped::reshaped` and `next`): a changed shape is proposed and
  approved as a connect's contract is (`connect-next.md`, `connect.check`
  with `was`, `reshaped::for_next`), then `sync.reshape` declares the
  table again with the fields it adds (every field it has kept) and sets
  the row's contract, its next version; `sync.plan` (adds, changes and
  removes by the key, the rows written since the last round, the guard);
  a `wait` (`allowed`) where the contract approves every round; `sync.write`
  (changes, then adds, in windows each one `Records::lay` saying
  `project.connect.synced`); a `wait` (`guarded`) where more than a fifth of
  the table, or every row, would go; `sync.remove` (windows into the Trash,
  `project.connect.removed`, each row's Trash entry found after); `sync.done`
  (measures `pipeline.synced`, says `took`); the asker told. What is written
  is worked out again from the file and the table each time a step is
  done, so a round taken up after a stop writes only what is still to be
  written; what it says is counted from the windows' events.
- **Where a round waits** (`decided`, `allowed`, `guarded`), the door says it
  waits from the step that said so (`shown`, `shown-changes`,
  `shown-removals`) until the wait has ended: an answer given before the
  wait begins, or while it is taken up after a stop, is heard, since a
  wait hears what is said after where its question was. The Pipelines
  page reads its connects again as one of those steps begins. As card
  820 holds a connect's decision, so each of a round's waits: its answer
  is said with what it answers (`project.connect.decided`'s `asks`:
  `contract`, `changes`, `removals`), the wait hears only an answer of
  its own, the door reads the kept answer of the wait it is at (so an
  answer said as the daemon stopped is the answer), refuses a second in
  a sentence ("the rows `<file>` has not got were let go already: a
  decision is made once"), and is held per connect from the check to the
  saying (`sources::Deciding`), so Take them away and Keep them sent at
  once are said once.
- **What a hand edit becomes**: a row written since the last round that
  the file says otherwise is made what the file says and named
  (`overwritten`); a row the file has not got goes to the Trash with the
  rest. The client writes no row of a table kept in sync.
- **Keeping one connected once in sync**: `Connects::keep` (`POST
  .../keep`, `mw pipeline keep`, the drawer's Keep in sync…): the key a
  field of the contract, said by every row of the table once; the
  contract's next version, the table declared again.
- `Fills::set` takes a file's contract where a pipeline of its name came
  from the same file and fills the same table (so `approve = "every"` is
  set by Edit); a new one is still refused. `/api/fills` lists a file's
  rounds (`settings::connected::rounds_of`), each with `came`, `written`,
  `kept`, `took` and `overwritten`.
- No table step. API suite `synced.rs` (with the simulation stopping the
  daemon at each place of a round), studio suite `synced.rs`
  (`typed::reshaped`).

### Smart connect: a file synced by itself (card 822)

- **The contract**: `[sync] when` of a file is read by `typed::when`
  (`of_file`, its cases in the studio suite's `contracts.rs`): `once`,
  `asked`, `every <while>` (a minute at the least), `at <time of day with
  its zone>` (`behaviour::at`, as a row of `triggers` says one; the daemon
  knows no zone, so the client writes the chooser's clock zone) or `watch`;
  `each` and `called` are refused as not yet. `Fills::set` takes it (so
  Edit, and the drawer's Change…, set it), but never from `once` to kept
  in sync or back: `Connects::keep` is the way in, and a file kept in sync
  stays so. Connecting takes it (`POST /api/connect`'s `when`, `mw connect
  --when`, Smart connect's Keep in sync), `std/connect` 3's `when`, held
  where `asked` was: the floor (`connect.floor`'s `when`) and the agent's
  answer (`connect.check`'s `when`).
- **What syncs it**: `std/fills` 2 keeps a `std/synced` 2 going for each
  file pipeline that is on and syncs by itself (`fill.contracts` says
  `synced`, the `when`, for a file's row; `synced-<row>`), stops it as the
  row is paused, made `asked` or taken away, and starts it again as the
  contract changes. Its main run sets up what waits: `every`, a `std/later`
  child (`every`, kept across a restart and begun again each time it ends,
  heard as `instance.finished`); `at`, a `std/pipeline-at` child (`at`,
  heard as `pipeline.due`, a time come while the daemon was away said once
  as it is back); and stops the others. A watched file is followed
  (`source.follow`) from the instance's own first moment (`instance.active`,
  its handler `first`), never in its main run: what is said before an
  instance is active is heard by nobody, so a change said between a follow
  begun there and that moment was lost (1 did so, card 891). As it is first
  followed a round is asked for with `first`, begun only where the file is
  other than the last round read, so a change made before the following
  began (as it was connected, paused or edited) is read too. On
  `system.started` a watched file is followed again and checked.
- **Following a file** (`sources::timed`): `source.follow` keeps the file
  of the row followed in memory (`Followed`, one task each, spawned by the
  engine so a halt ends it, stopped by `source.unfollow`, which the
  blueprint's `stops` says), through `hosting::Watch::files` with
  `or_looking_slowly`. A change begins a wait of `SETTLE` (2 s) on the
  conductor's clock, said as it begins (`project.connect.changing`, passed
  on, never kept) and begun again by each change; once quiet, where what the
  file holds (its fingerprint) differs from what it was, it says
  `project.connect.changed` (kept), which `std/synced` hears.
- **A round asked for** (`sync.begin`): none where the pipeline no longer
  syncs by itself or is paused; none for a change where a round began
  after it was said (`since`, the event's time: that round read it); with
  `check` (a watched file as the daemon starts) or `first` (as it is first
  followed), none where the file's fingerprint is the last complete
  round's (`sync::fingerprint_left`); only `check` says the round is late.
  Begun as whoever last wrote the pipeline's row (`edited_by`, else who made
  it: who connected it, changed when it syncs, or resumed it), as they hold
  now through `Identity::holder`: a person holding what Sync now takes who
  may read the file, else it fails in a sentence, which `std/synced` tells
  whoever applied it in one line of the pipeline's. The round is begun by
  `Connects::begin`, as Sync now's, holding the row's turn
  (`Collections::changing`) from the look for a round under way to the
  apply, so two at once begin one. A round under way: for `every` and
  `at`, none (it reads the file as it is); for `watch`, the action waits
  for it to end (following `instance.finished` before it looks again) and
  begins one more, and none where one began meanwhile. One `std/synced` run
  at a time (`one_at_a_time`), so changes heard while one waits find the
  round begun after them and begin nothing.
- **Late**: `every` is due its timer's start and `after`, `at` the time it
  hands; begun after the daemon last started (`system.started`) later than
  that, the round's `late` says so, as does a watched file found changed
  as it starts. `std/connect` 3 takes `began` and `late`: a round begun by
  itself says them as it ends (`said.began`, `said.late`), and its line
  (`inbox.tell` about the pipeline's row, raised each round and saying the
  latest, rather than one a round) says what began it and the `late`
  sentence. `/api/fills` lists each round's `began` and `late`, and a file
  synced by itself its `next` (its timer's end, or the next time of day:
  `settings::connected::next_round`).
- The client: the Pipelines table's `syncs` and `next` (`pipelinerows.ts`,
  `whenWords` of `fills.ts`), the drawer's Syncs line with Change…
  (`views/syncwhen.tsx`, setting the contract's next version), Smart
  connect's Keep in sync offering the same, each round's words in Runs.
- No table step. API suite `selfsynced.rs` (every hour, Pause and Resume,
  an hour missed while stopped; at a time of day, two missed while
  stopped; a burst, one more after a round under way; a watched file
  changed before it is followed, while paused and while stopped; Edit and
  what is refused; the daemon stopped at
  each place of a round at its time of day and of one as the file
  changes), studio suite `contracts.rs` (`typed::when`), client
  `fills.test.ts`, `pipelinerows.test.ts` and the check `synced.mjs`.

### A table kept to its last days (card 887)

- **The contract** says `name` and `[retain]` alone (`typed::contract::retained`): `table`, `days` (1 to
  3,650), `field` (a date field; left out, a row is aged by when it was made), `when` (`every <while>` or
  `at <time of day with its zone>`, `typed::when::of_retain`) and `deletes` (`trash` or `forever`).
  Anything a filling contract says beside them is refused, naming it.
- **Set** through `Fills::set` like any contract, so `mw pipeline set`, Edit and the client's New all take it.
  A fill and a retention of one name are refused as one becoming the other. Over a table that is there,
  the setter must be able to change its rows (`may_change`); the board, a table of a model and one kept
  outside the database are refused (`settings::retained::refused`).
- **Run** by `std/retain`, kept going by `std/fills` 4 as `retain-<row>`, labelled `pipeline` and called
  by the pipeline's name. It waits on `std/later` or `std/pipeline-at`, as `std/synced` does, and each
  round is one run of it (`on.waited`, `on.due`) that asks `retain.round`.
- **A round** finds a window of rows past the days (by `created`, or by the first ten letters of the date
  field before the day so many days ago), holds their turns, and in one write deletes them, puts one Trash
  entry and says `project.fill.retained` (`studio::expired`). Rows mended by hand stay.
- **Credited** to the factory for the pipeline: each entry's `by` is `system:<name>` and each event says
  `credit`. Each window is measured (`records.expired`, `records.expired_rows`), and the round
  (`pipeline.retained`).
- **Seen** on the Pipelines page as any pipeline: Source is its timer, Reads its rounds, Writes `−N removed`,
  each round's diff its windows with Restore. API suite `retained.rs`; client check `retention.mjs`.

### Triggers and environments

- A row says the environment its runs are under (`environment`, passed
  through `triggers.fired` to `pipeline.fired`), and `go` calls the pipeline
  under it with the step word `environment:`, so the environment's rules hold
  as the call starts it: who approves, checked against whoever applied
  `std/pipeline`, and the branches it runs, against what the run is handed.
  The cell takes `environments:secrets` beside `blueprints:run`, as setting the
  rules does, since the run is started as whoever applied the triggers, whom
  the rule may name.
- A triggered run never proceeds on the standing of whoever applied the
  triggers alone. Under an environment whose rule says who approves, `go`
  asks one of them first (`approval.ask` with `environment:`, before the call;
  the call is skipped where they decline) unless everybody the run is begun
  for is one of them. That is a block's decision (`asks` of each run
  `triggers.fired` gives, over `kernel::go::first` with its cases), over:
  whoever applied the triggers, whoever last wrote the row's `environment`,
  and whoever asked by hand.
- Who last wrote `environment` is kept on the row by the factory
  (`environment_by`, a field with `writer_of: environment`), so a row written
  by somebody the rule does not name (a key with fewer scopes included) waits
  for a go-ahead even when whoever applied the triggers is named. A row from
  an earlier version that records nobody waits too.
- Something new that has a row run something under an environment as
  whoever applied what keeps the rows calls `kernel::go::first` the same way.

## Environments

- A project's environments (`dev`, `staging`, `prod`: named sets of variables
  a project defines; `docs/environments.md`) are kept each whole under the
  project and its name, in the journal of the conductor that runs what is
  applied for the project (`runs::beside::PROJECT_ENVIRONMENTS`,
  `Whose::Project`), so a copy and a move of the project to its own journal
  take them by that line.
- Each change is one write with its event, holding one turn for every
  conductor (`Engine::change_environment` in `runner::environs`, the turn
  `Inner.environs`), emitted by name and never by value
  (`project.environment.*`). Something new kept of an environment is a field
  of `environments::project::Environment`, read back by `read`, and changed
  through `change_environment`, never by a write of its own.
- Changing one takes `projects:write`, `shell` and `secrets:use`, since what
  it says reaches the commands and secret names of what is applied as whoever
  applied it (`CHANGING` in `crates/environments/src/asked.rs`).
- An agent is shown, and handed, only what is marked for agents
  (`Variable::agents`, off unless set; `Environment::shown` and `values` with
  `to_an_agent`). A name the application itself sets in a program's
  environment is never marked (`may_hand`). Anything new an environment holds
  is off for agents unless marked.

### Members of the page, and of an environment

- Who sees a project's environments is `environments::members`: open
  unless somebody is named. The page's members (the environments as a
  whole) are kept beside them by the project
  (`runs::beside::PROJECT_ENVIRONMENTS_MEMBERS`, key `<project>` and a line
  break), written with `project.environment.members` as one write holding
  the turn (`members::say_page`, `Engine::say_environments_page`); an
  environment's are a field of it (`Environment::members`, said by
  `say_members` through `change_environment`, `changed.members`). Both are
  held for every conductor (`Held::page`, `Held::admits`), loaded as the
  conductor takes up (`members::hold`) and forgotten with the project.
- Who sees is one rule, `members::Looking` (`sees_page`, `sees`): whoever
  holds `environments:secrets` manages them and sees all; anybody else
  where every list that names somebody names them. The routes ask it
  through `seen` and `page_seen` (`deployed/src/environs.rs`): the page kept
  from somebody is refused with a sentence (`page_kept_from`), an
  environment kept from them is answered as one not there (`missing`) and
  left out of lists (environments, flags). Something new that hands out an
  environment, or fills from one, asks `seen`.
- What runs is held to it where it comes to run under one
  (`Held::holding`, `Entering::manages`, `rules::not_a_member`), what an
  agent's instance reads of one and the secrets it is handed
  (`Engine::environment_view`, `secret_for`), what an agent's program is
  handed (`Agents::under` in `keys.rs`, which refuses its turn), and what a
  saved request is filled from (`requests::sent`).
- `members` is a word beside an environment's name
  (`members::RESERVED`), which no environment may be called.
- The client shows them in Details, not a button or page of their own (the
  owner's word): the page's in the settings its head's gear opens
  (`openPageSettings`, `envmembers.tsx`), an environment's in its
  drawer's Details (`EnvironmentDetails`). The page's Details also say who
  may do what (`standardSaid`, `GRANULAR` in `envmembers.ts`). The standard
  things (seeing the environments, their variables' values and runs, and
  Run as the rules allow) are the daemon's default for whoever may read the
  project, with no member added by hand: the client adds nothing to it. The
  rest stays granular, each its own right: secrets and members
  `environments:secrets`; making, removing or changing an environment
  `CHANGING` (`environments::asked`); Fetch `projects:write` and `shell`.

### Builders and New

- An environment's builder is the behaviour it says it is loaded by
  (`Environment::deploy`), one of those the project finds that take a
  `branch` (`GET /api/projects/{id}/builders`, `deployed/src/builders.rs`; Run
  and `PUT …/deploy` find it with the project, `behaviour_params_in`).
- New writes one of a few shapes (`behaviours::builders`, `SHAPES`, a
  template each with its tests in the behaviours suite) as JavaScript and
  loads it as the project's own through the one loader
  (`modules::Loading`, vouched as any load is), refusing a name the
  project has. What a person said is written as the defaults of its
  settings, as JSON. Each checks the branch out as a worktree in
  `.builds/<environment>` first, by the daemon's `place.checkout`
  (`places::checkout`: detached, in place of what was there, under the
  repository's turn as a card's place is made; card 914), not by `git
  worktree` in a `shell` step of its own, which could meet a card's place
  being made. One made before keeps its own text until it is made again.
  Behind a build's wall, Git sees only that build in the repository's
  list of linked worktrees. Another environment can replace its checkout
  while the command starts without taking away a file the wall needs.
  What it runs is handed, as each decision's `env`, the environment's
  variables by their names, each secret marked for its builder
  (`Secret::builder`, `mark_builder`, `PUT …/secrets/{name}/builder`,
  `mw secret builder`) as `{ secret: name }` under its variable, and
  `BRANCH` and `COMMIT` (card 1183): what an instance under the environment
  reads as `environment.secrets` (`Held::view`, names and variables, never
  a value; for what an agent applied, those marked for agents too). So it
  holds `secrets:use`. A static site is served by the program's
  own `site serve` (`served::plain`), as the store program is hosted.
  Played with the stand-in in the API suite's `builders.rs`; a container
  image is asked what it would run (`/try`), with nothing run.

### Saved requests under an environment

- `{{name}}` in a saved request of the API (`requests` crate) is filled as it is sent from the
  environment it is sent under (`environments::filled`): a variable where it has one of the name,
  else its secret, and refused naming what is neither. An agent is filled with what is marked for
  agents alone and refused an unmarked secret, as what it applies is; anybody else needs
  `secrets:use` to have a secret filled. The secret's value is in the request handed to the route
  and nowhere else: what is kept and answered writes it as its name (`filled::hidden`). Something
  new that fills from an environment for something sent goes through `filled`.

### An instance's environment

- An instance runs under one environment of its project, or none, for its
  life (`instances.environment`, with a database rule refusing later changes;
  `ProcessInfo::environment`). Applying something that would make an instance
  of a project with several environments must name one (`Apply::environment`,
  `environment` of `POST /api/apply`, `mw apply --environment`), else it is
  refused with the list (`environments::held::must_choose`). A project's only
  one is taken unnamed, and held to its rules as if named. Children, self
  applies and attachments inherit the parent's (`Engine::environment_for`); an
  apply over an instance naming another is refused (`not_another`).
- What runs under an environment reads it from what is held in memory for
  every conductor (`environments::held::Held`, `Inner.environs`; loaded as
  the engine takes up, `taken_up.rs`, updated after each write, dropped by
  `Held::forget`), never from the journal during evaluation:
  `environment.name`, `environment.vars` (only marked ones for what an agent
  applied), `FACTORY_ENVIRONMENT`, and which secret a name in `env` is
  (`Held::sought`: the environment's where it lists the name, else the
  factory's; `/` in a name is refused; an unmarked one is refused to what an
  agent applied, never replaced by the factory's).
- `hosting::secrets::Secrets::get` stays the factory's alone; what the runner
  hands on is opened by `handed`. A device keeps no project environment
  secrets and refuses a step handed one (`member.rs`).
- An environment is removed only where nothing runs under it, checked holding
  the turn for changing environments (`environments::kept::remove`); an
  instance made under one holds that turn from the existence check to the
  write of its row (`Held::holding`; both orders made in `under.rs`).
- New code that reads an environment for what runs reads `Held`; new code that
  changes one updates `Held` after its write.

### Environment rules: branches and approvers

- What comes to run under an environment is checked against its rules in that
  same turn (`Environment::rules`, `environments::rules`): an apply that names
  it (from outside, or a step of a run under none that says `environment:`,
  the one case where a child is not under its parent's:
  `environments::held::chosen`). Never what is started by what already runs
  under it, which came in through the check.
- `branches` refuses a branch it does not name, read from what the run is
  handed as `branch` (as Run hands its deploy).
- `approve` lets anyone it names start anything, and anybody else only from a
  run that holds a go-ahead naming the environment, approved by one of them,
  read and never consumed (`told::goes::GoAheads`, installed by
  `Held::answers` before a start takes anything up; the runner sits below
  `told` and calls it through `environments::held::Approvals`, which holds the
  factory's journal and nothing of the runner).
- An apply over an instance under the environment that names it from outside
  is checked the same way (`apply_once`), so Run pressed again over a deploy
  that stays up is checked as the first was.
- Something new that names an environment for what it starts goes through an
  apply, and so through the check. Something new an environment enforces is a
  field of `Rules`, a case of `Rules::comes` with its line in the
  environments suite's `rules.rs`, and is set by `PUT .../rules`.

### Agents under an environment

- An agent works under one environment of its project, or none
  (`slots.environment`; `Slot::environment`). `agent.ensure` gives it the
  environment of the instance that brings it up; one added by hand names one
  (`SlotSpec::environment`, `mw agent add --environment`) and is refused,
  with the list, where it names none in a project that has some
  (`Agents::none_said`).
- Its row is written holding the turn at changing environments, as an
  instance's is, and an environment is not removed while an agent works under
  it (`kept::remove` is handed the agents under it).
- What its program is handed is worked out with its keys
  (`Agents::keys_for`, `crates/agents/src/keys.rs`): each variable marked for
  agents under its own name, each marked secret as its variable, and a key its
  slot names looked up in the environment first, refused where the
  environment lists it unmarked (never replaced by the factory's). All of it
  is scrubbed from the program's output (`Keys::unsaid`) and named, never
  valued, where the agent is told what it holds (`Keys::variables`).
  Something new an agent's program is handed of an environment goes through
  `keys_for`.

### Environment secrets

- An environment's secrets are listed by it (`Environment::secrets`: the name,
  who set it, what an agent is handed it as). Their values are files of the
  factory's one secret store, in a folder of their own
  (`hosting::secrets`: `secrets/@projects/<project>/<env>/`), each sealed
  under the whole name it is looked up by (`project/env/name`), so one moved
  into another's place does not open.
- Nothing is found by a name a blueprint writes that reads like one of these:
  `Secrets::get` is the factory's alone and refuses one. An environment's
  secret is asked for by its three parts (`get_of`), by whoever has said which
  project and environment it is for.
- The file is written before the list names it, and the list stops naming it
  before the file goes. A stop between the two leaves a file nothing reads,
  never a wrong list. A list entry with no file reads as *not set* (`kept`),
  which is also what a copy of the factory shows, since a copy carries no
  value.
- Setting, removing and marking one takes `environments:secrets`, which the
  factory's owner holds without being given it (`people::identity`). Its names
  are shown to whoever holds `secrets:use`, and to an agent those marked for
  it; for anybody else the list is left out, not empty.
- **Reached from the project, always** (card 939; the owner, on a project's page: "i dont see a place to put the
  key"; the classic client's `src/views/projectsecrets.tsx`). The line Secrets of its gear and of its menu in the side panel opens its
  Environments page with `dev` (else its first) in the drawer at its Secrets, kept in view as what is above it is read
  (`openEnvironment(…, 'secrets')`). With none, a dialog says it keeps its secrets per environment and makes one, `dev`
  unless named otherwise, in one step, then opens it there; to whoever may not make one it says who may. There is no
  second store: a project's secrets are its environments'. The palette's Open secrets and Add a secret act on the
  environment in view (its drawer, or the Environments page of a project that has some), else on the factory's, for
  whoever manages them (`openSecrets`).
- **Needs a key** (`needskey.ts` with its cases, `views/needskey.tsx`): a secret something names and nobody has set
  (the owner's `GET /api/secrets?named=true`, `kept: false`) is said with Set beside it on the line of each agent it is
  handed to (the Agents list) and over the Environments page of the project whose agents, services or running
  instances name it, each with what names it. Set asks for the value as the Secrets page does, once, hidden. Only to
  whoever manages the factory's secrets, who alone can set one.
- A project deleted for good (from the Trash or at once) takes what is kept by
  its name beside the runner's rows (its environments, its forks' origins:
  every `Whose::Project` line) and its environments' values with it
  (`Trash::project_gone`). In the Trash they stay, so it can be given back
  whole. Something new kept by a project's name beside the runner's rows is a
  line of `runs::beside::KEPT` and goes with it by that.

## Feature flags

- A project's feature flags (`docs/environments.md`, *Feature flags*) are rows
  of its `flags` table (`std/flags`, a start). What a flag says in an
  environment is kept in that environment's variables and nowhere else
  (`FLAG_<NAME>`, `kernel::flags::variable`). There is no copy in the row,
  because the row may be in another file than the environment and the two
  could not be one write.
- A flag is written with its events as one write (`environments::flagged`,
  through `Engine::set_flag`: `project.environment.changed` and
  `project.flag.changed`, which names the row so its history keeps the
  change). Its variable is changed only as the flag, by the route
  (`deployed/src/flags.rs`) or `flag.set`; the route that sets variables refuses one
  beginning `FLAG_`.
- What a change evaluates to is one rule, `kernel::flags::change`, with its
  cases. A turning on or widening (`widens`) where the environment's rule
  names approvers, by somebody it does not name (a key counts as itself), is
  emitted as `project.flag.asked` and waits for `approval.ask` in `std/flags`,
  which writes it once approved, provided whoever asked still holds
  `projects:write`. Anything else is written at once as whoever asks; turning
  off never waits.
- An approval never undoes a later change. What is asked is kept on the
  environment (`Environment::asked`, the id last asked by the flag's variable)
  with what the flag said then, in the write that emits it (`flagged::ask`).
  The approved change is written only where, in the write that would land it,
  it is still that id and the flag still says that (`flagged::Expected`).
  Every write of the flag clears the id (a turning off that changes nothing
  included) and a later ask sets its own, so two approvals cannot land out of
  order. Overtaken, nothing is written and `project.flag.unchanged` records it
  on the row's history.
- Something new that writes a flag goes through `flagged::set` (via
  `set_flag`) so it takes a waiting change's place. Something new a flag can
  say is a `Kind` and a case of `said`.

## The application's own experiments

- What of the application itself may be turned on before it is complete is
  `kernel::experiments` (`LIST`), off unless the factory's owner turns it on
  in System, Experiments; kept in the factory's journal and so in a copy. A
  part of a feature that is not usable alone lands behind a line of it, and
  the line is removed when the feature is complete.
