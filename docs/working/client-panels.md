# The web client: side panel and page heads

This file covers the client's side panel (Resources, Channels, Pages, the inbox and Search panels, their
folds, search box and foot), workspaces as the client shows them, what a person arranges for
themselves, a project's outline, the right of a page's head with its gear or its Tools panel, addresses as paths, and a
project's Repo and Git pages. Read it before changing anything in the side panel, a page head, or
how a thing is addressed. General client rules are in `client.md`; tables in `client-tables.md`;
checks in `client-checks.md`.

## What a person arranges, and where it is kept

- What follows a person is kept with their account: their themes and chosen theme (see `client.md`),
  and how they arranged the side panel (`people::arranged`: channel groups, each an id, a name and
  its channels in order; channels pinned to the top; what is pinned at the top of Resources,
  each by the address that opens it; the lines they hid from a project's tree, each
  `<project>/<key>`; and of a channel's Tools panel the tabs of its own they keep, the tabs they
  pinned there for themselves and the channel's they hid, *Tabs pinned to the Tools panel* in
  channels.md). What is per window stays in the browser under the signed-in
  account: folds, open tabs per workspace, recently opened things.
- An arrangement is the caller's own and never taken from a request (a key's is its maker's). Read
  with `arranged:read`, changed with `arranged:write`, which people hold and agents and older keys
  do not. Checked where written (`people::arranged::checked`: ids one line and short, names
  non-empty and short, no duplicates, bounded counts, nothing beyond its seven parts), case for case
  with the client (`ui/src/arrangedcases.json`).
- Each change is one write that emits `arranged.kept` (on `journal::HERE`, carrying it whole with a
  count `nth`, for `member:own:<actor>` only); a change that alters nothing is no write. Its table
  is the factory's own, kept in a copy with the accounts, moved with no project.
- **The daemon stores it and acts on none of it.** Nothing in the daemon may read a group or a pin
  to decide anything (who reads a channel, what a workspace lists, who is told what). A group is not
  something a channel has. An id naming something gone or unreadable is not refused (a channel may
  come back from the Trash); the client skips it. Two things it does about the arrangement alone:
  it refuses a name (below), and it adds a project's new channel to a group (next).
- **A project's new channel goes where its owner keeps the project's other channels** (card 769):
  in the write that makes it (`talk::arranging`, filled by `people::arranged::followed`), every
  account whose arrangement has all of the project's other channels it may read (not archived) in
  one group has the new one put at that group's end, said to them as `arranged.kept`. Any door
  makes it so (`mw`, the client, a blueprint), seen or not. A private one is placed for those it is made with and changes nothing
  for anybody else; somebody let in later has it under its project. Not all together, or none of them in a
  group, it is listed under its project as before; taken out again (No group), it stays out. Only
  a channel made, not one moved to the project, and only for whoever may read it.
- **No two headings of the Channels panel are the same** (card 769, `headed` in
  `ui/src/channelgroups.ts`), whatever their capitals and spaces, worked out for each viewer from
  the channels listed for them and nothing else. A group made or called something else is refused
  the name of a project that has a channel listed for whoever asks (or Pinned or Archived, the
  panel's own), in the daemon (`people::arranged::misnamed`, told those names by the route, the
  first handing over included) and in the dialog, which stays with the sentence. A group kept under
  a name from before refuses no other change. A project named as a group is that group: its
  channels are listed in it after the group's own. Two projects of one name: the second says its
  id. A group named as the panel's own headings says `(group)`.
- **Private and open are not put together under one name** (the owner, card 769): where one of the
  two headings lists nothing but private channels for the viewer and the other does not, both stay,
  called what they were, and the private one has the lock and is read out as private (`HeadLock`).
  Who is not in the private channel has one heading, unmarked, and may call a group by the name;
  let in, they have both; out of it again, what they had. Nothing is renamed for anybody.
- A workspace is no heading of this panel, so one named as a project of it makes no second
  heading. Two workspaces never read the same (`called_so` in `workspaces`), made or renamed: each is
  listed to everybody who reads projects, so the refusal says nothing that is kept from anybody.
- Client: `ui/src/arrangedkept.ts` reads and follows, over plain functions in `ui/src/arranged.ts`;
  changes go one at a time from the account's current arrangement (`arrange`, over `InTurn`); of two
  events, the later `nth` wins. A change is drawn at once, and what is said of the account while
  changes are on their way (an answer, a reading, another page's event) is drawn with each of them
  made over it (`drawnOver`): drawn as it came, the answer to one took off the page every change
  asked after it until those were answered. `groups.mjs` holds the answers back to play it. The browser keeps a copy only to draw before reading, leaving out
  unlisted and gone channels (`copyOf`).
- What an older client kept in the browser (`client.channel.groups`, `client.side.lately` pins) is
  uploaded once, the first time the account's arrangement is read and only where the account has
  none (`/arranged/first`, so two windows at once keep the first), then removed from the browser. A
  page whose person may not change it changes it for that page only. `followed.mjs` checks it.
- A channel made from a group's menu (New channel…, for `channels:write`) uses the one channel
  dialog (`Ask` in `ui/src/app.tsx`, told the group by `madeInto` in `views/grouped.tsx`). Once made
  it is put at the group's end through the arrangement (`placed`), the group unfolds and it opens.
  One made in another workspace still goes in the group; messages about it are `madeSaid` in
  `ui/src/channelgroups.ts`.
- **Every group's head in the Channels panel has a ⋯ at its right** (card 1109; the owner: "a three dot icon to modify
  properties of this group (includes renaming and deleting) IF i have permission to do so"), shown as a row's are
  (`RowActs`: pointed at, or with the keyboard on the head, always under a finger), and only where it offers a line.
  A project's group offers what the project's own menu does with the project (`forProjectChannels` in
  `views/spaces.tsx`, its lines shared with `forProject`): New channel… for `channels:write`, made the project's in the
  one channel dialog (told by `madeFor`, which says it belongs there and asks no workspace), and for `projects:write`
  Rename…, Move to… (another workspace, or a new one) and Move to Trash…, which asks first what goes with it. A group of
  one's own offers New channel… and, for whoever may change what is kept with their account (`arranged:write`),
  Rename… and Remove group, which says its channels stay. `groupmenu.mjs` checks it.

## Pinned and Recents

- At the top of Resources: what is pinned, then what was recently opened (`Lately` in
  `ui/src/views/lately.tsx`). Pins are kept with the account; recents in the browser
  (`ui/src/latelykept.ts`, which hands both as one `Kept`). Both lists are functions of what was
  kept, what was read, and the panel's workspace (`ui/src/lately.ts`, with cases: `recentNow`,
  `pinnedNow`, `cleaned`, `heldStill`, `said`, `keptOf`).
- A thing is what opens as a tab, is of the factory's work, and is not always listed (`isThing`: a
  project page, board, table, library, mockups, files and a file, a project's behaviours or
  pipelines, something running).
  Activity, Measurements, Members and the Trash are fixed lines, not things; channels, the start
  page, settings and package pages are not things either.
- A line is the thing's mark and its tab title (`tabTitle`), with whose it is beside it only where
  two lines read the same.
- A thing becomes latest when somebody opens or shows it (`onOpened`, told by `openTab` and
  `select`), never when tabs are restored or a tab shows because another closed. The latest eight
  are listed; more are kept, since the list is per workspace.
- What is pinned is not also in Recents. Pin from a project's row menu or from a line of either
  list. Remove from Recents (`unlisted`) changes nothing else.
- **A pin of the newest** (card 1017) is a thing of its own kind (`{ kind: 'newest', project, name,
  by }`, kept as `/newest/<project>/<table>/<field>` among the account's pins, so the daemon checks
  it as the text every pin is and arrangements of before read as they did). It is pinned from a
  table's or library's Details, Pin part (`pinNewestLines` in `views/pagehead.tsx`, one line per
  date field). Which row it is, is read and never kept (`ui/src/newestread.ts`): one row, sorted by
  the date latest first (`?sort=<field>&down=1&limit=1`; rows with no date sort last), read once
  it is pinned and again as `/api/events` says a row of that table was added, changed or removed
  or the project's files were written (`touches` in `ui/src/newest.ts`). The line is that row's
  title (`tabTitle`), pressing it opens the row as the row opens anywhere (`openTab` hands a
  `newest` to `openNewest`), and one whose rows are refused (403/404) is passed over as gone
  (`refused` of `Known`).
- What is gone is not listed and is dropped from recents when a reading says so (a project
  forgotten, a table no longer declared, something running that names nothing). Pins are the
  account's and are skipped. One deleted from its own page is dropped at once (`forgot`,
  `forgetThing`). Something running is listed only once its project is known (`project` of `Known`
  in `ui/src/running.ts`).
- **The list holds still while the panel is hovered or has the keyboard** (`overPanel`,
  `heldStill`), so a pressed line does not jump from under the pointer. Only what can no longer be
  listed leaves meanwhile. A check reads either list with the pointer off the panel.
- Each line has its own container (`.lately-thing`), since checks find a project's tree by rows
  directly in the panel's list.
- Something new that opens as a tab is a case of `thingOf` and `projectOf` in `lately.ts`. Something
  new at the top of the panel that changes by itself holds still the same way. `lately.mjs` checks
  it.

## A project's outline

- What a project lists of its tables is read by `ui/src/tablesread.ts` (`refreshCollections`). A
  reading that fails is asked again three times, each after longer (`againAfter`), then at the next
  word the stream brings, and as the stream comes back; until one comes in, the project says under
  it that its tables could not be read, with Try again (`views/projecttree.tsx`). Before (card 689),
  a page that missed one reading lacked that project's tables until it was opened again.

- How a project's things are arranged in the side panel is its **outline**, kept by the factory for
  everybody who reads the project (`kernel::outline` for the plain values, the `outline` crate for
  the keeper, `ui/src/outline.ts` for the client).
- A thing is one line the panel draws for a project, keyed by its search-id suffix (`board`,
  `table:<name>`, `library:<name>`, `mockups:<name>`, `design`, `environments`, `pipelines`, `insights`,
  `blueprints`, `git`, `repo`, `entry:<path>` reserved for a file, and links: below). `insights`, a project's
  Insights guide (card 864, `views/insights.tsx`), is drawn only where its outline puts it, as a link is: its setup
  row and its New… put it there (`std/insights`). A folder is the outline's own: an id the
  factory gives (`f1`, never reused while kept), a name, and contents. It is on no disk.
- **It only says where a thing is shown.** Nothing a thing is known by changes, nothing moves on
  disk, and nothing in the daemon reads a folder to decide anything.
- It is kept in the factory's small durable state (`kernel::outline::NAMESPACE`, by project): taken
  into a copy (`folders::studio_copy::KEPT`), left in place when a project moves to its own journal, kept
  with a project in the Trash, gone with one deleted for good; a project made anew under the same id
  starts with none. A project nobody arranged has none and is drawn as before (`laidOut`).
- **It is changed by operations, never written back whole** (`make`, `put`, `rename`, `remove`,
  `restore`, `name`, `unlink`, `forget`; `POST /api/projects/{id}/outline`, `mw project outline`), by whoever holds
  `projects:write`, each one write emitting `project.arranged` (on `journal::HERE`), which carries
  no outline.
- It is read as the reader may see it (unreadable tables, libraries and mockups removed, folders
  kept), so writing back what somebody saw would lose the rest. Naming something the caller may not
  read is refused in the same words as something missing.
- Each operation carries `seen`: things drawn at the top that the outline does not name, in drawn
  order, so a position given by what was seen is the one meant. A terminal sends none.
- What an outline must satisfy (`checked`) and what each change does (`apply`) are one rule in Rust
  and in the client, checked against `ui/src/outlinecases.json` (kernel suite and
  `outline.test.ts`). Something new is a case there first. Unknown node keys are skipped and kept.
- Client: `ProjectTree` (`views/projecttree.tsx`) draws it, read when a project is listed and again
  on `project.arranged` (`ui/src/outlined.ts`); unnamed things are drawn after it in the usual
  order. Folders fold like everything else (`outlineFold`, in Expand all; `outlineFoldsGone`), and
  the panel's box finds a thing by its folder's name (`projectItem` built from `laidOut`). Something
  new a project lists is a key of `keysOf` and a case of `Thing`. `outlined.mjs` checks it.
- **Menus** (`views/outline.tsx`, for `projects:write` only, but for hiding a line, which is
  anybody's own: *A line's toggle and mark*): a project's row offers New… (Page…, below; Folder…,
  a dialog that refuses a name a sibling folder has; Table…), Rename…, and, where arranged, Forget
  the arrangement… behind a question. A folder line offers New…, Rename…, Move to… and Remove folder
  (no question; its contents take its place; Undo calls `restore`). A table's, a library's or mockups'
  line ends with Remove… (`views/tableremoved.tsx`, for whoever holds `projects:write`, `records:write`
  and `columns`), as a library's line does in the Pages panel (beside the wikis) and a table's settings
  (Remove table…): one question says what goes into the Trash with it and how it comes back; done, its
  tabs close and Moved to Trash is said with Undo; what the daemon refuses is said in the question.
  Other lines offer Move to…
  (`placesFor`: the top and each folder by depth, the current place marked; a folder is not offered
  itself or its contents; `indent` draws depth), and Rename… above it: a table's sets its title
  (`called.ts`), anything else's its shown name (below).
