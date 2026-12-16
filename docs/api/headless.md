# What the client reaches that no command sends

Everything the client does, a person or an agent can do from a terminal with a named `mw` command.
The `headless` gate holds that: it reads every route the client calls in `ui/src`, and every route
`mw` sends in `crates/cli` and `crates/commanded`.

A route the client calls that no command sends is listed here, under the heading that says why.
Each can still be sent with `mw api <METHOD> <path>`, which reaches any route that answers JSON.
A route a command comes to send, or the client stops calling, is taken out of the list.

What is still to close only shrinks. The gate holds its rows to a room (`HEADLESS_ROOM` in
`xtask/src/gates.rs`) that is lowered as each is given its command, so a new route is given one too.
The gate reads a path the client hands to another file as a component's property no further.

## The client's own plumbing

How the client works: typing, presence, live editing, batched reads and a first run's defaults.
A command has what each comes to another way, or no use for it.

| Route | What it is |
|---|---|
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

## Reached another way

A named command reaches the same end by another route, or on this machine.

| Route | Command | How |
|---|---|---|
| `GET /api/board/items/{id}` | `mw record show` | A card is read as the record it is. |
| `GET /api/profiles` | `mw profiles` | Read from this machine's files, not through the daemon. |
| `PATCH /api/pages/{id}` | `mw record set` | A page's text is written through its row; saving as typed, with `base`, is the client's. |
| `POST /api/channels/{id}/agents` | `mw agent add --channel` | The same through `POST /api/agents`. |
| `POST /api/profiles/{name}/reset` | `mw profile reset` | Done on this machine, not through the daemon. |
| `POST /api/projects/{id}/files` | `mw file write` | The same file put byte for byte through `PUT /api/projects/{id}/raw`. |
| `PUT /api/projects/{id}/file` | `mw file write` | The same, byte for byte; the client's three-way merge with `base` is its own. |

## Still to close

Things a person does on purpose that have no command yet, in the order a person would want them.

### 1. A table's columns

| Route | What it is for |
|---|---|
| `POST /api/collections/{project}/{name}/fields` | Adding a column; `mw table column` changes one that exists. |
| `DELETE /api/collections/{project}/{name}/fields/{field}` | Removing a column. |
| `PUT /api/collections/{project}/{name}/fields/{field}/icon` | A column's icon. |
| `DELETE /api/collections/{project}/{name}/fields/{field}/icon` | A column's icon taken away. |

### 2. A table's automations

| Route | What it is for |
|---|---|
| `GET /api/automations` | Every automation, across projects. |
| `GET /api/projects/{id}/automations` | A project's automations. |
| `POST /api/projects/{id}/automations` | An automation added. |
| `POST /api/projects/{id}/automations/try` | An automation tried on a row, with nothing written. |
| `PATCH /api/automations/{automation}` | An automation changed. |

### 3. Many rows at once, and views

| Route | What it is for |
|---|---|
| `POST /api/collections/{project}/{name}/records/batch` | One change to many rows at once. |
| `DELETE /api/collections/{project}/{name}/views/{view}` | A saved view removed. |
| `PUT /api/collections/{project}/{name}/views/{view}/draft` | A person's unsaved change to a view. |
| `DELETE /api/collections/{project}/{name}/views/{view}/draft` | The same, thrown away. |
| `POST /api/collections/{project}/{name}/views/{view}/draft/save` | The same, saved for everybody. |

### 4. Reading what a table is about

| Route | What it is for |
|---|---|
| `GET /api/records/{id}/named` | The rows that name a row. |
| `GET /api/collections/{project}/{name}/commented` | How many comments each row has. |
| `GET /api/collections/{project}/{name}/talked` | Who spoke on each row. |
| `GET /api/collections/{project}/{name}/activity` | A table's history, a window at a time. |
| `GET /api/collections/{project}/{name}/rows/counted` | A view's counts by band. |

### 5. A service's log and the search index

| Route | What it is for |
|---|---|
| `GET /api/services/{name}/log` | What a service printed. |
| `GET /api/search/status` | How far the search index is. |
| `POST /api/search/reindex` | Everything read for search again. |

### 6. A project's telemetry

| Route | What it is for |
|---|---|
| `GET /api/projects/{id}/telemetry` | A project's telemetry switch. |
| `PUT /api/projects/{id}/telemetry` | The same, turned. |
| `GET /api/otlp/{project}` | What telemetry is held to, redacted and captured. |
| `PUT /api/otlp/{project}` | The same, changed. |
| `POST /api/projects/{id}/telemetry/keys` | A key for one service to send telemetry with. |
| `DELETE /api/projects/{id}/telemetry/keys/{service}` | The same, taken back. |
| `GET /api/projects/{id}/telemetry/captured` | A window of captured exports, as lines of JSON. |
| `POST /api/projects/{id}/telemetry/captured/again` | The same, read again. |

### 7. A page's past and its links

