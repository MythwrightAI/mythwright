# Every route, by area

This is the second half of [the API guide](../api.md): every route the
daemon serves, by what it is about, with the scope a key needs for it and
what it does. The guide says how a request carries a key, what an error
looks like, how events are followed and said, and has the requests used
most written out with what came back.

A test of the API suite (`routed.rs`) reads every route the router serves
from the code, and fails when one is not written here or in the guide, or
when one written here is not served. A route added to the daemon is added
to its area's table in the same change.

How to read the tables:

- **Scope** is what the key or session must hold. A scope named by its
  area alone (`board`) holds every part of it (`board:read`,
  `board:write`). *signed in* is any credential at all; *none* takes no
  credential. *Person* means the caller is a person, by a session or one
  of their keys: an agent's or a device's credential is refused.
- A table may ask more than the scope (*the table's own*): what it says
  only certain people read (`reads`, a private table), or what setting
  one of its fields takes (`takes`). A refusal says each scope it took.
- A channel kept to its members (*members*) is read and written only by
  them; to anybody else it answers as a channel that is not there.
- `{id}`, `{project}` and the like are a part of the path; `{*path}` is the
  rest of it. Query parameters and body fields are named in backticks.

## Signing in, and who is asking

| Route | Scope | What it does |
|---|---|---|
| `GET /api/meta` | none | What a client needs before signing in: `signed_in`, the version, every scope there is. |
| `POST /api/auth/register` | none (the first account only from this machine; later ones an `invite`) | Makes an account: `email`, `name`, `password`, `invite`, `page`. |
| `POST /api/auth/login` | none | Signs in with `email` and `password`; a session token, or a cookie with `page: true`. |
| `POST /api/auth/logout` | none; `everywhere: true` takes a session | Ends this session, or every session of whoever asks. |
| `GET /api/auth/shows` | a browser page's session (`x-page-key`) | The `by` its page writes in addresses the browser fetches by itself. |
| `POST /api/auth/once` | person, holding everything their account holds | Makes a link that signs a browser in once, within a minute. |
| `POST /api/auth/once/asked` | none | A challenge (`nonce`) to prove the data folder can be read. |
| `POST /api/auth/once/proved` | none (a `proof` made with the installation's secret) | The owner's sign-in link, for a `nonce` proved. |
| `POST /api/auth/link` | none (the link's `once` is the credential) | Trades a sign-in link for a session; `page` asks for a cookie. |
| `POST /api/signin/issued` | none (an issuer's signed `statement` is the credential, good once) | Signs in whoever a statement an issuer named here signed for this factory names: a session token, or a cookie with `page: true` (decision 0038). |
| `GET /api/me` | signed in | Who is asking: principal (with `held_back`, what is held only once elevated), actor, account, whether they may invite, and `elevation` (until when this session is elevated, and how it was proved). |
| `POST /api/me/launch` | agent | Checks a measured argument array or `null` for another local launcher. Returns the allowed slot name or refuses. |
| `POST /api/me/elevate` | person's session (none, with a `code`) | Elevates the session: `password`; or, for the owner, `nonce` and `proof` of the data folder; or, from a terminal, the `code` a page shows with `nonce` and `proof`. `why` says what asked. |
| `DELETE /api/me/elevate` | person's session | Ends the session's elevation: `ended`. |
| `POST /api/me/elevate/asked` | the owner's session | A `code` for the page to show, which a terminal on this machine answers within two minutes (`mw elevate <code>`). |
| `GET /api/elevations` | person (`all=true`: `admin`) | The record of elevated access, newest first, each with what was done in it: one's own, or everybody's. `limit`; `workspace` keeps what was done of its projects and of none (decision 0019). |
| `GET /api/routes` | signed in | Every route the daemon serves, by area, as this page writes it: `method`, `path`, the `scope` it takes (and the `scopes` it names), what it `does`, and an `example` (the path and body sent, and the answer) where the guide writes one out; and `sender`, the program the guide sends its requests with. |
| `PUT /api/me/name` | person, holding everything their account holds | Names the account: `name`. |
| `PUT /api/me/password` | person, holding everything their account holds | Sets a password on an account that has none: `password`, `email`. |
| `GET /api/together` | signed in; each read what its own route takes | Several reads in one request: `get` once for each, a path of the API as written after `/api` with its own query (`get=/projects/shop/tree`), at most 200. Each is asked of its own route as whoever asks them all, and answered as it would be alone (`answers`, in the order asked: each its `get`, `status` and `body`), refused in the same words; never this route itself, and never a stream or what is not JSON, which is answered `400`, unread, to be asked alone. |

Whatever a route answers to a `GET`, whole and of a kilobyte or more, in a kind that is text (JSON,
script, a style sheet, SVG, HTML), is gzipped for whoever says they take it (`Accept-Encoding: gzip`),
and says `Vary: Accept-Encoding`; nothing answered to anything but a `GET` is, nor a stream or a part.

A request sent with the owner's session and `x-elevate: <nonce>.<proof>`
(a nonce from `POST /api/auth/once/asked`, proved with the data folder) is
elevated for itself alone. A refusal for want of elevated access is `403`
with the kind `elevate`.

## Keys, accounts and groups

| Route | Scope | What it does |
|---|---|---|
| `POST /api/credentials` | person (no scope of its own; gives only what they hold) | Makes a key: `name`, `scopes`, and the `workspace` it is made in, which Settings lists it under. Its token is in this answer and nowhere else. |
| `GET /api/credentials` | signed in (one's own); `admin` for all | Lists keys, agents' and devices' credentials, never a token; `workspace`, those of it and of no project, each saying whether it is the factory's (`factory`, decision 0019). |
| `GET /api/credentials/{id}/withdrawing` | the key's maker, or `admin` | What withdrawing a key would withdraw and stop, the `agents` let in with it and those `invited` with it among it. Changes nothing. |
| `DELETE /api/credentials/{id}` | the key's maker, or `admin` | Withdraws a key and every key made with it, and stops what they applied unless `leave=true`. |
| `POST /api/credentials/{id}/roll` | the key's maker, `admin`, or the key itself | Gives a key a new token; the old one is refused from then. |
| `GET /api/accounts` | `admin` | Lists accounts, each with what it holds and its groups. |
| `PUT /api/accounts/{id}/given/{scope}` | `admin` and `elevated:grant`, holding `{scope}` | Gives a person one scope beyond their role. |
| `DELETE /api/accounts/{id}/given/{scope}` | `admin` and `elevated:grant` | Takes a given scope away, from the person and from their keys. |
| `POST /api/invites` | `admin` | Makes an invitation to an account: `email`, `expires` (7d unless said, at most 30d), and what it gives (decision 0012): `workspace`, `reach` (`whole`, or `named` where it names `projects`) and `projects`, each one whoever invites opens; refused where an agent of a project it opens opens more than it gives. With no `workspace`, the account is `whole` in every workspace. `channels`: those whoever registers with it is added to, or asked to join, as each says then (card 278), each one whoever invites may write in. |
| `GET /api/groups` | `channels:read` (what each holds to `admin`) | Lists groups of people and agents. |
| `POST /api/groups` | `admin` and `elevated:grant` | Makes a group: `name`, `holds`. |
| `PATCH /api/groups/{group}` | `admin` and `elevated:grant` | Renames a group (`name`) or changes what it holds (`holds`). |
| `DELETE /api/groups/{group}` | `admin` and `elevated:grant` | Removes a group. |
| `POST /api/groups/{group}/members` | `admin` and `elevated:grant`, holding all the group holds | Puts a person or an agent in a group: `who`. |
| `DELETE /api/groups/{group}/members/{member}` | `admin` and `elevated:grant` | Takes a member out of a group. |
| `GET /api/members` | `admin` | Who opens what (decision 0012): each project's named members (`projects`), each workspace's members and their reach (`workspaces`), the projects closed to their workspace (`closed`), the workspaces whose new projects are made closed (`shut`), and `new_workspaces_open`. |
| `GET /api/members/wider` | `admin` | The agents that open more than whoever made them does now (`agents`): each `agent`, `project`, `made_by`, `made_by_name` and the projects `beyond`. Changes nothing. |
| `PATCH /api/members` | `admin` | Says whether a workspace made from now takes in everybody whose reach is `whole` somewhere, but an agent held to its project or its maker: `new_workspaces_open`. |
| `PUT /api/projects/{id}/members/{member}` | `admin` | Names a person (`user:<id>`, or their handle or email), an agent (`agent:<name>`) or a group (`group:<id>`) on a project, who opens it; `member` names each of these routes' members so. |
| `DELETE /api/projects/{id}/members/{member}` | `admin` | Takes a member off a project. |
| `PATCH /api/projects/{id}/reach` | `admin` | Says whether a project is open to its workspace's members whose reach is `whole`: `open_to_workspace`. |
| `PUT /api/workspaces/{id}/members/{member}` | `admin` | Makes somebody a member of a workspace, or changes their reach: `reach`, `whole` (every project of it open to it; the default) or `named` (only the projects they are named on). |
| `DELETE /api/workspaces/{id}/members/{member}` | `admin` | Takes a member out of a workspace. |
| `PATCH /api/workspaces/{id}/reach` | `admin` | Says whether a workspace's new projects are made open to it: `new_projects_open`. |
| `POST /api/agents/{name}/narrow` | `admin` | Narrows an agent to its own project: out of every workspace and off every other project, so that a member of its project who opens less may still have it work their board (decision 0012). |

## Events

| Route | Scope | What it does |
|---|---|---|
| `GET /api/terminals` | personal session with `shell` | Your open terminals, with `attached` true for those belonging to this page. |
| `POST /api/terminals` | page with `shell` and `elevated:terminal` | Open in `project`, optional `folder`, with `rows` and `columns`. Returns `id`. |
| `GET /api/terminals/stream` | page with `shell` | One fetched SSE stream per page. Frames carry `id` and base64 `data`, `warning` or `closed`. On reconnect `replay: true` marks the last 256 KiB. |
| `POST /api/terminals/{id}/input` | opening page with `shell` | Write the raw request bytes. |
| `POST /api/terminals/{id}/resize` | opening page with `shell` | Set positive `rows` and `columns`. |
| `POST /api/terminals/{id}/close` | personal session with `shell` | End one of your terminals and its jobs. |
| `GET /api/events` | signed in; each event what its topic takes | The stream of events: `since`, `topics`, or `Last-Event-ID`. |
| `GET /api/events/recent` | signed in; each event what its topic takes | Events kept, newest first: `topics`, `instance`, `run`, `after`, `limit`. |
| `POST /api/emit/{topic}` | `emit:<topic>` | Says an event of a blueprint's own topic; the body is its data, with the `project` it is of. One that names none is answered with `unplaced`, a sentence: only whoever opens every project hears it. |
| `POST /in/{key}/{topic}` | a key in the address holding nothing but `emit:` scopes | The same, for a service that can only be given an address. |
| `POST /in/{caller}` | the caller's signature | Says the caller's topic, for a request signed as its description says. |
| `GET /api/callers` | `admin` | Lists the callers described, each with its `project`; `unplaced` says where no project's members hear one. |
| `PUT /api/callers/{name}` | `admin` | Describes a caller: `topic`, `secret`, `header`, `prefix`, `signed`, `time_header`, `within`, `project`. `project` alone, one you open or `null`, changes that alone. |
| `DELETE /api/callers/{name}` | `admin` | Removes a caller's description. |
| `GET /api/issuers` | `admin` | Lists the issuers named, and `audience`: this factory's id, which each statement for it names. |
| `PUT /api/issuers/{name}` | `admin`, elevated | Names an issuer or says it again: `keys` (Ed25519, base64url), `vouches` (`any`, `@domain`, addresses), `session` (`1d` unless said). A key taken away or `vouches` narrowed ends the sessions it reaches. |
| `DELETE /api/issuers/{name}` | `admin` | Removes an issuer: ends its accounts' sessions, withdraws their keys and stops what those applied. |
| `PUT /api/issuers/{name}/cut/{account}` | `admin` | Cuts one account (id or address) off from signing in by that issuer, ending its sessions and withdrawing its keys. |
| `DELETE /api/issuers/{name}/cut/{account}` | `admin`, elevated | Lets an account cut off sign in by that issuer again. |
| `POST /api/otlp/{project}/v1/{signal}` | `emit:otel.<spans, metrics or logs>.<project>` | `{signal}` is `traces`, `metrics` or `logs`. An application's OpenTelemetry, in protobuf or JSON, as it is or with gzip: said as events of the project on `otel.<signal>.<project>` in one write, at most 1,000 items and 64 KiB an event; redacted as it is read, before any of it is said (the project's secrets, the patterns it has on, the keys it keeps and hashes), the first event saying how many values each rule masked, dropped and hashed as `redacted`; answered as OTLP answers, every refusal a `Status` (`mw help otlp`). A project's service key (its signals narrowed to one service, `emit:otel.<signal>.<project>/<service>`, made beside the telemetry switch) is taken only where every item says its service: a request with another's, or none, is refused whole, 403. |
| `GET /api/otlp/{project}` | `projects:read` | What the project's signals are held to: `written_per_minute`, `received_per_minute`, `events_per_minute`, `level`, `redaction` (`patterns`, each pattern's word and whether it is on; `allowed`, the attribute keys kept, or `null` for every one; `hashed`, the keys kept as a hash), and `capture` (`on`, `days`, `bytes_per_day`); `redacted`, by signal, the last request's counts and when (`at`); and `captured`, what its captured exports hold: `bytes`, `files`, `from`, `today` and whether today's are `full`, beside the capture. A window of them is downloaded, and read again, beside the telemetry switch (`mw help otlp`). |
| `PUT /api/otlp/{project}` | `projects:write` | Sets any of them, said as `otlp.set`; of `redaction`, each part it names, whole; of `capture`, each part it names (`days` 1 to 30, `bytes_per_day` at least 1024). |
| `GET /api/projects/{id}/telemetry` | `projects:read`; whether each pipeline is on, as `records:read` reads it | Whether the project's telemetry is `on`: each of its `tables` with its `signal`, the `pipeline` that fills it and whether that is `on` and `set`; its `key` (its `name`, whether it is `out`, when `made` and last `used`, never the key itself); the `endpoint` its application sends to; and its `services`, each service's key with when it was made, by whom and last used. |
| `PUT /api/projects/{id}/telemetry` | person, `blueprints:run`, `records:write` and each `emit:otel.<signal>.<project>` the key says; off, person and `blueprints:run` | The telemetry switch: `on: true` sets each table's pipeline, or switches it on again as it was, and makes the project's key where none is out, its `token` in the answer once; `on: false` withdraws the project's key and every service's, and pauses the pipelines, their rows kept. |
| `POST /api/projects/{id}/telemetry/keys` | person holding the project's signals (or that `service`'s) | A key that sends the project's telemetry as one `service` alone, its `token` in the answer once; while the telemetry is on and that service has no key out (`mw help otlp`). |
| `DELETE /api/projects/{id}/telemetry/keys/{service}` | the key's maker, or `admin` | Withdraws that service's key, and no other. |
| `GET /api/projects/{id}/telemetry/captured` | `records:read`, and opening the project | A window of one `signal`'s captured exports (`spans`, `metrics` or `logs`), `from` and `to` in milliseconds: OTLP's JSON, a request a line, streamed as a file to download. |
| `POST /api/projects/{id}/telemetry/captured/again` | `records:write`, and opening the project | Reads a window (`from`, `to`) of every signal's captured exports again in the background, answered at once; `otlp.captured.read` says what it came to. |
| `GET /api/projects/{id}/insights` | `projects:read`; whether each is on, as `records:read` reads it | The project's insights (builds, deployments, merge trains and the like), each with its `kind`, `table`, the pipeline that fills it and whether that is `on` and `set`; whether its measuring `key` is kept, and the `topics` it is told on. |
| `PUT /api/projects/{id}/insights` | person, each `emit:<topic>` of its measuring key where none is kept, and what setting a pipeline takes (`blueprints:run`, `records:write`) | Switches the `insights` it names (every one where none is said) `on` or off: on sets each pipeline, or switches it on as it was, offers its table its charts and keeps the measuring key; with every one off, the key is withdrawn. |

## Projects and their files

| Route | Scope | What it does |
|---|---|---|
| `GET /api/projects` | `projects:read` | Lists the projects whoever asks opens (decision 0012). A route whose path names a project answers whoever does not open it as for a project that is not there. `mixed`, on a project made over another of its id that is in the Trash, is said only to whoever opens everything: the entries (`trash`) and what to do (`said`). |
| `POST /api/projects` | `projects:write`; `admin` for a `path` of one's own, and for a name whose folder is there already with something in it | Makes a project: `name`, `path`, `workspace`, what it is set up with (`set_up`), and `channel`: a channel there is for its fleet to report in, in the place of one of its own, which is then not made (`blueprints:run`, and read of the channel). `set_up` unsaid is `true`, the default setup's rows that are on, as `mw project create` asks; `false` is the project alone, `[]` the same without its first documents. The answer's `set_up` says what was given, each by its name with its instance, and `left` with why; `{}` where nothing was. A name a project has already, by its id or its name, is refused (`409`), and so is one kept for a project in the Trash. Which project has it is said to whoever opens that one, and that it is in the Trash to whoever opens everything; anybody else is told only that the name is taken. The project keeps who made it (`made_by`) and through which door (`made_through`). |
| `POST /api/begin/{step}` | `projects:begin`; opening the project it names | One of a new project's first steps (card 1422), done by the runner as whoever asks, as the bot and a blueprint do it: `project.brief` (`name`, `brief`), `interview.start` (`project`, `blueprint`, `agent`), `team.propose` (`project`, `team` or `file`), `team.apply`, `workspace.set_up` (`project`, `file` or `environments`, `pipelines`, `pages`) and `build.start`. Says `project.begin.step`. |
| `GET /api/projects/{id}` | `projects:read` | One project. |
| `GET /api/projects/{project}/run-mode` | `projects:read` | How its work is run (card 1426): `mode`, one of `guided`, `autopilot` (the default), `agent` and `direct`, and each in `modes` with what a person reads of it (`said`, `does`). |
| `PUT /api/projects/{project}/run-mode` | `projects:write`, and `gates:write` where fewer people are asked | Says it, `mode`, as its one row of `run-mode`; a guided process follows it at its next gate. |
| `PATCH /api/projects/{id}` | `projects:write`; `admin` with `id` | Renames a project (`name`); with `id` (and `move_folder`), gives it another id, carried as the factory next starts, which it does at once where something keeps it running (`id_change` says which), the old id answering as an alias (card 1326). Refused while anything works in it. |
| `GET /api/project-aliases` | `projects:read` | The ids projects had, of the projects whoever asks opens, each with until when it answers (`answers`), and how many days an old id answers (`days`). |
| `PUT /api/project-aliases` | `admin` | Says how many days an old id answers for the project it is now: `days`, at most 3650. Holds at once for every alias. |
| `DELETE /api/projects/{id}` | `projects:write`; `blueprints:run` while something runs for it; `admin` and `agents:write` while it has agents | Forgets a project into the Trash, leaving its files. |
| `GET /api/projects/{id}/remove` | `projects:remove` | What removing the project whole would take away: what runs for it (`running`), its `agents`, `channels` and `tables`, and how many `cards` its board has. Changes nothing. |
| `POST /api/projects/{id}/remove` | `projects:remove` | Removes the project whole: stops what runs for it, takes its agents away, archives its channels and puts it in the Trash (`trash`), its files left. `removed` says what went, and `left` what could not, with why. Given back from the Trash, its channels come back and what ran for it is applied again. |
| `POST /api/projects/{id}/place` | `projects:write` | Where the project is drawn in the side panel: `under` a project, in a `group`, or neither for the top. |
| `POST /api/projects/{id}/trust` | `admin`; trusting, also `elevated:grant` | Whether the project's own files may stand in for shipped blueprints: `trusted`. |
| `POST /api/projects/{id}/move` | `projects:write`; `admin` outside the factory's own place for projects | Moves the project's folder to `to`, a whole path that is not there or is an empty folder; refused while something works in it, naming what. Answers the project, `moved` (where it was, whether it was copied, its worktrees) and `said`. |
| `POST /api/projects/{id}/scan` | `projects:read` | Reads the project's folder again and says what changed. |
| `GET /api/projects/{id}/tree` | `projects:read` | The project's files and folders, less what a private table keeps. |
| `GET /api/projects/{id}/attached` | `projects:read`; each message as its channel is read | The messages that attach the file at `path` (or a file in that folder), and how many more are in channels the reader may not read. |
| `GET /api/projects/{id}/file` | `projects:read`, and the table's own for what one keeps | A text file at `path`: its `content`; `head` for only what it is. |
| `PUT /api/projects/{id}/file` | `projects:write`, and the table's own | Writes `content` at `path`; `new` refuses to write over a file. A design file written from what it was (`base`) is merged by node id with what was saved of it meanwhile, property by property, the later save's where both changed one; what it came to is `merged`. |
| `DELETE /api/projects/{id}/file` | `projects:write`, and the table's own | Puts the file or folder at `path` in the Trash. |
| `GET /api/projects/{id}/raw` | `projects:read`, and the table's own | A file's bytes at `path`, such as a picture, as the kind its name says; a part of it where a `Range` asks. |
| `PUT /api/projects/{id}/raw` | `projects:write`, and the table's own | Writes the request's bytes as the file at `path`. |
| `POST /api/projects/{id}/files` | `projects:write`, and the table's own | Puts the request's bytes in `folder` under `name` made safe, numbered where it is taken, never over anything; answers its `path`, `name`, `size`, `media` and how it is `shown`. At most `most_file_bytes` of `/api/meta`. |
| `POST /api/projects/{id}/folders` | `projects:write` | Makes a folder at `path`, with what it is in. |
| `GET /api/projects/{id}/outline` | `projects:read` (what one may see) | How the project's things are arranged in the side panel; `gone`, for whoever may arrange it, the keys of its links to what is deleted for good. |
| `POST /api/projects/{id}/outline` | `projects:write` | One change of that arrangement: `op`. |
| `PUT /api/projects/{id}/workspace` | `projects:write` and `admin` | Moves a project to another workspace: `workspace`. Who gains and loses it by that is said (`identity.member.moved`). |
| `GET /api/projects/{id}/git` | `projects:read` | The project's repository: branches, commits of `branch`, remotes. |
| `POST /api/projects/{id}/git/commits/known` | `projects:read` | Which of `words` are commits of the project's repository, each with the commit whole. |
| `GET /api/projects/{id}/git/commits/{commit}` | `projects:read` | One commit: its message, author and committer, parents, the branches that hold it, where a remote shows it, and its files with their patch. |
| `GET /api/projects/{id}/git/{package}/{part}` | `projects:read`, `extensions:{package}` | What an installed package shows of the repository's hosting service. |
| `GET /api/projects/{id}/branches` | `projects:read` | The repository's branches and remotes. |
| `POST /api/projects/{id}/branches/fetch` | `projects:write`, `shell` | Fetches from the remotes, and lists the branches again. |
| `POST /api/examples/{name}` | `blueprints:run` | Loads an example's blueprints into the factory, each kept as a version and made current. |
| `GET /api/examples` | signed in | The examples that come with the program. |
| `GET /api/workspaces` | `projects:read` | Lists workspaces and what is in each, and which is `usual`: those whoever asks is a member of, or opens a project in, with the projects they open (decision 0012). |
| `POST /api/workspaces` | `projects:write` | Makes a workspace: `name`. |
| `GET /api/workspaces/{id}` | `projects:read` | One workspace and what is in it. |
| `PATCH /api/workspaces/{id}` | `projects:write` | Renames a workspace whoever asks opens: `name`. |
| `DELETE /api/workspaces/{id}` | `projects:write`; with `to`, `admin` and `channels:write` of each channel in it | Removes a workspace whoever asks opens; `to` says where what was in it goes, which they open too, and who gains and loses each project by it is said (`identity.member.moved`). |
| `GET /api/workspaces/{id}/tree` | `projects:read` | The workspace's tree in the side panel, as whoever asks may see it: its folders, projects, channels and pages, with the nodes implied by what is in it in place. |
| `POST /api/workspaces/{id}/tree` | `projects:write` | One operation on the tree of a workspace whoever asks opens, said as `op`: `folder` (a new one), `name` (a folder renamed), `move` (`nodes`, `into`, `before`), `link` (an `address`) or `unlink`; with `seen`, the implied nodes the page drew that it does not name; answered with the tree as whoever asks may see it. |
| `GET /api/resources/{*address}` | what the address's kind takes to read: `records:read` (a page, a table, a record), `board:read` (the board), `channels:read`, `projects:read` (a project, its library, repository or a type), `agents:read`, `blueprints:read` (a process) | What an address names (`table:shop/notes`, `channel:general`), resolved for whoever asks: what it is and where it is opened; one kept from them is answered as nothing there, in the same words. |

### Files of this machine outside every project

A file a table's column names (a run's log) is read only from a folder the
factory was told of, by whoever that folder's reader takes: a scope, or
`group:<id>` for a group's members; whoever manages the factory reads
every one. A path outside them, one that goes up by `..` and one through a
link that leads out of its folder are refused, saying why.

| Route | Scope | What it does |
|---|---|---|
| `GET /api/machine/folders` | `admin` | The folders whose files are read, each with its `reader`. |
| `PUT /api/machine/folders` | `admin` and `elevated:grant` | Adds a folder, or gives one another reader: `folder` (whole), `reader` (a scope or `group:<id>`; `admin` when left out). Never one that holds the factory's data or the command line's sessions, or is inside either. Says `system.folders`. |
| `DELETE /api/machine/folders` | `admin` | Takes `folder` off the list; its files are read no more. Says `system.folders`. |
| `GET /api/machine/file` | the folder's reader | A part of the file at `path`: its last `tail` bytes (64 KB unless said, beginning with a whole line), before `upto` where it is said; or from `from` to `upto`. A megabyte at most: `size`, `from`, `upto`, `text`, and `binary` for a file that is no text, with no `text`. |
| `GET /api/machine/follow` | the folder's reader | Server-sent events: the file's `size` at once, then each time it changes, told by the system; ends where the file goes or is read no more by whoever follows. |

## The board

| Route | Scope | What it does |
|---|---|---|
| `GET /api/board/{project}` | `board:read` | A project's columns and every card, in column order. With `first`, each column's first so many cards in the order it shows them (`sort`, the whole view's: `placed`, `newest`, `priority` or `due`; `lanes`, each column's own as a JSON object by its name; a column longer than `first` as placed is read from where cards arrive, `arrived`), and for each column its whole count, the order it was read in and a cursor to read on (`windows`); of the cards left out, those part of another (`rest`, `[id, column, part_of]`) and what the cards answered are part of (`called`, a title by id). |
| `GET /api/board/{project}/columns/{column}/cards` | `board:read` | The next window of one column (`sort` as `windows` said it, `after`, `limit`, fifty by default): its `cards`, where to read on (`after`) and its whole count (`total`). |
| `GET /api/board/items/{id}` | `board:read` | One card, as the board lists it. |
| `POST /api/board/{project}/items` | `board:write`, and what its fields take | Adds a card: `title`, `body`, `status`, `labels`, `fields`. |
| `PATCH /api/board/items/{id}` | `board:write`, and what its fields take | Changes a card, or moves it with `status` (`before`, `note`, `give`; `sent_back`: its history says it was sent back, and not moved); a move that would be refused is refused before anything is changed. With `status`, `seen` names the commit of its branch that was looked at (the diff's `worked.head`; takes `projects:read`): refused as Approve is where the branch is elsewhere. `try`, where its change can be tried, is one web address (`http`, `https`) and what to call it after a space. |
| `DELETE /api/board/items/{id}` | `board:write` | Puts a card in the Trash. |
| `POST /api/board/items/{id}/approve` | `board:write`; what passing it from a line takes, where one of the asker's asks about it | Approves a card. Where the stage that looks it over hands what passes on, it goes there in the same write; else, where a line in the asker's box still asks about it, what that line says follows is done too; else it stays, or is refused (409), naming its column, where the project has a stage that looks cards over and the card is in the column of none. The body is optional: `{ "seen": "<commit>" }`, the diff's `worked.head`, says which commit was looked at (takes `projects:read`), and no other is merged by it. Where the branch is elsewhere, nothing is written: 409, whose `error` has both commits, `seen` and `now` (null with no branch). Its history says one act: approved, and where it went. Says the `card` and what was done (`did`). |
| `POST /api/board/items/{id}/press` | `board:write`, and whoever the column's row says may press | Presses what a card's column offers (`action`), or takes it back (`back`). |
| `POST /api/board/items/{id}/route` | `board:write` | Sends a card to another stage than where its merge sends it (`to`, by its title or column; `why`): moved there at once, or, riding a train whose gates run, once the train lands (`card.routed`). |
| `POST /api/board/{project}/trains/{stage}/cancel` | `board:write` | Cancels the train of a stage (by its title or column) while its gates run (`why`): the gates are cut off and its cards go back to gathering (`train.cancel`, then `train.back` for each). Refused where its gates are not running, or were cancelled already and are still ending. |
| `GET /api/board/items/{id}/cost` | `board:read` | What a card cost, round by round: turns, what agents said they used. |
| `GET /api/board/items/{id}/across` | `board:read` | What a card waits on of other projects' boards (`waits_on`) and the cards of other boards that wait on it (`blocking`), as whoever asks may read them: each by its `id`, `project`, `title`, column (`status`) and whether it is `done` in its own board's last column; one they may not read, or that is gone, as `hidden` (of `blocking`, not even by its id). Only the waiting card keeps the link: this is read as it is asked for (card 1079). |
| `GET /api/board/items/{id}/parts` | `board:read` | What a card is part of (`parent`, or `names` where that is no card of its board) and its parts, each with its column, with how many are in the board's last column (`done`, `finished`). |
| `GET /api/board/{project}/kinds` | `records:read` | The board's kinds of card (rows of its `kinds`) and what it is offered of the kinds that ship: `offered.new`, those this version adds, and `offered.back`, those it was given and took away. |
| `POST /api/board/{project}/kinds` | `records:write` | `add` a kind by its name (one that ships is given as it ships; `colour`, `icon`), `take` offered kinds by name, or `decline` them so they are offered no more. |
| `GET /api/board/{project}/hierarchy` | `records:read` | The board's hierarchy of card types: each kind (`kinds`: `id`, `title`, and the kinds it may be part of, `parents` by id and `titles`; none is no rule), and the hierarchies offered (`presets`: `name`, `title`, `chosen`). |
| `POST /api/board/{project}/hierarchy` | `records:write` | Sets it in one write: `preset`, one offered (`tasks`) or `none` for every kind held to no rule, or `parents`, each kind by its title, word or id with the kinds it may be part of (`{"Task": ["Feature", "Bug"]}`; `[]` for none). Says the same as `GET`. |
| `GET /api/board/items/{id}/decided` | `board:read` | The card's `decide` blocks in order, each with its question, choices, who may answer, current answer and history. |
| `POST /api/board/items/{id}/decide` | reading the card and `board:write` | Send `block` with `choice` (words or number), `comment` or both. The author gets a line and the factory says `board.item.decided`. |
| `GET /api/board/items/{id}/review` | `board:read` | What a card's review is under (`seats`, `needed`, `picks`, `seating`, `decides`), each field with where it came from: the card's own, its column's, or the default; where a person who passes it moves it (`pass`) and whether that merges its branch (`by_hand`: `merge` or `leave`), how many agents its stage's role has (`reviewers`, the external agents of the project in the role among them), and whether it waits on a person where it is (`person`: in the column the stage reviews, with nobody of the role or no seat to look at it). |
| `GET /api/board/items/{id}/asks` | `board:read` | Where what the card's worker asks or reports for a person goes (`asks_first`, `asks_wait`, `asks_then`, `asks_lead`), each field with where it came from (the card's own, the row of the stage that works it, or the default) and why a word it says was passed over (`wrong`); the stage (`stage`, `column`), the sentence it comes to (`says`), and who leads the card now (`lead`, `lead_is`: `follows` or `given`). |
| `GET /api/board/items/{id}/path` | `board:read` | Where a card has been (`past`: each stay in a column, how it came and went, who held it, its round of the cost, and the agents' `turns` taken there as `cost` lays a turn out, those answering what was said on it with the stay they were asked in) and where it is expected to go (`expected`: steps from where it is, each with the step it follows, its edge `on` and `when`, its `kind` and what it `says`, with `kind` `person` where the current review left it for a person) and why it waits now (`waits`: `null`, or `for`, one word of `stopped`, `agent_stopped`, `person` (with what for, `to`: `answer`, `own`, `move`, `press`), `rule`, `paused`, `agent`, `to_be_given`, `role`, `worker`, `seats`, `no_places`, `cards` and `turn`, with who, which and since when beside it, as *Why a card waits* in the guide to the fleet lists them; the first step says the same in words), from its history, the board's rules and its own settings; its review policy and asks given in the query are tried over it, and nothing is written. What is being done with it now (`now`: its turns not over, each `turn`, `slot`, what it `does`, whether `waiting` and how many are `ahead`, `since` and the `last` thing it reported; and its current `holder` with the last thing they said on it, or `null` after hand-back); and how long it took (`times`: `came`, `added`, `done`, `spent` in each column, `since` it came where it is, `back`, `reached`, `rounds`, `worked`). Waits for changes already committed when asked. If history cannot catch up in five seconds, retry after a 503. |
| `GET /api/board/items/{id}/turns/{turn}/log` | `board:read`, the table's own | What the program of one of the card's turns printed as it worked, a line each (`lines`: `line`, `ts`, `stream`, `text`), from the line after `after`; refused for a turn of a channel kept to members the reader does not read, and of an agent they are not shown. |
| `GET /api/board/items/{id}/talking` | `board:read` | Which agents follow what is said on the card (`following`), whether its board has an agent named on a card follow it (`follows`), and whether it is in its finished column (`done`, `finished_in`). |
| `GET /api/board/items/{id}/members` | `board:read` | Everyone on the card (`members`), each with `actor`, `name`, `kind` (`agent` or `person`), `marks` (`assignee`, `holding`, `seated`, `answering`, `reviewer`, `commented`, `following`, `member`), what the card says of them (`own`: `role`, `follows`, `may`, `model`, `turns`, `cost`, `notify`), what applies and where from (`applies`), and the models its program offers where known (`models`); and whether the reader may change them (`may_change`). An agent of a project the reader does not open is a name nobody has (`known: false`), or, where it is rightly on the card, says what it does and spent there, its `program`, `models` and what it `holds` `null`. With `count=true`, only how many they are (`count`). |
| `POST /api/board/items/{id}/members` | `board:write`, and what changing the card takes | Brings somebody onto the card (`who`: an agent's name, a person's handle or email, or an actor), sets what they do there (`set`, each setting by its name, `null` to leave it unsaid), or takes them off it (`remove: true`); said in the card's history as the caller's. An agent never sets its own. Answers as `GET`. |
| `GET /api/board/{project}/times` | `board:read`, the board's own | How long each card of the board took, a window of cards at a time in the order of their numbers from `after` (`limit`, 100 at most): each card's `card`, `title`, `status` and its times as a card's path says them, the board's `columns`, and `after` where there are more; read from each card's history as it is asked. |
| `GET /api/board/{project}/holding` | `board:read` | Who has each card of the board just now: each agent's turn on one that is not over (`turns`: `turn`, `slot`, `card`, `thread`, and `waiting` while it is in the agent's queue), followed by `agent.turn.queued`, `.started` and `.finished`; and, for whoever also holds `blueprints:read`, the work under way for cards that is no agent's turn (`work`: the `instance`, its `key`, `what` it is, `command`, `merge`, `train` or `gates`, and the `cards`), with the `behaviours` whose instances that is. |
| `GET /api/board/{project}/rules` | `board:read` | What the factory's bot does with the cards of each column, as the rows of the project's `stages` say: the bot's name (`bot`) and every column (`columns`), each with its rules (`rules`: the `row`, its `title`, the rule in a sentence `says`, its `state` where something holds it up, what `waits` in the column because of it, who it is `driven` by, whether it is `paused`, whom it `gives` a card to, and what is `wrong` with that), what a rule that brings cards to it says there (`brings`), the few words its head says of them (`head`), and whether a rule of it is paused (`marked`). The same sentences as `mw board rules`. |
| `GET /api/board/{project}/elsewhere` | `board:read` | The cards of boards other than this project's whose id or title holds `q`, of the boards and cards whoever asks may read, the last edited first, at most `limit` (20): what a card's Waits on offers of other boards (`cards`, each its `id`, `project`, `title`, `status` and `done`). |
| `GET /api/board/items/{id}/diff` | `board:read`, `projects:read` | What the card's work changed on its own branch (`lane/<card>`): its commits the project's branch (`onto`) has not, git's summary (`stat`), and with `?whole=true` the change itself (`patch`, at most a megabyte, `cut` where longer), all read at one commit, the branch's tip, whose whole id is `head`; `worked` is null with `said` where it has no branch. With `?named=true`, `named` is the commits of the branch its project's folder is on whose words name the card, newest first, twenty at most. |
| `GET /api/board/items/{id}/file` | `board:read`, `projects:read` | A file as it stands at the tip of the card's own branch, as its review draws a document rendered (card 983): `{ "path", "text", "cut" }`, at most a megabyte, cut at a line. Asked with `?path=<path>`, the repository's path as the change names it; one that leaves it is refused. A file the branch has not got, or a card with no branch, is not there. |
| `POST /api/board/{project}/columns` | `board:write` | Sets a board's `columns`; a column that still has cards stays. |
| `GET /api/board/{project}/activity` | `board:read` | Everything that happened to the board's cards: its table's activity, as below. |

## Tables and records

A card is a record of the board's table, so the routes that read records
read cards too, as `board:read`; they are changed only by the board's
routes.

| Route | Scope | What it does |
|---|---|---|
| `GET /api/collections` | `projects:read` (a private table one may not read left out) | The tables blueprints declared; `project` for one project's. |
| `GET /api/collections/{project}/{name}/records` | `records:read` (`board:read` for the board), the table's own | Every record of a table, in the order they were made. |
| `POST /api/collections/{project}/{name}/records` | `records:write`, the table's own, and what its fields take | Adds a record: `fields`. Not a card. Of a table written by what keeps it (`by_hand: false`) refused (409) to anybody but what keeps it, naming that; `?override=true` mends one by hand, which takes `columns` and is said in its history as theirs. |
| `POST /api/collections/{project}/{name}/records/batch` | `records:write`, the table's own, and what each row and its fields take | Does one thing to several rows of a table at once (`ids`, ten thousand at most), as a person's choice of rows in the client does: `remove: true` puts them in the Trash as one thing, given back together by one restore (`trash`, `kept`, `removed`), and `fields` gives every row the same values (`changed`, the ids of those that did not hold them already). Every row is checked as one alone is, with every row's turn held, and nothing is done to any where one is refused, a row of another table or one not there included, in the sentence that row was refused in. One write, with each row's `record.removed` or `record.updated` saying `batch`. Not of a board, nor of a table kept outside the factory's database; `?override=true` mends rows of a table written by what keeps it, as of one row. |
| `GET /api/collections/{project}/{name}/rows` | `records:read` (`board:read` for the board), the table's own | One window of a table's rows: `view` (as the asker changed it, where they did), `sort`, `after`, `before`, `around`, `find`, `limit`, `ids`. |
| `GET /api/collections/{project}/{name}/rows/counted` | as the rows | How many rows a view has, by band, with `figures` such as `points:sum`. |
| `GET /api/live/{project}/{name}` | as the rows | A table through a saved view, live (`view`, `fields`, `since` or `Last-Event-ID`): its rows (`row`), then each that changes as the view shows it now (`row`, `gone`), read again whole (`again`) where the journal took events out past its place or the table or view changed, `ready` with a place, `ended`. Refuses a table whose rows are files and a view held to a day said by a word. |
| `GET /api/collections/{project}/{name}/commented` | as the rows | How many comments each record has, by its id. |
| `GET /api/collections/{project}/{name}/talked` | as the rows | Who said something on each record, by its id: each once, by `actor` and the name they said it under (`who`), in the order they first did. |
| `POST /api/collections/{project}/{name}/fields` | `records:write` (`board:write` for the board), `columns`, the table's own | Adds a column: `label`, `kind`, `of`, `like`, `place`, and of a `button` what a press does (`button`, below). A button is added to a table kept by what keeps it too. |
| `PATCH /api/collections/{project}/{name}/fields/{field}` | as adding one; `columns` for `kind`, `rename` or what `of` offers | Changes one thing of a column: `label`, `kind`, `of`, `rename`, `file` (whether a text column's words say where a file is; `null` for as declared), or of a button somebody added `button` (what a press does; takes `columns`). |
| `DELETE /api/collections/{project}/{name}/fields/{field}` | as adding one | Takes away a column somebody added, and what rows held in it. |
| `PUT /api/collections/{project}/{name}/fields/{field}/icon` | `records:write` (`board:write` for the board), the table's own | Chooses a column's `icon`. |
| `DELETE /api/collections/{project}/{name}/fields/{field}/icon` | as choosing one | The column is drawn with the icon declared again. |
| `PUT /api/collections/{project}/{name}/title` | `projects:write`, `records:write`, the table's own | Gives a table a `title` to be shown by. |
| `DELETE /api/collections/{project}/{name}/title` | as giving one | The table is shown by its name again. |
| `PUT /api/collections/{project}/{name}/by-hand` | `columns`, `records:write`, the table's own | Says whether people write the table's rows (`by_hand`): `false`, and the client offers nothing that writes one and every door that writes a record refuses one but from what keeps it, or mended with `?override=true`; `true` again, refused for a table its blueprint declares `by_hand: false`. Not of a board, a library or mockups. |
| `DELETE /api/collections/{project}/{name}` | `projects:write`, `records:write`, `columns`, the table's own | Removes a table, a library or mockups into the Trash whole: its rows with what is kept of each, its columns and views, a library's documents out of the project's folder; `trash` and `kept` as any delete answers. Refused, saying what to do first, for the board, a table of the project's settings, a model's, one a pipeline that is on fills, one whose blueprint declares `by_hand: false` and runs, and one another table names. Given back whole by `POST /api/trash/{id}/restore`. |
| `GET /api/collections/{project}/{name}/views` | as reading its records | The views the asker sees, each with its `visibility` (`shared`, or `private`: its `owner`'s alone), and what the asker changed of each and keeps to themselves (`drafts`, each as the view would be). Nobody is handed another's private view, nor its name, by any route; an agent never sees one. |
| `POST /api/collections/{project}/{name}/views` | `records:write` (`board:write` for the board), the table's own | Saves a view, sent whole: its `name`, its `kind`, its `filter` and the rest *What a view says* lists, below. A name a view does not have is refused (400), and nothing is saved. A new one is the asker's alone (`private`) until shared; one renamed (`was`) keeps who sees it. A name only somebody else's private view has is made free (`Mine 2`). |
| `DELETE /api/collections/{project}/{name}/views/{view}` | as saving one | Removes a saved view the asker sees, never the last one everybody sees. |
| `POST /api/collections/{project}/{name}/views/{view}/share` | as saving one | Shares one's own private view with everybody who may read the table. |
| `DELETE /api/collections/{project}/{name}/views/{view}/share` | view owner, as saving one | Makes the view private again, keeping its name and settings. |
| `PUT /api/collections/{project}/{name}/views/{view}/draft` | as reading its records, a person | Keeps the view as the asker changed it, said and refused as saving one is, theirs alone until saved for everybody: it follows them to every browser, and their rows of it are read so. Followed by `drafted.kept`, heard by them alone. |
| `DELETE /api/collections/{project}/{name}/views/{view}/draft` | as reading its records | Reset: forgets what the asker changed of the view. |
| `POST /api/collections/{project}/{name}/views/{view}/draft/save` | as saving one | Save for everyone: writes the view as the asker changed it, as any save of it, and forgets their draft. |
| `GET /api/forms/{project}/{table}/{form}` | a person in a session whom the form lets in, as at a send | Reads the shared form `{form}`: `project`, `table`, `form`, `title`, `lead`, `thanks`, `questions` (each its `field`, `ask`, `help`, `required` and its field's `kind`, and for a choice what can be chosen, `of`), `limit`, and `left` where the limit is each person's; nothing else of the table. To whoever may change the table, besides: `broken`, why it cannot be sent, and `lapsed`, where whoever let its senders in may no longer change the table. Every miss is the send's one 404 and one sentence, a broken form to anybody else among them. |
| `GET /api/forms/{project}/{form}` | a person in a session whom the form lets in | The form `{form}` found by its id among the tables of `{project}` (a form's id is its project's alone), read as by its address: what a page's form block reads, which names the form and never its table. Which table it is, is said only to somebody the form lets in; to anybody else, and for a project or form not there, the form's one 404 and one sentence. |
| `POST /api/forms/{project}/{table}/{form}` | a person in a session whom the form lets in: whoever may change the table, or one its `senders` name (`members`, `user:<id>`, a `group:<id>` they are in) while whoever said so may change it still; no key, agent, device or caller | Sends the shared form `{form}` (its view's `form.id`): `answers`, each question's field with its answer, and nothing it does not ask, which is refused with nothing written. Adds one row as the sender, through every check any row takes, `record.created` marked with the form; on a private table it lets them write the row and never read it. Answers `sent`, `at` and the `answers` as sent, never the row's id, and `left`, the sends left, where the form's limit is each person's; `form.sent` is told to the sender alone. Past the form's limit (`limit`: `count` times a `per`, `hour`, `day`, `week` or `ever`, by `each` person or by everybody), counted in the row's own write, 429 with the limit's sentence (`error.kind` `limited`) and `next_at`, the moment the next is taken, with `Retry-After`: said only to somebody the form lets in whose answers were taken, and nothing written. Every miss (no such project, table or form, a form not shared, not theirs, broken since it was saved, or let in by somebody who may no longer change the table) is one 404 and one sentence. |
| `GET /api/forms/{project}/{table}/{form}/sent` | a person in a session whom the form lets in, as at reading it | What the asker sent through the form, newest first: `sent`, each its place `seq`, `at` and the `answers` as they were sent, read from the `form.sent` told to them alone in each send's write and never from the table's rows, so a row changed or removed since is not shown and nothing of a table they may not read is. Nobody reads anybody else's sends here: not the factory's owner, nor whoever may change the table, who are not told anybody's `form.sent` either. At most 50; `more` where there are older ones, read with `?before=<seq>`. As far back as the project's journal keeps its events. Every miss, a key and an agent among them, is the form's one 404 and one sentence. |
| `PUT /api/forms/{project}/{table}/{form}/senders` | a person in a session who may change the table, its reading included | Says who may send the form: `senders`, each `members`, `user:<id>` or `group:<id>` of somebody there. The asker is kept as who let them in (`granted_by`): the leave lapses once they may not change the table. One write with `collection.views` and `form.senders` (who was let in or out, by whom), heard by whoever may read the table. Answers the form's `view`. |
| `GET /api/records/{id}` | `records:read` (`board:read` for a card), the table's own | One record or card. |
| `PATCH /api/records/{id}` | `records:write`, the table's own, and what its fields take | Changes the `fields` named and leaves the rest. Not a card. Of a table written by what keeps it (`by_hand: false`) refused (409) to anybody but what keeps it, naming that; `?override=true` mends one by hand, which takes `columns` and is said in its history as theirs. |
| `DELETE /api/records/{id}` | `records:write`, the table's own | Puts a record, and the pages under it, in the Trash. Not a card. Of a table written by what keeps it (`by_hand: false`) refused (409) to anybody but what keeps it, naming that; `?override=true` mends one by hand, which takes `columns` and is said in its history as theirs. |
| `GET /api/records/{id}/named` | `records:read` (`board:read` for a card), the table's own | The rows that name this one, for each relation column switched on to show on its table (`shown_on`), leaving out tables the asker may not read; with `?table=&field=`, that one relation whether shown or not (a page's Linked entries). Read as asked, never kept. |
| `GET /api/records/{id}/history` | `records:read` (`board:read` for a card), the table's own | What happened to a record, oldest first. Waits for changes already committed when asked. If history cannot catch up in five seconds, retry after a 503. |
| `GET /api/records/{id}/earlier/{seq}` | `records:read` (`board:read` for a card), the table's own | What each field of words whose earlier text was kept with the change at the line `seq` of the record's history said before and after it (`fields`: `field`, `was`, `now`): after is what the next change kept, or what it says now. A line that kept some says which (`earlier` of its `data`). |
| `POST /api/records/{id}/comments` | `records:write` (`board:write` for a card), the table's own | Comments on a record, optionally on a log with `line` set to `attachment:line`, using `body`, `public`, `anchor`, `parent` (what it answers), and `resolved` (on words: `true` marks what was said on them resolved, `false` opens it again; `body` may then be left out). On words of an article a page links to, read beside it, `anchor.part` is the `part` `POST /api/articles` says, refused where the page says no link to that article; an agent named there is given the article as the factory keeps it, the words and their thread, and nothing else of the page (card 1272). |
| `PATCH /api/records/{id}/comments/{seq}` | its author: as commenting; anybody's, or `redact`: `admin` and `elevated:erase`, by a person | Edits what was said at `seq`: `body`. Its author's edit is marked edited; with `redact` (or by somebody else) its words are removed wherever the factory holds them, with an optional `note`, and the answer says what may still show them (`stays`). No agent changes a comment. |
| `DELETE /api/records/{id}/comments/{seq}` | `admin` and `elevated:erase`, by a person | Deletes what was said at `seq`: its place stays, saying who deleted it, when and why (`note`), and its words are removed wherever the factory holds them. |
| `PUT /api/records/{id}/comments/{seq}/reactions/{emoji}` | reading the record, and what commenting takes or `react` | Puts the emoji on what was said at `seq` as whoever asks, kept on its line (`data.reactions`): whether it `changed`, and its `reactions` now. Said as `comment.reacted`. A deleted comment takes none. |
| `DELETE /api/records/{id}/comments/{seq}/reactions/{emoji}` | reading the record, and what commenting takes or `react` | Takes back whoever asks's emoji on what was said at `seq`: whether it `changed`, and its `reactions` now. |
| `GET /api/records/{id}/attachments` | `records:read` (`board:read` for a card), the table's own | A record's attachments. |
| `POST /api/records/{id}/attachments` | `records:write` (`board:write` for a card), the table's own | Attaches the request’s bytes under `name`, its type from `Content-Type`. Optional query fields are `says` and `marks` (a JSON array of `line=reason` strings). |
| `DELETE /api/records/{id}/attachments/{attachment}` | as attaching | Puts an attachment in the Trash. |
| `GET /api/asked` | signed in (each ask as its record reads) | What one asked for and what waits for one's decision; `run` for a run's. |
| `POST /api/asked` | `records:read` (`board:read` for a card); `channels:write` with a `channel` or `thread` other than the asking agent's own turn's | Changes a record, or asks somebody who may: `record`, `set`, `why`, `to`; `channel` and `thread` say where to be told, for an agent its turn's unless said. |
| `GET /api/asked/{id}` | as its record reads (`blueprints:read` for a run's) | One ask, and whether whoever asks may decide it. |
| `POST /api/asked/{id}/approve` | a person other than the asker, who could make the change and may be shown the ask; `blueprints:run` and `blueprints:read` for a run's | Approves an ask: the change is made, or the run goes on. |
| `POST /api/asked/{id}/decline` | as approving | Declines an ask; `why`. |
| `POST /api/asked/{id}/withdraw` | whoever asked, who may be shown it | Withdraws one's own ask. |

### What a view says

A view is sent whole to `POST …/views` and to `PUT …/views/{view}/draft`:
what is left out, or sent as `null`, is not said. This one shows what is
due by today and is either urgent or of more than five points:

```json
{
  "name": "Due",
  "kind": "table",
  "filter": [
    { "field": "due", "is": "on_or_before", "value": "today" },
    { "any": [
      { "field": "labels", "is": "any", "value": ["urgent"] },
      { "field": "points", "is": "gt", "value": 5 }
    ] }
  ],
  "sorts": [{ "field": "due" }, { "field": "points", "down": true }]
}
```

| Name | What it says |
|---|---|
| `filter` | The conditions a row meets to be shown, all of them. Each has a `field`, what it `is` to be, and the `value` it is given. |
| `any`, `all` | In `filter`, a group in place of a condition: any one of its list holds, or all do. Groups go three deep. |
| `name`, `was` | What it is called, and, where it is renamed, what it was called until now. |
| `kind` | How it is laid out: `table` (the usual), `board`, `list`, `gallery`, `calendar`, `order`, `study`, `chart`, `graph` or `form`. |
| `by` | The column it goes by: a board's columns, a calendar's day, what comes before in an order, a study's answer. |
| `group` | The column its rows are gathered by. |
| `done` | For an order, the choice whose last value says a row is done. |
| `sorts` | The columns its rows are sorted by, one after another: each a `field`, and `down` for the greatest first. |
| `sort` | The order where `sorts` says none: `placed`, `newest`, `priority` or `due`. |
| `hides`, `columns`, `stamps` | The columns left out, the order of the rest, and which of `created`, `created_by`, `edited` and `edited_by` it shows. |
| `widths`, `figures` | A map from a column to its width in pixels, and one to the figure at its foot (`sum`). |
| `freezes`, `unheaded` | For a table, the column it is frozen up to, and the columns with no heading. |
| `pages` | How many rows a page shows, 200 at most; 0 for no pages. |
| `lanes` | For a board, a map from a column to what it shows: `only`, words in its cards (`text`), and its `sort`. |
| `colours` | Rules in order, each a condition with a `colour`, and the `cell` it colours where it is not the row. |
| `chart` | What it draws: `kind`, `x`, `y`, `time`, `colour`, `count`, `log`, `order`, `x_from`, `x_to`, `y_from` and `y_to`. |
| `form` | What it asks: `title`, `lead`, `questions`, `thanks`, and a `limit` (`count`, `per`, `each`). A question has a `field`, `ask`, `help` and `required`. |
| `only` | The older way to filter, below. |

A name that is none of these is refused with a sentence that says which it
is, where, and what the names are. So is one in a condition, a sort, a
board's column, a form, its questions or its limit. A chart or a colour
rule with one is refused with how it is written.

**What it is handed out with is taken back.** A view may be sent as it was
read. Its `saved`, `visibility` and `owner`, and its form's `id`, `senders`
and `granted_by`, are the daemon's to say: they are taken, and change
nothing.

**`only` is the older of two filters.** It is a map from a column to the
things a row holds one of, as in `{ "labels": ["ui", "docs"] }`. It is
still kept, and a row meets it and `filter` both. A view that has it is
handed out with it, never with `filter` in its place, so a client reads
both.

To move a view over, send each column of its `only` as a condition of
`filter`, with `only` as `null`: `{ "field": "labels", "is": "any",
"value": ["ui", "docs"] }`. For `created` and `edited` the condition is
`since`, with the longest span named.

### Settings files

A project's settings files (`docs/settings.md`): its team, board,
pipelines and hosting, each a TOML file of the project's folder that says
the rows of its tables. `{kind}` is `team`, `board`, `pipelines` or
`hosting`.

| Route | Scope | What it does |
|---|---|---|
| `GET /api/projects/{id}/settings` | `records:read` | Each file the project's tables can be said in: `kind`, `path`, `version`, `text` as the rows say it, whether it is `kept` with the rows, and whether the file on the disk is the `same`; and who has them `following`. |
| `GET /api/projects/{id}/settings/{kind}` | `records:read` | One of them. |
| `PUT /api/projects/{id}/settings/following` | a person's own session, `records:write`, `projects:write` | Has the project's files followed as they change (`on`, true unless said): each heard changed is applied as whoever turned it on, never with `shell`, `secrets:use`, `environments:secrets` or `admin`. |
| `POST /api/projects/{id}/settings/{kind}/export` | `records:read`, `projects:write` | Writes the file from the rows and keeps it with them from then on; `over` writes over a file that says what the rows do not. |
| `POST /api/projects/{id}/settings/{kind}/apply` | `records:write`, and what each row's table and cells take | Applies `text`, or the file on the disk, as one write; `over` applies a file written from an earlier version. Answered once what hears the rows has taken them (`untaken` where not). |
| `GET /api/projects/{id}/fleet/channel` | `projects:read` | Where the project's fleet reports, as its team's file says it: `channel` by its name, or nothing for the project's own. |
| `PUT /api/projects/{id}/fleet/channel` | `projects:write`, `blueprints:run`, and read of the channel | Has the project's fleet report in `channel` (a channel there is, open and not archived), or in its own where it is `null`: the fleet is applied again with it as whoever asks, its agents are in the channel by the answer, and the move is said in both. Answers `channel`, its `id`, whether it `moved`, and the fleet's `instance`. |
| `GET /api/collections/{project}/{name}/activity` | what reading its records takes (`board:read` for a board, `records:read`, and a private table's own) | Every line of its records' histories, newest first, a window at a time (`lines`: `seq`, `ts`, `record`, its `title`, `topic`, `kind`, `actor` it is credited to, `who`, `said`; `next`, given back as `before`), held to `by` (an actor, a person's name, an agent's or `me`), `kind` (one of `kinds`), `record`, `since` and `until` (milliseconds, or how far back, as `7d`), `limit`; `finished` is the board's last column. Followed by `collection.history`. |
| `GET /api/collections/{project}/{name}/analytics` | as reading its activity | Who looked at it and its records (`views`: whether views are `kept`, the asker's `own`, `viewers` with `views` and `last`, `days` with `views` and `viewers`, each day as `offset` minutes ahead of the factory's clock says it) and who did what (`counts`: for each `actor`, `made`, `moved`, `finished`, `changed`, `commented`, `lines`, `last`), between `since` and `until` (thirty days back to now unless said). Counted, never scored. Followed by `collection.viewed`. |
| `GET /api/history` | none of its own; each table's lines are read only where reading its records is held (`board:read`, `records:read`, a private table's own) | Everything's history in one place: every line of every record's history the asker may read, of every project and the factory's pages, newest first, a window at a time (`lines`: `seq`, `ts`, `record`, its `title`, `project`, `table` and its `table_title`, `thing` (one of `things`: `cards`, `rows`, `documents`, `pages`, `settings`, `agents`, `environments`), `change` (the kind of change, as a table's activity says it), a document's `path`, `topic`, `actor` it is credited to, `who`, `said`; `next`, given back as `before`), held to `project` (one, or several by commas), `workspace` (its projects, and the pages in it or in them), `by` (an actor, a person's name, an agent's or `me`), `kind` (a thing), `q` (words in what a line says or whom it says did it), `since` and `until` (milliseconds, or how far back, as `7d`), `limit` (50 unless said, 200 at most). Each table is read by its own index; looking for words reads at most 400 lines of each a window, so a window may be short, or empty, and still say `next`. Followed by `collection.history`. |
| `POST /api/collections/{project}/{name}/viewed` | as reading its records | Keeps that the asker was shown it, or its `record`, once a half hour, where views are kept. Reading a board or a record whole keeps that too. |

### Automations

What is done by itself when a row of a table is added, changed or comes to
match ([automations](../automations.md)): each a row of its project's
`automations`, which `/records` reads and writes as any row. These read
them with what each came to, and check one against what whoever makes it
may do. In a body, `if` is a list of conditions as a view's filter has
them and `then` a list of what is done, each written as JSON in a string,
as the row keeps it.

| Route | Scope | What it does |
|---|---|---|
| `GET /api/automations` | `records:read` | Every project's automations on tables you may read, each as below, with what its project is called. |
| `GET /api/projects/{id}/automations` | `records:read` | A project's, or of one `table`: each with `when`, `if`, `then`, `on`, who wrote it, what is `wrong` with it now, the `last` time it acted and on what, and how often it was `held` back in the last hour; and whether what does them is `running`. |
| `POST /api/projects/{id}/automations` | `records:write`, and what each thing it does takes; `projects:write` for the first, which makes the table | Makes one: `table`, `when` (`matches`, `added`, `changed`), `if`, `then`, `title`, `limit` (times an hour at most). It is on. |
| `POST /api/projects/{id}/automations/try` | as making it takes | What one would say for `record`, or for the newest row, and whether it matches: nothing is done. |
| `PATCH /api/automations/{automation}` | `records:write`, and what each thing it does takes where those change | Changes what one says, or switches it (`on`). |
| `POST /api/records/{id}/press/{field}` | what reading the row takes, and what the thing the button does takes | Presses a button of a row that does something: it is done now, for that row, as whoever pressed it. Says what was done (`did`). One that opens something is refused: it is opened where it is pressed. Of a column of several buttons, the first. |
| `POST /api/records/{id}/press/{field}/{which}` | as the one before | Presses the `which`th of a column's several buttons, counted from 1 in the order they stand in its cells; refused where it has fewer. |

A column may be a **button** (`kind: button`), which holds nothing. What
a press does is its `button`: `{ "open": "file", "field": "log" }` opens
the file the column `log` says, `"record"` the row or page a relation
`field` names, `"link"` the web address `link` with the row's columns put
in by their headings in braces (`https://ci.example/runs/{Run}`), `"row"`
the row (nothing said is that); `"in"` is `drawer` (the usual), `same` or
`new` (a web address opens in a tab, `new` where nothing says). Or `{
"do": <one thing an automation does> }`: `set`, `tell`, `ring`, `say`, or
`ask` (the agent named in the project's channel by whoever presses it).
`label` is the words on it; `icon` an icon's name (`refresh-cw`) and
`shows` whether it is drawn as its `words` (the usual), its `icon` alone
(its words its tip and its name to a screen reader) or `both`; `face`
its other face on a row whose column `field` says one of `is` (`{ "field":
"state", "is": ["paused"], "label": "Resume", "icon": "play" }`), a press
doing the same. A column
holds several buttons side by side where `button` is a list of them, from
one to six, each with its own `label`; a column of one is written as the
one. A view may stand a column with no heading (`unheaded`, a list of
columns). A blueprint declares one the same way, in a field's `button`.

### Saved requests

A project's requests of this API, saved to be sent again, each a row of
its `requests` table in a `folder`, and each answer a row of its
`responses` naming it. `{{name}}` in a request's path, query, headers and
body is filled as it is sent from the environment it is sent under; a
secret is filled by the daemon and is never in what is kept or answered.
`{request}` is the request's id or its title.

| Route | Scope | What it does |
|---|---|---|
| `GET /api/projects/{id}/requests` | `records:read` | The project's saved requests: `title`, `method`, `path`, `query`, `headers`, `body`, `as`, `folder`, `notes`, `environment`, `checks`. |
| `POST /api/projects/{id}/requests` | `records:write`; `projects:write` for the first, which makes the tables | Saves a request (`method`, `path` of the API or an `http://` address outside the factory, the rest as listed), sent `as` `me` or a key of yours by its id, never with a token to the API. `checks` is a check a line: `status is 200`, `status is 2xx`, `$.path equals <value>`, `$.path exists`, `$.path matches <pattern>`, `within 500 ms`. |
| `GET /api/projects/{id}/requests/{request}` | `records:read` | One saved request and its newest `answers`, the newest first. |
| `PATCH /api/projects/{id}/requests/{request}` | `records:write` | Changes what a saved request says, and leaves the rest. |
| `POST /api/projects/{id}/requests/{request}/run` | `records:write`, and what its route takes of whoever it is sent as; `http:send` where it goes to an address outside the factory | Sends it under its `environment` or the one said, as itself says or `as` says, and keeps the `response`: status, time, size, the body up to 64 kB, each secret written as its name, and what came of each check (`checks`, a line each, and `passed`). One to an address is sent by the daemon, straight there and with no redirect followed, as whoever sends it. An agent is filled with what is marked for agents and sends as itself. |

## Blueprints, processes and runs

| Route | Scope | What it does |
|---|---|---|
| `POST /api/apply` | `blueprints:run`, or `run:<name>` for that blueprint alone | Starts or updates a process of a blueprint: `blueprint` (its name, or `name@version`), `params`, `key`, `project`. A version of a project you do not open is answered as one nobody has. A text (`source`, `path`) is refused. What its meta `requires` is asked too. |
| `GET /api/actions` | `blueprints:read` | Every action, event, function and name a blueprint can use. |
| `GET /api/processes` | `blueprints:read` | Processes (each kept as an instance: `instances`), by `project`, `live`, `roots`, `parent`, `blueprint`, `environment`, `supervisor` (what a conductor looks after), `label` and `limit`; each with its `labels`, `supervisor` and `decided`; with `fields` (names and a comma between, as `project,blueprint`), only those of each. |
| `GET /api/processes/{id}` | `blueprints:read` | One process: what it runs, recent runs, children and graph. |
| `PUT /api/processes/{id}/labels` | `blueprints:run` | Adds to its labels and takes from them (`add`, `remove`, each a list of words): its `labels` now, its blueprint's with what was added and without what was taken. |
| `POST /api/processes/{id}/apply` | `blueprints:run`, or `run:<name>` of its blueprint | Applies a running process again as it is now; `wait`. With `take`, by what its blueprint's name finds now for its project (a project's own loaded since, or what ships once that is taken away). |
| `POST /api/processes/{id}/stop` | `blueprints:run` | Stops a process and what it started. |
| `GET /api/processes/{id}/versions` | `blueprints:read` | Every definition the process was applied with, latest first. |
| `GET /api/processes/{id}/steps` | `blueprints:read` | Its steps laid out, a flow at a time (`flows`: each its `flow`, whether its blueprint lays it out or they were learned from its runs, whether it is housekeeping, how many `runs` were of it, and each step's `key`, what it `says`, and in how many of its last 100 runs it `ended`, `failed` and was `not_run`; `more` learned past twelve), and how many `runs` were read. |
| `GET /api/conductors` | `blueprints:read` | Each conductor, the factory's first: its `project` (`@` for the factory's), its `process`, the `actor` it runs as, and how many processes it `looks_after`. |
| `GET /api/conductors/{project}` | `blueprints:read` | The conductor of a project (`@` for the factory's): its `process` and `actor`, what it `looks_after`, what of the project nothing live looks after (`unlooked`), and what of it failed: not decided yet (`undecided`), on its first run (`failed_first`), and before it was looked after (`failed_before`). |
| `POST /api/conductors/{project}/apply` | `blueprints:run` | Applies the conductor of a project again now (`@` for the factory's), with its settings file as it stands: as that conductor, looked after by the factory's; whoever asks adds no authority. |
| `GET /api/messages/{id}/offers` | `channels:read` | What a conductor's message offers to begin (`@` for what the factory's conductor offered as it first spoke): each offer's `key`, `title`, `says`, `blueprint`, `with`, what it `begins` in a sentence, and the `process` it began for whoever asks already, if any. Refused for a message that is no conductor's. |
| `GET /api/messages/{id}/offers/{key}` | `channels:read` | One of them, the same. |
| `POST /api/messages/{id}/offers/{key}` | `blueprints:run` | Takes it: its blueprint applied as whoever asks, through the same door as `POST /api/apply`, looked after by the factory's conductor; or what it began for them already, found by its key (`found`). Says `message.offer.taken`. |
| `GET /api/runs` | `blueprints:read` | Recent runs, by `instance` or `project`, up to `limit`. |
| `GET /api/runs/{id}` | `blueprints:read` | One run, with its steps. Where the journal does not take how it ended or what came of a step, it reads as running, and `unwritten` says `what`, `why` and `since` when it is tried again; so in a list. One something of which is kept from whoever asks says `kept_from`. One whose steps cannot be read back from the archive says why in `archived.unread`, is kept from everybody, and says in `once_elevated` to whom elevated access shows what is left of it; so in a list. |
| `GET /api/runs/{id}/steps/{step}/log` | `blueprints:read`, and being handed the run whole | What a step printed: `after`, `limit`, `tail`. |
| `GET /api/pipelines/begun` | `blueprints:read`, as a run | The run a pipeline's press began: `project`, `asked`. |
| `GET /api/pipelines/ran` | `blueprints:read` | What each pipeline that runs (`name`, said once for each) of a `project` came to `since` (milliseconds): when it `last` began, how many began (`today`) and `failed` since, and its `latest` runs, the newest first, as far as 500 runs of each. |
| `GET /api/fills` | `records:read`; `blueprints:read` for what its rounds came to | A project's pipelines that fill a table (`project`), each with its contract, version, whether it is `on`, why it cannot run (`says`), its four `steps` with what each came to `since` (milliseconds), what `failed` and at which step, and its latest `rounds` (each its `run` and the process it is a run of, `instance`; a file's, each with what `began` it and why it was `late` where it was); a file kept in sync by itself says when its `next` round begins, where that can be said. |
| `GET /api/types` | `projects:read` | The resource types kept: tables a group (a project) can be given as they are declared, each at its version. |
| `GET /api/types/{name}` | `projects:read` | One resource type. |
| `PUT /api/types/{name}` | `projects:write` or `admin` | Saves a type at its own name, from its declaration as a body, or from a table as it is declared now (`from`: `group` and `table`, which whoever asks opens; `says`), at the next version; answered with the type, whether it `changed`, and `notices` of what it does not keep. |
| `DELETE /api/types/{name}` | `projects:write` or `admin` | Takes a type away, and its file; the tables made of it stay. |
| `GET /api/types/{name}/plan` | `projects:read` | What using the type in a `group` would do to its table, changing nothing: each field added or changed, and whether what it steers changes (which takes `admin`). |
| `POST /api/types/{name}/use` | `projects:write`; `blueprints:run` for a type with a blueprint | Uses the type in a `group`: its table made, or brought to the type's declaration. |
| `POST /api/types/{name}/update` | `projects:write`; `blueprints:run` for a type with a blueprint | Use again, of a `group` whose table is of the type. |
| `GET /api/fills/{project}/{name}` | as above | One, as above, with its contract as `text` and each of its `versions` (who, when, the line of the row's history). |
| `GET /api/fills/{project}/{name}/rounds` | as above | A window of its rounds, the latest first: at most `limit` (50 where none is said, 200 at most), going on `after` the round whose `run` that is, and whether there are `more`, with the table it `fills`. Each as `rounds` above says it, with who said what began it (`from`) and the rows it `wrote`: added with their `values`, changed with their values now and what each changed field was `before`, removed with their `key`; `unkept` where its pipeline keeps no history. Said whole only to whoever reads the table and hears what set it off; to anybody else `kept_from`, when it was and how it went. |
| `PUT /api/fills/{project}` | `blueprints:run`, `records:write`; `projects:write` for the first, which makes the table | Sets a pipeline's `contract` (TOML): added, or its next version where one of its name is there. Refused, a sentence for each thing wrong, where it is wrong or does not fit the table it fills; a file's contract only where smart connect made it, and never from once to kept in sync or back. |
| `PUT /api/fills/{project}/{name}/on` | `blueprints:run` | Switches it on (`on: true`) or pauses it (`on: false`). Paused, it keeps its place; on, it fills what was said meanwhile, and says `incomplete` where it was paused longer than the factory kept what was said. Refused while the table it fills is in the Trash. |
| `DELETE /api/fills/{project}/{name}` | `blueprints:run` | Takes it away into the Trash (`trash`): its table and rows stay. |
| `POST /api/connect` | a person with `blueprints:run`, `records:write`, `projects:write`, who opens the project and may read the file | Smart connect: the file `path` of `project` (CSV, TSV, JSON, JSON Lines; 50,000 rows, 16 MB) made a table by `std/connect`, once or kept in sync where `sync` (read again `when` it says: `asked`, the default, `every 1h`, `at 02:00 Europe/Zagreb` or `watch`, refused in a sentence where it is none of those), its agent sent the names alone where `names_only`, `agent` the one asked (whichever is free where none is named; one the asker is not shown, and a name nobody has, are refused alike before anything is read). Read first, refused in a sentence where it cannot be; refused where a pipeline came from it or it is being connected. Answers its `instance` and `rows`. |
| `GET /api/connect` | `projects:read` | A project's files being connected, and those that ended in the last day (none of a project one does not open): each its `stage` (reading, proposing, waiting, making, loading, loaded, declined, expired, failed, stopped), who asked, what it proposes (`pipeline`, `table`, `agent`, `floor`) and what it `came` to. |
| `GET /api/connect/{instance}` | `projects:read`, opening its project | One, with what it `read` (its sample only to whoever may read the file), the contract proposed as `text`, what it `changed` of the floor and what was `wrong` with what an agent answered. |
| `POST /api/connect/{instance}` | whoever asked, or `admin`; a person who opens its project | While it waits: `approve` (with the `contract` changed, or nothing for as proposed; checked, refused in a sentence) or `decline` (`why`). Approving applies the project's `std/fills` where it is not. A round of a file kept in sync waits as one (`asks`: `contract`, its next version; `changes`; `removals`, past its guard), and is approved or declined the same way. |
| `POST /api/fills/{project}/{name}/sync` | a person with `blueprints:run`, `records:write`, `projects:write`, who may read the file | Sync now: a round of a pipeline kept in sync with a file (`std/connect` 3, `sync-<row>-<n>`), as whoever asks (one synced by itself begins its own rounds the same way, as whoever last set it: `std/synced`). Refused in a sentence where it is paused, connected once, or a round of it is under way. Answers its `instance` and `run`. |
| `POST /api/fills/{project}/{name}/keep` | `blueprints:run`, `records:write`, `projects:write` | `{ "key": "<field>" }`: a pipeline connected once kept in sync from now on, each row known by that field, which no two of its table's rows may share (refused in a sentence where two do, or one says nothing). |
| `POST /api/projects/{id}/fleet` | `projects:write` | Writes the project's fleet blueprint, where it has none. |
| `POST /api/projects/{id}/starts` | `blueprints:run` | Sets a project up with more of a setup's rows (`names`), skipping what it has. |
| `GET /api/starts` | `blueprints:read` | What each row of a setup takes, of the usual one or `setup`. |
| `GET /api/setups` | `projects:read` | The setups saved for new projects, the shipped one, and which is usual. |
| `GET /api/setups/{name}` | `projects:read` | One setup's rows; `default` is the factory's. |
| `PUT /api/setups/{name}` | `projects:write`, `blueprints:run`; `admin` for `default` | Saves `rows` as a setup. |
| `DELETE /api/setups/{name}` | as saving one | Removes a setup; removing `default` brings back the shipped one. |
| `POST /api/preview` | `projects:read` | Markdown `source` as the page a library would make of it. |
| `GET /api/comparisons` | `blueprints:read` | Comparisons, of a `project` or all. |
| `POST /api/comparisons` | `blueprints:run` | Starts one blueprint several ways and counts each: `counts`. |
| `GET /api/comparisons/{name}` | `blueprints:read` | One comparison, its figures side by side. |
| `POST /api/comparisons/{name}/shares` | `blueprints:run` | Sets what share each way gets: `shares`, `why`. |
| `PUT /api/comparisons/{name}/rule` | `blueprints:run` | Sets or clears the `rule` the shares follow. |
| `POST /api/comparisons/{name}/end` | `blueprints:run` | Ends a comparison, keeping the way named in `goes`. |
| `GET /api/blueprints` | `blueprints:read` | The blueprints the factory keeps, each with its current version; with `?project=`, also what that project keeps of its own (`own`). Here and in the six routes below that take a `project`, one not opened is answered as one that is not there. A kept version is there for whoever opens a project that runs it, ran it or first loaded it, and for everybody where the factory keeps it or ever ran it; to anybody else it is a version nobody has. |
| `POST /api/blueprints` | `blueprints:run`, and what the blueprint may use | Loads `source` as a blueprint (its `kind`, or the ending of its `file`) and keeps it as a version, made current: for the factory, or with `project` for that project alone, as its own. Its name may be one that ships, which it is then used in place of (`replaces`, the version that ships); `name`, where said, is what the text must call itself. |
| `GET /api/blueprints/{name}` | `blueprints:read` | A blueprint's versions (those kept that are there for whoever asks, each with the `projects` they open that it is the own of, and the one that ships), which is current, what each says of itself, what it is `written` in for one that ships, and `models` to read for one in Rust; with `?project=`, what begins there under the name now (`finds`: `version`, `from`). |
| `GET /api/blueprints/{name}/source` | `blueprints:read` | What to begin one of your own from: the text of one that ships as JavaScript or that is kept (with `?project=`, the project's own), or, for one in Rust (`written: rust`), what it says of itself as the start of a file whose `next` is to be written; with a script's `cases`. |
| `DELETE /api/blueprints/{name}` | `blueprints:run` | Takes the factory's own under the name away, or with `?project=` that project's own: what begins there finds what ships (`finds`). The versions stay kept for what runs them. |
| `PUT /api/blueprints/{name}/current` | `blueprints:run` | Makes a kept `version` the one what begins from now on asks (with `project`, there alone). |
| `POST /api/blueprints/{name}/try` | `blueprints:read` | Asks it once with `view` (at `version`, or what `project` finds under the name, or its current one; one that ships among them): its answer, or why it is refused or failed. Nothing is done of it. |
| `GET /api/updates/blueprints` | the factory's owner, in a session of their own and not by a key | What names another project's version of a blueprint and is refused it (`mw blueprint list --stopped`), as it is now: `lines`, each with its `project`, `what` it is (`text`, `process`, `row`, `setting`), its `id`, where in it (`at`), what it `names` and the `version` that finds, `whose` that is, for a text of the factory's where it `stops_in`, whether it only `may` begin it, and the `commands` after which it is found there and the name alone finds what it did, in their order (`project` is null and `stops_in` empty for a process in no project, whose commands let everybody read that text); what was `unread`, with why; and a `note` of what the list cannot find. Anybody else is refused, in words that do not say whether there is anything on it. |
| `GET /api/projects/{id}/blueprints` | `blueprints:read` | The blueprints the project runs, or has its own of: each one's `name`, the `version` its newest instance runs, what it is `written` in (`rust`, `javascript`, `typescript`, `webassembly`) and where it is `from` (`program`, `package`, `factory`, `project`), what begins there under the name now (`finds`), what it says of itself (`meta`, its settings as `takes`), how many instances are `live`, its `instances` there with their `params`, `version` and `from`, and its latest `runs`; and how many `texts` (blueprints, not blueprints) run there. |
| `POST /api/projects/{id}/blueprints/{name}/take` | `blueprints:run` | Applies again by hand each instance of the name that stands in the project and runs another version than the name finds there now, so each takes it: what each `was` and how it `took` it. |

## The factory's own parts

| Route | Scope | What it does |
|---|---|---|
| `GET /api/parts` | `projects:read` | How the factory stands with its own workspace (`workspace`: `none`, `offered`, `declined`, `giving`, `given`; `space`, `application`, `internal`, `gives`) and every part the application project holds as a file: its `path`, `kind` (`blueprint`, `prompt`, `package`, `theme`, `setting`) and `standing` (`shipped`, `own`, `waiting`, `left`, `marked`, `gone`), with the `card` and `conflicts` of one that waits. |
| `GET /api/parts/part` | `projects:read` | One part, by `path`: its `file`, what it was last written as from what ships (`base`), what ships now (`shipped`), and where a new version waits, its `card`, `conflicts` and what the card `says`. |
| `POST /api/parts/settle` | `admin` | What becomes of a part whose new version waits: `path`, and `how`: `take` (the two put together written as the file), `keep` (the file as it is), `leave` (the same, and no new version of it offered again) or `hand` (the two put together, marks and all, committed and its card put in `ready` for the project's fleet). |
| `POST /api/parts/workspace` | `admin` | Answers the workspace offered to a factory from before: `set_up` true gives it, false turns it down for good. |
| `GET /api/parts/style` | `themes:read` | The factory's own stylesheet (`styles/custom.css` of the application project) as `text/css`, never kept by the browser, or `204` where there is none or it is switched off. Each `url()` naming a file by a path from where the sheet is becomes an address of `GET /api/parts/style/file`, carrying the `by` this was asked with. |
| `GET /api/parts/style/file` | `themes:read` | A picture or a font of the application project that the stylesheet names, by `path`; inert opened by itself (`sandbox`). Any other kind of file is not found. |
| `GET /api/parts/css` | `themes:read` | How the factory's own stylesheet stands: its `path`, the application `project`, whether it is `there` and `on`, and its `version` (a hash of its text). |
| `PUT /api/parts/css` | `admin` | Switches the factory's own stylesheet `on` (true) or off (false) for every page; says `part.style`, and answers how it then stands. |
| `GET /api/parts/start` | `themes:read` | The start screen a window of the client shows where no tab is open (`start/screen.toml` of the application project): its `path`, the application `project`, its `standing` (`shipped`, `own`, or `refused` where the file cannot be read), `why` it is not shown where it is not (a sentence), its `version`, and the `screen` shown: its `header` (`mark`, `title`, `words`) and its `sections`, each of a `kind` (`buttons`, each a `command` and a `label`; `recent` or `pinned`, with a `count`; `setup`, with how many times it `shows` once its steps are done, where the file says). Where the file is not shown, the screen as it ships. |
| `GET /api/parts/tools` | `themes:read` | The tabs every channel's Tools panel comes with, which have no × there (`channels/tools.toml` of the application project): its `path`, the application `project`, its `standing` (`shipped`, `own`, or `refused` where the file cannot be read), `why` it is not used where it is not (a sentence), its `version`, and the `tabs` used, each a tab's name. Where the file is not used, the tabs as they ship. |
| `GET /api/parts/booting` | `themes:read` | How the factory's own loading screen stands (`start/booting.svg` and `start/booting.css` of the application project, which the daemon writes into the client's page as it serves it, in place of the product's mark): its `path` and `sheet`, the application `project`, whether it is `on` (it goes with the factory's own stylesheet), whether each is `there` (`sheet_there`) and `used` (`sheet_used`), `why` one there is not used (`sheet_why`), a sentence, and what was `left` out of them, a sentence each. |

## Environments, deploys and flags

| Route | Scope | What it does |
|---|---|---|
| `GET /api/projects/{id}/environments` | `projects:read` (an agent sees what is marked for agents); refused where they are kept to members and whoever asks is not one | A project's environments that whoever asks may see, with who they are kept to as a whole (`members`) and whether whoever asks manages them (`manages`). |
| `PUT /api/projects/{id}/environments/members` | `environments:secrets` | Who the project's environments as a whole are kept to: `members` (everybody; empty for open) or `add` and `remove`, each a person by name, email or id, or an agent by its name, one the asker is shown. A member already there may be said again, or taken off, as the list says them. |
| `PUT /api/projects/{id}/environments/{environment}/members` | `environments:secrets` | The same, of one environment. |
| `GET /api/projects/{id}/builders` | `projects:read` | The project's blueprints that take a `branch` (its own, then the factory's), each with its `description`, and the `shapes` New makes. |
| `POST /api/projects/{id}/builders` | `blueprints:run`; with `environment`, `projects:write`, `shell`, `secrets:use` | New: writes a builder of `shape` (`command`, `service`, `site`, `image`) called `name` with its `fields` as a blueprint of the project's own, loads it, and chooses it for `environment` where one is named. |
| `POST /api/projects/{id}/environments` | `projects:write`, `shell`, `secrets:use` | Makes an environment: `name`. |
| `GET /api/projects/{id}/environments/{environment}` | `projects:read`; not there for whoever it is kept from | One environment, its variables, who it is kept to (`members`) and its last deploy. |
| `GET /api/projects/{id}/environments/{environment}/remove` | `projects:write`, `shell`, `secrets:use` | What removing it would take, and what stands in the way. |
| `DELETE /api/projects/{id}/environments/{environment}` | `projects:write`, `shell`, `secrets:use`; `environments:secrets` where it has secrets | Removes an environment, with its variables and secrets. |
| `PUT /api/projects/{id}/environments/{environment}/vars/{var}` | `projects:write`, `shell`, `secrets:use` | Sets a variable's `value`, and whether agents get it (`agents`). |
| `DELETE /api/projects/{id}/environments/{environment}/vars/{var}` | `projects:write`, `shell`, `secrets:use` | Removes a variable. |
| `GET /api/projects/{id}/environments/{environment}/secrets` | `environments:secrets` | Its secrets' names and what uses each, never a value. |
| `PUT /api/projects/{id}/environments/{environment}/secrets/{name}` | `environments:secrets` | Sets a secret's `value`, what agents get it as (`agents`) and what its builder hands it as (`builder`). |
| `PUT /api/projects/{id}/environments/{environment}/secrets/{name}/agents` | `environments:secrets` | Sets what agents get a secret as (`agents`), or that they do not. |
| `PUT /api/projects/{id}/environments/{environment}/secrets/{name}/builder` | `environments:secrets` | Sets what the environment's builder hands a secret to what it runs as (`builder`), or that it does not. |
| `DELETE /api/projects/{id}/environments/{environment}/secrets/{name}` | `environments:secrets` | Removes a secret and its value. |
| `PUT /api/projects/{id}/environments/{environment}/rules` | `environments:secrets` | Who must `approve` a change, and which `branches` may be deployed. |
| `PUT /api/projects/{id}/environments/{environment}/deploy` | `projects:write`, `shell`, `secrets:use` | Its builder: the `blueprint` the environment is deployed by (one of the project's that takes a branch), or none. |
| `POST /api/projects/{id}/environments/{environment}/run` | `blueprints:run`, `projects:read` | Deploys a `branch` to the environment. |
| `GET /api/projects/{id}/flags` | `projects:read`, and the flags table's own | A project's feature flags, with their value in each environment. |
| `PUT /api/projects/{id}/flags/{flag}/{environment}` | `projects:write` | Sets a flag's `value` in an environment, or asks whoever must approve. |
| `DELETE /api/projects/{id}/flags/{flag}/{environment}` | `projects:write` | Removes a flag from an environment. |
| `POST /api/projects/{id}/flags/{flag}/compare` | `blueprints:run` | Starts a flag given to a share as a comparison: `environment`, `blueprint`, `per`, `counts`. |
| `GET /api/profile/vars` | `blueprints:read` | The variables of this factory's profile (`vars`) and what it is called (`profile`). Changed through `std/profile` (`POST /api/apply` with `vars`, or `set` and `unset` for some of them, card 1323). |
| `GET /api/profiles` | `fleet:read` | The other factories on this device, and where each is opened. |
| `GET /api/environments` | `fleet:read` | The same, by the name it had before. |
| `POST /api/profiles/{name}/reset` | `admin` and `elevated:erase` | Another profile on this device started over: its factory stopped, and its data folder put aside, dated, beside where it was. Never this factory, nor the factory's own folder. |

## Agents and packages

| Route | Scope | What it does |
|---|---|---|
| `GET /api/agents` | `agents:read` | The agents, with what each runs on and the programs there are. One with turns not over says the one in hand (`working`) and those queued (`waiting`, in order): each its `turn`, `kind`, `channel`, `thread`, `reply_to`, `created`, `started` and `card`. `card` is the card the turn is on, and `null` for one about no card. Follow `agent.turn.queued`, `.started` and `.finished`, which say the same `card`. |
| `POST /api/agents` | `agents:write`, each scope it gives (never `elevated:*`); more for what it lets the agent do, and `elevated:grant` for no wall or a place of the device shown to it | Adds an agent or says it again: `name`, `adapter`, `model`, `project`, `channel`, `scopes`, and a `template` to start from, which what else is said goes over. A new agent told no `scopes` and no template holds nothing. Its `project` is one whoever asks opens; one of no project is `whole` in every workspace, and is made only by whoever opens all that does (decision 0012). |
| `PATCH /api/agents/{name}` | `agents:write`, and each scope it gives | Changes what an agent holds (`scopes`) or its `project`; with both, the move is asked before anything is given. Of an external agent, also `hears` (the kinds of line of its inbox it is delivered) and `role` (the role a seat of a review or a council is given it by), `program` (the program it works with, a word; empty for none known), and `grace` (how long it stays connected after its last stream closes, as `30s`; `null` for the usual). |
| `DELETE /api/agents/{name}` | `agents:write` | Stops an agent now, or once its work is done (`idle=true`); `within`. |
| `GET /api/agents/{name}/remove` | person, `agents:write`, `admin` | What removing an agent would take. Changes nothing. |
| `POST /api/agents/{name}/remove` | person, `agents:write`, `admin` | Removes an agent for good. |
| `POST /api/agents/{name}/try` | `agents:write` | Starts the agent's program and asks it which models it offers, nothing more. `left_out` names the keys of the person's settings that an agent on `read` or `edit` is not handed. |
| `GET /api/agents/{name}/turns` | `agents:read`, `channels:read` | The last fifty turns of an agent, or of one taken away, that the caller may see: each only where they open the project it was asked for, or read the channel where it is of no project. |
| `POST /api/turns/{id}/stop` | `agents:read`, and `agents:write` or having asked it | Calls off one turn, its agent and its queue kept: one in hand is stopped where it is and ends saying who called it off, one waiting is ended where it waits (card 715). One the caller may not see, as the list of turns says, is answered as an id nobody has. |
| `GET /api/agents/requests/kept` | `agents:read` | How many days the factory keeps its Agent requests (`days`, and the `most` that may be said); the rows are the table `@/agent-requests` (card 1245). |
| `PUT /api/agents/requests/kept` | `agents:write` | Says how many days the Agent requests are kept (`{ "days": N }`, 1 to 3,650), and sends those asked before then to the Trash at once. |
| `GET /api/agents/presence/active-for` | `agents:read` | How long after its last request an external agent with no stream open reads as working (`active_for`, in milliseconds, with the `usual` and the `most`; card 1490, decision 0045). |
| `PUT /api/agents/presence/active-for` | `agents:write` | Says it (`{ "active_for": "15m" }`, `0s` for never, `usual`, a day at most), by whoever may change agents and never an external agent; it holds at once. |
| `POST /api/agent/invite` | `agents:write`, giving only what one holds | Invites an agent that runs elsewhere: `name`, `project`, `scopes`, `expires`, `template`, `role` (the role a seat of a review or a council is given it by), `program` (the program it works with, a word of the person's). A new one told no `scopes` and no template holds its own `inbox` alone. |
| `POST /api/agent/local` | local, anonymous | Ask for a place or claim a reservation with the private proof. See [local joining](local-joining.md). |
| `POST /api/agent/review` | local user session with `agents:write` | Review, decline or reserve a request, see the team choice or promote a member. |
| `POST /api/agent/place` | local place key | Work in the approved place or leave. |
| `POST /api/agent/join` | none (the `invitation` is the credential) | Trades an invitation for the outside agent's credential, once. It may say the program it works with (`program`), kept where its invitation gave none; the answer says what is kept (`program`). |
| `POST /api/agent/leave` | the outside agent's credential | The outside agent gives its credential up. |
| `GET /api/agent/waiting` | `inbox:read`, as the outside agent itself | What waits for it, read as it connects: the lines of its own box not read nor put away, grouped by `places` (a channel, a card), oldest first, each with `since` (what its thread had after it) or, for a card given, `card` and `settled`; `more` where the box holds more. `?line=<id>` answers that line alone (`line`, `place`, `called`), or `line: null` where it is read, put away, passed over or not its own. Anybody else is refused. |
| `POST /api/agent/working` | the agent itself | Send `action` of `set` with `lines` (1–20 strings of 1–160 characters), `doing` or `done` with one-based `line`, or `clear`. Optional `turn` or `card`. Returns `plan`, null when cleared. With a card, waits for changes already committed when asked. If history cannot catch up in five seconds, retry after a 503. |
| `GET /api/agents/{name}/working` | `agents:read` or the agent itself | Live `working` lists with `slot`, `source`, `tasks`, `line`, `since` (epoch ms), `age`, `elapsed_ms` and `stale`. Follow `agent.planned` and turn and card events. Read `plan` with turns or `plans` on a card’s path after work ends. |
| `GET /api/agent/working-after` | signed in | The interval `working_after` in milliseconds. |
| `PUT /api/agent/working-after` | `agents:write`, excluding agents | Set `working_after` to a positive duration or `usual` (5m). |
| `GET /api/agent/seats` | the outside agent's credential | The seats of reviews and councils waiting for the outside agent that asks to answer them, oldest first (`seats`: each its `turn`, `prompt`, `options`, `channel`, `thread`, `asked` and `until`). Anybody else is refused. |
| `POST /api/agent/seats/{turn}` | the outside agent's credential | It answers its seat: `words`, and `choice` where the seat offers one (or a last line `DECISION: <choice>`). Gone on with as a program's reply is; answers the turn as it ended (`status`, `decision`, `reply`). One no longer waiting is refused (409). |
| `GET /api/agent/templates` | `agents:read` | The agent templates: those that ship and the factory's own, each with what it holds and whether it is vouched for. |
| `GET /api/agent/templates/{name}` | `agents:read` | One agent template. |
| `PUT /api/agent/templates/{name}` | `admin`, `agents:write`, and each scope it gives | Saves the factory's own template as a file of the application project, from its `text`, or `from` an agent's settings as they are (with `title`), and vouches for it. |
| `POST /api/agent/templates/{name}/vouch` | `admin`, `agents:write`, and each scope it gives | Vouches for a template of the factory's own as its file says it now. |
| `DELETE /api/agent/templates/{name}` | `agents:write` | Takes the factory's own template away, into the Trash. |
| `GET /api/packages` | `agents:read` | Packages installed, and those that come with the program (`offered`). With `?whole=true`, includes settings, needs and update changes. Add `name` for one with its users, or `project` for effective settings. |
| `POST /api/packages` | `admin` | Installs a package: one that comes with the program by `name`, or a `source`. With `packages`, a list of those, installs them as one step: their needs are checked against each other as if all were in place, and all are installed or none. |
| `POST /api/packages/{name}/settings` | `admin` | Sets `setting` to `value` (on or off), optionally in one `project` or all current projects of a `workspace`. |
| `DELETE /api/packages/{name}` | `admin` | Removes a package. |
| `POST /api/packages/{name}/update` | `admin` | Replaces an installed package with the copy that comes with the program. |
| `POST /api/packages/update` | `admin` | Replaces the installed packages of `names` (or every one not the copy that comes with the program) with those copies as one step, all or none; `together` names those replaced. |
| `POST /api/packages/create` | `channels:write`, and `agents:write` to bring the agent in | Opens a channel to make a new extension in with an agent of the factory that is running: `name` (the extension to be; the channel is `extension-<name>`), `agent`, and the `workspace` it is in. Whoever asks, the agent and the factory's conductor are in it; the conductor says there how an extension is made, with a link to the guide, and tells the agent what the channel is for, by its name, which begins its first turn. Its words are the factory's prompts `conductor/extension.md` and `conductor/extension-asked.md`. Answered with the channel; nothing is installed. |
| `GET /api/providers/{name}/models` | `agents:read`; `agents:write` where they were never asked | The models a package's program offers. |
| `POST /api/providers/{name}/models` | `agents:write` | Asks the program which models it offers again. |
| `GET /api/signins` | `admin` | What agents' programs can sign in with, never a value. |
| `POST /api/signins` | `admin` | Adds a sign-in: `name`, `for`, `kind`, `value`, `folder`. |
| `DELETE /api/signins/{name}` | `admin` | Removes a sign-in and its value. |
| `POST /api/signins/{name}/restore` | `admin` | A sign-in put aside may be used again at once. |

## A page's blocks of code

Each of these answers `404`, saying running blocks is off, while no package that says runners is installed
(`docs/extensions.md`, *Running a page's blocks of code*).

| Route | Scope | What it does |
|---|---|---|
| `GET /api/code` | signed in | Whether running blocks is on: while it is off, `off` with the sentence that says how it is turned on; while on, the `package`, each runner (`languages`, `tool`, `ready`, `why`, `gpu`), the `limits`, the `wall`, the `gpu`'s name, and what the asker `allowed` once. |
| `GET /api/code/runs` | reading the page, and opening its project | The last run of each block of `?page=` (`topic:<id>`, `file:<project>:<path>`), as its project keeps them for the asker. Here and in the three below, a document of a project one does not open is answered as one of a project that is not there. |
| `POST /api/code/run` | `extensions:<package>`, reading the page, and opening its project | Runs a block behind the wall: `page`, `block`, `code` and `language` where it is written now, `tests` (the hidden tests its fence names where it is written now), `allow`, `seconds`. Its `run`, or what is to be asked first (`asks`, `said`); a run with hidden tests says how they went (`outcome.tests`: `passed`, `total`, `failed`). |
| `GET /api/code/tests` | changing the page, and opening its project | The hidden tests of `?page=`'s blocks, each by its name, with who kept them and when. |
| `PUT /api/code/tests` | changing the page, and opening its project | Keeps a block's hidden tests beside its page: `page`, `name` (as its fence says `tests=<name>`), `tests`; empty `tests` takes them away. Says `code.tests`, with nothing of what they are. |
| `GET /api/code/projects/{project}` | `projects:read` | Whether the project keeps runs for `all` who read it or for who ran each (`own`). |
| `PUT /api/code/projects/{project}` | `projects:write` | Sets that: `shown`. |

## Channels and messages

| Route | Scope | What it does |
|---|---|---|
| `GET /api/channels` | `channels:read` | The channels whoever asks may read, with their members. |
| `POST /api/channels` | `channels:write`; `agents:write` to name agents | Makes a channel: `name`, `topic`, `kept`, `alone`, `members`, `workspace` or `project`. |
| `GET /api/channels/{id}` | `channels:read`, members | One channel, with its members. |
| `PATCH /api/channels/{id}` | `channels:write`, a manager of it or `admin` | Renames a channel (`name`), says what it is for (`topic`), or whether a person added is asked first (`asks_first`, card 278). |
| `DELETE /api/channels/{id}` | `admin` | Puts a channel in the Trash; `force` though something running posts there. |
| `GET /api/channels/{id}/messages` | `channels:read`, members | Messages, oldest first: `before`, `limit`, `thread`. |
| `POST /api/channels/{id}/messages` | `channels:write`, members | Says something: `body`, `attachments`, `thread`, `reply_to`, `mark`. An agent under a grant names it in `x-grant` and says words alone, for whoever gave it (`for`, `for_name`, `grant` on the message; decision 0029). Its answer says `kept_from_some` where a project's file goes with it and somebody who can read the channel does not open that project. |
| `POST /api/channels/{id}/attachments` | `channels:write`, members; `projects:read` with `from` | Sends a file for a message to come: the request's bytes, `name`. |
| `DELETE /api/channels/{id}/attachments/{attachment}` | `channels:write`, whoever sent it | Lets go of a file sent for a message never sent, and of what is kept of it: taken out of a draft (card 1184). |
| `GET /api/attachments/{id}` | `channels:read`, members (or what the record or file it is of takes) | An attachment's file. |
| `GET /api/attachments/{id}/marks` | reading the record | Head (`says`), `total`, `marks` with first, last and why, numbered `lines`, `folds` with first and count, and `comments` by line. With `?lines=440-450`, only those lines. |
| `POST /api/attachments/{id}/marks` | uploader or changing the record | Give `lines` as a string and `why` to mark, or `remove: true` to unmark. |
| `GET /api/attachments/{id}/view` | as the file | An attached page, shown in a sandbox. |
| `GET /api/attachments/{id}/seen` | `channels:read`, members | What an attachment is, and whether the project file it names is still there; `kept`, and nothing of where it is, for whoever does not open the project. |
| `POST /api/attachments/{id}/project` | `channels:write`, members, `projects:write` | Keeps an attachment as a project's file: `project`, `path`. |
| `DELETE /api/messages/{message}/attachments/{id}` | `channels:write`, whoever said the message or manages the channel | Takes an attachment off a message, which keeps saying so: a project's file stays, a copy goes to the Trash. |
| `GET /api/messages/{message}/reactions` | `channels:read`, and reading its channel | The message's reactions (`reactions`: each `emoji` with `by`, who put it there, as `actor` and `name`, in the order they did), as it is read with the message. |
| `PUT /api/messages/{message}/reactions/{emoji}` | reading it, and `channels:write` or `react` | Puts the emoji (one, written as itself) on the message as whoever asks: whether it `changed`, and its `reactions` now. Said as `channel.reaction`. A message holds 20 emoji at most; one of an archived channel takes none. |
| `DELETE /api/messages/{message}/reactions/{emoji}` | reading it, and `channels:write` or `react` | Takes back whoever asks's emoji: whether it `changed`, and its `reactions` now. |
| `GET /api/messages/{message}/decided` | `channels:read`, and reading its channel | The questions asked in it (card 1372): its `decide` blocks in the order they stand, each with its id, question, choices, `groups`, who answers it, `many`, its answer (`choice`, `chosen`, `by`, `who`, `at`) and every answer before, as a page's are said. Carried with the message too (`decided`). |
| `POST /api/messages/{message}/decide` | reading it, and `channels:write` | Answer a question of it (`block`, and `choice`, `comment` or both; `choice` its words or number, or a list where the block says `many: yes`), kept beside the message; refused to an agent where the block is answered by people. Said as `channel.decided`, and told in a `decided` line (`why` `message`) to its author, whoever the block asks and whoever answered it before. |
| `GET /api/decide/settings` | signed in | The factory's settings of every question (card 1479): `decide.most`, `decide.find_after` and `decide.group_after`, each with its value, default, bounds and sentence. |
| `PUT /api/decide/settings` | `admin` | Changes them by name (`most` or `decide.most`; null puts one back to its default); `decide.tuned`. |
| `GET /api/reactions` | `channels:read` or `records:read`, and reading each | What somebody marked with an emoji and has not taken back (card 1177), of what whoever asks may read: `emoji` (one, written as itself), and `by`, whose (an actor, `agent:maker`, or an agent's name; whoever asks, where unsaid). Answers `messages` (each its `message`, `channel`, `name`, the channel's, and `at`) and `comments` (each its `record`, `comment`, the number it was said at, and `project`), each the oldest first: so an agent finds what it put its ⏳ on and did not finish. |
| `GET /api/emoji` | `emoji:read` | The factory's own emoji (card 1253), by name: each its `name`, `kind`, `bytes`, `by` and `by_name`, who added it, `at`, and `may_remove` for whoever asks; with `may_add` and `most_bytes`. One in the Trash is not listed. |
| `GET /api/emoji/{name}` | `emoji:read` | One's picture, as itself (a PNG, GIF, WebP or SVG), inert opened by itself; fetched by a page's own address with `by`. |
| `POST /api/emoji` | `emoji:write` | Adds one called `name` (said in the address, `?name=`) (2 to 32 lower-case letters, digits, `-` and `_`, never a built-in's), the picture the body, 256 KB at most and told by its bytes. Said as `emoji.added`. |
| `DELETE /api/emoji/{name}` | `emoji:write`, and having added it or `admin` | Removes one into the Trash (`trash`, `kept`), where its name is held until it is given back. Said as `emoji.removed`. Written by name it then reads as its name. |
| `POST /api/channels/{id}/members` | `channels:write`, members; `agents:write` for an agent | Adds a person or an agent: `actor`. A person is told in their inbox; where the channel asks first they are invited instead, and the channel is answered with the `invitation` beside it. `unopened` is a sentence where they do not open the channel's project or workspace yet: they are told of it once they do. An agent is brought in straight away. |
| `GET /api/channels/{id}/invitations` | `channels:read`, whoever reads it | How its invitations go (`asks_first`), the `invitations` that wait, and the invitations to register that name it (`registering`, card 1349): each by an id that is not its code, its `email` only to `admin`. |
| `DELETE /api/channels/{id}/registering/{invitation}` | `channels:write`; whoever made it while they may write there, or a manager of the channel | Takes the channel from an invitation to register (card 1349), withdrawn whole where it names nothing else: answers it and `withdrawn`. |
| `GET /api/invitations/{id}` | `channels:read`; its invitee or whoever reads its channel | One invitation to a channel: its `status` (`waiting`, `accepted`, `declined`, `withdrawn`, `expired`). |
| `POST /api/invitations/{id}/accept` | `channels:write`, its invitee | Accepts it: they are in the channel from that write. Answers the `invitation` and the `channel`. |
| `POST /api/invitations/{id}/decline` | `channels:write`, its invitee | Declines it; whoever made it is told in their inbox (card 1349). |
| `DELETE /api/invitations/{id}` | `channels:write`; a manager of its channel, or whoever made it while they may write there | Withdraws it while it waits; whoever made it is told in their inbox where somebody else did (card 1349). |
| `POST /api/channels/{id}/managers` | `channels:write`, a manager of it or `admin` | Makes a member a manager of it, or not: `member`, `manages`. |
| `POST /api/channels/{id}/leave` | `channels:write`, members; `agents:write` with `agent` | Takes whoever asks, or the `agent` named, out of the channel. |
| `POST /api/channels/{id}/agents` | `agents:write`, `channels:write`, as adding an agent | Adds an agent, or says it again, and brings it into the channel. |
| `POST /api/channels/{id}/keep` | `channels:write`, a member | Keeps an open channel to its members. |
| `POST /api/channels/{id}/open` | `channels:write`, `admin`, the factory's owner | Opens a channel kept to its members again; `name`. |
| `PUT /api/channels/{id}/alone` | `channels:write`, members | Whether a kept channel's agents work there only: `alone`. |
| `GET /api/channels/{id}/limits` | `channels:read`, members | What a channel's agents are held to: its `own`, the factory's `usual`, and what holds, `turns_an_hour` and `shown`. |
| `PUT /api/channels/{id}/limits` | `channels:write`, managers | Changes a channel's own: `turns_an_hour` (0 to 10,000) and `shown` (1 to 500), each a whole number, or `null` for the usual; one not sent is left as it is. |
| `GET /api/channel-limits` | `channels:read` | The factory's usual for every channel that says nothing: `turns_an_hour`, `shown`, each only where it is said. |
| `PUT /api/channel-limits` | `admin` | Changes the factory's usual, as a channel's own is changed. |
| `POST /api/channels/{id}/archive` | `channels:write`, members | Archives a channel, unless something running posts there. |
| `POST /api/channels/{id}/unarchive` | `channels:write`, members | Brings an archived channel back. |
| `PUT /api/channels/{id}/belongs` | `channels:write`, members | What a channel belongs to: `project` or `workspace`. |
| `GET /api/channels/{id}/running` | `channels:read`, members, `blueprints:read` | The running instances that post in a channel. |
| `GET /api/channels/{id}/discussing` | `channels:read`, members | How a channel's discussions go, and those going. |
| `POST /api/channels/{id}/discussions/{root}/end` | `channels:write`, members | Ends a discussion, and stops its run. |
| `GET /api/channels/{id}/docs` | `channels:read`, members | The documents a channel keeps to hand, each as one may read it: of a project one does not open, `kept` and a `doc` that names nothing. |
| `POST /api/channels/{id}/docs` | `channels:read`, `channels:write`, members, reading what is added | Keeps a document to hand: `record`, `project` and `path`, or `doc`. |
| `DELETE /api/channels/{id}/docs` | `channels:read`, `channels:write`, members | Takes one away: `doc`, as the list says it to whoever asks. Anything else takes nothing away, and is answered with the list as it is. |
| `GET /api/channels/{id}/pins` | `channels:read`, members | The tabs and messages a channel pins to its Tools panel for everybody in it, those one may read what each shows of: `key`, `tab`, `by`, `by_name`, `added`; a pinned message (`{"kind": "message", "id": …}`) with the `message` as it reads now. |
| `POST /api/channels/{id}/pins` | `channels:write`, managers, reading what is pinned | Pins a tab for everybody in it: `tab`, its `kind` and what names it (`{"kind": "board", "project": "shop"}`); or a message said there, `{"kind": "message", "id": "msg_…"}` (at most 100, apart from the tabs' 50). |
| `DELETE /api/channels/{id}/pins` | `channels:write`, managers | Unpins one for everybody: `key`, as it is listed. |
| `POST /api/channels/{id}/typing` | `channels:write`, members | Says that whoever asks, a person, is writing in the channel just now (`channel.typing`, kept nowhere); `thread`, the message whose thread they write in, where they write in one. A page says it every few seconds while something is in its box and not sent. |
| `GET /api/people` | `channels:read` | Everybody who can be brought into a channel: `actor`, `name`. |
| `GET /api/system/speaker` | `channels:read` | The factory's bot: its name, its commands, what it may do. |
| `POST /api/system/speaker` | `admin` | Renames the bot: `name`. |
| `PUT /api/system/speaker/holds` | `admin`, giving only what one holds | What the bot may do at most: `holds`, or `null`. |
| `PUT /api/system/speaker/commands` | `admin` | Switches a command the bot may be said in a channel off in one workspace's channels, or on again: `workspace` (its id or name), `command` (`trash restore`), `on`. It only takes away from what the command's mark lets a channel say; answered with `off`, what is off there now. |
| `GET /api/system/speaker/history` | signed in (what one may read) | What the bot did and said lately; `limit`. |
| `GET /api/bots` | `channels:read` (each instance: `blueprints:read`) | Every bot: the factory's own (`speaker`: name, actor, how many channels it is in) and each bot of a channel one reads, with its channel, what it answers to, whether it is in it, and what runs it. |

## The inbox, following, and pages

| Route | Scope | What it does |
|---|---|---|
| `GET /api/inbox` | `inbox:read` | Newest lines with their `tab`, whole-box `unread` and `unread_by_tab` counts. Filter with `tab=messages` or `tab=notifications`, include put-away lines with `all=true`. |
| `GET /api/inbox/tabs` | `inbox:read` | The caller's `tabs`, by line kind. A reply on a followed page uses `followed_reply`. |
| `PUT /api/inbox/tabs/{kind}` | `inbox:write` | Choose the caller's `tab` for a kind of line, including existing lines. |
| `GET /api/inbox/{id}` | `inbox:read` | One whole line with `created`, `raised` and `count`. A notice includes `thread` (oldest first, each with `id`, `from`, `why`, `says`, `at`), `new` and available `actions` with its target (`open`) and kind to silence (`off`). |
| `POST /api/inbox/{id}/reply` | `inbox:read`, `inbox:write` | Append `body` to your notice or answer your own conversation line. Naming agents sends just this reply under the same permissions as a conversation. Returns the message id as `message`. |
| `POST /api/inbox/{id}/read` | `inbox:write` | A line is read: answered with the line and how many wait unread where `inbox:read` is held too, and with its `id`, `read` and `away` alone where it is not. |
| `POST /api/inbox/{id}/unread` | `inbox:write` | A line is unread again; answered as reading one. |
| `POST /api/inbox/{id}/away` | `inbox:write` | Puts a line away; answered as reading one. |
| `POST /api/inbox/read` | `inbox:write` | Mark all read, optionally limited by `tab` and `place`. Returns how many changed and, with `inbox:read`, the remaining unread total. |
| `GET /api/inbox/{id}/changes` | `inbox:read` | The changes a line about something followed told of. A table closed to its follower answers `403 inbox_closed`. Missing, hidden channel and other people’s lines answer `404 not_found`. |
| `GET /api/inbox/{id}/parts` | `inbox:read`, each part as it reads | The parts of a line a blueprint sent, as they stand now: of a card listed, what it was `decided` since the line was told, whether it `waits`, its `thread`, each thing said by its place in the card's history (`seq`), and where it can be tried (`try`); how many are `left`; and whether the line is `answered`. |
| `POST /api/inbox/{id}/parts/{part}/cards/{card}` | `inbox:read`, `board:write`; to pass, what the move or press the part says takes (for `pass_press`, whoever its row says may press), asked before the card is approved | Passes or fails a card a line lists: `verdict`, `reason`, and `seen`, the commit that was looked at, as Approve takes it. |
| `POST /api/inbox/conversations` | `inbox:write`, `channels:write`; `agents:write` for an agent started for it | Begins a conversation with its first message: `to`, `subject`, `text`. An agent of a project one does not open is answered as one that is not there. |
| `POST /api/inbox/conversations/{id}/channel` | `channels:write`, one of it | Makes a conversation a channel: `name`, `workspace` or `project`. |
| `GET /api/saved` | person, `inbox:read`, `channels:read` | The messages one saved to come back to, the latest saved first, each as one may read it now (one of a channel one no longer reads is left out): `saved` (each its `message`, `added`, `channel_name`, `channel_title`, `conversation`), a window at a time (`limit`, at most 100; `before`, the message it begins after), `ids` of every one, and whether there are `more`. |
| `PUT /api/saved/{message}` | person, `inbox:write`, reading the message | Saves a message to one's own list (at most 1,000): `saved`, and whether that `changed` anything. |
| `DELETE /api/saved/{message}` | person, `inbox:write` | Takes a message off one's own list. |
| `GET /api/inbox/kinds` | `inbox:read` | Every kind of notice, with whether it is told whoever asks (`told_now`), what they chose (`mine`) and, of a `project`, what it chose. |
| `PUT /api/inbox/kinds/{kind}` | `admin` | Makes or changes a kind of notice, checked against what its event is described to carry: `topic`, `fits`, `whom`, `says`, `opens`, `own`, `told`, `label`. |
| `DELETE /api/inbox/kinds/{kind}` | `admin` | Takes a kind away with every choice of it; one that ships is turned off instead. |
| `PUT /api/inbox/chosen/{kind}` | `inbox:write`; for everybody of a project (`whole`), `projects:write` | Whether a kind is told: `told` (`null` takes the choice back), for whoever asks or with `whole` for everybody of `project`, everywhere or in one `project`. |
| `GET /api/following` | `inbox:read` | Everything one follows. |
| `POST /api/following` | `inbox:read`, `inbox:write`, reading what is followed; for a page, `records:write` and leave to change it | Follows something or stops: `kind`, `thing`, `follows`, `often`, `at`. |
| `GET /api/pages` | `records:read` | Pages filtered by `discussion` (`on` or `off`), `status` and `followed` (`true` or `false`). With `words=off`, omit `data.body` and `data.summary` and keep only `id`, `kind` and `status` in each visual. The default is `words=on`. Library lists always omit document bodies. |
| `POST /api/pages` | `records:write` (`admin` for the first) | Makes a page: `title`, `body`, `discussion` (true for New discussion; none otherwise unless a `status` is said), `status`, `workspace`, `project` or `under`. |
| `GET /api/pages/{id}` | `records:read` | A page, by id or title, with its replies, where it is in its wiki (`path`), the pages under it (`pages`), its branches (`branches`) and, of a branch, the page it is of and its name (`branched`). |
| `PATCH /api/pages/{id}` | `records:write` | Saves what its page says as it is written (by a row's id, a row's page: `fields` its `page` alone, card 1114): `fields`, `base` (what each document began from), `sitting`, and `live` (the `room` of the document written with others it saves from, and its `version` there). What was changed elsewhere meanwhile is put together; where both changed the same lines differently nothing is written, and `conflicts` hands back each such document with `there` and its `places` to choose between. |
| `POST /api/pages/{id}/visuals` | `records:write` | Asks one of the page's project's agents for a visual of it (`std/visualise`): `kind` (`passage` or `simulation`), `passage`, `on` (the words, as a comment on words keeps them), `heading`, `around`, `agent` (its tutor where none is named; refused where the asker is shown none of that name); or `again` (a visual's id) with `asked`, the changes. Either with `environment`, the one of the page's project's it is made under: the project's only one where none is named, and refused, naming them, where it has several. The page's visual as it is now, being made, and its `project`. |
| `DELETE /api/pages/{id}/visuals/{visual}` | `records:write` | Takes one of a page's visuals away, its file into the Trash. The page as it is then. |
| `POST /api/pages/{id}/visuals/{visual}/stop` | `records:write` | Stops one of a page's visuals being made: the page says it was stopped and by whom, and the blueprint that asked its agent is stopped, which ends the agent's turn. The page as it is then. |
| `POST /api/pages/{id}/visuals/pick` | `records:write` | Asks the agent `agent` names (the project's tutor where none is; refused where the asker is shown none of that name) to name the passages of the page a moving picture would help most, as many as the page lacks of the most its project's setting says, and asks for a visual of each it names (`std/visualise`, `kind: pick`, which reads the setting's row), under `environment` as a visual is. `{ "most" }`, how many at most; refused where the setting is off, the page has its most, or its project has several environments and none is named. |
| `GET /api/projects/{id}/visuals` | `projects:read` | Visuals picked as a page is written: whether a page's writer picks them as it writes or revises a page of the project, and how many at most a page: `{ "on", "most" }` (on, and 3, unless it was set), as the one row of the project's `page-visuals` table says. Asking for a visual at will is never limited by it. |
| `PUT /api/projects/{id}/visuals` | `projects:write` | Sets it: `on` and `most` (0 to 10), each where it is said, written to that row (said as `record.updated`, and in the project's `pages` settings file). What it is now. |
| `POST /api/pages/{id}/live` | `records:read` | Joins a document written by several at once (`field`: `body`, `summary`, or `page` by a row's id; `client`): its text, version and the steps since, and who is here. |
| `POST /api/pages/{id}/live/steps` | `records:write` | Steps of a document at a `version` of the `room` joined: `taken`, or the steps the page has not seen, or `rejoin`. |
| `POST /api/pages/{id}/live/here` | `records:read` | Where the page `client` is (`field`, `anchor`, `head`, `version`), or that it went (`gone`); who is here. |
| `POST /api/pages/{id}/replies` | `records:write` | Replies: `body`, `parent`; refused, with how to switch it on, where the page's discussion is off. |
| `POST /api/pages/{id}/answer` | `records:write` | Which reply answered it (`reply`), or that none did; refused where its discussion is off. |
| `POST /api/pages/{id}/follow` | `inbox`, `records`, a person or a key | Follows a page's discussion or stops: `follows`, `pages`, `often`; following is refused where its discussion is off. |
| `GET /api/pages/{id}/linked` | `records:read` | The pages that link to a page. |
| `GET /api/pages/{id}/agents` | `agents:read`, and reading the page | Each agent the factory starts that may be named on a page, with `asked: false` and `why` where naming it there would not ask it: what its comment box says of one as it is named (card 1244). |
| `GET /api/workspaces/{id}/graph` | `records:read` or `board:read`; each thing as reading it takes | A workspace's pages, documents, cards and records (`nodes`: `id`, `kind`, `title`, `project`, `links_in`, `links_out`) and what links them (`edges`: `from`, `to`, `via`), narrowed by `project` and `kind`. |
| `GET /api/pages/{id}/revisions` | `records:read` | What a page said before, oldest first; each chosen from a branch names it (`branch`: `id`, `name`). |
| `GET /api/pages/{id}/decided` | `records:read` | Its `decide` blocks in the order they stand, each with its id, question, choices, who answers it, its answer and every answer before. |
| `POST /api/pages/{id}/decide` | `records:write` | Answer a `decide` block of it (`block`, and `choice`, `comment` or both; `choice` a list where the block says `many: yes`); refused to an agent where the block is answered by people. |
| `GET /api/pages/{id}/blocks` | `records:read` | Its layout blocks in the order they stand (card 1221), each with its `id` (a line `id:` at its top; null where it says none), `kind`, first `words` and the block it is inside (`in`, its place in the list); `again` where an earlier block says the same id, which keeps it, and `wrong` where the line saying its id cannot be read. |
| `GET /api/pages/{id}/branches` | `records:read`, and reading the page | A page's branches (card 1221, P7), by the page or one of its branches: `{ "page", "branches" }`, each branch's `id`, `name` and `title`, as they were made. |
| `POST /api/pages/{id}/branches` | `records:write`, the table's own | Makes a branch of the page called `name` (60 characters at most, one name a page), a copy of its text and settings, or of its branch `from` names (by id or name): a page beside it, of its place, in no tree, list, search or route. Said as `topic.branched` of the page. `{ "page", "branch" }`. |
| `POST /api/pages/{id}/choose` | `records:write`, the table's own | Makes the branch `branch` names (by id or name) the page's: its text and settings written onto the page as one revision that names it (`branch` in its revisions), said as `topic.revised` and `topic.chosen`; with `trash_others: true` every other branch is sent to the Trash. `{ "page", "chosen", "changed", "trashed" }`; `changed` false where the page said so already. |
| `POST /api/pages/{id}/move` | `records:write` | Moves a page among its own project's (or workspace's) pages: `under`, `before`. Under another owner's page it is refused. |
| `POST /api/pages/{id}/place` | `records:write` | Gives a page and the pages under it to another `workspace` or `project`, which is said; a page under another comes out from under it. |
| `DELETE /api/pages/{id}/unplaced` | `records:arrange` (which `records:write` stands in for) | Clears the mark that a page's block was taken out of the body of the page it is under (the note's ×), said as `topic.unplaced` with `cleared`. `{ "page" }`, as it is now. |
| `GET /api/pages/{id}/part` | `records:read`, and reading the part's table | Which part a part's row is the row of: `{ "page", "kind", "project", "word", "name", "table"? }`. To whoever may not read the table, a part gone and an id that is no part's row, "nothing there", as a page that is not there. |
| `GET /api/pages/{id}/rowed` | reading the page, and `records:read` and reading each table for its rows | The rows a link of the page is (card 1048): `?url=`, an address the page says (any other is refused); `{ "project", "url", "rows", "more" }`, `rows` each a row of a table of the page's project (its own, or that of the nearest page over it that is one's) one of whose texts is the address word for word, as its bookmark keeps it, with its `table` and the text `field` that holds it; at most 5, `more` where there are others. Only rows of tables the reader may read, and rows they may read: a private table says nothing, as if it held nothing. Asked of each table's rows by what they hold, never by reading it whole. For the drawer a link is read beside its page in. |
| `GET /api/collections/{project}/{name}/page` | `records:read`, the table's own | The row of a table, for a page's table block: `{ "page", "project", "table" }`; "nothing there" to whoever may not read the table, and for a table with no row (a private one). |

## Secrets and the Trash

| Route | Scope | What it does |
|---|---|---|
| `GET /api/secrets` | `secrets:use`; `admin` with `named=true` | The names of what the factory keeps secret; `named` adds where each is named; `workspace`, those something of it or nothing of a project names (`factory`, decision 0019). |
| `PUT /api/secrets/{name}` | `admin` | Keeps a secret: `value`. It is never read back. |
| `DELETE /api/secrets/{name}` | `admin` | Removes a secret. |
| `GET /api/trash` | signed in (what one could read) | What is in the Trash, newest first, and how long it is kept; `workspace`, what was of it and of no project (decision 0019). |
| `POST /api/trash/{id}/restore` | what removing it took | Gives something back; `beside` keeps a file beside what is in its place; `left`, what of a project did not come back with it, kept with it and said in `trash.left`; `said`, what else there is to know, as that two projects had its id. `only` holds it narrower, as the bot holds `trash restore` said in a channel: `kind`, and with `channel` (a workspace's own) and `workspace` a project of that workspace only, refused before anything is written where it took channels or blueprints with it. So held, a refusal says why in `error.reason`: `place`, `missing`, `denied`, `whole`, `taken` or `unknown`. |
| `DELETE /api/trash/{id}` | what removing it took, and `elevated:erase` | Removes it for good. A project's goes with everything kept under its id, unless another project has that id. |
| `GET /api/system/trash` | `admin` | How long the Trash keeps things. |
| `POST /api/system/trash` | `admin`; fewer days than now, also `elevated:erase` | Sets that: `days`, a number or `always`. |
| `GET /api/system/elevation` | signed in | How many minutes elevated access lasts, and the fewest and most it may. |
| `PUT /api/system/elevation` | `elevated:grant` | Says it: `minutes`, from 1 to 60. |

## The daemon, its device and its fleet

| Route | Scope | What it does |
|---|---|---|
| `GET /api/fleet` | `fleet:read` (instances `blueprints:read`, agents `agents:read`) | This device: instances, services, agents, devices, its hub, the place in events. `device.walls`: whether walls are `held`, or `why` not, and in `git` the same of the daemon's own git. |
| `GET /api/metrics` | `fleet:read` | Measurements: `name`, `since`, `by`, `step`, `labels`. |
| `GET /api/system/views` | anybody signed in | As `GET /api/me/views`. |
| `PUT /api/system/views` | `admin` | Whether the factory keeps who looks at what, from now on: `kept`. |
| `GET /api/metrics/labels` | `fleet:read` | The labels measurements have, and their values. |
| `GET /api/metrics/resources` | `fleet:read` (a project's rows to whoever opens it) | System resources: what the daemon's parts, each project, turn, service and step spend of the machine, sampled now; `projects` narrows to some, leaving out the daemon and the machine. |
| `GET /api/metrics/resources/follow` | `fleet:read` (a project's rows to whoever opens it) | Server-sent events: the same at once and every five seconds, sampled only while somebody follows; `projects` as above. |
| `GET /api/storage` | `projects:read` (a project's figures to whoever opens it) | What each project takes on disk as the last whole count found it, in five parts (`files`, `media`, `versions`, `made_again`, `trash`), each with its lines, and whether work ran in it since (`changed`); what is kept from some readers said once as `kept`, and a project whose restrictions changed since as its whole with `held`, to whoever does not hold `admin`. `counted` says when; `tried` the last try where it came to no count, with what it could not read to `admin`; `said` why there are no figures. `project` narrows to one. To `admin`, the factory's own part and each disk. |
| `POST /api/storage/count` | `projects:read` | Counts the whole factory again and answers with that count as `GET /api/storage` does, with `walked`; within `floor_seconds` of the last count, or while one walks, answered by that one. `409` where the try could not read everything (`storage.failed`), and within the floor that try answers again. `wait: false` answers `202` only where a walk is under way; `project` narrows the answer. With `progress: true` a waiting walk streams newline-delimited JSON, each `counting` naming an open project or null, then the answer or an `error`. |
| `GET /api/storage/settings` | `projects:read` | The settings of the counts: `built` (the folders counted as what a build makes, by name), `fresh_minutes`, `floor_seconds`, and the `usual` of each. |
| `PUT /api/storage/settings` | `admin` | Changes any of them, said as `storage.set`. |
| `GET /api/services/{name}/log` | `fleet:read` | What a service printed: `after`, `tail`. |
| `GET /api/search` | `search` (each thing found as it reads) | Searches names and text: `q` (words, `"phrases"`, `-words`, and `kind:`, `project:`, `by:`, `label:`, `before:`, `after:`, `field:value`), `kind`, `project`, `here` (the project looked at, which counts for more), `limit`. Says `instead` where words that found nothing were tried as the index's nearest, and `unread` for filters passed over; `index` is as `/api/search/status` answers. |
| `GET /api/search/settings` | `search` | The search's settings, each with its value, default, kind and sentence, and the index kept. |
| `PUT /api/search/settings` | `admin` | Changes settings by name (nothing puts one back to its default); `search.tuned`. |
| `GET /api/search/status` | `search` | How far the search's index is: its `phase`, and how many are read and kept (`done`, `total`, `docs`) only to `admin`, as they count what others may not read. |
| `POST /api/search/reindex` | `search` | Reads everything for the search again; `search.progress`, heard by `admin`, says how far. |
| `GET /api/system/names` | `fleet:read` | The names the daemon answers to, and its address. |
| `POST /api/system/names` | `admin` | Adds a name it answers to: `name`. |
| `DELETE /api/system/names/{name}` | `admin` | Removes one. |
| `GET /api/system/drain` | `fleet:read` | Whether the daemon is draining; `wait=true` answers when it is done. |
| `POST /api/system/stop` | `admin` | Stops the daemon: at once, by draining (`drain`, `within`), or at a step. |
| `GET /api/system/logs` | `admin` | How long steps' logs are kept, where, how many bytes of what each step was handed are kept once it has ended (`received_kept`, `received_usual`), and how many times its usual time a step may take before it is stuck (`stuck_after`, `stuck_after_usual`). |
| `POST /api/system/logs` | `admin` | Sets that: `days`, `folder`, `received_kept` (bytes, 0 for none, or `usual`), `stuck_after` (1 to 100 times, or `usual`), `runs_whole` (days a run stays whole before its steps are packed into its project's archive, `always` or `usual` for 90). |
| `GET /api/projects/{project}/runs-whole` | `projects:read` | For how many days the project's runs stay whole before they are packed (`days`, null for always), what the project said itself (`own`) and the factory's span (`factory`). |
| `POST /api/projects/{project}/runs-whole` | `projects:write` | Says the project's own span: `days` (a number, `always`, or `usual` to go by the factory's), by whoever may change the project. |
| `GET /api/projects/{project}/runs-deleted` | `projects:read` | As `runs-whole`, and `deleted`: after how many days its packed runs are deleted through the Trash (`days`, null for never), what the project said itself (`own`) and the factory's span (`factory`). |
| `POST /api/projects/{project}/runs-deleted` | `projects:write` | Says after how many days the project's packed runs are deleted: `days` (a number, `never`, or `usual` to go by the factory's); a span shorter than the factory's counts only where its owner says it. |
| `GET /api/system/across` | signed in | What is said across the top of every page. |
| `POST /api/system/across` | `admin` | Sets that: `says`, `quiet`. |
| `GET /api/work` | `projects:read`, `projects:stop`, `projects:start` or `projects:quiet` | How a project's work stands (`?project=`), or every project's: `state` (`on`, `quiet`, `stopping`, `stopped`, `starting`), the hold, `quiet`, and what is at work as the confirmation says it (`at_work`: `cut`, `finishes`). Follow `project.holding` for `stopping`, `project.held` or `project.start_failed` for `stopped`, `project.going_on` for `starting` and `project.back_on` for `on` or `quiet`. While work is running, `project.quiet` means `quiet` and `project.quiet_over` means `on`. |
| `POST /api/work` | `projects:stop`, `projects:start` or `projects:quiet` | Stops a project's work, or every project's with no `project` (`to: stopped`, `how`: `terminate` or `safe`, `for`, `wait`); turns it down (`to: quiet`, `for`); or has it go on as it was (`to: on`). With something at work and no `how`, a stop is refused with what it would cut. A failed conductor start returns 503 with the reason and how to retry. |
| `GET /api/system/memory` | `admin` | How much memory what the factory starts may use: what was said, what is held, what is used now, and what was ended for lack of it. |
| `PUT /api/system/memory` | `admin` | Sets `all` and `each` to an amount (`12 GB`), `usual` or `none`, and `on_failure` to `refuse` (default) or `warn`. |
| `GET /api/experiments` | signed in | The features not finished yet, and which are on. |
| `PUT /api/experiments/{name}` | `admin` | Turns one on or off: `on`. |
| `GET /api/icons` | signed in | Whether the factory fetches the small icons of the sites pages link to: `fetching`. |
| `PUT /api/icons/fetching` | `admin` | Turns fetching sites' icons on or off: `on`. On, a site is asked once, as a link to it is first written into a page. |
| `GET /api/icons/{site}` | signed in | A site's icon as the factory kept it, by its host and port; nothing where it has none or does not fetch them. A page may say itself in the address (`by`). |
| `GET /api/bookmarks` | signed in | What the page a bookmark links to (`url`) said of itself, as the factory kept it once the bookmark was written (in a page of a wiki or a library's document, by whoever wrote it): `kept`, `title`, `summary`, `site`, the day it was `published` (`2026-12-05`, or null), whether it has a `picture`, and whether it let itself be `framed` elsewhere; `kept` false where nothing is, or icons and bookmarks are not fetched, with `why` its card is plain. Nothing is fetched here. |
| `POST /api/bookmarks` | `records:write` | An address pasted into a page (`page`, a page of a wiki or a library's document the asker may write) and chosen as a bookmark, a mention or an embed (`url`): the page it leads to, its picture and its site's icon fetched once each, as a bookmark written is, and answered as `GET /api/bookmarks` answers; asked again, nothing more is fetched. Conflict while icons and bookmarks are not fetched. |
| `GET /api/bookmarks/picture` | signed in | The picture of the page a bookmark links to (`url`), as the factory kept it; nothing where it has none or does not fetch them. A page may say itself in the address (`by`). |
| `GET /api/bookmarks/framed` | signed in | The factory's page that frames the page at `url` beside a page, sandboxed and held to a policy of its own (no script, frames over http or https, framed only by the factory's pages), where the factory found as it fetched it once, as a bookmark or a link read beside, that it lets itself be framed; not found otherwise, or while the factory does not fetch them. Nothing is fetched here. A page may say itself in the address (`by`). |
| `POST /api/articles` | `records:read` | The article of the page a link leads to (`url`), read as plain words for the drawer, from a link of a page the asker may read (`page`, a page of a wiki or a library's document), which must say the address: fetched the first time it is asked for, kept after. `said` (`read`, `kept` for subscribers, `scripted`, `empty`, `unreachable`), `title`, `summary`, `site`, `published`, `framed`, `blocks`, and `part`: `article:` and the key the article is kept by, which a comment on its words gives as its `anchor.part` on the page (`POST /api/records/{id}/comments`, card 1272). Nothing is fetched while icons and bookmarks are not. |
| `GET /api/pages/{id}/articles/{key}` | `records:read` | An article the page `id` links to, as the factory keeps it, for whoever may read the page: what `POST /api/articles` says of it, with `words`, the article as plain words. `key` is its address (written as one part of the path), the 32 hex digits it is kept by, or the `part` a comment on its words is on (`article:` and them): what an agent asked on an article's words reads it again by (card 1289). Nothing is fetched: one whose link was never opened is not kept (404), and neither is one the page does not link to. |
| `GET /api/about` | signed in (packages with `agents:read`, the data folder with `admin`) | What the program is for, its guides, its packages. |
| `GET /api/about/guides/{name}` | signed in | One of its guides, as a page. |
| `GET /api/about/help` | signed in | The command line's help as `mw help --json` prints it: each command with its `forms`, `flags`, `topic` and `line`, the flags every command takes, and each topic with its `line`. |
| `GET /api/about/help/{name}` | signed in | One topic of the help by any of its names: `name`, `also`, `line`, and its `text` as `mw help <name>` prints it. Not found where `mw help` has none. |
| `GET /api/releases` | signed in | What each release brought, newest first. |
| `GET /api/devices` | `fleet:read` | The fleet's devices, this one's key, and its hub. |
| `POST /api/devices` | `admin` | Invites a device: `name`, `expires`, `at`. |
| `DELETE /api/devices/{name}` | `admin` | Takes a device out of the fleet. |
| `POST /api/gateway/join` | `admin` | Joins this device to a hub: `invitation`, `allow`. |
| `POST /api/gateway/leave` | `admin` | Leaves the hub. |
| `POST /api/gateway/hub/link` | `admin` | Lets this device link to its hub in version 1 again (`link`: 1), for a hub put back on an older program; it goes to version 2 again where the hub says it has it (card 969). |
| `GET /api/gateway/programs` | `fleet:read` | Whether this factory runs programs on its own machine (`runs`: `here`, or `nothing` where started with `--runs nothing`), and the device a step's program goes to where it runs none (`device`). |
| `PUT /api/gateway/programs` | `admin` | Names that device (`device`: a device of the fleet, never this one), or none (`device`: `null`). |
| `POST /api/gateway/hello` | none: what is sent is sealed by a device proving its key | A device's first handshake message, and the hub's sealed answer. |
| `POST /api/gateway/hello2` | none: sealed | The same in version 2, the hybrid handshake (Noise IKpsk2 with ML-KEM-768, card 969): the answer is the session's name, the ML-KEM ciphertext, then the hub's half of the handshake. |
| `POST /api/gateway/link` | none: sealed | A member's link: a stream of sealed frames. |
| `POST /api/gateway/report` | none: sealed | A member's sealed report, and the hub's sealed answer. |

## One person's own settings

Each of these is the person's own, and follows them to any browser.

| Route | Scope | What it does |
|---|---|---|
| `GET /api/themes` | person, `themes:read` | One's themes, those offered to everybody, and which is chosen. |
| `POST /api/themes` | person, `themes:write` | Makes a theme: `name`, `colours`, `light`, `look`. |
| `PUT /api/themes/{id}` | person, `themes:write` | Changes one of one's themes. |
| `DELETE /api/themes/{id}` | person, `themes:write` | Takes one away. |
| `PUT /api/themes/chosen` | person, `themes:write` | Chooses a theme: `theme`, or `null` for the usual one. |
| `POST /api/themes/{id}/offer` | person, `themes:write`, `admin` | Offers one of one's themes to everybody. |
| `DELETE /api/themes/{id}/offer` | `themes:write`, `admin` | Withdraws a theme offered, whoever offered it. |
| `GET /api/appearance` | person, `themes:read` | The reader's appearance and channel history settings. |
| `PUT /api/appearance` | person, `themes:write` | Sets `text`, `width`, `colour`, `contents`, `typeface`, `folds`, `page`, `rows`, `writing`, `links`, `attaching` together. Updates `back` separately. |
| `GET /api/keymap` | person, `themes:read` | The keys one bound to the client's commands oneself. |
| `PUT /api/keymap` | person, `themes:write` | Sets that whole: a list of sections, each a `context` and its `bindings` of keys to a command id, or to `null`. |
| `PUT /api/keymap/vim` | person, `themes:write` | Turns Vim mode in the client on or off: `vim`, true or false; the keymap stays as it was. |
| `GET /api/arranged` | person, `arranged:read` | How one arranged the side panel, and a channel's Tools panel. |
| `PUT /api/arranged` | person, `arranged:write` | Sets that: `groups`, `pinned`, `things`, `hidden`; `tools`, `tabs` (pinned for oneself, each a `channel` and its `tab`) and `unseen` (a channel's pins hidden from oneself). |
| `POST /api/arranged/first` | person, `arranged:write` | Sets that only where nothing is set yet. |
| `GET /api/clock` | person, `clock:read` | How a time is written for one: `zone`, `hours`. |
| `PUT /api/clock` | person, `clock:write` | Sets that. |
| `POST /api/clock/first` | person, `clock:write` | Sets that only where nothing is set yet. |
| `GET /api/notes` | person or agent, `notes:read` | Every private note one keeps on a member: `notes`, each its `member`, `note`, `nth` and `changed`. Nobody else's, whoever asks. |
| `GET /api/notes/{member}` | person or agent, `notes:read` | One's own note on a member (`user:<id>`, `agent:<name>`, a handle, an email or an agent's name): `note` is `null` where one keeps none, as it is where only somebody else keeps one. |
| `PUT /api/notes/{member}` | person or agent, `notes:write` | Keeps one's own note on a member whole: `note`, 4,000 letters at most; nothing but spaces clears it. |
| `DELETE /api/notes/{member}` | person or agent, `notes:write` | Clears one's own note on a member, deleting it (not into the Trash): `cleared`, whether there was one. |
| `GET /api/me/views` | anybody signed in | Whether the factory keeps who looks at what (`kept`), whether one's own are (`own`), and whether one may say the first (`may`). |
| `PUT /api/me/views` | person | Keeps what one looks at, and shows one among who looked, or not: `keep`. |
| `POST /api/client/frames` | `emit:frames.measured` | What a page measured of its frames in the minute just gone (`pointer_frames`, `rest_p95`, `renders` and the like, and `engine`, `window`, `cause`), said as `frames.measured`. |
| `GET /api/client/frames/kept` | `records:read` | Whether what pages measure is kept as rows of the application project's table Client frames, and where. |
| `PUT /api/client/frames/kept` | `blueprints:run`, `records:write` | Keeps what pages measure as rows of Client frames (`on: true`), or stops (`on: false`): the pipeline set from its contract, or switched. |

The `/api/appearance` response and private `appearance.kept` event carry `back` beside `appearance`.
Its defaults are `{"first":25,"step":25,"ratio":2,"most":200}`.
Counts are whole numbers from 1 to 500, with `most` at least `step`.
The multiplier `ratio` accepts decimals from 1 to 10.

Send `{"back":{"ratio":1.5}}` alone to change only the multiplier, or
`{"back":null}` to restore all four defaults. Omit `back` to keep it unchanged.

## Grants

A person's leave to an agent to post words in one channel, addressed to one member there, for them (decision 0029,
`mw help grant`). Read by its giver, its agent and whoever holds `admin`.

| Route | Scope | What it does |
|---|---|---|
| `GET /api/grants` | anybody signed in | The grants one gave and those given to one, or every one for `admin`, each settled: one past its date, its uses, or whose giver, agent or channel went is ended then. `?agent=` lists one agent's. |
| `POST /api/grants` | a person in their own session, who may write in the channel | Gives one: `agent`, `channel`, `to` (a member of the channel), `days` or `forever`, `uses`, `ends_when` (`record`, `field`, `value`: a card or record the giver may read), `why`. Said in the channel by its speaker. |
| `GET /api/grants/usual` | anybody signed in | How many days a grant lasts where its giver says nothing: `days`, `null` for never. |
| `PUT /api/grants/usual` | `admin` | Sets that: `days`, or `null` for never. |
| `GET /api/grants/{id}` | its giver, its agent, `admin` | One grant, settled, with its `uses`: each message posted under it, and each refused. |
| `POST /api/grants/{id}/withdraw` | its giver, `admin` | Withdraws it: the next message under it is refused. |

## Served beside the API

These are pages a browser opens by their address, not for a service.

| Route | Scope | What it does |
|---|---|---|
| `GET /library/{project}/{name}` | none: it only sends on | Sends the browser on to the library's address with `/` at its end. |
| `GET /library/{project}/{name}/` | `records:read`, the table's own | A library's front page. |
| `GET /library/{project}/{name}/{*path}` | `records:read`, the table's own | A page of a library, or a file beside its pages. |
| `POST /api/mockups/way` | `records:read`, opening the project, the table's own | Opens a way in to a mockup for a while (one that whoever asks may not read is answered as one that is not there): `id`; its `path`, when it runs out (`expires`) and how long that is from now, in milliseconds (`left`). |
| `GET /mockups/{id}` | `records:read`, opening the project, the table's own | Opens a way in and sends the browser there. |
| `GET /mockups/in/{name}` | none | Sends the browser on to the way in with `/` at its end. |
| `GET /mockups/in/{name}/` | none: the way in, for as long as it lasts | A mockup's page, in a sandbox. |
| `GET /mockups/in/{name}/{*path}` | none: the way in | A file of the mockup's folder, in a sandbox. |
| `POST /api/livepages/way` | `projects:read`, opening the project, and what a table keeps private | Opens a way in to a project's pages for a while (a project that whoever asks does not open is answered as one that is not there): `project`, `path` (an `.html` file); the page's `path` under it, its `address`, when it runs out (`expires`) and how long that is from now, in milliseconds (`left`), by which a page shown longer asks for a new one. |
| `GET /pages/{project}/{*path}` | `projects:read`, opening the project, and what a table keeps private | A page's own address: opens a way in and sends the browser to the page under it. |
| `GET /pages/in/{name}` | none | Sends the browser on to the way in with `/` at its end. |
| `GET /pages/in/{name}/` | none: the way in, for as long as it lasts | The project's `index.html`, in a sandbox. |
| `GET /pages/in/{name}/{*path}` | none: the way in | A file of the project, held to what its reader may read and what the project lists, in a sandbox. |
| `POST /api/projects/{id}/design/publish` | `projects:write`, and what a table keeps private | Publishes the project's site (`design/site.json`) as plain files into a folder of it: `to` (`site` unless said); the `folder`, the `files` written, those `removed` to the Trash, and the `notes` of what is not right. With `send`, writes nothing and answers with the `files` (each its `path` and its `text` or `base64`) for the command line to write where it runs. |
| `POST /api/projects/{id}/design/live/here` | `projects:read`, and what a table keeps private | Says where the page `client` is on the project's design canvas (`canvas`: its `page`, `pointer`, `selection`, `view` and whom it is `following`), or that it went (`gone`): passed on to whoever may read the design (`design.live.here`), never kept; who is `here` handed back. |
| `POST /api/projects/{id}/design/pins` | `records:write` | Pins a comment to a spot of a frame: `frame`, the `node` it is on by its path, `x` and `y` on that node, `px` and `py` on the frame, and `body`; a record of the project's `design-comments`, made where it is not, with `body` its first comment. With `pin` (its id), changes that pin alone: `resolved`, or `px` and `py`, where it was last seen; the table is written by this door and refused at the record routes. |
| `GET /api/projects/{id}/design/history` | `projects:read`, and what a table keeps private | Every change of the design saved through the factory, the newest first (of one file with `path`): each its `nth`, `path`, `who` made it and `at`, and where it came through a designer's card accepted, the `card` and its `agent`. |
| `GET /api/projects/{id}/design/history/{nth}` | `projects:read`, and what a table keeps private | What one change held: its `path` and `text` (nothing where the file was taken away). |
| `GET /api/projects/{id}/design/versions` | `projects:read`, and what a table keeps private | The design's named versions, the newest first: each its `name`, who named it and when, and the `paths` of its files. |
| `POST /api/projects/{id}/design/versions` | `projects:write` | Names the design as it is a version (`name`), every file of it kept whole; refused where one is called that already. |
| `GET /api/projects/{id}/design/versions/{name}` | `projects:read`, and what a table keeps private | A version, every file of it whole (`files`, by path). |
| `POST /api/projects/{id}/design/versions/{name}/restore` | `projects:write` | Puts the design back as the version has it: what it is now named a version first (`before`), the files written back and checked as any write is, those it had not put in the Trash (`removed`), and what it comes to named a version (`version`). |
| `POST /api/sites/way` | `projects:read`, opening the project, and what a table keeps private | Opens a way in to a project's site drawn live for a while (a project that whoever asks does not open is answered as one that is not there): `project`; its `path`, and its `address`. Its forms are kept as records of their tables, as whoever opened it. |
| `GET /sites/{project}` | `projects:read`, opening the project, and what a table keeps private | A site's own address: opens a way in to it and sends the browser there. |
| `GET /sites/in/{name}` | none | Sends the browser on to the way in with `/` at its end. |
| `GET /sites/in/{name}/` | none: the way in, for as long as it lasts | The site's page at `/`, drawn from the design as it is now and the records its reader may read, in a sandbox whose forms may post to the way in alone. |
| `GET /sites/in/{name}/{*path}` | none: the way in | The site's page at that route (a route asked without its `/` sent on to it), `site.css`, or a picture under `assets/`, drawn as `/` is; or a file run in a frame or drawn as a model (`_frames/<project>/…`, `assets/_files/<project>/…`), of a project its reader opens. |
| `POST /sites/in/{name}/{*path}` | none: the way in, as its reader | A form sent (`_forms/<screen>/<form>?back=<route>`): held to its fields and kept as a new record of its table, then back to its page; refused, a page saying why in its sentences. |