- **A thing may be shown as something else** (`name` of a thing node, set and cleared by the `name`
  operation; `mw project outline <id> --name board --to Roadmap`): for everybody reading the project,
  in the side panel (`usualOf` where unnamed), the page head and the tab title (`headWord` in
  `views/thingwas.tsx`), the project page's tiles and gear, and the panel's box. The page head shows
  what the thing is faintly beside it (`ThingWas`, `whatIs`: `Board · table board`). Nothing a
  blueprint, the CLI or the API reads by name changes: the key and the table are as they were. A
  table is refused (it has its title, so one name for people, not two). Blank clears it; Rename…
  saves the usual word as a clear. It is kept and hidden with its thing, so who may not read a thing
  never learns its name, and naming one they may not read is refused as missing. Something new that
  draws a project's thing by name takes it from `thingShown` (`ui/src/outlined.ts`).
- Each change goes through `changeOutline` (`ui/src/outlined.ts`), one at a time per project, drawn
  at once by the same `apply`, sent with `seenOf`. A line with a menu is in a `.nav-line`, so a
  check finds a line's button by `:scope > button.nav-item` or `:scope > .nav-line >
  button.nav-item`. `arranged-tree.mjs` checks the menus.
- **A link shows a channel or a page under a project without its being the project's** (card 810, the
  owner, 2026-12-02: "a page/channel shouldn't have to be owned by a particular project"). It is a
  thing of the outline, `link:channel:<id>` or `link:page:<id>` (a page of the factory's wikis; a
  library's page is its project's and is linked nowhere), put, carried and moved as anything is, and
  taken out only by `unlink` (Remove link on its menu, with Undo; `mw project outline <id> --link-to
  channel:<name> | page:<title> [--in <path>]`, `--unlink`). What it links to stays where it belongs
  (its workspace, its group, its wiki) and who may read it is as it was; nothing is added under the
  project but the line. It is never renamed: it is called what it links to is called (`name` of a
  link is refused).
- **Read as its reader may read what it links to** (`outline::Outlines::read`): a link to a private
  channel they are not in, or to a channel archived, a conversation, a page in the Trash or one they
  may not read, is left out of what they are handed, so that neither its id nor its name reaches them;
  it is kept, and handed again as it comes back. Naming one (to put, move before, or unlink) is
  refused in the words said of one that is not there. API suite `outlinelinks.rs`.
- **A link to what was deleted for good** (card 818; `outline::gone`): a channel or page that is
  not there for anybody and not in the Trash (emptied, deleted there, or deleted at once where the
  factory keeps nothing) names nothing anybody may read, so it is left out of what everybody is
  handed as before, and kept. Whoever may arrange the project (`projects:write`) is told it beside the
  outline (`gone` of `GET /api/projects/{id}/outline`, `Outlines::reading`: the links' keys alone,
  in the outline's order, nothing to name), and may `unlink` it, which is let through for a link the
  outline has to what is gone and for nothing else: a private, archived or trashed thing's link is
  refused when named as before, in the words of one that is not there. Plainer than dropping links
  as things go for good: those paths are several and below the outline, and a link left before is
  taken out the same way. The client lists each under *Linked here* on the project's page as *A
  channel deleted for good* (or page) with Remove link (`unlinkGone` in `outlined.ts`, asked of the
  daemon alone, since it is drawn nowhere in the side panel); the page reads the outline again as it
  opens and as `trash.gone` or `channel.removed` is heard. `mw project outline <id> --unlink
  link:channel:<id>` takes one out from a terminal.
- Client: `ui/src/outlinelinks.ts` (plain values, with tests) and `ui/src/linksheld.ts` (what is drawn
  of a project's links from its outline and the channels and pages the page has now; Listing's
  `links`, drawn in the outline's order and never seen unplaced). A channel the page did not have
  before, or a page it had and lost, has every project's outline read again, since the outline it was
  handed left that link out and nothing else says so. `views/outlinelinks.tsx` draws a link's line
  (`LinkLine`: the channel's `#` or lock, the page's own icon, its name, and a small link mark
  `.link-mark` after the name, in the panel's faint ink; it opens the channel or page as a tab where it
  is), the picker New… offers on a project's or folder's line (Link a channel…, Link a page…: what the
  reader may read and is not linked here yet, found by typing, Enter or the pointer choosing), Show in
  a project… on a channel's menu (`grouped.tsx`) and a page's (`wikitree.tsx`), and *Linked here* on
  the project's page, each marked as a link. The panel's box finds a link by what it links to is
  called. `outlinelinks.mjs` checks it.
