# What the API serves that no command sends

Everything the API serves, a person or an agent can do from a terminal with a named `mw` command.
The product ships no client, so the command line is its door. The `headless` gate holds that: it reads
every route the API serves in `docs/api/routes.md`, and every route `mw` sends in `crates/cli` and
`crates/commanded`.

A route that no command sends is listed here, under the heading that says why.
Each can still be sent with `mw api <METHOD> <path>`, which reaches any route that answers JSON.
A route a command comes to send, or the API stops serving, is taken out of the list.

What is still to close only shrinks. The gate holds its rows to a room (`HEADLESS_ROOM` in
`xtask/src/gates.rs`) that is lowered as each is given its command, so a new route is given one too.

## A client's own plumbing
How a client works: typing, presence, live editing, batched reads and a first run's defaults.
How the client works: typing, presence, live editing, batched reads and a first run's defaults.
A command has what each comes to another way, or no use for it.

| Route | What it is |
|---|---|
| `POST /api/terminals` | Start a shell from a signed-in page. |
| `GET /api/terminals/stream` | Fetch that page’s terminal output. |
| `POST /api/terminals/{id}/input` | Send keystrokes from the opening page. |
| `POST /api/terminals/{id}/resize` | Fit the terminal to its view. |
| `DELETE /api/channels/{id}/attachments/{attachment}` | Lets go of a file sent for a message that was never sent. |
| `DELETE /api/pages/{id}/unplaced` | Clears the note a page block shows when its part was not found. |
| `GET /api/attachments/{id}/seen` | Whether a project file posted in a channel is still there, for its link. |
| `GET /api/collections/{project}/{name}/page` | A page's table block finding the table it shows. |
| `GET /api/forms/{project}/{table}/{form}` | A form found by its table; `mw form read` finds it by its id. |
| `GET /api/invitations/{id}` | One invitation's state, for the line that offers it. |
| `GET /api/messages/{id}/offers/{key}` | One offer of a message; `mw offer show` reads them all. |
| `GET /api/pages/{id}/agents` | What a page's comment box says of an agent named there. |
| `GET /api/pages/{id}/part` | A page block finding its part. |
| `GET /api/pages/{id}/rowed` | The rows a link of a page names, drawn beside it. |
| `GET /api/parts/style` | The factory's own stylesheet as CSS; `mw part css` says whether it is on. |
| `GET /api/pipelines/begun` | The run a pipeline's press began, to open it. |
| `GET /api/routes` | The client's API page; `mw help api` and the API guide say the same. |
| `GET /api/together` | Several reads in one request; each is a route of its own. |
| `POST /api/arranged/first` | The arrangement's default, set on the first run. |
| `POST /api/channels/{id}/typing` | Says a person is typing. |
| `POST /api/client/frames` | What the page measured of its own frames. |
| `POST /api/clock/first` | The clock's default, set on the first run. |
| `POST /api/collections/{project}/{name}/viewed` | Keeps that a table was looked at, for its Analytics. |
| `POST /api/pages/{id}/live` | The live-editing protocol; `mw page` and `mw record set` write a page whole. |
| `POST /api/pages/{id}/live/here` | Presence in a page being edited. |
| `POST /api/pages/{id}/live/steps` | The live-editing protocol's steps. |
| `POST /api/projects/{id}/design/live/here` | Presence on a design's canvas. |
| `POST /api/projects/{id}/git/commits/known` | Which words of a message are commits, to link them. |
| `POST /api/signin/issued` | Signs a page in by an issuer's statement and keeps the page's session. |
| `GET /api/pages/{id}/articles/{key}` | An article a page links to, drawn in its block; `mw page` reads the page. |
| `GET /api/system/across` | What a client draws across the top of every page; `mw status` says it from `/api/meta`. |

## Served to a browser only

Pictures, pages to open or frame, and streams a command cannot follow to their end.