| Route | What it is for |
|---|---|
| `GET /api/pages/{id}/revisions` | What a page said before. |
| `GET /api/pages/{id}/linked` | The pages that link to a page. |
| `GET /api/workspaces/{id}/graph` | A workspace's graph of pages, cards and records. |

### 8. A process and a pipeline in detail

| Route | What it is for |
|---|---|
| `GET /api/processes/{id}/versions` | Every definition a process was applied with. |
| `GET /api/processes/{id}/steps` | A process's steps laid out. |
| `GET /api/pipelines/ran` | What each pipeline came to lately. |
| `GET /api/fills/{project}/{name}/rounds` | A pipeline's rounds. |

### 9. Themes and appearance

| Route | What it is for |
|---|---|
| `GET /api/themes` | A person's themes. |
| `POST /api/themes` | A theme made. |
| `PUT /api/themes/{id}` | A theme changed. |
| `DELETE /api/themes/{id}` | A theme removed. |
| `PUT /api/themes/chosen` | The theme one wears. |
| `POST /api/themes/{id}/offer` | A theme offered to everybody. |
| `DELETE /api/themes/{id}/offer` | The same, taken back. |
| `GET /api/appearance` | How what one reads looks. |
| `PUT /api/appearance` | The same, changed. |

### 10. Saving an API request

| Route | What it is for |
|---|---|
| `POST /api/projects/{id}/requests` | A request saved; `mw api run` and `mw api answers` use saved ones. |
| `PATCH /api/projects/{id}/requests/{request}` | A saved request changed. |

### 11. Setups and starts

| Route | What it is for |
|---|---|
| `GET /api/setups` | The setups kept. |
| `PUT /api/setups/{name}` | A setup saved. |
| `GET /api/starts` | What each row of a setup takes. |
| `POST /api/projects/{id}/starts` | A setup's rows added to a project that exists. |

### 12. Cards across boards

| Route | What it is for |
|---|---|
| `GET /api/board/items/{id}/across` | What a card waits on in other boards. |
| `GET /api/board/{project}/elsewhere` | Cards of other boards to wait on. |
| `GET /api/board/{project}/columns/{column}/cards` | One column, a page at a time. |
| `GET /api/board/items/{id}/file` | A file at the tip of a card's branch. |

### 13. Channels and attachments

| Route | What it is for |
|---|---|
| `POST /api/attachments/{id}/project` | An attachment kept as a project's file. |
| `GET /api/channels/{id}/running` | What runs and posts in a channel. |
| `GET /api/channels/{id}/discussing` | How a channel's discussions go. |
| `GET /api/system/speaker/history` | What the factory's bot did lately. |
| `PUT /api/system/speaker/holds` | What the factory's bot may do at most. |

### 14. Factory settings set once

| Route | What it is for |
|---|---|
| `GET /api/experiments` | Unfinished features, and which are on. |
| `PUT /api/experiments/{name}` | One turned on or off. |
| `POST /api/system/across` | What every page says across its top. |
| `GET /api/system/elevation` | How long elevated access lasts. |
| `PUT /api/system/elevation` | The same, changed. |
| `PUT /api/system/views` | Whether the factory keeps who looks at what. |
| `GET /api/me/views` | The same, for oneself. |
| `PUT /api/me/views` | The same, changed. |
| `GET /api/agents/requests/kept` | How long Agent requests are kept. |
| `PUT /api/agents/requests/kept` | The same, changed. |
| `PUT /api/clock` | One's time zone and clock; `mw study` reads them. |
| `GET /api/icons` | The site icons kept. |
| `PUT /api/icons/fetching` | Whether site icons are fetched. |
| `GET /api/client/frames/kept` | Whether the client's frame timings are kept. |
| `PUT /api/client/frames/kept` | The same, changed. |
| `GET /api/system/trash` | How long the Trash keeps things; `mw trash --keep` sets it. |
| `GET /api/profile/vars` | The profile's variables; `mw profile set` and `unset` change them. |

### 15. Seldom wanted

| Route | What it is for |
|---|---|
| `GET /api/credentials/{id}/withdrawing` | What revoking a key would stop, before it is revoked. |
| `PUT /api/projects/{id}/environments/members` | Who a project's environments as a whole are kept to. |
| `GET /api/projects/{id}/environments/{environment}/remove` | What removing an environment would stop. |
| `GET /api/projects/{id}/environments/{environment}/secrets` | An environment's secrets, listed. |
| `GET /api/code/tests` | A page's hidden tests. |
| `PUT /api/code/tests` | The same, changed. |
| `POST /api/packages/create` | A channel opened to make a package with an agent. |
| `GET /api/bookmarks` | What a bookmarked page said of itself. |
| `POST /api/bookmarks` | A pasted address made a bookmark. |
| `POST /api/articles` | A linked article read as plain words. |
| `GET /api/about` | What the program is, its guides and packages. |
| `GET /api/about/guides/{name}` | One guide. |
| `GET /api/releases` | What each release brought. |
| `POST /api/preview` | Markdown shown as a library page. |
| `GET /api/inbox/{id}/changes` | The changes an inbox line told of. |
| `GET /api/machine/file` | A file of a folder of this machine. |
| `GET /api/projects/{id}/design/versions/{name}` | One named version of a design, whole. |
| `POST /api/projects/{id}/design/pins` | A comment pinned to a design's frame. |
| `POST /api/mockups/way` | A way in to a mockup: an address for a browser. |
| `POST /api/livepages/way` | The same, for a project's HTML pages. |
| `POST /api/sites/way` | The same, for a project's site. |