- **A linked page folds the pages under it, and a leaf comes last** (card 1035, the owner, 2026-12-06:
  a wiki linked into a project was drawn flat, and a line with no `+` between lines with one read as
  confusing). A linked page that holds pages its reader may read (`pagesUnder` in `ui/src/wikis.ts`,
  `linkedPages` in `linksheld.ts`) has a toggle whose fold is the project's thing's (`thingFold`), and
  unfolds into `LinkedPages` (`wikitree.tsx`): the Pages panel's own `PageLine`s, each opening and
  folding as there; Expand all unfolds it. A channel, and a page with none under it, is a leaf with
  no toggle. In the usual order (`keysOf`) every line that unfolds comes first and the leaves last
  (Listing's `leaves`). An outline that names links alone at its top, as `mw project outline
  --link-to` or Link a page… at the top of a project nobody arranged leaves it (`linksAlone`), places
  nothing by hand and is drawn in that usual order; any other change to it first puts its links at
  the end in the order drawn, writing down what is drawn so that nothing moves (`sentAs`, used by
  `changeOutline`). An outline placed by hand is drawn exactly as placed.
- **A blueprint places a thing in a folder** with `outline.put` (as whoever applied it,
  `projects:write`): `things` into the folder `folder` names by path (`Insights/Runs`,
  case-insensitive), creating missing folders at the end (`kernel::outline::placed_in`); idempotent;
  one write (`Outlines::put_in`). Something new that arranges from a blueprint goes through it.
- **Carrying a line** (`views/outlinedrag.tsx`, handed to the tree as `useCarried`): every placeable
  line says what it is (`data-place` on its own row), and only its own line is grabbed, never a Repo
  file. Where it lands is one function of line boxes measured at the
  start and the pointer (`landing`); a keyboard step (Alt and arrows) is another (`stepped`); each
  lands by one `put` through `moveTo`. Nothing moves during a carry; a folded folder is landed in at
  its end without unfolding.
- **The carry belongs to a tree, not to the outline** (`views/treedrag.tsx`, `useTreeCarry`, over
  `ui/src/treedrag.ts` with cases: `landing`, `stepped`, `steppedRows`). It reads lines from the
  page (`data-place` on a line's own row, `data-outline` on a line that holds lines) and is handed
  what a landing does (`land`), and optionally `step` and `allows`. The Pages panel uses it for a
  wiki's pages (`views/wikitree.tsx`). Something else drawn as a tree whose lines are carried uses
  it the same way. `outlinedrag.mjs` checks it.
- **A page is made from the side panel** with New… then Page…, first, on a project or folder line (card 1110; the
  owner: "here we should be able to create a new page"; `views/newpage.tsx`, over `ui/src/newpage.ts`), for whoever
  may arrange the project and write records. It is the project's own: a document of its library where it has one
  (`docs` where it has several), made under the library's page as the Pages panel makes one; a page of its wiki
  (`topicsApi.make` with the project) where it has pages of its own and no library; and where it has neither, the
  page that begins its wiki. Its title is asked first, since a document's file is named by it, with one sentence
  under it that says which of the three it is, why, and where it is shown (`madeSaid`). Made, it is put in the
  folder the menu is of (a document by its file, `entry:<path>`, which the tree now draws as a line of its own,
  called by the document's title, that opens it; a wiki's page as `link:page:<id>`), the folder unfolded, and
  opened to be written. `newpage.mjs` checks it.
- **A table is made from the side panel** with New… then Table… on a project or folder line
  (`views/tablemade.tsx`, over `ui/src/tablemade.ts`), offered to whoever may write the project and
  holds `blueprints:run`. It applies `std/table` for the project as the caller under key
  `table-<name>` and puts the table in the folder asked; a stop between the two leaves it at the end
  of the list. Its dialog asks its name alone (and the environment, below): it is made as a table, and its
  views, laid out any way, are chosen after, as Notion's are (card 1087).
- A name the project already has a table of is refused before asking, by the daemon's slug rule
  (`slugOf`, `reader::expr::slug`), and again by the daemon: `std/table` passes `anew` to
  `collection.ensure`, which refuses a table something else declared. Something new that makes a
  table for somebody passes `anew`. Where the project runs under environments, the environment is
  asked. API suite `tablemade.rs` and `tablemade.mjs` check it.

- **A project that is not trusted** says so at the end of its row (`TrustMark`, `views/trusted.tsx`),
  outside its name's button and before its menu, whose room the row then keeps (`rowacts.css`): for
  whoever manages the factory it is a button that asks the same question as the gear of its page; for
  anybody else a plain mark whose words say who may trust it. The project's menu there offers Trust this
  project… or Stop trusting… to whoever may. One question for all three, drawn once (`TrustAsked`).
  `trustmark.mjs` checks it.

## Tables that name one another

- Tables whose records name each other's are drawn as one tree under their project, as Notion
  draws sub-pages (`ui/src/related.ts` with cases, `views/relatedtree.tsx`). Nothing is
  declared for it but the fields that name, and nothing on disk changes: each table keeps its
  own folder.
- **How the panel knows the tree.** Of the tables the panel lists (`listedOf` in the store: the
  libraries, and the other tables but the board, mockups, those that sit beside another and a
  project's settings kept as tables, its pipelines that fill among them: `sitsApart`), a
  table hangs under the table its first `record` or `records` field names (`upOf`). So each
  table is in one place: a day naming its week and its month by two fields is under the week. A
  table naming one the panel does not list (the board) is at the top as before; tables that name
  each other in a ring are each at the top. Any tables linked so are a tree: years, quarters,
  months, weeks and days (`examples/period-notes/period-notes.js`), or projects, milestones and
  tasks.
- A table that something hangs under is the tree's one line where the table's would be
  (`librariesOf` and `tablesOf` leave out the tables under it), its own outline key as before.
  It is called by the folder its tables' files are kept in together, where each is kept in a
  folder of its own inside one (`notes/years` … `notes/days`: Notes; `treeCalled`), else by its
  top table; what somebody named the line in the outline stands over both. Its name opens the
  top table; its arrow unfolds the top table's rows, and each row that a table hangs under folds
  into the rows of that table that name it (`naming`), down to rows nothing names. A row's name
  opens it (a document as its file, any other row in its form). At the tree's end, **Tables**
  folds the tree's tables themselves, each opened as its page.
- Rows are read the first time their level is unfolded (`rowsOf`, shared with the table view)
  and again as they change; Expand all leaves the tree's folds as they are, since unfolding one
  reads rows. Folds are kept as the panel's are (`nodeFold`: `related:<project>:<top>[:<id>]`).
- For whoever may write the table (`records:write` and what it `takes`; not one written only by
  what keeps it), a line has a `+` at its end, shown while the line is pointed at or has the
  keyboard: it writes a record of the table under it naming that row (`add` in `within.tsx`), its
  title written in a field in place (Enter writes it, Escape lets it be). The tree's own line's
  `+` writes a row of its top table.
- A table kept from the reader (`reads`) is not among the tables they are given, so nothing of
  it is drawn or read: to them the tree ends above it (API suite `related.rs`).
- A line deep in the tree has room for its name and little else: the day a row is of is said
  where it is pointed at. `notestree.mjs` checks the tree, its boxes and its `+`.

## Display names of projects and tables

- What everything else knows a project or table by never changes. A project's display name
  (`Project::name`; `id` is identity) is changed by `projects:write` (`Projects::rename`, `PATCH
  /api/projects/{id}` with `name`, `mw project rename`, Rename… on its row and page gear); refused
  if empty, over 80 letters, or another project's name in any case; one write emitting
  `project.renamed` (on `journal::HERE`), followed by every page (`store.ts`).
- A table may declare a display title (`title` of `collection.ensure`, kept in `studio::shown`).
  Whoever holds `projects:write` and may change the table may override it for everybody
  (`title_chosen`, `Collections::title`, `PUT`/`DELETE /api/collections/{project}/{name}/title`, `mw
  record title … |--usual`, Rename…). The override stands over what is declared and is carried when
  the table is declared again (`added::carry`); it emits `collection.titled`, taking what reading
  the table takes. Its name stays what `rows.read`, its address and `record_to` use.
- The client shows a table by `tableCalled` (`ui/src/called.ts`, its refusal rules matched with the
  daemon's). A board, library, mockups, Repo and Environments keep their fixed words and cannot be
  renamed.
- A table may also declare `description` (drawn at the foot of its head), and a field may say where
  it is among the fields a record is called by (`calls`), which `knownBy` uses before `title`. A row
  count uses the table's display name's last word, pluralised (`rowWords` in `ui/src/sits.ts`).

## Folds and Collapse/Expand all

- Everything the Resources panel lists folds. Parts are under headings in a fixed order: Pinned,
  Recents, Projects, Factory (`SECTIONS`; `Section` in `ui/src/views/navtree.tsx`).
  Pinned and Recents are drawn only when non-empty. What runs in a project is its Blueprints line
  (*A project's Blueprints page*, below), which unfolds into the blueprints it runs; the Blueprints part and a project's
  Blueprints fold are gone, and what a browser kept of their folds is dropped as it is read
  (`BLUEPRINTS_BEFORE`).
- In a browser that kept nothing, Projects and Factory start unfolded; everything under
  them, and Pinned and Recents, start folded.
- The browser keeps only what was turned from how a fold starts (`turned`, `client.turned`; names in
  `ui/src/folds.ts`: `SECTIONS`, `projectFold`). For the two parts that start unfolded, the name
  records that it was folded (`section:<part>:folded`, `STARTS_UNFOLDED`, `startsUnfolded`); for
  everything else, that it was unfolded. Code that unfolds a part for somebody hands it to
  `unfoldedAll`, never adds its name. Old names that no longer mean anything are dropped as they are
  read (`turnedNow`); a fold that is taken away is removed too.
- A project's name opens its page and unfolds it (`openedByName`); pressing it again does not fold
  it (its arrow does). One that lists nothing is only opened; its toggle unfolds it to say Nothing
  inside. Repo and Members under Factory open their page only. Opening a channel
  unfolds nothing.
- At the panel's head, Collapse all forgets every fold of that panel (`foldedAll`; the other panels'
  folds are kept) and Expand all unfolds every fold of what was read (`resourcesFolds`; drawn by
  `views/folding.tsx`): the parts, each listed project, a project's files only where its folder
  was already looked at on this page (`hasLooked`), and a thing's rows (or a project's
  environments, pipelines, blueprints and branches) only where they were read on this page and are some
  (`thingsUnfolded`, `heldRead`); a line that holds nothing stays folded, and so does a line its
  reader hid. It asks the daemon for nothing. A project's environments are read as it is
  listed, so Expand all unfolds them wherever there are any.
- The panel's search box holds open a part where it finds something (`held`); emptied, folds are as
  they were.
- **The Channels panel folds the same way** (`CHANNELS` in `folds.ts`, `views/grouped.tsx`): its
  branches (pinned, each group, each project's channels, archived) start folded, as does each
  channel's own fold; under a channel its people, agents and bots start unfolded. A folded branch
  shows how many unread wait under it; the archived branch shows how many it holds. Collapse all
  folds every branch and channel; Expand all unfolds every listed branch and channel with its
  members (`channelsUnfolded`, of `channelsDrawn`).
- **A blind council's seat channels hang under the council** (card 1334; follows Notion, which
  nests a page under its parent): under a channel's Councils, each council's line is followed by a
  `.tree.seat-channels` of the channels kept to the reader that are its seat channels
  (`seatChannelsOf` in `ui/src/seatchannels.ts`: kept, of the channel's project, called
  `@<council> in #<channel> · <agent>`, as `std/council-session` names them), each a row by its
  agent with its lock, opening the channel as a tab (`SeatChannels` in `app.tsx`). They are left
  out of the channels in no group (`seatChannelIds` in `channelsListed`, `views/grouped.tsx`), so
  they are not drawn twice; one the reader pinned or put in a group of their own stays where they
  put it. They fold with the Councils fold; they are not found by the panel's box. Nothing is
  read for them: they are channels the page has. `councilseats.mjs` checks it.
- A group just made is unfolded so a channel dropped in is visible; a missing group's fold is
  dropped once groups are read (`groupFoldsGone`), since group ids are reused. Folds are per window,
  not per account.
- **A check unfolds as a person would**: `unfoldAll` in `ui/scripts/folded.mjs` presses Expand all
  (twice, once more after the blueprints list), called by every check's `side(page, 'Resources')`;
  `unfoldChannels` likewise for Channels; `unfold` presses one arrow only if it is folded. Never
  press a fold's arrow to open it without checking it is closed. `folding.mjs` checks both panels.
- **Each panel is one tree**: what is under a heading hangs from the heading's arrow (`Section`
  draws it as `.tree`, with `under` for extra behaviour, as for Recents). All levels use one drawing
  of the lines in `folding.css` (`.tree`): every row's mark sits `--mark-in` from the row's left, a
  line runs down from its middle and across at `--row-half`, and each level is the same step in,
  shrinking when the panel is dragged narrow (`--mark-in`, `--tree-in`, from `--side-width` on
  `.sidebar`). So what is under a heading is `.nav > .tree > …`; a check finds a project by `:scope
  > .tree > [data-project]`. Something new that folds draws its mark where the others do.
  `joined.mjs` checks it. A fold's mark is `Twist` (`ui/src/ui.tsx`), in a square of 14 pixels that
  the tree's lines run to: by default a box with a plus while folded and a minus while unfolded
  (the owner, 2026-11-30: boxes are the usual, chevrons a person's choice); where the reader chose
  chevrons in System (*Tree folds*, `folds` of their appearance, worn as `data-folds` on the page
  and before anything is drawn by `index.html`), a chevron pointing at the name while folded and
  turned down while unfolded, as Notion's. Both are drawn and the page's mark says which shows, so
  nothing is drawn again as the choice changes; every tree of the panels draws it. A wiki's page
  draws its box, then its icon; with chevrons, a page that holds pages draws its icon in that
  square and the chevron over it while its row is pointed at (`inbox.md`, *A page's icon*).

## A line's toggle and mark

- **Every line of a project's tree in Resources has a toggle and a mark**, each in a column of its
  own, then its name (`Line` in `views/navtree.tsx`, what each line is in `ui/src/linemarks.ts` with
  cases), as every page of Notion's sidebar has: a project, a folder of its outline, a folder of
  projects on the disk, each thing a project lists (Board, a table, a library, mockups, Design
  where it has `design/tokens.json`, Environments, Pipelines, Blueprints, Git, Repo), a folder of its files, a tree of tables and its
  rows, and the Factory's lines.
- The line showing (`.nav-row.current`, a line's `aria-current`) is the client's grey of a thing chosen
  (`--bg3`, as a chosen line of a list is), and so is the rail's sliding mark (the words' colour): never the
  accent, which the owner keeps out of the chrome but for the notification dot (card 809; the bell's until card 1255).
- A mark is a letter its tab is drawn with too (`MARKS`), or one of the client's drawn signs where a
  letter says the wrong thing: Pipelines is `signs.pipeline` (two steps joined by the way work goes
  from one to the next, card 809; it was ▶, which read as Play), on its line, its tab, its page's
  head and the project page's list.
- A line that can hold anything folds, whether or not it holds anything now; unfolded with nothing
  in it, it says **Nothing inside** in the panel's quiet note (`NOTHING_INSIDE`), where the mark of
  what would be in it would stand. A library unfolds into its pages, as the Pages panel draws them
  (`LibraryPages` in `views/wikitree.tsx`, card 734), wherever it is placed among the pages (`pagesUnder`). A board and a table unfold into their views (card 929;
  the owner, 2026-12-04, of a table that unfolded into hundreds of rows; `viewlines.ts` with its cases,
  `views/viewrows.tsx`): the views its page offers, in its order, each a line with its layout's mark and
  its name, which opens the table on that view (`showView`) and unfolds into its rows. A view's rows are
  read in that view: the daemon holds the window to its filter, and the panel asks it in the view's sorts
  as its page does (`sortsOf`), a window of `FIRST_ROWS`, `More…` at the end reading the next one, read the
  first time it is unfolded and again, as many as are shown, as the table's records change; a view with
  none says **No rows in this view**. A table with one view has its rows straight under it, as Notion's
  sidebar lists a database with one view: a line saying only the one way it is laid out would be a level
  that tells nothing; empty, it says **Nothing inside**. Mockups unfold into their first rows
  (`views/thingrows.tsx`, `More…` opening their page). A row opens as it does elsewhere (a card on its
  board, a document as its file, any other row its form over its table). What is unfolded is kept as any
  line's fold is (`turned`, a view's under its table's key and its name). The Repo unfolds into its
  files, read as before. `viewtree.mjs` checks it.
- **Environments, Pipelines, Blueprints and Git unfold into what the project holds of each** (`views/inside.tsx`,
  what each line says in `ui/src/inside.ts` with cases), read the first time the line is unfolded and
  followed while it is, each by the module its page reads by: the environments (`envsheld.ts`,
  `followEnvironments`: again as something is applied in the project and as a run or instance they
  name ends), each saying how it stands from its *Last run* (`deployed`, `deploying`, `failing`, `ran`,
  `running`, `not run`), the page's whole sentence its title, pressed opening it on the Environments
  page; its pipelines (`pipelinesheld.ts`, shared with the Pipelines page: what its triggers' rows
  name and its own blueprints, and each one's latest runs, again as a run of the project begins or
  ends and as a triggers row changes), each saying how its newest run went (`succeeded`, `failed`,
  `running`, `never run`), pressed opening the Pipelines page with its row marked and in view
  (`showPipeline`, `pipelineAsked`); the blueprints it runs (`blueprintsheld.ts`, shared with the Blueprints page), each saying
  whether it runs and as how many processes, pressed opening its details in the drawer beside that
  page (`openBlueprint`); its own branches (`githeld.ts`, `GET /api/projects/{id}/git` as the Git
  page reads it, followed by `project.git.changed`), the one the folder is on first with `here` and
  how it stands against what it follows (`↑2 ↓1`), pressed opening the Git page listing that
  branch's commits (`showGit(project, 'commits', refname)`). A remote's branches are on the Git page.
  Each shows a window of `FIRST_ROWS`, the last line opening the page. **Nothing inside** is said only
  where the project has none (a repository with nothing committed has no branch).
- **A line can be hidden from a project's tree by whoever reads it** (`Hide from this project's
  tree` on any thing's ⋯, which every reader has, `hideLine`), kept with their arrangement
  (`hidden`, `hide` in `arrangedkept.ts`, `withHidden` in `arranged.ts`) and so in every window they
  sign in to; never the outline, which is everybody's. A toast offers Undo; **Show the hidden line**
  (or **Show N hidden lines**) on the project's menu brings them all back (`shownLine`,
  `showHidden`). A hidden line is left out of what is laid out (`ProjectTree`) and out of Expand
  all, so it comes back as its fold was left. Something new drawn as a thing of a project is hidden
  by its outline key the same way.
- A line nothing can be in (a file, a row nothing names, Activity) has no toggle and keeps its
  room (`span.nav-twist`), so that every mark and every name stands under those of the lines over
  it; the tree's line across stops where a toggle would be.
- A line with no mark of its own is drawn with its kind's (`MARKS`), the letter its tab is drawn
  with: a project the product's mark (a project has no picture of its own; its tab is drawn with
  the same), a folder a drawn folder (`signs.folder`), a table `▥`, a file `≡`, a row `▭`.
- A thing's fold is kept as `project:<id>:thing:<key>` (`thingFold`; the Repo's keeps
  `project:<id>:repo`), Resources' as the other folds are. Right (or l) on a line that has the
  keyboard unfolds it, and Left (or h) folds it, or on one folded goes up to the line it is under:
  every panel's tree is gone through by keys (`treekeys.ts`, *Keys everywhere* in `client.md`);
  with Alt they are a carry's.
- The toggle's column is `--mark-in` plus a toggle and a gap wide (`.nav-row.marked` in
  `folding.css`), giving way as the panel is dragged narrow; on a phone it is finger-wide, drawn back
  as the arrows above it are (`phone.css`). Something new drawn under a project is a `Line`.
  `marked.mjs` checks it by boxes.

## Workspaces in the side panel

- The side panel shows one workspace at a time, the reader's own choice. It is shown and chosen in a
  strip at the foot of both workspace panels (`SpaceFoot` in `ui/src/views/chosen.tsx`, one choice
  for both, fixed while lists scroll). There is no "everything" choice, and the workspace is no row
  among the projects.
- Its projects are listed directly (`listed` in `ui/src/workspaces.ts`); its channels are its own
  under no heading, then its projects' under each project (`gathered`). What belongs to another
  workspace is left out and counted.
- A project no workspace names (its placement not yet read) is listed under the usual workspace,
  where the daemon puts it: one function, `spaceOf`, with `usualOf` for which is usual (what the
  daemon says, else the first made). A channel uses `spaceOfChannel`: its project's workspace, else
  the one it belongs to, else the usual one; `choiceOf`, `holdsChannel`, `belongsTo` and `spaceNear`
  go through it.
- Until workspaces are read, lists are held to nothing. Which factory this is shows in the tab
  title, the phone's top bar and Settings, never on a panel head (`views/where.tsx`).
- A reading of the workspaces that never came back (dropped on its way, as a browser drops what is
  in flight when the network changes) or that the daemon could not answer is asked again by itself
  three times, each after longer, then at the next word the stream brings (`readWorkspaces`;
  `spacesAgainAfter` and `readAgainAfter` with their cases in `workspaces.test.ts`); one refused is
  not. Asked again only when the stream came back, a reading dropped after the stream was up left
  the foot with no workspace to choose until the page was opened again (card 429).
- The choice is kept in the browser under the signed-in account by workspace id
  (`ui/src/chosen.ts`). **No route is told which workspace somebody is looking at.** What a list
  shows is a function of what was read and the choice (`Held`: `holdsProject`, `choiceOf`,
  `holdsChannel`; `standing`; `unseen` and `waitingIn` for unread counts; cases in
  `workspaces.test.ts`).
- If the chosen workspace is gone, the panel takes the workspace of the tab showing in the last-used
  group (`spaceNear`), else the usual one. On load with nothing chosen, see `beginAt` in
  `client.md`. The result is kept once everything is read (`spacesRead`, `entered` in the store).
  Whatever chooses a workspace the page may not have read yet reads first (`readWorkspaces`).
- Choosing switches the open tab set (see `client.md`) and changes nothing else: no fold, group or
  pin; opening something of another workspace does not move the panel. Pinned or grouped channels
  follow the same rule (`arrangedOf` in `ui/src/channelgroups.ts`); a group with all its channels
  hidden is not drawn.
- Unread counts in channels the panel leaves out are not shown on the strip (the owner moved them,
  card 706): the inbox's place on the rail says them (its grey dot, and its name), and the inbox
  has a line at its list's head per workspace where any wait (`elsewhere` in `ui/src/chosen.ts`,
  `elsewhereOf` in `ui/src/elsewhere.ts`, `views/inbox.tsx`; the notifications' panel's until card
  1307, the bell's at the top right before card 1255), the most first, which shows that
  workspace. Each workspace in
  the menu shows its count too.
- The foot's menu is `RowMenu` (`views/rowmenu.tsx`, from `views/grouped.tsx`, handed `up`, `wide`,
  `label`, `from`): floats, opens upward, takes the keyboard when opened from a focusable control
  (arrows, Home, End; Escape gives it back), and is closed by pressing the strip again. It lists
  what existed when opened, so a check waits for a new workspace to be read before looking for it.
- The menu reads top down (`offered` in `views/chosen.tsx`): the current workspace with how many
  workspaces there are, who is signed in, the workspaces, New workspace (`forSpace` in `views/spaces.tsx`), then
  set apart System (opens System at its Workspace section: `showSettings`, `/system/workspace`), Invite members only
  for somebody who may invite (`can_invite`), and Log out (`signOut`).
- System has a Workspace section for the panel's workspace (`views/spacesettings.tsx`, first of the
  Workspace group in System's list, card 984): its name is a field saved on Enter or blur, sent once and only if changed, with the
  daemon's refusal shown under it, following terminal renames while not being edited. Removal is at
  the foot of that section (`SpaceRemoval`, Remove this workspace), only while another workspace
  exists. Both need `projects:write`; others see the name as text. The removal question
  (`RemoveSpace`) asks where the contents go (other workspaces, the usual one first), always sends
  that, and keeps its button closed until the workspace's name is typed exactly (`removeClosed`,
  with cases). That confirmation is the client's only: `mw workspace remove` and the route take an
  id.
- **Moving something from its row is one line, `Move to…`.** It opens a submenu: for a project each
  workspace (current marked) and New workspace, never "none"; for a channel (`belongsItem` in
  `views/spaces.tsx`) each workspace and then, under a heading, each project. Lines and questions
  are plain functions with cases (`ui/src/moveto.ts`: `projectPlaces`, `channelPlaces`,
  `projectQuestion`, `channelQuestion`). Choosing asks a question (`MoveTo`) that names the thing
  and the destination and says nobody is let in or kept out; the daemon's refusal is shown in it.
  Needs `projects:write` (project) or `channels:write` (channel). Channel groups are the reader's
  arrangement, not moves, and stay as menu lines.
- **A submenu is a capability of any `RowMenu`** (`sub` of `Offered`): it says so (`aria-haspopup`,
  an end mark), opens on hover, press, tap, Enter or Right (the last two move focus into it); Left
  and Escape close it and return focus, leaving the menu open (that Escape is heard before anything
  else). Placed by `besideAt` (`ui/src/submenu.ts`, with cases): right of the menu if room, else
  left, first line level with its opener, moved up to fit, and over the menu where neither side
  fits. It floats, moves nothing, is placed before it is drawn, and survives the pointer crossing
  other lines on its way (`towards`). `movedto.mjs` (run by `spaces.mjs`) checks it.
- **Projects are listed as their folders are arranged on the disk** (`ui/src/foldered.ts`, with
  cases; `views/foldered.tsx`): the factory follows how a person arranges their files. Projects whose
  folders sit in a folder of the factory's place for projects (`<data>/projects/black-friday/<id>`,
  by `mw project move` or Move folder…) are listed under a line named after that folder, and a folder
  in a folder is a line in a line. A project directly in that place, or anywhere else on the device
  (a checkout taken up with `--path`), is at the top as it always was. Where that place is comes
  with the projects (`projects_folder` of `GET /api/projects`, to whoever reads their paths, in the
  form the factory writes its own projects' paths in); `foldersOf` reads paths with either slash, in
  any case on Windows, and in the long form. Until it is read (or from a daemon from before)
  nothing is grouped.
- A folder with one project in it is still a folder, as a file manager and Notion draw one: somebody
  made it, and a second project moved in does not make the first jump. A folder stands where the
  first project listed in it would have stood; what is in it is in the order they are listed. Only
  the panel workspace's projects are in it, so one folder may be drawn in two workspaces.
- **A folder's line is no project**: its arrow and its name both fold it (no page, no menu, no
  `data-project`; `data-folder` with its path under the place, `a/b`). It starts folded and is
  kept as the panel's folds are (`projectsFolderFold`, `projects:folder:<path>`, Resources'; Collapse
  all forgets it, Expand all unfolds every folder drawn: `resourcesFolds` takes them). The panel's
  box finds a folder by its name (shown as it was left) and carries its name to what is in it, so a
  project found by its own name holds its folder open (`placedItems`, `ofFolder`). A project moved
  (`project.moved`) is read again and drawn where its folder is now.
- **A project's own place wins over its folder** (card 1476; `placed` in `foldered.ts`,
  `views/projectplaced.tsx`): one put under another is a line at the end of that project's line, and
  one in a group is under a folder line named so (`data-group`), for everybody. Set by dragging its
  row onto a project's or a group's, or by Move to… on its menu (At the top, the groups, New group…,
  Under a project). One whose parent is not listed here is at the top.
- In a workspace's own arrangement such projects leave where they were arranged, and groups are drawn
  after it. Dropped on a place of that arrangement, a project is taken out of the other
  (`takenOut`). `projectplaced.mjs` checks both.
- **How what a person arranged fits**: nothing in the panel orders projects by hand; what a person
  arranges is a project's outline (folders of things under one project, kept for everybody), what
  is pinned and recent, workspaces, and channel groups. None of it is changed by folders on the disk:
  a project in a folder keeps its outline, its pin and its workspace, and its own fold. A folder on
  the disk is not an outline folder and is made, renamed and emptied only by moving folders.
  `foldered.mjs` checks it.
- A new side panel list of projects or channels is handed `held` and counts what it leaves out with
  `unseen`. Something added from the panel is offered the workspace showing: the channel dialog asks
  the workspace above the name (never "none"), caret in the name; the project dialog asks none and
  makes it in the panel's workspace, said in its head (`madeIn` in `views/newproject.tsx`); a
  terminal can say one (`project create --workspace`).
- The factory's blueprints are not held to the workspace; the Factory's lines are always listed.
  Tabs that no longer exist are dropped from what a browser kept (`TAKEN_OUT` in
  `ui/src/tabskept.ts`, `tabsOf` in `ui/src/context.ts`).

## Activity's Processes and the conductors

- Wherever a person sees one, a blueprint at work is a **process** (card 858): Activity's tab
  Processes, `/api/processes`, `mw processes`. The code's own names say process too since card
  902's R1a (`ProcessInfo`, `ProcessFilter`, `runs::processes`, the engine's `processes`); what is
  stored, heard or on the wire still says `instance` until R1w and R1b: the tab kind `instance`,
  its address `/instance/<id>` (which `kernel::paths::RESERVED` holds with the client's
  `RESERVED`), the event topics `instance.*`, the table `instances`, the JSON keys `instances` and
  `instance`, `InstanceStatus`, and the two column lists the SQL names (`INSTANCE_COLUMNS`).
  "Programs" is what the agents' own programs are called, so that a process is always a blueprint
  at work.
- **Processes is one table** (`views/processes.tsx` over `ui/src/processrows.ts`, a list of
  *Lists that are no table* in `client-tables.md`, its views kept in this browser under `@` and
  `@processes`): filter, sort, gather, Chart, Graph and saved views as any table. Its columns are
  Name (what the process is called for what it does: what its blueprint says, the API's
  `process_name`, card 901; a conductor as it is named), Does (for a pipeline's process, what the
  pipeline does as its project's Pipelines page says it: `build.ran → Build times`, `as main moves
  → gates`, joined from the same rows by `withPipelines`, read by `views/pipelinesread.ts` for the
  projects whose keepers are listed), Blueprint, Status (a choice in its colours: failed red, active green), Decided, Note, Labels, Key,
  Project (none where it is of one project), Environment, Looked after by, Under (hidden, the
  relation the Graph draws), Holds, Updated and a Details… button; Note, Decided and Does are no column
  until a row says something in them. Its first views are **Processes**, All processes and **Pipelines**, held to
  the label `pipeline`. A **keeper** (labelled `keeper`: `std/fills`, `std/pipeline`) is out of the
  way in every view but All processes, what it started set under its project's conductor
  (`aside`), unless it failed, when it is always shown, its note red; views this browser kept from
  before are offered Processes once (`offerOnce`). Each colours the note's cell red where the process failed and amber where
  it went on past what it says (`NOTE_COLOURS`, the view's own colours).
- **A row's Open peeks at what it names in the drawer** (card 1103, `views/rowpeek.tsx`, as a library's documents are,
  card 872): a process's Open (and its title pressed) in Processes and on a project's Pipelines page, and a run of
  Recent runs pressed, open its page in the drawer (`InstanceView`, `PipelineRun`), Activity staying the tab and the
  row marked; the drawer's head offers Open in new tab; Down and Up, where nothing written in has the keyboard, take it
  to the row after or before; Ctrl or Cmd, or the middle button, open it as it opened before (`placeFrom`: in a
  table's place where it was pressed there, else a tab of its own); on a phone it is opened as its page. A conductor's
  Open reads about it in the drawer, as it did.
- **Its card reaches the window's foot** (card 1104, `.activity-filled` in `activity.css`): while Processes shows the
  page is as tall as the window, the card takes what is left under the head and its table scrolls inside it, its
  count and page controls held at its bottom (sticky in the table's foot). A window too short for that (under 560 px
  tall) keeps the card as it was, at most 72% of the window.
- **The tree is rooted at the factory's conductor** (`rooted`, `underOf` in `ui/src/conductors.ts`,
  with cases): under it each project's conductor and what was applied for no project; under a
  project's conductor what it looks after, and what of the project nothing looks after (so that
  there is one root); under each, what it started (`parent`), which stands over who looks after it.
  Of several conductors of a place the live one is its conductor. Narrowed to a project, the
  factory's conductor is not read, and that project's conductor is the root. The rows are handed in
  the tree's order, and the one table view sets each in under the row it is under where the view is
  neither sorted nor gathered (`under` of `Laid`, `depthsOf` in `ui/src/rowtree.ts` with cases:
  under the nearest row above that the view shows; `data-depth` and `grid-nested` on the title cell).
- **What was decided** of a failure is said in words (`decidedSaid`): `failed; told`, `failed on its
  first run` (decided `nothing` with no newer process of its project under its key),
  `failed; a newer one stands in its place`, `failed; not decided yet` (looked after, nothing
  decided), `failed before it was looked after` (no conductor looks after it). A child's failure is
  what started it's to look after, and says nothing.
- **Labels**: a blueprint says in its meta the labels its processes carry (`std/fill`,
  `std/connect`, `std/synced`: `pipeline`, a process that is one pipeline's; `std/fills`,
  `std/pipeline`: `keeper`; `std/conductor`: `conductor`). A command pipeline's runs carry no label
  of their blueprint's; the client labels the latest run of each `pipeline` where it says it, on
  the project's page and in Activity alike (`labelled` in `pipelineprocesses.ts`). A
  process's details in the drawer (Details… of its row, Details of its page) show them as tags,
  each with Remove, and add one by its word (`labelWord`: lowercase letters, digits and `-`), for
  whoever holds `blueprints:run` (`views/processlabels.tsx`, `PUT /api/processes/{id}/labels`); one of
  its blueprint's may be removed from this process and given back by adding it. The list follows
  `instance.labelled`.
- A row opens the process in the page's place; a conductor's row opens its page.
- What a list's rows are called comes to its plural by `many` of `util.ts` wherever a table says how
  many (`3 of 12 processes`, not `processs`).
- Activity reads once and again on `instance.*`, `process.*` and runs, never on a timer. Its Log
  says what the conductors did and what was done to a process's labels beside what the factory
  says of itself (`CONDUCTED`, `conductedLine`): Looked after (`process.adopted`), A failure told
  (`process.told`), A failure's word owed (`process.unsaid`), A failure let be (`process.let_be`), Taken over (`process.taken_over`) and
  Labelled (`instance.labelled`, with who), each process by its name (`WithRunning`).
- **A project's Pipelines page is its Processes** (card 858, `views/pipelines.tsx` over
  `pipelineprocesses.ts`): one table of the project's processes, its first views **Pipelines** (held
  to the label `pipeline`) and **All processes**; nothing is folded under it. A pipeline (a contract
  that fills, a name its triggers say, a file being connected; `pipelinerows.ts`, each saying what
  it does, with no kind beside, the owner's word of 2026-12-04) is said on the row
  of the process that runs it (a fill's `instance`, a connect's own, the latest root process of a
  blueprint its triggers run), and keeps its pipeline's id (`fill:<name>`, `runs:<name>`) so that it
  is found as it was before it ran; one nothing has run yet is a row of its own, labelled a
  pipeline. What it says of each (its source, reads and refused, its contract's version, today's
  tallies, when it syncs) is read from `/api/fills`, `/api/pipelines/ran`, the triggers table and
  `/api/connect` beside `/api/processes`. Pipelines hides what only a process says (its key, what
  looks after it, what it holds), All processes what only a pipeline says. A view held to the
  label calls its rows pipelines; with none, the page says No pipelines yet (its conductor is no
  pipeline). A view added begins with no filter, as Notion's does. A pipeline's row opens its
  drawer, a file being connected where it is approved, any other process as Activity opens it.
  Its head's buttons stay where they are: card 883 (link, pin and gear only, the rest in the gear's
  settings) is for the client's queue.
- **A conductor's page** (`views/conductor.tsx`, `ConductorSeen`) is how a conductor is read about
  (`readAbout` with `conductor:<project>` or `conductor:@`, in the drawer; `showConductor` from a
  channel's Tools panel, What it looks after… on the bot): from the Bots tab's Conductors (the
  factory's first, read from `GET /api/conductors`, then each project's, each saying how much it
  looks after) and from a conductor's row in Processes. It says its name, the channels it speaks in,
  its process and **Apply again** (`POST /api/conductors/{project}/apply`, for `blueprints:run`);
  What it looks after, each with how it stands and what was decided; What nothing looks after,
  where anything; Undecided (normally nothing); Failed on its first run and Failed before it was
  looked after, each with `mw apply --process <id>` to copy, which applies it again as whoever runs
  it; and What it did lately, the factory's bot's history held to its project (`doneBy`: a record of
  the project, or said in a channel of it; the factory's, what is of no project). It reads
  `GET /api/conductors/{project}` once and again on `process.*` and `instance.*` of its project,
  never on a timer.
- `processes.mjs`, `conductor.mjs`, `noted.mjs` and `bots.mjs` check them.

## Activity, Measurements and Agents narrowed

- These three pages (the agents being the Members page's Agents tab, whose choice is in the page's
  head while that tab shows) are of the panel's workspace, and each head has the same choice within it
  (`Narrow` in `ui/src/views/narrow.tsx`): the whole workspace by name (the default), each of its
  projects under a heading, and last, set apart, All workspaces (everything in the factory,
  including what was applied for no project and the factory's own log and figures). A project of
  another workspace is no line; choose that workspace at the foot instead.
- Each page is of the workspace whose tab set it is in; if it is the showing tab in both, it follows
  the panel.
- The choice is the reader's, kept in the browser per workspace (`ui/src/narrowed.ts`,
  `client.factory.shown:<actor>`). Plain functions with cases in `ui/src/narrowing.ts`: `shownBy`,
  `settled`, `cleaned`, `lines`, `fromBefore` (an older single-project choice is read once as its
  project's workspace's choice, then removed).
- Until workspaces are read, the pages read nothing (`waiting`); if they cannot be read
  (`spacesAsked`), everything is shown. All workspaces is a line only where it shows more (`more` of
  `Narrow`; `leftOut` in `ui/src/agentbands.ts`); with one line, nothing is drawn.
- `narrowTo(project)` in the store (from a project's page or gear) chooses the project and moves the
  panel to its workspace if needed: the one place opening something moves the panel. It narrows
  first and then opens, so the page opens in the right tab set; keep that order.
- **The address says a project chosen** (card 799): `/activity?project=shop`, `/measurements?project=shop`
  (`Shown.project` in `tab.ts`, said by `shownNow` in `address.ts` from `narrowed.ts`'s `shown`, and
  `narrowTo` when an address is opened by `show`). A tab of the browser's own opened by Ctrl, Cmd or the
  middle button on a line that narrows (`Activity of Shop` in a table's Details: `data-narrowed`, read
  by `openApart`), and a reload of it, are of that project, though the press never ran the line's own
  `narrowTo` and nothing the browser kept says so. The window's middle button narrows likewise
  (`views/sametab.tsx`). With no `?project=` the choice is what was kept, as before: the whole
  workspace and All workspaces are not said.
- **Nothing in the daemon learns which workspace somebody is looking at, and no route takes a
  workspace** but the graph's (`GET /api/workspaces/{id}/graph`, whose wikis may be the workspace's own and no
  project's: *A workspace's graph* in `client.md`) and Activity's History (`GET /api/history?workspace=`,
  for the same reason: a page of the workspace's is no project's; `whereOf` in `ui/src/histories.ts`
  asks by the one project chosen, else by the workspace, else for everything). Pages ask by projects. Agents are read whole and held to the page's projects
  (`banded`; the factory's own only under All workspaces). Activity asks with `project` repeated
  (`?project=a&project=b`, `named` in `crates/api/src/routes/work.rs`); measurements with the label
  repeated (`labels=project:a,project:b`, `carries` in `crates/journal/src/metrics.rs`). A workspace
  with no project asks for nothing. Permissions are as for one project (API suite `several.rs`,
  journal suite `labelled.rs`).
- A late answer for a previous choice is not drawn (`asked`); measurements mark whose they are
  (`data-of`), which checks wait for. Something new on these pages read by project is handed the
  project list (`only` of `shown`). A check about what is nobody's chooses All workspaces first.
  `narrowed.mjs` checks it.

## The foot, and what Help said (System › Version)

- The foot (`SpaceFoot`) holds the workspace alone; before workspaces are read it says nothing.
- **The ? that stood at the top right is System › Version** (card 1116; it was there from card 706,
  where Split was): `ui/src/views/versionpanel.tsx`, a section of System (`views/settings.tsx`)
  in a group of its own. It shows what the About page's Technical tab shows (`Technical` of
  `views/about.tsx`: version, the commit a nightly says after its `+`, client build, where it runs,
  the system, the data folder, the extensions installed and whether each came with this version,
  what to say in a report), then What's new (the latest releases, View all releases) and the guides
  (the Setup Guide, each public guide opening the About page at it, and the support link where one
  is written). The program's mark is the rail's last item, under System's gear, and opens the About
  page, with its name as its tip (card 1295; at the rail's top over Channels from card 1255; at the top right, beside the
  bell, from card 1020);
  what the bell listed is lines of the inbox (card 1307, `inbox.md`). The palette's Open System at Version (`system.version`) opens it.
- The support address is written by whoever builds the product in `brand.toml` (`support`, the one
  key that may be empty: `OPTIONAL` in the `brand` crate's build script, `brand::SUPPORT`, sent as
  `support` of `/api/meta`). Left empty, as in this repository, no such line is drawn and no address
  of anybody's appears in the application. What may be drawn is decided by `supportLink`
  (`ui/src/help.ts`): a web page or a mail address, never anything a browser would run; opened in a
  browser tab, nothing fetched by the page.
- What to say in a report (`whatToSay`: program and version, client build, daemon's system from
  `/api/fleet`, browser) goes on the clipboard only.
- What is new is `docs/releases.md`, built into the program (`api::releases`, `GET /api/releases`),
  so installs have it offline. A release is a `## ` heading; Version's list is read from the
  headings. A test fails if the newest heading is not this program's version
  (`crates/api/tests/suite/releases.rs`). The notes open as a page in a tab (`views/releases.tsx`,
  made like a document page via `studio::pages`, drawn by `WholePage`, which scrolls the requested
  release into view: `shows`).
- The dot on the rail's gear (System; on Help before card 1116) shows while the newest release is not the one this
  browser last listed in System › Version (`ui/src/releases.ts`, kept per account); the gear's name stays System,
  the dot said beside it (`aria-description`).
- The foot's menu is a `RowMenu`, which takes non-pressable lines (`Said`: headings, who is signed
  in; skipped by the keyboard), a drawing before a line (`mark`, with room kept so names align), and
  a style (`look`). Lines are found by position, not by name (a workspace may be called Settings). A
  line is as wide as its menu and its words wrap (`foot.css`).
- Drawings are a few strokes each in `views/signs.tsx`, never from the column icon set
  (`icons:set`), which is loaded only where a column icon is drawn. A workspace is drawn by its
  first letter (`Face`, `letter`); a picture would be everybody's and so the daemon's to keep.
- **Every mark of a thing is a drawing** (card 1014): the side panel's lines, the tabs and the bar over
  what shows, a workspace's tree, the lists of a page's Tools and menus, a library's files, a design's
  layers and who is offered to be named. Each kind's is named (`Drawn` in `ui/src/linemarks.ts`) and
  drawn by `kindSign` in `views/signs.tsx`, saying which it is (`data-sign`); a name it has no drawing
  of is drawn as a page. They were letters from the corners of Unicode (▦ ▥ ❏ ▭ ◇ ⎇ ↻ ◔ …), which many
  fonts lack: on Windows a table's rows and a library were drawn as empty boxes. A letter stays only
  where every font has it: a channel's `#`, a design's text `T`. Something new with a mark of its own
  is a name of `Drawn` and a drawing beside the others. `glyphless.mjs` checks it.
- Something new in either menu that leads outside the daemon is an address from `brand.toml`, or it
  is not drawn. `foot.mjs` checks it.

## Rows and heads of the side panel

- A row is as wide as the panel: its name shrinks (`.nav-row .nav-item` in `style.css`), and what
  follows the name inside it (not-trusted mark, a count, how something stands) stays whole inside
  the row.
- **A row's buttons keep no room** (`RowActs` in `views/rowacts.tsx`, `rowacts.css`), as Notion's
  sidebar: its ⋯ and +, or an inbox line's ×, are in one `.nav-acts` at its end, so at rest the
  name runs as far as the panel's width allows. Pointed at, with the keyboard on it
  (`:focus-visible`, so a name pressed by the pointer shows nothing once the pointer leaves), or
  with one of its buttons holding the keyboard (as the ⋯ does while its menu is open), the buttons
  show over the name's end on a fade: `--fade` (28px) of gradient, then solid under the buttons.
  The fade is the row's ground as drawn (`--row-ground`: nothing, pointed at, chosen) laid over
  the panel's (`--panel-ground`), since a chosen row's colour lets the panel through; it lets every
  press through to the name, and only its buttons are pressed. What stands at the row's end (an
  unread count, how something stands, whose a recent thing is) is under the buttons while they
  show: they take its place, and it is back as the pointer leaves. An inbox line's × stands over
  the end of its first row. Under a finger (`hover: none`) they are in the row's own room and
  always shown, as before. Every panel's rows draw their buttons in one (`Line`, `Fold`, a
  channel's and a group's rows, Pinned and Recents, a wiki's pages, the inbox); something new with
  buttons at a row's end does too. A check finds a row's button by `:scope > .nav-acts >
  .row-more`. `rowacts.mjs` checks it by boxes.
- A panel's head shows what the panel is (Channels, Pages, Resources, Inbox, Search, Extensions), whole at
  the usual width beside every head button; dragged narrow, the title and the search button's words
  give way before anything pressable leaves the panel. Head buttons are one group at its right
  (`.brand-acts`), which on a phone goes under the title. Something new at a panel's head goes in
  that group.
- A check finds a panel by its `aria-label` on its `nav`. `spaces.mjs` and `profiles.mjs` check
  heads by boxes.
- On a phone, controls in rows and headings are finger-sized and do not extend past the room around
  them (`.nav h3 button`, `.nav-row.inner` in `phone.css`); `sought.mjs` checks every panel at 390
  and 412 wide.

## The panel search box

- Each panel that lists things (Resources, Channels, Pages, inbox) has one box under its head
  (`PanelSeek` in `ui/src/views/panelseek.tsx`) that narrows everything the panel lists: in
  Resources pinned and recents, the Factory lines and Members, and each project with its contents
  (its Blueprints line among them) and files as far as read; in Channels
  each channel by name (`calledOf`, `hashed`), with groups, pinned and project branches; in Pages
  each topic by title, summary's first line, status and project (`topicsFound`); in the inbox each
  line by sender, place and words.
- **It narrows what the panel has read and asks the daemon nothing**; a fold it holds open reads
  nothing either (`onOpen` of `Fold` is not called while `held`).
- Matching is one plain function (`narrowed` in `ui/src/panelsought.ts`, with cases) over a tree
  each panel builds (`projectItem`, `keptItems`, `channelItems`; inbox: `linesFound`), using
  `wordsOf` and `says` from `matching.ts`: every typed word must appear in the thing or in the
  name of a container that carries its name (`shop board` finds Shop's board; Repo carries
  nothing).
- A thing that matches itself shows as left, folds and all; a container that matches only through
  its contents shows only those, held open (`held`, arrow inert), and returns to its folds when the
  box is emptied (by hand or Escape, which is then the box's alone).
- Views read results through `Sought` (a context, in Resources) or compute them (`GroupedChannels`,
  `InboxSide`) and ask `shows` and `holds` by the ids `panelsought.ts` gives (`ofProject`, `ofKept`,
  `ofChannels`). Something new a panel lists is a case of its tree with an id, or a search hides it.
- Empty headings are not drawn; where nothing matches, one line says so (`NothingFound`). What was
  typed is kept per panel and per account, in memory only: back after switching panels, gone on
  reload.
- Files under one project's Repo are drawn two hundred at a time with a line that draws the next
  (`filesBounded`, `MOST_FILES`, `drawnFirst`, `moreSaid`). The narrowing applies after a held-still
  list is held.
- **It is the panel's only box, and searching everything starts from it.** While empty it shows at
  its right the keys that put the keyboard in it from anywhere, Search this panel (`side.seek`,
  Alt+/, card 1165: the panel shown first where it is folded away, the box of whichever panel is
  drawn taking the keyboard as it is drawn, `seekasked.ts`; the Extensions panel has no box, and
  there the key goes on), as they are bound now (`seekHint`; not under a finger), in room it always
  keeps (`.panel-seek.keyed`). The slash alone stays the composer's, and a board's search on a
  board. While something is typed it offers one line, Search everything for "…" (`everywhere`,
  words whole up to `MOST_SAID` letters, wrapping), with that search's keys at its end, which,
  Enter, and Ctrl+K in the box open search with the text (`searchEverything`, taken up by
  `paletteWith`). Ctrl+K elsewhere opens it empty. That line belongs to the box, not the list.
  Something new that searches more than the panel read starts from the box, never a second box.
  `sought.mjs` checks it.
- **Search is a place of the rail, below the inbox** (`view('search', …)` in `app.tsx`), over
  Extensions: pressed, it shows the Search panel; pressed again, the panel is put away, as the other
  places do. Its tip says the keys of the dialog (`searchKeys` in `shortcuts.ts`: Ctrl K · Ctrl
  Shift F, ⌘ on a Mac), which open the search of everything over the page as they always did, empty
  from anywhere but a panel's box. It has no Alt number. `sidesearch.mjs` and `boardsearch.mjs`
  check it.

## The Search panel

- The search of everything in the side panel (`ui/src/views/searchside.tsx`): a box under its head,
  the kinds to look among as the dialog has them (`KindPills`, `NARROWED`), wrapping in the narrow
  panel, and what is found under them, each with its kind and where it is, laid out for the panel's
  width (`searchside.css`: where a hit is goes under its title, the snippet three lines at most).
- **It is the dialog's search, not a second one.** The asking (`useSearched`, a moment after typing
  stops, older answers dropped), the keys (`hitKeys`: Up, Down, Enter), a hit's line (`HitLine`),
  what stands where nothing is found (`HitsNone`) and what a hit opens (`openHit`) are in
  `views/search.tsx` and used by both. Something new either shows goes there.
- A hit opened stays listed and chosen, and the caret stays in the box, so that several are opened
  one after another (Notion's search closes on a choice; this panel stays because it is a panel).
  On a phone a hit pressed opens and the panel is put away, as any panel's line does there
  (`clearSide`).
- The icon at its head (Open in a dialog) opens the dialog with what was typed and the kind chosen
  (`searchEverything(text, kind)`, taken up by `paletteWith`); Ctrl+K in the box does the same, and
  Escape there empties the box while there is something in it.
- What was typed, the kind and the last answer are kept per account in memory only (`kept`), as the
  panel boxes keep theirs: back after another panel was shown, gone on reload. The caret is put in
  the box each time the panel is shown.

## The right of a page's head

- The right of a page's head is one component on every page of a thing (`PageActs` in
  `ui/src/views/pagehead.tsx`): when it was last changed, Follow where the thing can be followed
  (`FollowButton` in `views/followbutton.tsx`, for the tab `followableOf` in `following.ts` names:
  a board, a table, a library, a project), what shares it, its address, its pin, and
  a gear, or, on a page with a Tools panel beside it (a table, a library, a board, the Pipelines page), that panel's
  button, itself drawn as the gear (Page settings, its tip Settings, card 883), and no other. A channel's Tools panel
  is opened by the same gear at the end of the channel's head, with no word beside it. The title and the words beside it are one item (`Titled`, `.head-title` in `head.css`),
  centred on the head's line, the small words on the title's baseline.
- A page says what it is (`tab`) and hands the rest; nothing is written per kind of page.
  Table-backed pages (table, board, library, mockups) hand it through `TableActs`
  (`views/tablehead.tsx`), a file that is no document through `FileActs` (`views/filehead.tsx`).
  A document (a Markdown file) and a page run live have no `PageActs`: theirs is a topic's top row
  (*A page's top row*, below), which uses the same Share, address and pin (`ShareButton`,
  `LinkButton`, `PinButton` of `pagehead.tsx`).
- **A line is drawn only where pressing it does something**: no Share where nothing shares the thing
  (a private table says so beside when it changed), no gear line that does nothing. New items are
  lines the page hands (`menu`, `share`, `more`). A panel a page opens beside itself is one extra
  button, its `tool`, last in the row and lit while open (a table's Tools); a gear of the page's own
  lines alone (`own`) is not drawn where it has none, when the page was changed being no line of
  its own.
- The group ends the head's first line (`.head-break`); the page's own head buttons go on the next
  line at the right (a `grow` after the break), so what they open hangs from their right edge. A
  page with nothing after it says `last` (the board, whose view tabs are their own line). Not drawn
  in the drawer, nor on non-things (a channel, Activity, Measurements, Members, Settings);
  something running has none yet.
- **The gear is the one thing to press for what else is done with a page**, and on a table, a
  library and a board **the list of the Tools panel beside it is**, Details (cards mythwright-711, 724):
  those pages have no gear. A new action on a page is a gear line, or a line of those Details,
  before it is a button.
- **A table's, a library's and a board's Details** (`TableDetails` in `views/tabledetails.tsx`,
  the list of `TableTools`, *The Tools panel beside a table* in client-tables.md) are one column, as
  Notion's view settings are: each group's heading over its lines (`.tools-group`, `data-heading`),
  each a `RowMenu` line drawn quiet (`DetailLine`: its mark, its name, its `hint` at its end; `on` a
  switch with `closed` as its title; `sub` a menu opened under it; `opens` a part of the panel in
  the list's place, with a chevron). In one order: the view's name in place and View settings
  (client-tables.md); what the page has of its own (a board's A/B testing from `startDetails` in
  `views/starts.tsx`, under its own name with Off or On by its switch); the table's settings (Board
  settings, Library settings, Table settings: a board's Card types, a table's Rename…, Edit properties, Automations
  (where the blueprint that declares it is, card 158: Source left Details), View archived rows); Data (Export as CSV with its count, Import or merge a CSV… for whoever may); Tables
  (each with its side panel mark and its row count, opened in the drawer; live, so a count comes as
  its rows are read); the board's tools (Board: add a card, add a column, arrange the columns with
  its note); Pin (to a channel, `pinLines`: the last channel by name, every other in Pin to another channel…'s picker, `views/pinpicker.tsx`); Activity (a table's or a library's Analytics, the
  project's Activity and Measurements); and Last edited (who and when, `saidOf(..).detail`, what it
  leaves out as its title). No Copy link but the view's (the page's is the head's link button). A
  line is never cut short, its word going under it at the right. The palette's *Settings of this
  page* (`tools.settings`) opens the panel at its list on the page in front, with
  the keyboard on the view's name.