| Route | What it is |
|---|---|
| `GET /api/attachments/{id}/view` | An attached page shown in a sandbox; `mw attachment --out` saves the file. |
| `GET /api/auth/shows` | What a browser page writes in the addresses it fetches by itself, for its own session. |
| `GET /api/bookmarks/framed` | A page made to be framed beside a page. |
| `GET /api/bookmarks/picture` | A picture. |
| `GET /api/emoji/{name}` | A picture; `mw emoji list` lists them. |
| `GET /api/icons/{site}` | A picture. |
| `GET /api/machine/follow` | A stream of a file as it changes; a command reads an answer to its end. |
| `GET /api/metrics/resources/follow` | A stream of what the daemon spends; `mw metrics` reads it once. |
| `POST /api/me/elevate/asked` | A code for a page to show; a terminal answers it with `mw elevate <code>`. |
| `GET /library/{project}/{name}/` | A library as pages to read; `mw page` and `mw record` read what is behind them. |
| `GET /library/{project}/{name}/{*path}` | The same, one page. |
| `GET /mockups/{id}` | A mockup to open. |
| `GET /pages/{project}/{*path}` | A project's HTML page to open. |
| `GET /sites/{project}` | A project's site to open. |
| `GET /api/parts/style/file` | A picture or a font the factory's own stylesheet names. |
| `GET /library/{project}/{name}` | Sends a browser on to the library's address with `/` at its end. |
| `GET /mockups/in/{name}` | A mockup to open, by a workspace's name for its project. |
| `GET /mockups/in/{name}/` | The same. |
| `GET /mockups/in/{name}/{*path}` | The same, one file. |
| `GET /pages/in/{name}` | A project's HTML page to open, by its name. |
| `GET /pages/in/{name}/` | The same. |
| `GET /pages/in/{name}/{*path}` | The same, one file. |
| `GET /sites/in/{name}` | A project's site to open, by its name. |
| `GET /sites/in/{name}/` | The same. |
| `GET /sites/in/{name}/{*path}` | The same, one page. |
| `POST /sites/in/{name}/{*path}` | A form of a site sent by whoever reads it. |
| `POST /api/auth/once/asked` | A challenge a browser's link is proved with; `mw open --link` asks it below. |

## Sent by other programs

What another program sends the factory, never a person: a device or a hub, a sender of telemetry, a caller.
A command has no use for them; each program has its own side.

| Route | What it is |
|---|---|
| `POST /api/gateway/hello` | A device or a hub begins its handshake. |
| `POST /api/gateway/hello2` | The handshake's second step. |
| `POST /api/gateway/link` | A device links once its handshake is done. |
| `POST /api/gateway/report` | A linked device says how it is. |
| `POST /api/otlp/{project}/v1/{signal}` | OpenTelemetry a program sends a project. |
| `POST /in/{caller}` | A caller the factory knows sends what happened. |
| `POST /in/{key}/{topic}` | A program with a key of one topic says what happened; `mw emit` says it through `/api/emit`. |

## Reached another way

A named command reaches the same end by another route, or on this machine.

| Route | Command | How |
|---|---|---|
| `GET /api/about/help` | `mw help --json` | The same, printed by the program itself. |
| `GET /api/about/help/{name}` | `mw help` | The same, one command or topic. |
| `GET /api/board/items/{id}` | `mw record show` | A card is read as the record it is. |
| `GET /api/environments` | `mw profiles` | The same as `GET /api/profiles`, by the name it had before. |
| `GET /api/profiles` | `mw profiles` | Read from this machine's files, not through the daemon. |
| `POST /api/channels/{id}/agents` | `mw agent add --channel` | The same through `POST /api/agents`. |
| `POST /api/profiles/{name}/reset` | `mw profile reset` | Done on this machine, not through the daemon. |
| `POST /api/projects/{id}/files` | `mw file write` | The same file put byte for byte through `PUT /api/projects/{id}/raw`. |
| `PUT /api/projects/{id}/file` | `mw file write` | The same, byte for byte; the client's three-way merge with `base` is its own. |

## Still to close

Things a person does on purpose that have no command yet. While the product had a client, this list held
what that client called; once it shipped none, it held every route the API serves, and these 15 came in
with no command. `HEADLESS_ROOM` is 15, lowered as each is given one.

### 1. Projects, workspaces and members

| Route | What it is |
|---|---|
| `GET /api/projects/{id}` | One project. |
| `GET /api/workspaces/{id}` | One workspace and what is in it. |
| `PATCH /api/members` | Whether a new workspace takes in everybody whose reach is whole. |
| `PATCH /api/workspaces/{id}/reach` | Whether a workspace's new projects are made open to it. |
| `GET /api/notes` | Every private note one keeps on a member. |
| `DELETE /api/setups/{name}` | Removes a setup. |

### 2. Grants, asks and runs

| Route | What it is |
|---|---|
| `GET /api/grants/usual` | How many days a grant lasts where its giver says nothing. |
| `PUT /api/grants/usual` | Sets that. |
| `POST /api/asked/{id}/withdraw` | Withdraws one's own ask. |
| `GET /api/projects/{project}/runs-whole` | For how many days a project's runs stay whole. |
| `POST /api/projects/{project}/runs-whole` | Sets that. |
| `GET /api/projects/{project}/runs-deleted` | After how many days packed runs are deleted. |
| `POST /api/projects/{project}/runs-deleted` | Sets that. |

### 3. Designs and what the machine spends

| Route | What it is |
|---|---|
| `GET /api/projects/{id}/design/history/{nth}` | What one change of a design held. |
| `GET /api/metrics/resources` | What the daemon's parts spend of the machine, sampled now. |