## Kept in the browser alone

What a file of the client keeps in `localStorage` or `sessionStorage` is no route, and no command reads it.
Each such file is listed with what it keeps: `layout` is how a page looks, kept per browser on purpose;
`copy` is a copy of what the factory keeps, or what it kept before; `page` is the page's own working;
`gap` is a choice a person may expect to find wherever they sign in.

| File | Kind | What it keeps |
|---|---|---|
| `ui/src/api.ts` | `page` | The page's own key, which proves the page to the daemon and means nothing outside a browser. |
| `ui/src/main.tsx` | `page` | Whether a page that failed to open was tried again, in this tab only. |
| `ui/src/store.ts` | `page` | Clears what the one signing out kept here. |
| `ui/src/table.ts` | `page` | A switch a check of the client sets to be offered a choice still being made. |
| `ui/src/appearancekept.ts` | `copy` | How what one reads looks, kept with the account; this copy draws the first paint. |
| `ui/src/wearing.ts` | `copy` | The theme one wears, kept with the account; this copy draws the first paint. |
| `ui/src/themed.ts` | `copy` | Themes made here before themes were kept with the account, handed over once. |
| `ui/src/arrangedkept.ts` | `copy` | The side panel's arrangement as it was before it was kept with the account, handed over once. |
| `ui/src/toolspins.ts` | `copy` | A channel's tools panel tabs as they were before they were kept with the account, handed over once. |
| `ui/src/running.ts` | `copy` | The names of processes, for a first paint before they are read. |
| `ui/src/drawer.ts` | `layout` | How wide the drawer is. |
| `ui/src/side.ts` | `layout` | How wide the side panel is. |
| `ui/src/views/besidewidth.ts` | `layout` | How wide what is shown beside a page is. |
| `ui/src/views/livepage.tsx` | `layout` | How tall a project's HTML page is drawn. |
| `ui/src/railshown.ts` | `layout` | Whether the rail is shown. |
| `ui/src/sidepanel.ts` | `layout` | Which sections of the side panel are folded. |
| `ui/src/threadfoldkept.ts` | `layout` | Which threads are folded. |
| `ui/src/views/channeldocs.tsx` | `layout` | Which of a channel's documents are folded. |
| `ui/src/views/linkedrow.tsx` | `layout` | Whether a linked row is shown folded. |
| `ui/src/views/linkedopen.tsx` | `layout` | How a linked row opens. |
| `ui/src/tabchosen.ts` | `layout` | Which tab of a page's tabs block is shown. |
| `ui/src/toolspanel.ts` | `layout` | Whether a channel's tools panel is open, and which of its tabs shows. |
| `ui/src/drawerread.ts` | `layout` | Which text what is read in the drawer is set in. |
| `ui/src/mdshown.ts` | `layout` | Whether Markdown is shown as written or formatted. |
| `ui/src/views/jsonview.tsx` | `layout` | Whether values are shown raw or as a tree. |
| `ui/src/views/ordered.tsx` | `layout` | How a list of choices is ordered. |
| `ui/src/views/windowed.tsx` | `layout` | What a window of rows shows. |
| `ui/src/keymapkept.ts` | `layout` | The commands used lately, offered first. |
| `ui/src/reactions.ts` | `layout` | The emoji used lately, offered first. |
| `ui/src/releases.ts` | `layout` | Which release's notes were seen. |
| `ui/src/meter.ts` | `layout` | Whether the frame meter is shown. |
| `ui/src/listviews.ts` | `gap` | Saved views of a list that is no table, such as a project's pipelines. |
| `ui/src/chosen.ts` | `gap` | Which workspace the side panel shows. |
| `ui/src/narrowed.ts` | `gap` | What the activity, measurements and agents pages are narrowed to. |
| `ui/src/tabsof.ts` | `gap` | The open tabs of each workspace. |
| `ui/src/viewshown.ts` | `gap` | Which view of a table each reader looks at. |
| `ui/src/viewtools.ts` | `gap` | The words typed in each view's search. |
| `ui/src/tabletools.ts` | `gap` | A table's Tools panel. |
| `ui/src/charts.ts` | `gap` | How a Markdown table is drawn as a chart. |
| `ui/src/views/board.tsx` | `gap` | A table's switches, such as showing vertical lines. |
| `ui/src/views/laid.tsx` | `gap` | A table's switches, such as wrapping all content. |
| `ui/src/latelykept.ts` | `gap` | What was opened lately. |
| `ui/src/views/composer.tsx` | `gap` | A message written and not sent, in this tab only. |