- **The Pipelines page's settings are its Tools panel** (card 883; the owner: "the two buttons on the left and the layout
  should be in the settings button and that should open a drawer"): its head holds Copy link, Pin and the gear alone;
  the gear opens the panel beside the page (`TableWith`, `ViewsTools` handed `list`), whose list is no table's Details
  (`PipelinesDetails` in `views/pipelinetools.tsx`): the view's name and View settings as a table's (without
  Dependencies and Copy link to view, which are a daemon's table's), then Pipelines (New pipeline that fills a table,
  Keep a table to its last days…, Smart connect…), Project settings (Telemetry, On or Off, opening the project's Telemetry in the list's place: a part
  of the page's own, `parts` of `TableTools`, card 1191; the project's page's gear has a line that opens it there), Pin,
  and Activity. What those open is in the drawer, which the panel gives way to (card 881).
  `pipelinesettings.mjs` checks it. Of the other heads, only the Environments page has buttons beside its gear
  (Members, which opens its drawer, and Add an environment, its primary action as a table's New is): left as they are.
- A gallery of mockups has no Tools panel, and keeps its gear (`GearActs` in `views/tablehead.tsx`):
  its blueprint, and the tables beside it under a non-pressable heading (Tables), from the same
  `blueprintLine` and `besideOffered`.
- Which lines exist and their words are plain functions with cases (`besideLines`, `boardLines` in
  `ui/src/gear.ts`): a line's explanation is its `hint` where it fits, else a `note` under it.
- A board's card types (`settings` of `LayoutPanel`) are the first line of its Board settings, Card
  types, which opens them in the list's place; nothing hangs under a head any more.
- **Something that captures a key stops listening in the commit that removes it**
  (`useLayoutEffect`), or a key pressed in that moment goes nowhere.
- A table's page has no Layout button beside its view tabs: its layout is the Tools panel's Layout
  line; a table in the drawer (no panel) keeps both its buttons, Beside and Layout (`aside` of
  `ViewsHead`). A check goes through the gear with
  `ui/scripts/gear.mjs` (`gearLine`), and through a table's, a library's or a board's Details with
  the same file (`openDetails`, `openPart`, `openLayout`, `openProperties`, `openGroup`,
  `openTypes`, `detailLine`, `detailGroups`, `detailTables`, `closeTools`); a gear opened before rows were read says `being read` until reopened, and the
  Details say the count once it is read.
- Share is on a library and on a document of one that keeps the mark (`views/shared.tsx`): the
  library as pages, written out by the shipped blueprint applied from there; a document's `public`
  switch, which writes the record and its file's head, closed while the page has unsaved changes
  (a document saves what is typed first as Share is pressed, so it is closed only where that save
  failed).
  What Share offers is read when pressed and not followed.
- A file's gear: a copy beside it (`copyOf`, of what is saved, never over an existing file),
  download, its path, and delete behind a question (`projects:write`), drawn by `useFileDoings` in
  `views/filehead.tsx`, which a document's drawer uses too (its Details: Preview as published,
  Duplicate, Export as Markdown, Copy path, Copy link, the project's Activity and Measurements,
  Delete this file…). Nothing moves or renames a file: a document is known by its path, and
  comments would be lost.
- **CSV.** A table and the board are written out and read back by the browser alone
  (`ui/src/csv.ts`, with cases; `views/csvdialog.tsx`): every record whatever the view, `id` then
  each declared field by name; lists and multi-record references joined by `; `; references as ids;
  nothing of a field kept for whatever looks after the record. Read in, a line whose `id` is a
  record changes only the cells that differ; a line without `id` is added; an `id` that names
  nothing is reported and skipped. So reading a file straight back changes nothing. What a file
  would do is shown first, then done a record at a time through the normal add and change routes, a
  refused line reported with its reason while the rest go on; nothing is rolled back. Reading in is
  offered to `mayChoose`. A new kind of cell is a case of `cellOf` and `valueOf`. Libraries and
  mockups have neither.
- The pin is the side panel's (`pinThing`, `isPinned` over `lately` in `ui/src/latelykept.ts`),
  never a second one.
- **When a thing was changed** is worked out from what its page read (`ui/src/edited.ts`, with
  cases): the later of the table's own write and its newest record's. Who, from the last line of
  that record's history, read once, then from `collection.history` events. A line names somebody
  only where it matches the moment the page read. A table with no history, a view saved, and a file
  another program wrote name nobody. On a phone it is shown in the gear's menu, or the Details, not
  the head.
- Head menus are `RowMenu`: `Said` for text-only lines (`note` for a long sentence), `look: 'grave'`
  for deletes, a `mark` before every line. Three options exist only where handed: `hint` (faint
  words at a line's end), `on` (a switch that leaves the menu open; `closed` with a reason), and
  `fit` (keep a mixed-height menu on screen). A menu taller than the room under its opener stays
  under it and scrolls (`UNDER` in `views/rowmenu.tsx`). The gear and Share menus widen with
  `--size` and never exceed the window.
- Before the gear or Share opens, anything else open over the page is told as an outside press would
  tell it (`opensMenu` in `pagehead.tsx`). The head's own drawings are from `views/signs.tsx`.
  `head.mjs` checks it all, with `boarddetails.mjs` and `headaddress.mjs`; `tabletools.mjs` the
  Details of each kind of page and the panel from the top, `toolslist.mjs` the list by keys and its
  parts, `detailswitch.mjs` a switch in them.

## A page's top row

- A page read or written in place has one interface, whatever it is of (`views/pagetop.tsx`): a page
  of a wiki or a library's document (`topicpage.tsx`, one view for both since card 735), a Markdown
  file of no library (`docpage.tsx`) and a project's page run live
  (`PageView` in `livepage.tsx`). **Its top row** (`PageTop`, `.topic-top.page-top`) has where it is
  at the left and, at the right, words after words and icons after icons in the theme's greys,
  ending in **the gear** (`DrawerGear`, `.topic-drawer-open`, `aria-expanded` while its drawer is
  open). The gear opens the shared drawer (`openPageDrawer`, which `pageOfDrawer` answers for)
  with a tab each (`DrawerTabs`, the card drawer's tabs, a count after a name where it says one);
  the page says what it has to its drawer as it is drawn (`saidTo`), and which tab was last open
  is kept by the page's tab. While a drawer is open beside the page, the page narrows and its row
  stays its own (card 1241, *The drawer* in `client.md`): its path at the left and Source, Design, Copy
  link, Pin and the gear at the page's right edge, the gear putting the drawer away; never drawn in
  the drawer. Where the drawer lies over the page, the row ends where the drawer begins
  (`--drawer-over`). A document peeked at in the drawer has its own row in the drawer's head
  (`PageTop`'s `inHead`, `drawerband.ts`), with Design where its Aa stood (card 1218, spec 1246):
  a tool panel floating under it (`views/peekdesign.tsx`, not a dropdown), For you the Text of what
  is read there alone (`drawerread.ts`), This page its own rows (`PageRows`), and Design it whole,
  which opens it in a tab with its whole Design panel (`askTopic(…, 'design')`). A phone peeks at
  nothing beside: a document opens whole, its Design its own panel.
- **A library's document** is a page (card 735): its file tab draws `DocumentPage` (in
  `views/topicpage.tsx`), the page view given its file (`views/pagefile.tsx`), once the project's
  tables are read (`FileView` in `views/file.tsx` says Opening until then). Its row is a page's
  (its library and folders as the path, Follow while its discussion is on), with what a file has
  between the page's words and Design (Aa's place, card 1221): Pictures (n), Share, Preview while it is seen as published and
  Source (`DocumentTools`), and Copy link and Pin after Design (`DocumentPlace`), its file's. Source and
  Preview draw the file in place of the article (`DocumentSource`, saved by `useSavingItself` as a
  file is); its properties stand at the top of its article (`DocProps`). Its drawer is the page's,
  its Details ending in the file's (`Details` of `views/doctools.tsx`, `asPage`), the two one list (card 842: one
  column of labels `--detail-label` wide, each cut where it is long with its whole name its tip, every value at one
  point, the groups as far apart as two lines; its links, the page it is under and Its history, text links in the
  text's colour, underlined: `docdetails.mjs`). `onepage.mjs`
  checks that a document and a page of a wiki show the same parts. At a phone's width a page's top
  row lets its buttons go under its path where they leave it under 10em (`.topic-top` wraps), so a
  document's longer row never breaks its path a letter at a time.
- **A Markdown file of no library** (`views/docpage.tsx`): where it is
  (`Crumbs`: project, folders, its name as the page's `h1`) with how saving stands beside it
  (`SavedMark`, the topic's); then Pictures (n) where it uses any, Source (pressed while its Markdown
  shows, pressed again to go back), Preview only while it is seen as published; then Appearance,
  Copy link, Pin and the gear, whose drawer has Details alone (`Details` of `views/doctools.tsx`, over
  `ui/src/doctools.ts`, with cases), what the file's gear held (`useFileDoings`). It is written in
  place with no mode and no Save, saving itself as a page does (`useSavingItself` of `pagefile.tsx`:
  `SAVE_AFTER_MS` after typing stops, at once on Ctrl and S, as the tab gives way, the window is
  hidden, or the page goes, then by `api.writeFileLeaving`, a `keepalive` save); its text is read and
  saved by `useFileText` (`views/filetext.tsx`). What is not saved is said to the rest of the page
  (the tab's mark, what is asked before it is left) only where a save failed. A line asked for (a
  search hit) is where its Source opens. `docpage.mjs` checks it.
- **A page run live** (`PageView`): where it is (`Place`, the file's name opening its source) with
  `running` and the width it is shown at; Reload, Source and Open in a browser tab; Copy link, Pin
  and the gear, whose drawer (`views/livedrawer.tsx`) has Settings first (Shown at: Phone, Tablet,
  Whole, kept by the tab) and Details (where it is, its size, when changed, where it is served). It
  has no Aa: nothing of it is read in a reading column. `livepages.mjs` checks it.

## A page's title at the end of its path

- On every page the page view draws (`TopicPage`: a wiki's page, a library's document, a thread; card
  848, which replaced card 789's title that came there only once scrolled past) the title is the path's
  last part, always, and the page's one heading (`PageWhere` and `Title` in `views/pagewhere.tsx`,
  `pagewhere.css`): "Systems design › Foundations › Latency and throughput". There is no title row over
  the text, and no row of tools either (the owner, 2026-12-17): what is done to words is on the bar
  over them, Comment is a button of the top row before Design, and what that bar lacks is in Design's
  Writing (`views/designpanel.tsx`). After the title stand its status where it is tracked, who is here,
  and how saving stands.
- Whoever may change the page renames it there: pressed, or Enter on it, its words become a field in
  the part's own box, all of it chosen, as wide as what is written in it (the field and its words,
  unseen, in one cell: `.topic-path-sized`), with no edge of its own on the pointer's grey; Enter keeps
  it, and so does the person leaving the field (a press elsewhere, Tab); Escape leaves it as it was. The
  keyboard taken from it by anything else (the article's editor given it as it joins its room, the window
  going behind another) keeps nothing: the field stays open with what is written in it and has the
  keyboard back. A page just made from another's foot
  opens with its field so (`freshPages`). Pressed when the page is scrolled it renames, and the page
  stays where it is: nothing takes it to its top any more.
- A long title gives way first, its whole name its tip; under 420px of room the pages above it do, to
  their icons; under 190px only the title is there (container queries on `.topic-top > .topic-path`).
- The view (`.view`) scrolls a page, with Contents or with none: `.topic-page` has no overflow of its
  own, which kept its row and its tools from staying in sight on a page with no Contents.
- A page run live and a Markdown file of no library (`views/docpage.tsx`, `Crumbs`) end their path in
  their own name already; they have heads of their own and are not changed by this. A document seen as
  its source or as published keeps its path and title in the top row. `pagecrumb.mjs` checks it.
- What a table's lines open in its place (card 799) has a path of its own over its head (`Trail` in
  `views/sametab.tsx`, `.sametab-trail`): the project it is of first (card 928, pressed to open the project), the
  table as people call it (`tableCalled`, never its name as the daemon keeps it), each thing shown in its place
  (a blueprint by its name, the Pipelines page by the project's word for it, a run under either as Run),
  and what shows last, unpressable; each part goes back to what it names, and the one before the last
  is the way back (`.sametab-back`, Alt and the left arrow). It is in the page's flow and scrolls with
  it, as a page's path does; on a phone its parts are as tall as a touch. While something shows so,
  the side panel keeps the table's line marked as the line showing (`isCurrent` in
  `ui/src/panelcurrent.ts`, read by `navtree.tsx`, `lately.tsx` and `wikitree.tsx` in place of
  comparing with `active`: the path's first part is where the reader is), and the panel stays on the
  table's workspace (`near` in `chosen.ts` goes by the path's first part). *Tabs* in client.md says the rest.

## A topic's page head

- A topic's page (`views/topicpage.tsx`) has no `PageActs`: its top row is `PageTop` (above), its
  wiki's path at the left, then Follow (`FollowButton`, offering This page and This page and the
  pages under it; a channel's head has it too, before its participants), Write an article or Add
  post where `partsOf` offers them, Close or Open again, Comment on an article to whoever may change it
  (on the words chosen in it, else in the drawer's Comments), Design (Aa's place since card 1221: its Design panel, in
  the drawer alone, `views/designpanel.tsx`), and the gear, which opens the
  drawer (`views/topicdrawer.tsx`: Details, For you first in it (card 1485), Page, Comments on an article,
  History) at the tab last open, or goes back to them from the Design panel.
  Under the cover and icon, its head is the title (written in place), its status where it has one
  (`StatusBadge`, which opens the drawer at Details), a `grow`, who is here, and, to whoever may
  change it, how saving stands (`SavedMark`: Saving…, Saved, Not saved; the page is written in
  place and saves itself, with no Edit, Done or Cancel); while a document has the keyboard, the
  tools last on its line, and that line sticky (`views/topicheld.tsx`, `inbox.md`).
  Where it is, who made it and its followers are in Details, not in the head.
- The page has no tabs: an article's page is the article, a thread's the thread. The article has a
  slot for a column of contents at its left and boxes at its right (`contents`, `boxes` of
  `Article`), each drawn only where handed.
- **Contents** (`views/topiccontents.tsx`, plain values in `ui/src/contents.ts` with
  `contents.test.ts`) fill the left slot once an article has `CONTENTS_FROM` (3) headings. Headings
  are what `prose.ts` reads (`#` to `###`); each has a slug, unique within the page, made the same
  way from the article read (`headingsOf`) and from the editor (`Writer.headings`), so that the two
  find the same heading. Beside the article where `.topic-article` (a size container) is at least
  800px wide, by a container query in `contents.css`, so the article is laid out once; the column
  is sticky in the view's frame (`.view`), which is what scrolls (`reading.mjs` holds it in view after
  3000px). Narrower, a box above it, folded by the tab (`contents:open`). Hidden is `contents` of the reader's appearance, kept with the
  account (`people::appearance`), so it holds after a reload and in every article.
- `Prose` draws a heading in a `.prose-heading-line` with `data-section` and whatever `Headed` (a
  context of `ui.tsx`) hands beside it; only the article read provides it, so channels, replies and
  summaries draw headings as before. Beside each: a link mark that copies `sectionLink` (and takes
  the page there), shown on hover or focus (always on `hover: none`): to whoever may only read, since
  whoever may change it has the article written in place, its headings the editor's.
- Where the article is taken is the page's (`useSections`: `jump`, kept by the tab, and the number
  taken already), scrolled to once the heading is drawn read or in the editor (`sectionsIn`). It is
  said in the address bar as `#s/<slug>` (`Shown.section`) while the drawer is put away, and not
  while it is open. In the article written, the headings it is taken to are the editor's.

