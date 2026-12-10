# Glossary: the words people read, and the code's

One table, a row a word people read: in the client, in what `mw` says and in
the guides. Where the code says something else (a crate, a type, a column of
a database, an event, a route), it is beside it, with where each lives and
what the word means. A pair split on purpose is marked so: people's word and
the code's were kept apart by a decision of their own, and every
conversation about one goes through the translation (card 902). The plan is
to bring the code to people's words a pair at a time, most confusing first,
by a design reviewed before any rename; until then this table is the
translation, and nothing is renamed by it.

It is held to what is so by the `glossary` gate (`xtask/src/glossary.rs`):
each word people read is found in the client (`ui/src`) or in `mw`'s help
and guides (`crates/manual/src`), each code word in backticks is found in
the sources (`crates`, `behaviours`, `ui/src`; a route by what follows
`/api`), and each place named in backticks is there. A rename that misses
this table fails the gate, naming the row.

Cells: **People read** is the word as people read it; **Code says** is the
code's word, `same` where it is people's; **Split** says `on purpose` for a
pair kept apart by a decision (people were to read one word while the code
kept its own; card 902 names them), and is empty otherwise: a pair whose words
differ only because the code was written first is not marked, and is a
rename like any other.

## Words

| People read | Code says | Where | Meaning | Split |
|---|---|---|---|---|
| process | What card 902's R1a left: `InstanceStatus`, `INSTANCE_COLUMNS` and `INSTANCE_WRITTEN` (captured in SQL), the field `instance` of 16 serialized types (`RunInfo`, `Applied`, `SaidBy`, …), `instances` (table), `instance.started` (event); the code's own names say `ProcessInfo` and `ProcessFilter` | `crates/runs/src/store.rs`, `crates/runner`, `crates/api/src/routes/work.rs`, `ui/src/views/processes.tsx` | What runs a blueprint: started, listening for what it hears, and ended; each a row the runner keeps. | on purpose |
| blueprint | `Behaviour` (trait), `behaviour`, `behaviours` (crates), `/api/blueprints` (route) | `crates/behaviour/src/lib.rs`, `crates/behaviours`, `crates/api/src/routes/behaved.rs`, `ui/src/views/blueprints.tsx` | What decides what happens next, step by step: one pure function asked by the runner; one's own is a JavaScript file. | on purpose |
| page | `topics` (crate, table), `kernel::topics`, `/api/pages` (route) | `crates/topics`, `crates/paged/src/topics.rs`, `crates/paging/src/topics.rs`, `ui/src/views/pagehead.tsx` | A page of the factory's, with words and, where it is switched on, a discussion beside them, in a wiki's tree; a library's document is one too. | on purpose |
| row's page | `Paged`, `page_field` (the field `page`), `RowPage`, `RowTab` | `crates/typed/src/paged.rs`, `crates/topics/src/rowpage.rs`, `ui/src/views/rowpage.tsx` | The page of writing every row of a table people write has under its properties, as Notion's database rows are pages: kept in the row as its `page` (card 1114, decision 0022). | |
| Agent requests | `requested` (crate), `Requested`, `agent-requests` (table), `agent.named` (event), `/api/agents/requests/kept` (route) | `crates/requested`, `crates/agents/src/named.rs`, `crates/api/src/routes/requested.rs`, `ui/src/views/agentrequests.tsx` | Every time an agent was asked, wherever from, and every name of one that asked nobody, with why: the factory's own table of them, beside the agents on the Members page (card 1245). | |
| wiki | `Tree`, `PARENT` (`kernel::topics`) | `crates/paged/src/topics/tree.rs`, `crates/topics/src/shelf.rs` | Pages in a tree, each under the one above it. | |
| Choices to decide | `decide` (a block's language), `topic_decided` (table), `topic.decided` (event), `/pages/{id}/decide` (route) | `crates/paged/src/topics/decide.rs`, `crates/topics/src/decided.rs`, `ui/src/views/decideblock.tsx` | A question of a page answered where it is written: a block of its choices under it, each answer kept beside the page with who gave it and when, never in its words (card 1237). | |
| pipeline | `std/fill`, `std/fills`, `Fills`, `fills` (table), `/api/fills` (route) | `behaviours/std/fill.js`, `behaviours/std/fills.js`, `crates/settings/src/fills.rs`, `crates/api/src/routes/filled.rs`, `ui/src/views/fills.tsx` | Of a table: what fills it from an event or a file by its contract, a round each time; and of a project, steps run as its triggers say (`std/pipeline`). | on purpose |
| conductor | `conducting` (crate), `supervisor` (an instance's column), `std/conductor` | `crates/conducting`, `crates/runs/src/store.rs`, `crates/behaviours/src/conducts.rs`, `ui/src/views/conductor.tsx` | What looks after the processes of a project, or of the factory, and decides what failed. | on purpose |
| card | `Item`, `/api/board` (route), `board.item.moved` (event) | `crates/studio/src/board.rs`, `crates/api/src/routes/collab.rs`, `ui/src/views/board.tsx` | A row of a board: a piece of work in a column. | |
| column | `status` (a card's field), `columns` | `crates/studio/src/board.rs`, `ui/src/views/boardcolumn.tsx` | Of a board, where its cards stand; of a table, one of its fields. | |
| table | `Collection`, `collections` (table), `/api/collections` (route) | `crates/typed/src/collection.rs`, `crates/studio/src/collections.rs`, `ui/src/views/table.tsx` | Rows of a project's, each the fields its table declares. | |
| row | `Record`, `records` (table), `/api/records` (route) | `crates/windowed/src/lib.rs`, `crates/studio/src/records.rs`, `ui/src/views/records.tsx` | One of a table's: what each of its fields holds. | |
| library | `Documents` (`Store`), `documents` | `crates/typed/src/collection.rs`, `crates/studio/src/documents.rs`, `ui/src/views/library.tsx` | A table whose rows are documents, a file each in a folder of the project. | |
| agent | `Slot`, `slots` | `crates/agents/src/lib.rs`, `ui/src/views/agents.tsx` | A command-line program the factory runs as somebody's, with what it may do and the turns it takes. | |
| away | `away`, `agent.slot.away` (event), `presenceOf`, `last_connected` | `crates/agents/src/connected.rs`, `crates/slotted/src/external.rs`, `ui/src/external.ts` | Of an external agent: no event stream is open under its own credential, so nothing answers what is said to it until it connects again; the opposite of connected. Not a line of an inbox put away. | |
| extension | `extensions` (crate), `Extension` | `crates/extensions`, `extensions`, `ui/src/views/extensions.tsx` | What brings an agent's program, or blueprints, into a factory. The client says Extensions (card 1080); `mw package` and its help still say package until the renames reach it (card 1026). | |
| Create extension | `/packages/create` (route), `askCreate`, `EXTENSION_EXPLAINED`, `package check` | `crates/channelled/src/extending.rs`, `ui/src/views/extensionmade.tsx`, `behaviours/std/prompts/conductor/extension.md` | Making a package of one's own: installed from a file, or written with an agent of the factory in a channel the conductor opens with how it is done and the guide (`mw help extension`); `mw package check` reads one as installing would, installing nothing (card 1123). | |
| key | `credentials`, `/api/credentials` (route) | `crates/people`, `crates/api/src/routes/fleet.rs`, `ui/src/views/keys.tsx` | What a script or another program signs in with, holding what it was given. | |
| hotkeys | `KeysPanel`, `keymap`, `settings.keys` (the palette's command) | `ui/src/views/keys.tsx`, `ui/src/keymapkept.ts` | Of a person: every command and the keys that run it, in System › Hotkeys at `/system/hotkeys` (Keys until card 1118, and `/settings/keys` still opens it); kept with the account, read and written by `mw keymap`. Not a key of the factory's (`mw key`), which a script signs in with. | |
| service key | `servicekeys`, `service_scopes`, `/projects/{id}/telemetry/keys` (route) | `crates/resources/src/servicekeys.rs`, `ui/src/views/telemetrykeys.tsx` | A key of a project's own that sends its telemetry as one service (its `service.name`) and nothing else, beside the project's one telemetry key, which sends as any. | |
| inbox | `told` (crate), `inbox` | `crates/told`, `crates/talk/src/inbox.rs`, `ui/src/views/inbox.tsx` | What was addressed to somebody: a line each, done or put away. | |
| project | same | `crates/projects`, `ui/src/views/project.tsx` | A folder of work with its board, tables, library, pipelines and environments. | |
| workspace | same | `crates/workspaces`, `ui/src/workspaces.ts` | What groups projects and channels. | |
| team | `agents` (table), `team` (a settings kind, `teams/<project>.toml`), `std/role` (what a row brings up) | `crates/behaviours/src/tables.rs`, `crates/settings/src/file.rs`, `ui/src/views/teamrows.tsx` | Of a project: its team's rows, each so many agents of one role, listed as Team in the side panel and at the head of its agents on the Members page. | |
| member | `Membered`, `project_members`, `workspace_members` (tables), `/api/members` (route) | `crates/people/src/membered.rs`, `crates/api/src/routes/members.rs`, `ui/src/views/membersaccess.tsx` | Of a project, somebody named on it; of a workspace, somebody in it with a reach. Who opens a project is decision 0012. | |
| reach | `Reach` | `crates/people/src/membered.rs`, `ui/src/membered.ts` | How far a workspace's member opens it: `whole`, every project of it open to it, or `named`, only those they are named on. | |
| opens | `Opens` | `crates/kernel/src/opens.rs` | What somebody may find of the factory at all: the projects and workspaces open to them, or everything. | |
| channel | same | `crates/talk/src/channels.rs`, `ui/src/views/channel.tsx` | Where people and agents talk, kept or open. | |
| environment | same | `crates/environments`, `ui/src/views/projectenvs.tsx` | Of a project: a set of variables and secrets, each built from a branch. | |
| profile | same | `crates/folders/src/profile.rs` | A separate copy of the factory, with data of its own. | |
| run | same | `crates/runner/src/run.rs`, `ui/src/views/runsin.tsx` | One time a process does what its blueprint decides, step after step. | |
| step | same | `crates/runner/src/run.rs` | One decision of a run, done by an action. | |
| turn | same | `crates/agents/src/turns.rs` | One time an agent's program is started and asked something. | |
| Stop turn | `call_off`, `agent.turn.called_off` | `crates/agents/src/calledoff.rs`, `crates/api/src/routes/calledoff.rs`, `ui/src/views/turnstop.tsx` | One turn called off where it is, its agent and what waits for it kept; `mw agent turn stop`. Its row says who called it off. | |
| secret | same | `crates/hosting/src/secrets.rs`, `ui/src/views/secrets.tsx` | A value a program needs and nobody reads back. | |
| captured exports | `capture` (setting), `Captures`, `Capturing`, `captured` | `crates/received/src/archived.rs`, `crates/received/src/captured.rs`, `crates/resources/src/captured.rs`, `ui/src/views/telemetrycaptured.tsx` | Of a project's telemetry, each request it received kept as it came once redacted, for so many days, to download a window of or read again into its tables. | |
| redaction | `Redaction`, `Rules`, `Redacting` | `crates/received/src/redact.rs`, `ui/src/views/telemetryredaction.tsx` | Of a project's telemetry, what is done to it as it is read and before anything of it is kept: its secrets and known patterns masked, only the attribute keys it names kept, and those it groups by hashed. | |
| page settings | `TableDetails` (the list), `tools.settings` (the palette's command) | `ui/src/views/tabledetails.tsx`, `ui/src/tabletools.ts`, `ui/src/views/tabletools.tsx` | Of a table, a board or a library: the panel the gear at the end of its head opens beside it, one list headed Settings, the view's settings and then the table's; called Details until card 1106. | |
| System | `settings` (the tab's kind), `SETTINGS_SECTIONS`, `settings.open` (the palette's command) | `ui/src/views/settings.tsx`, `ui/src/settingsparts.ts`, `ui/src/views/versionpanel.tsx` | The factory's own settings, the page the rail's gear opens at `/system` (`/settings` from before still opens it): Account, Workspace, Security, This machine, and Version, what the install is (what the ? at the top right said until card 1116). Called Settings until card 1116; a page's own are its page settings. | |
| view | same | `crates/typed/src/views.rs` | A way a table is shown: its layout, filter, sorts and columns. | |
| form | same | `crates/typed/src/forms.rs`, `crates/forms`, `ui/src/views/formedit.tsx`, `ui/src/views/formfill.tsx` | A view of a table that others fill in, each send one row; filled in at `/form/<project>/<table>/<id>` and on a page; under it there, What you sent, each of the reader's own sends. A row's own page is not called its form. | |
| Trash | same | `crates/trash` | What was taken away, kept to be given back for a while. | |
| council | same | `crates/agents/src/council.rs` | Agents asked the same thing, each in a seat, and what they came to. | |
| commands it may run unasked | `commands` (a column of `slots`, a cell of the fleet's `agents` row, a param of `std/agent`), `turn.commands`, `extensions::commands` | `crates/extensions/src/commands.rs`, `crates/extensions/src/unasked.rs`, `ui/src/views/agentedit.tsx`, `crates/manual/src/help_steps.rs` | The commands an agent's program may run with nobody asked on `edit`, each a program and its first words (`npm test`), mapped by its package to the program's own allowances; refused for a program that cannot be held to a list (card 483). | |
| reaction | `Reaction`, `message_reactions` (table), `channel.reaction` and `comment.reacted` (events), `/api/messages/{message}/reactions` (route), `react` (the scope) | `crates/talk/src/reacted.rs`, `crates/topics/src/reacted.rs`, `crates/kernel/src/emoji.rs`, `ui/src/reactions.ts`, `ui/src/views/reactions.tsx` | An emoji put on a message or a comment by somebody who may read it, counted with who put it there, and taken back by them (card 1168, decision 0028). | |
| activates | `activates` (a param of `std/agent` and `std/role`, a cell of a fleet's `agents` table), `BASE` (what `usual` stands for), `activating` (what each agent activates, listed) | `crates/agents/src/reacting.rs`, `crates/behaviours/src/tables.rs`, `ui/src/activated.ts`, `ui/src/views/activates.tsx` | The blueprints an agent's slot activates beyond the hard rules, each started for it as it is brought up (decision 0026, card 1204): `usual`, those that ship for every agent; `none` alone, nothing; or a blueprint by its name. Set by `mw agent add` or `mw agent set` with `--activates`, a fleet's row and the agent's setup; listed with each agent. | |
| emoji | same; a shortcode is `shortcodeOf` | `ui/src/emoji.ts`, `ui/src/views/emojipicker.tsx` | A picture written as the characters themselves: put in what is written from the composer's picker or as `:shortcode:`, and what a reaction is. | |
| Keeps only | `[source] where` of a contract, `Condition`, `picks` | `crates/typed/src/contract/picked.rs`, `crates/sources/src/items.rs`, `ui/src/views/tabletelemetry.tsx` | Which of an event's items a table filled by a pipeline keeps: conditions each a field and one word, every one to hold; those passed over counted as `filtered` (card 1206). | |
| Tables a signal | `tables_per_signal`, `TABLES_PER_SIGNAL` | `crates/received/src/setting.rs`, `crates/settings/src/fills/telemetried.rs`, `ui/src/telemetry.ts` | How many tables may fill from each signal of a project's telemetry, each a pipeline of its own and a round of every batch (card 1206). | |
| Masked, Hashed | `Change::Mask`, `Change::Hash`, `MASKED` | `crates/typed/src/contract/changing.rs`, `crates/received/src/redact.rs`, `ui/src/telemetrytables.ts` | A column a table keeps hidden further than the project's redaction: as `‹masked›`, or as the project's keyed hash of the value (card 1206). | |
| through | `for` (who a message is said for), `grant`, `naming` | `docs/decisions/0029-an-agent-may-say-something-for-a-person-under-a-grant.md` | An agent's message said for a person under a grant they gave, shown with the person first ("Ada · through claude-code"): the act is the agent's, and `for` says whom it was for. | |