## A workspace's tree

- **Above each group's outline, the workspace's own arrangement** (card 865, G3; `ui/src/tree.ts`,
  `views/treeview.tsx`, the daemon's `resources::tree`): its projects, its own pages and
  channels, folders of its own (`w1`, ...) and links to any resource by address. Each workspace's
  tree is read as the workspaces are, whichever is shown, so that choosing one asks the daemon
  nothing that says which is looked at (`tabbed.mjs`), and again as `workspace.arranged` (or a
  group or channel coming or going) says. A tree nobody arranged (`nth` 0) is drawn as Projects always was; once arranged,
  Projects is the tree, each group drawn as always with its outline.
- A folder is made by the folder button of Projects' heading (New folder, a dialog that names it,
  `NewFolderAsk`), for whoever may arrange the workspace; a group, a line or a folder is
  dragged onto a folder to put it there, or onto the list to put it back at the top. A resource's
  own menu offers Link in this workspace (`pagehead.tsx`, `addressOfTab`), and a link's × takes it
  out. A link is drawn by its resource's own name and mark, asked of `/api/resources`, and opens
  its page. What the reader may not follow is not drawn; a link to something gone for good is said
  under the tree to whoever arranges it, with Unlink. What is drawn is one table of cases with the
  daemon's (`treecases.json`). `tree.mjs` checks it.
- **A channel's line has the Channels panel's menu** (card 1477): its ⋯ and a right press offer
  `forChannel` of `views/grouped.tsx`, the one menu both panels draw, each line held to its scopes.
  A channel linked under a project offers the same, then the link's own lines. `channelmenu.mjs`
  checks both.
- **A conversation is drawn in no tree** (card 1482), by itself or linked: it is the inbox's,
  listed there by its subject. An archived channel is drawn in none either (card 1456).

## Addresses are paths

- **A thing's address is a path**, with how it is shown after the `#`: `/shop/test-runs#newest`. One
  grammar of plain values with cases (`addressOf` and `tabAt` in `ui/src/tab.ts`, `tab.test.ts`).
- The path uses names people know: `/<project>` its page, and under it `board`, `repo` and
  `repo/<path>`, `git`, `environments`, `pipelines`, `design`, `blueprints`, `<table>` (a table, library or
  mockups by name; `tables/<table>` for one named like a reserved word) and `<library>/<path>` (a
  document). Not of a project: `run/<id>`, `instance/<id>`, `inbox/<line>`. (`reference` and
  `blueprint` stay words no project takes, and `blueprints` a word under a project that is no
  table's, so that an address of the Reference or of a blueprint from before opens nothing.)
- **An address of a resource** (card 865, `resource/<address>`: `/resource/table:shop/notes`,
  `ui/src/resourced.ts`) is asked of the daemon (`GET /api/resources/<address>`) as it is opened,
  and the page it says opens it (`open`) is opened, the bar saying that page's address; what is
  kept from the reader is said as nothing there. `mw resource <address> --open` opens a browser
  at it, signed in, its link's secret after the `#`. `resource` is a word no project takes.
- After `#`: a view by name (`ui/src/viewshown.ts`), a line (`L12`), a document's comments
  (`comments`), a card and a comment of it (`shop-17/c-482`), or a row of another table by id
  (`shop-test-runs-4`, valid only for that project and table), which opens the row's form over its
  table (`showRow` in `views/records.tsx`) and is copied from that form's head (`rowLink`).
  Of a topic: its drawer's tabs, `comments`, `comments/r-<n>` (read also from `talk` and
  `talk/r-<n>`, as they were written before), `history`, `history/<n>` and `details`, and
  `s/<slug>`, a heading of its article; under `s/` so that a heading called History or Comments is
  never taken for the tab, and
  only what is a slug already (`isSlug`) is one.
- Which kind a name is, and where a library keeps documents, come from the project's tables, read
  first if needed (`{ reads }`).
- **The address bar follows the showing tab** (`ui/src/address.ts`, `history.replaceState`), so Copy
  link and the bar agree; tabs with no address leave `/`. An address is opened as a tab once
  everything is read (`entered`) and again when the `#` part changes. A link on the page to one of
  this factory's addresses is opened the same way, never followed (`opens`, a document listener on
  `<a href>`); write such links with `hrefOf`. Opened while signed out, it waits and opens after
  sign-in.
- An address in the older form (`/#/table/shop/x`) still opens (`fromKept`) and the bar then shows
  the new form; pins are stored in the older form (`keptAs`).
- **No project may be named what the factory's own addresses start with**
  (`kernel::paths::RESERVED`: daemon routes, client asset folders, grammar words, and words kept for
  future factory pages): refused on create and rename with a reason, matched word for word with
  `RESERVED` in `tab.ts` by the client's test and by API suite `addresses.rs` (which also checks
  that every grammar path is answered with the page and no daemon path is taken for one:
  `missing_asset` in `crates/served/src/client.rs`). A project created before its name was reserved
  uses the older address form.
- An address lets nobody in: a page shows what its reader may read, or says the thing is missing.
- Something new that opens as a tab and is a thing is a case of `addressOf`, `tabAt` and `thingOf`
  (`lately.ts`). Something new the daemon serves under its own path adds its first word to both
  reserved lists.

## A project's Repo

- A project is not assumed to be software. What it has is listed directly under it (`ProjectTree`:
  board, tables except those beside another, libraries, mockups, its Blueprints, and its
  files where its folder was given), with no word for what kind of project it is. Its folder is its
  Repo: a page of the folder as it is, saying nothing of source control (line `Shop repo`, `Its
  repo` on the project's page).
- Every project is one folder, and says whose it is (`folder` of `studio::Project`: `given` by
  whoever added it, or `own`, made by the factory). Worked out each time from where the folder is
  (`kernel::whole::within`, `Projects::folder_of`), never stored.
- The side panel lists Repo only for a `given` folder; files are still reachable from the project's
  page, by address, and from pins and recents. A daemon that does not report `folder` gets Repo for
  every project.
- **The Repo page is a tree that unfolds in place** (`views/repotree.tsx` over `ui/src/repotree.ts`,
  card 706), drawn as the side panel's tree is (`Twist`, the folder and file marks, the guide
  lines), with each file's size and when it changed in columns at its end. A folder's toggle or
  name unfolds what is in it under it, one step in; a file opens in a tab. There is no `..` row:
  the panel's head says which folder the tree is of (the top, or a folder a file's path or a folder
  just made led to: `openFolder`), each folder above it a way up. Which folders are unfolded is kept
  by the tab (`useKept`, `repo:unfolded:<project>`). It is worked by the side panel tree's keys:
  the tree is a `.page-tree`, which `treekeys.ts` keeps as it keeps the panel's (`keepTree`) and
  `contextsAt` gives the `tree` context. Entries are those the page has of the project (`trees`,
  read as the side panel's Repo reads them); only unfolded folders are drawn, and of a folder the
  first `FIRST` (200) entries, a line drawing the next 200 at a press.
- New file and New folder are buttons in the Repo page's head and gear lines (made in the folder
  shown) and menu lines on the side panel's Repo and folder lines (made there)
  (`views/repomade.tsx`; logic in `ui/src/repomade.ts`, with cases). Needs `projects:write`. A file
  is written by `PUT /api/projects/{id}/file` with `new` (`Projects::write_new`); a folder by `POST
  /api/projects/{id}/folders` (`Projects::make_folder`, `mw file mkdir`); they emit
  `project.file.changed` and `project.folder.made`. Both refuse an existing name, and resolve paths
  as every project path does. A new Markdown file starts with a heading of its name.
- The add-project dialog asks for a folder under the name (`FolderField` in
  `ui/src/views/folder.tsx`) only of `admin` (taking up a folder exposes it to whoever reads the
  project), sent as `path`; the daemon's refusal is shown and the dialog stays.
- A check about a project's files makes its project with a given folder (`project create --path`);
  one passing through reaches them from the project's page (`lists.mjs` checks both). Checks find a
  thing by its project (`[data-project="shop"]`) and press folds by exact name.

## A project's Git page

- A project whose folder is a git repository of its own (`.git`, `studio::Project::repository`,
  checked when handed out, not stored) has a **Git** page (`{ kind: 'git' }`, `views/gitpage.tsx`
  over `ui/src/gitpage.ts`), opened from its page (Its Git) and by address. It is listed in the side
  panel, right before Repo, only for a `given` folder (`gitListed`): a factory-made folder is a
  repository only so work can branch it.
- **What git says is the application's.** Branch and upstream state, changes and staging, a branch's
  commits, branches and remotes are read by `places::seen` through `kernel::git::git` only
  (questions and parsers in `kernel::git`: `STATUS`, `COMMITS`, `REMOTES`, `status`, `commits`,
  `remotes`, with cases), served by `GET /api/projects/{id}/git` to whoever reads the project, and
  `mw project git`. A requested branch must be one listed, whole. Remote URLs are shown without
  anything before an `@` in a `://` URL (`git::shown`), where credentials go.
- **Git emits nothing as it changes a repository**, so the repository's folders are watched (`.git`,
  `refs` and below, by `hosting::Watch`: `places::seen::followed`, a task per project in
  `places::seen::follow`), fully only once somebody has looked at that repository since the
  daemon started (`places::seen::Looked`), since agents commit all day. A folder that is not a
  repository is watched for one being made. Changes emit `project.git.changed` (passed on, not
  kept).
- **A repository is followed once, whatever for**: the Git page and a pipeline's branch trigger
  (`branches.follow`) share one follower per project (`places::seen::For`, `places::seen::Heard`,
  begun by `places::seen::follow` for every project).
  Something new emitted as a repository changes is emitted by that follower; the API suite counts
  followers (`Watch::followers`, `gitpage.rs`).
- The page reads again on that event and on `project.file.changed`, one reading at a time
  (`OneAtATime`). A working-tree file written and not staged by another program is seen on the next
  other change, or by Refresh.
- **What a service keeps of the repository is a package's** (`repository:` in a manifest,
  `agents::shown`; see *What a package shows of a repository* in `docs/extensions.md`): which
  remotes it serves (a condition on `remote.name` and `remote.url`) and parts, each an action that
  takes no required input and gives `rows`, columns and the link field. A part runs as a step would,
  in the project's folder, as whoever runs the daemon; reading one needs `extensions:<package>`, and
  happens when its tab is first shown and on Refresh, never because the repository changed. A part
  that returns no `rows` is shown as unknown (with how the package is installed and signed in),
  never as empty.
- **The page is in tabs** (`ui/src/gittabs.ts`, with cases): Changes, Commits, Branches, Remotes,
  then one per package part, named as the package names it; a part the reader may not use is shown
  with the reason. A tab is known by a word (`changes`, the part's name, or `<package>.<name>` on a
  clash), kept by `useKept` and carried after `#` (`/<project>/git#pulls`); requested with
  `showGit(project, at)` (`ui/src/gitshown.ts`). Rows show only their declared columns; a link only
  if `http` or `https`.
- **A commit has a view of its own**, the Commit tab (`views/gitcommit.tsx` over
  `ui/src/commitshown.ts`), after git's own tabs and before a package's, there while it is the
  commit opened last; known by `commit:<id>` (`commitKey`, `commitOfKey` in `commitlinked.ts`),
  so its address is `/<project>/git#commit:<id>` and `showGit(project, 'commit:<id>')` opens it.
  It shows the message (its first line the heading, the rest drawn by `Prose` as of the
  project), author and committer (the committer only where it says something apart), its parents
  (each opening its own view), the branches that hold it, Copy id, and each file it changed
  against its first parent with its lines. A commit in the Commits list opens it too. The list is of the branch
  chosen above it only once that branch's commits are read (`commitsOf`, the list's `data-of`); until then it says it is
  reading them, never another branch's commits under its name (`inside.mjs` once read main's under topic's). It is read
  from `GET /api/projects/{id}/git/commits/{commit}` (`places::commit::shown`), and `mw git show`
  says the same as text. The questions and what reads git's answers are `places::commit` (the
  kernel is full), with cases in the agents' suite (`commits.rs`): only a word of hex reaches
  git, and only as itself.
- **Open on <host>** is a plain link the person presses (`target="_blank"`, `noopener`), shown
  where a remote's branch holds the commit and the remote's address is `https://`, `http://` or
  SSH written `user@host:path` or `ssh://user@host/path` with no port
  (`places::commit::page_of`, with cases): the host's page for it is taken to be
  `<repository>/commit/<id>`. Nothing is asked of the host, and nothing names one.
- Nothing names a service in the application; a package's parts (for example the GitHub package's
  `pulls`, `issues-open`, `checks`) are its own. Something new shown of git is a `kernel::git`
  question with a case; of a service, a package part. Actions from the page are not built and would
  be package actions.
- **What a service knows of each piece of work is a table a package's blueprint keeps** (for example
  `github/work`): a row per card whose branch reached the remote, beside the board and about the
  card (`beside: board`, `about: card`, `by_hand: false`). Nothing in the application names it. A
  card shows its row in its Details (`views/cardrows.tsx`) and in the table's tab beside them, both
  over `cardtabs.ts` (`aboutCards`, `rowsAbout`, `cellsOf`). It is applied by hand. `gitpage.mjs`
  and `gitwork.mjs` check it.

## A project's Blueprints page

- What runs in a project is its **Blueprints** page (`views/blueprints.tsx`, `blueprintlist.ts`,
  `GET /api/projects/{id}/blueprints`): a row a behaviour the project runs, with its version, its
  settings as the project has them (those of its running processes, or of its newest where none
  runs) and its latest run; what it is written in and where it is from are said in its details. It is read once and follows `/api/events`
  (processes of the project beginning, ending or changing, their runs, a behaviour loaded or made
  current; `blueprintsheld.ts`, which the side panel's line reads by too). Its line is under a
  project in the side panel for whoever may read what runs, where
  something runs in the project (`listsRuns`); its outline key is `blueprints` (as 0.1.0's line was), and
  `behaviours`, what it was keyed for a while, is still read and names nothing drawn. A text of
  0.1.0 applied is no blueprint and is not listed: the page says how many run so (`texts`).
- **One opened in the drawer** says what it says of itself, its settings, its processes and its
  latest runs (each opening the run's page). It is where a person does what made sense on a
  blueprint's page before:
  - **Settings…** beside a process opens the form of what it takes (`views/applying.tsx`, fed by
    `paramsOf` of `behaving.ts` from its meta), starting at what the process is set to; Apply
    applies it again by the behaviour's name under its key, project, environment and labels
    (`againOf`). One that something else started is changed where that is. What is a row of the
    project's tables (its team, the board's stages and steps, the pipelines' triggers, its flags)
    is changed in those tables or their files (`mw settings`), which the drawer says.
  - **Compare…** opens the comparison drawer (`views/compared.tsx`, `compareWays`): a way starts
    the behaviour as it is, another version of it (`name@version`) or another behaviour the factory
    keeps (`blueprintread.ts`), each handed what it is handed; what it is compared by and what is
    counted are as a comparison's always were. Comparisons are then read where the measurements
    are.
  - Its runs open on their own page (`views/pipelinerun.tsx`), by their steps: a graph beside their list, or a table
    (card 930).
- A process's own page (`views/behaving.tsx`) says the same of one process, with what its newest
  run decided. It reads as a page (card 857): its lead is what the blueprint says it is for (its
  `description`, where it says one), what it is written in and what that means for changing it
  (`writtenSaid`: Rust, the core the program ships, changed by one of your own in JavaScript; or
  JavaScript, yours to change; from `GET /api/blueprints/{name}`), its version, and Open its file where
  the factory keeps it as a file of its application project (`blueprints/<name>.js`, `parts.ts`). What
  it takes is a table (Name in code, Kind, Default as a value or Must be given, What it is): those that
  must be given and the first of the rest at once (`FIRST_SETTINGS`, `settingsShown`), the others under
  More settings, and over eight a box that finds one by its name, kind or sentence. What it may do,
  holds and ends with are chips, each with what it means as its tip (an action's summary from `GET
  /api/actions`). One of a blueprint from before says it runs a text that is no longer shown, and
  lists its runs.
- `ui/scripts/blueprints.mjs` checks it.

