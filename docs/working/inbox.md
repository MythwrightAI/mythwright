# Topics, the inbox and conversations

This file covers the forum's topics and wikis, everybody's inbox and
its kinds of line (somebody named in a message, a conversation, a line a
blueprint told, somebody named in a comment on a record, a page somebody
follows, anything else somebody follows and a digest, a notice said from an
event), all in one box since card 1307 (the bell that kept news apart is
gone), the kinds of notice and who chooses them (What you are told), conversations and
direct messages, the Members line of the side panel, and the parts a told
line shows beside its words. Read it before changing `crates/topics`,
`talk::inbox`, `talk::conversed`, `told`, or the client's inbox, topic and
member views. Channels themselves are in `docs/working/channels.md`.

## Topics and wikis

### Pages, and a page's discussion (card 733)

- **People see Pages wherever they saw Topics** (the owner, 2026-12-01: "topics
  can be components of a page / or a certain type of page", and of the options
  "every page can have a discussion"): the rail's and the side panel's Pages,
  `mw page` (`mw topic` is gone, no alias), `mw help page`, the guide
  `docs/pages.md` (`guides/pages.md`), `/api/pages…` (answers `{ "pages" }`,
  `{ "page", "replies", "path", "pages" }`, a save `{ "page" }`), the client's
  address `/page/<title's words>-<number>` (`page` is a word no project may
  take; `/page/<wiki>/<page>`, `/page/<title>` and an address `/topic/…` of
  before still open: card 1236). The code keeps `topic` as it keeps
  `behaviour` behind "blueprint": the crate `topics`, the table `topics` and so
  the ids `@-topics-12`, the model `topic`, the events `topic.*`, the tab kind
  `topic`, a link `[words](topic:<id>)`, the fold and store keys, `std/topics`.
  A project's page run live was asked for at `/api/pages/way` and a Markdown
  text drawn as published at `/api/pages/preview`, among a page's routes: they
  are `/api/livepages/way` and `/api/preview` (card 734), and the client's tab
  of a page run live (and a pinned tab's kind, `kernel::pinned`) is a
  `livepage`, where it was a `page`. No alias is kept.
- **A page's discussion** is its replies to the page as a whole, its answer,
  its status and its followers: a field of the row, `discussion` (a flag of the
  model `topic`, set aside from views; `kernel::topics::DISCUSSION`), changed
  at any door a field is (`PATCH /api/records/{id}`, the Details' switch,
  `mw page discussion <page> on|off`). It reads on unless the row says
  `false` (`discussion_of`), so a page given back from the Trash as it was
  kept before, or a row written by a program from before, has its discussion;
  the topics' fourth table step wrote `true` into every topic there was, so a
  table's view shows it so. A page is made with it off, unless made as a
  discussion (`discussion: true`, New discussion, `--discussion`) or with a
  status (a question is a discussion): `Topics::make`, `make_under`. A
  blueprint makes one with `page.make` (`topics::made`, card 749), through
  the same two (`make_with`, `make_under_with`, which also take its icon as
  it is made), as whoever it runs as, said as `record.created`.
- **Off, nothing of a discussion is taken.** `status_of` reads none (how a
  question stands is its discussion's; the stored status comes back as it is
  switched on, and `status_said` compares the stored ones, so switching says
  no status event). Answering and following are refused by the keeper
  (`Topics::answered`, `follow`, `may_follow`, asked before any follow is
  written), and anything said on the page as a whole, by every door, by the
  studio asking the model's keeper (`Written::quiet`, in `Records::say_on`),
  each with `kernel::topics::no_discussion`'s sentence naming the command that
  switches it on. What is said on a few of its words (`anchor`), and what
  answers that (`Records::on_words` walks the chain to its top), and an
  agent's answer to what it was asked, are taken either way, as a document's
  comments are. Switching says `topic.discussion.on` or `.off`, which a
  follower is told of (`tells_followers`, `change_said`).
- **The forum's views list the pages whose discussion is on**:
  `GET /api/pages?discussion=on|off&status=<status>&followed=true`
  (`topics::Narrowed`), `mw page list --discussions --status S --followed`;
  `GET /api/following` leaves out a page whose discussion is off (the follow
  is kept, and listed again as it is switched on).
- **In the client** (`views/wikitree.tsx`) the panel's `+` offers New page and
  New discussion, and each page's menu both under it; the Details list has
  Discussion first, a switch (`.topic-details-discussion`), and says Status
  and Followers only while it is on. A page whose discussion is off is an
  article whatever it says (`partsOf`), has no Follow at its head, and its
  Comments draw only what was said on its words (`onWordsOnly` in
  `replies.ts`) with no box for the page as a whole. `pagediscussion.mjs`
  checks it.
- **A site's route says `page`** (`design::site`, `designsite.ts`), where it
  said `topic`: a route that still says `topic` is read as `page`, and the file
  is written with `page` the first time the daemon reads it for the site
  (`site::renamed`, from `served::sites::design_of`), the key alone renamed
  where it can be, the rest as it was written.

### A project's library as pages (card 734)

- **A library is a wiki of the one tree, its folders and documents the pages
  under it** (the owner, 2026-12-01: "a library's documents become pages too,
  one kind of page in the same tree"). Nothing is moved or kept twice: the tree
  is read from the files as they are, as the library is, and kept nowhere
  (`topics::shelf`). The library is known by what its documents' ids begin
  with (`shop-docs`, `kind: library`, titled by its project's name and its own,
  `Shop Docs`, card 787 below); a
  folder is the page of what is in it (`shop-docs:guides`, `kind: folder`)
  unless a document is called what it is (`howto.md` is the page of `howto/`,
  as a document's pasted files are kept in the folder called what it is); a
  document (`kind: document`) is under its folder's page, with `file`, its
  place in the project. Among those beside one another they stand by name;
  the libraries stand after every wiki of pages (`LAST`). A private library,
  and a document in a folder kept from the reader, is no page of theirs.
- **In the Pages panel each project's libraries are a line of the panel's own, beside the wikis, after them** (card
  1167, the owner, 2026-12-08: "can we remove this Project Documents default section? Instead I would rather they just
  be added as a root page, sibling of BigLeagues-wiki"). Each line keeps its project's name and mark, which is why
  they were gathered at first (card 787, the owner, 2026-12-02: "alot of unspecific doc directories", of eleven wikis
  called Docs): nothing reads as an unnamed Docs. `topicsListedNow` takes the libraries from the wikis and gathers
  them by project (`byProject` in `shelf.ts`, projects by name, each project's libraries in the order the daemon lists
  them); `WikiTree` draws a line a project after the wikis and before Closed, each folded to begin with; there is no
  fold over them (a browser's kept `channels:topics:documents` is dropped as it is read, `turnedNow`). A project with
  one library is that library's line (`PageLine` told what it is
  `called`, with the project's mark), its fold its page's as before; one with several is a line that folds them
  (`ProjectLine`, `TOPICS.project`, its name opening nothing since no one library is its own), each called by its own
  name (`calledInProject`). Everything else of a line (its id, `data-outline`, menu, carry, keys) is the library's, as it
  was. A library the reader may not read is not among the pages, so a project none of whose libraries they may read has
  no line. A library of a project the page no longer has (forgotten, card 1464) is left out by `topicsListedNow`
  as the store lets go of the project, whatever a reading of the pages says; given back, it is listed again. The panel's box finds a project's documents by the project and by the library, holding a project's line of
  several open (`topicItems`). A library may be placed among the pages, below; nothing else of it is carried into a
  wiki's tree.
- **A library may be placed among the pages** (card 1474, the owner, 2026-12-14: "can we make it so project
  libraries are linkable in the pages section though?"). Placed under a page of a wiki, it is an entry there that
  stands for the library, and is not listed with the libraries at the foot. Nothing of the library moves or is copied.
- The page it is under keeps it: `libraries` of its row (`kernel::topics::libraries`), a list of the library's
  page id and its position as JSON, an own field of the topic's model the keeper alone writes. A library is under
  one page at most; where two say so, the first in the order the pages stand holds it (`libraryheld.rs`).
- It is placed by `move_to` of the library's page (`page move shop-docs --under <page> [--before <page>]`, Move to…
  on its line, or carried there in the panel). `--top`, With the libraries, or carried to the top puts it back.
- It goes under a page of any owner, since it stays its project's and placing it changes no owner. A page goes before
  it as before any page (`with_held` puts it among the tree's lines for the landing). One write says
  `topic.library.placed` of each page that holds it now or no longer.
- `GET /api/pages` lists it with `parent` and `position` there, for whoever reads that page; anybody else finds it
  with the libraries. The page it is under going to the Trash puts it back; given back, it is under it again.
- In the client (`shelf.ts`: `libraryLands`, `landsBefore`; `wikis.ts`: `libraryMovesFor`) its line has
  `data-place`, the library's mark where placed, and Move to… for whoever may arrange pages. A project given
  another id (card 1326) is not followed: its library is back with the libraries. `libraryplaced.mjs` checks it.
- **Rename… on a project's one library renames the project** (card 1475): its menu offers Rename… after New
  discussion, for whoever holds `projects:write`, as `mw project rename` does. The name is written in the line itself
  (`ProjectNameField` in `wikitree.tsx`), saved on Enter or as it is left and let be by Escape; its id and folder stay.
  A name another project has is refused in a sentence and the field stays. `projectrename.mjs` checks it.
- **A library is titled by its project wherever it is named** (card 787): the daemon's `title` of one is `Shop Docs`
  (`shelf::Names`: the project's name, or its id for whoever may not read projects), so the crumbs over a document, the
  pages offered for a link (`in Shop Docs`), Linked from, what several pages are told apart by, a new page's dialog and
  `mw page list` and `show` say it with nothing more; read again on `project.renamed`, `project.removed` and
  `project.created` (a project given back). Under its project's line its short name is `library`'s. What said a
  project already stays as it was: a library's tab (`Shop docs`), a search's hit (`Shop · docs`), what is followed
  (`docs of Shop`), the graph's drawer. A file's tab says its project where it is pointed at (`tabTip`). A library's
  title is nobody's address: `namedIn` reads the pages of wikis alone. Move to… of a wiki's page
  offers no library's page, which the daemon refuses. `projectdocs.mjs` checks it.
- A library of a project in the Trash is no wiki while it is there: its table is kept and its folder
  cannot be read, so `Topics::libraries` passes it over, and it is as it was once the project is given
  back (one removed project had the whole list of pages fail until 2026-12-02).
- `Topics::list` lists them after the topics, with no document's words;
  `read`, `save`, `reply`, `revisions` (its file's git history since card
  735), `linked` and `make_under` ask `Topics::shelved` first, by id;
  `find` refuses a library's page with a sentence (`Shelved::refused`), and
  what a document does as a page (answer, follow, visuals, live writing)
  goes through `Topics::page` instead since card 735; `move_to` moves a
  document under a page of its library (`carried`), places a library among the
  pages (`libraryheld`, card 1474) and refuses anything else of a library,
  carried or carried into; `place` refuses one. `save` writes through the records' door
  (`Records::checked`, `write`), so its file is written as a library's record
  always was, and a cover is held to `kernel::topics::fits` there (a library
  has no model to hold it at the records' door). A page made under a library's
  page is `records.add` of a document, its `path` its title's slug in the
  folder that page holds its pages in, the next free name where that is taken
  (`make_shelved`); a library that keeps no `path` makes them at its top only.
- **What a document has of a page** (`summary`, `icon`, `cover`,
  `cover_position`, `discussion`) is `typed::documents::PAGE`, given to every
  library as it is read (`studio::collections::read_collection`, as a
  model's fields are given to a table declared before them: nothing is
  applied again), each `hidden` and `quiet` (no history line). The library
  keeps it beside the file (`studio::alongside`, rows of the project's
  `records` by the document's id) whatever `fields_kept` says: the gate that
  kept nothing beside a library keeping its fields in its files is gone, and
  such a library reads beside its files only what it has of a page
  (`in_file`, `of_the_page`). A file's own block that says one stands over it.
  No table step: a factory from before has no such row, and its documents
  read with none.
- **A document's discussion is off until it is switched on**
  (`typed::documents::discussion_of`: only `true` is on), whatever door made
  it; `Records::say_on` asks `typed::documents::quiet` beside a model's
  keeper, so nothing is said on one as a whole by any door while it is off,
  with the sentence a page's has. What was said on a document as a whole
  before is kept and read with it. In the client a document is drawn as
  any page, whose drawer's Details have the switch (`views/topicdrawer.tsx`).
- **In the client** (the classic client's `src/shelf.ts`, its cases in `shelf.test.ts`) a
  library's page opens as what it is (`tabOfPage`: a document as its file, drawn as a page since card 735,
  the library and a folder as the library's page; a topic tab that reads one,
  by an address or a link, opens it so and closes itself). A library's and a
  folder's line have no `data-place` (a document's has, card 735), and the carry refuses landing among
  them but a document under its own library's pages (`shelvedAmong`, `documentLands`); its menu (`shelfLines`) offers New page and New
  discussion, which ask the title first (`asking` of kind `new`, `Named`,
  drawn under Resources too), and for a document Rename…, Move to… and Move to Trash. A
  project's library line unfolds into the same lines (`LibraryPages`, in
  place of its first rows). The pages are read again on `project.file.changed`
  of a `.md`, `project.rescanned` and `collection.ensured`, and on `record.*`
  of an id with a `:`. `librarypages.mjs` checks it.

### One page view for every page (card 735)

- **A library's document is drawn and written by the page view** (the owner,
  2026-12-01: "pages are the one unit"). A file tab of a library's document
  draws `DocumentPage` (`views/topicpage.tsx`): `TopicPage` given its file
  (`views/pagefile.tsx`: `FileOfPage`, `useDocumentFile`, `DocumentTools`,
  `DocumentSource`, `documentLive`), so its head, live editor with autosave,
  Contents, margin comments, visuals, Simulate and drawer are a page's. What it
  says is read and saved as stage 2 does (`GET`/`PATCH /api/pages/<id>`,
  `Topics::save` writing the file); its title is its heading. The editor keeps
  what is pasted beside the file and reads links from where it is
  (`DocField` asks `useFileOfPage`). Its tab stays its file's (address, pin,
  Recents); a topic tab that reads one still opens its file tab and closes
  itself. A Markdown file of no library is still `DocPage`.
- **Written together**: `Topics::join`, `send` and `here` take a document
  (`Topics::page`, which is `find` for a page of a wiki and the document for a
  library's, refusing a library or a folder with `Shelved::refused`); its
  events say `project` and `library` (`revised::about_of`), so they are its
  project's.
- **Its revisions are its file's git history** (`topics::filed`): each commit
  that changed the file (`git log --follow --name-only`, at most 200, read
  through `kernel::git::git` as the daemon asks git anything), what the file
  said then read as the document it was (`typed::documents::read`), by its
  author and with its `commit` and `subject`; and what the file says now where
  that is not its last commit's (`commit: null`). The summary is the
  factory's, so every revision says the one it has now. Nothing is kept: it is
  read as it is asked for. The client's History says `Not committed yet` and
  each commit's first line (`Revision.commit`).
- **What a document has of a page** grew to all of a page's but its place:
  `typed::documents::PAGE` adds `status`, `answer`, `followers` and `visuals`
  (both `own`, written by the keeper's methods alone) and the four page
  settings (card 714's Page tab), all kept beside the file. The records'
  door holds a library's page fields to `PAGE` (`models::model_of`,
  `held_as_model`: a field of the library's own called the same is its own),
  so a cover, a status (`page_fits`: one of the four or none) and the own
  fields are held at every door. `Topics::own`, `answered`, `may_follow` and
  the visuals' methods take a document (`held_as_page` reads its discussion as
  off where it says nothing), and `follows::resolve` and `followers::title_of`
  name one. Its followers are told of its being written (`record.updated`
  that changed its title or body, read as `topic.revised`) and of what is said
  on it (`studio::history`'s `followed` and `named`, `named::paged`).
  `Topics::left_making` looks at every library's documents too.
- **A library and its folders have no discussion**: `mw page discussion
  shop-docs on` says each document has its own (`crates/commanded/src/topics.rs`).
- **Moving a document moves its file** (`topics::carried`, from
  `Topics::move_to`): under another page of its own library only (the
  library, a folder, a document), never under itself or to the top or into a
  wiki; before is not read (a document stands by name). Its file, and the
  folder called what it is, are renamed on the disk (`Projects::move_file`,
  then a scan), so git sees a move and the bytes stay. Every document that
  moved (it and those in its folder) is said moved (`document.moved`, `was`,
  `from`, `file`), and what was the old id's goes to the new:
  `Collections::carry` writes the row beside its file again under the new id
  (a row is never given another id: `records_project_stays`), and the keeper
  of histories, as it comes to the move, keeps the old id's lines and earlier
  words under the new id too (`carry_lines`; nothing under the old id is
  changed or taken away), so a comment said a moment before is carried.
  Until then `Topics::document_replies` reads the ids it had (`were`, from
  the project's `document.moved`). Links are written by whoever moved it
  (`relinked`, through the records' door, so each is a change of that page):
  `topic:<was>` in every page and document they may change, and a link by
  where it is in each document of its project; the moved documents' own links
  by where they lead are written from where they are now. The client's tree
  carries a document line onto another page of its library (`documentLands`
  in `shelf.ts`, with cases), Move to… offers its library's pages
  (`documentMovesFor` in `wikis.ts`), and a tab open on it follows it
  (`followMoved` in `views/wikimoved.tsx`), and its folds and those of the
  pages under it go to their new ids (`documentFoldsMoved` in `folds.ts`,
  from what was unfolded before the move).
- **What a document's page has of its file**: Source and Preview draw the file in place of the
  article (`DocumentSource`); its source marks the words said on (`marked` of the page's words) and a
  mark pressed opens them in the drawer (`onMark`, the words' `open`). While it is seen so the page
  leaves its live room (`useLive` given no topic), so the page joins afresh from what its file says
  once it is written in again. A block's Comment, on any page, begins a reply to the page naming the
  block in its drawer's Comments (`beginReply`, `replyBegun` in `views/replies.tsx`), as a
  document's comments did. A comment's mark on a document's line in its library opens its page at
  Comments, the box given the keyboard (the file tab's `comments` hint).
- **A site's route names a library's page** (`design::site::is_topic`, `isTopic` in
  `designsite.ts`, with cases): a document's page by its id, the library or a folder as a wiki;
  `served::sitetopics` reads a library's tree from its files as `shelf` does (`shelf_of`) and a
  document's project and file from its record (`Topic::document`). A picture written by where it is
  from the document (`install/shed.png`) is that file of its project (`besideOf` in `topicsite.ts`),
  put out and served as a page run among the words is (`_frames/<project>/<path>`, `framed`).
- **How a document stands is said as a page's**: the keeper of pages keeps the document model too
  (`Revised::keeps`, `typed::documents::PAGE`), asked in the write that keeps what is beside the file
  (`Collections::keep_beside`, with what was kept there before): `topic.opened`, `.answered`,
  `.closed`, `.standing`, `.untracked` and `topic.discussion.on`/`.off`, by whatever door changed
  it, said in its project's journal and heard by whoever reads its library; no revision is kept of
  it (its history is its file's).
- **A search hit opens at what matched**, a page of a wiki's and a document's alike: the index hands
  the heading a match is under for both (`fts::READ`), and `toPlace` in `views/search.tsx` brings the
  first block that says the matched words after that heading into the middle of the window.
- `DocPage` is a Markdown file of no library's alone: what it had for a library's document (comments,
  marks, its library's properties and Share, a block's Comment, the drawer's Comments and History)
  went with card 735 to the page view.
- **A kept tab of a page run live from before card 734** (`/page/<project>/<path>`
  in what an arrangement kept, `kind: 'page'` in Recents) is read as the
  `livepage` it is and kept so the next time it is written (`fromKept` in
  `tab.ts`, `thingOf` in `lately.ts`); a pinned one is rewritten once by the
  talk tables' last step.

### Where topics are kept

- Topics are a table of the factory's own. A table's place is a project id or
  the factory's own place, `@` (`kernel::place::FACTORY`, which no project slug
  can be). Such a table is declared by a blueprint applied for no project,
  which takes `admin` beside what declaring any table takes; it is kept in the
  factory's database only, never as files (`studio::factory::placed`); its
  records are `@-topics-12`; its events carry `project: "@"`, which keeps them
  in the factory's journal and makes them nobody's to whatever hears by project
  (`runner::whose`), so a handler of any project hears them and narrows by
  what the event names.
- `std/topics` declares `topics` (the model `topic`, `studio::models::TOPIC`,
  struct `Topic`) and `categories`; it is applied when the first topic is made,
  by whoever manages the factory (`topics::Topics::make`); a member is told so.
- A topic's body and summary are `document` fields (Markdown in the row,
  512 KB at most). Topics are readable by whoever reads records; per-topic
  view permissions are not built. `mw page`, `/api/pages`.
- A topic's status is optional: a row whose `status` is empty has none
  (`kernel::topics::status_of`), which is how one is made where nothing is
  said (`Topics::make`, `make_under`, `POST /api/pages` `status`,
  `mw page make --status`, only `open` or `standing`: `made_status`). Use
  one for a question; a wiki's page or a gathering thread needs none. None
  is handed as `status: null`, named in no agent's prompt, and answering is
  refused (`not_a_question`, checked under the topic's turn in
  `Topics::answered`). Clearing it (`record set <topic> status=`, Not
  tracked in the client) says `topic.untracked`; a topic made with a status
  says it. A row an earlier version left empty (only by `record set
  status=` or a records route, since the keeper always wrote `open`) now
  reads as none.
- Every write of a topic's row, by any route, is one write with what goes with
  it: the topics keeper installs into the studio what a write of its model
  also does (`studio::factory::Written`, called in `save_also` with the old
  row): a revision (`topic_revisions`, the `topics` crate's own migrations)
  where the text changed, and the status event (`topic.revised`,
  `topic.answered`, `.closed`, `.opened`, `.standing`, `.untracked`, on
  `journal::HERE`).
  Something new that goes with a topic change is written there, never by one
  route.
- What a model keeps for itself (`own`: a topic's `workspace`, `project`,
  `followers`, `parent`) is refused at every route that writes records
  (`models::own_refused`, in `Records::add` and `checked`) and written only
  by the model's own methods (`Topics::place`, `follow`, `make_under`,
  `move_to`). A new `own` field says which method writes it (`Model::doors`).
- A topic belongs to a workspace or a project, exactly one
  (`kernel::topics::Place`), and is moved somewhere that exists when a node
  starts and when a project or workspace is removed (`Topics::settle`,
  `routes::topics::follow_places`). A page of a wiki may also be shown under
  any project by a link in that project's outline (`link:page:<id>`, *A
  project's outline* in client-panels.md), staying in its wiki.

### Pages and the tree

- A topic is a page of a wiki: it may hold topics under it to any depth, and
  one with no parent is a wiki. There is no wiki table and no folder kind. The
  parent is `parent` (`kernel::topics::PARENT`); the order among siblings is
  the record's own `position`, written only by the keeper for topics.
- How the tree is read (a parent naming no page, and every page of a ring,
  read as none), whether a page may move somewhere and where it lands are
  `kernel::topics::tree` (`Tree`, `landing`, `between`), checked case for case
  with the classic client's `src/wikis.ts` against `crates/kernel/tests/cases/wikicases.json`.
- The keeper's methods `Topics::make_under`, `move_to` and `place` (any page,
  with every page under it, given to another owner; one under another is cut
  loose from it) hold one turn for the whole tree
  (`ARRANGING` in `crates/topics/src/tree.rs`) and each written page's turn,
  and write every changed page in one write (`Collections::put_many_saying`),
  emitting `topic.moved` and `topic.placed`. New changes of where a page is go
  through them. Each, its write done and the tree's turn let go, takes up
  itself what the write left for the keeper of places of the pages whose
  sub-pages changed (`placed_now`, `crates/topics/src/placing.rs`), so a page
  read as the change is answered has its blocks and its order written; the
  keeper that follows the journal takes up whatever is left (card 1022).
- **Placing is not owning** (card 905): a page and the page above it are of
  one owner, a project or a workspace. `make_under` gives a page the owner of
  the page it is under; `move_to` refuses `under` a page of another owner
  (`Refused::Elsewhere`, `landing` comparing `Line.owner`); only `place`
  gives a page another owner, and cuts it loose from the page above it. A
  page so cut loose says `topic.moved` with `placed: true` beside its
  `topic.placed`, and only the latter tells followers. `settle` first cuts
  loose, from each wiki down, a page whose owner is not the owner of the page
  above it (never changing its owner), then puts a gone owner's wiki and its
  pages in a workspace and gives a page with no owner its wiki's. A page
  given back from the Trash goes back under its page where they are of one
  owner, and is otherwise a wiki at the end, which is said; it keeps its
  owner. So reading a page's place needs no tree walk. The tree is read from a few
  cells and no body (`Collections::cells`). A topic an earlier version made
  has no `parent` and is a wiki; nothing is written for it.
- `POST /api/pages` takes `under`; `POST /api/pages/{id}/move` takes
  `{ under: <page>|null, before? }`; `GET /api/pages/{id}` returns `path` and
  `pages`; `mw page make --under`, `mw page move --under|--top [--before]`.
- Deleting a page deletes every page under it, by every route, through the
  keeper (`Written::goes_with`, inside `Collections::trash_saying`'s write and
  once before it, holding the arranging turn, `Written::arranging`, then each
  page's turn via `Collections::changing_all`): one Trash entry holding the
  pages whole (`kept.with`), each emitting `record.removed` with `with` and
  `trash`. Restored in one write (`Written::given_back`) under its parent
  where that exists in its workspace, else as a wiki, reported in the answer
  and `trash.restored`. Deleted for good with each page's attachments and
  revisions (`Written::forgotten`). New per-record keeper state goes in
  `forgotten`; taking several records' turns uses `changing_all`.

### Replies and agents

- Replies are the record's comments, each of which may name what it answers
  (`parent`, `Records::reply`, `studio::replied`,
  `kernel::topics::placed_under`: eight deep, then placed beside the eighth).
  Any record's comments may.
- A reply is edited by its author, and redacted or deleted by a person who
  manages the factory, as any comment is (*Comments and replies* in data.md):
  `Topics::read` hands its `changes` and `deleted`.
- An agent named in a reply, or talked with in its chain, gets a turn of the
  topic (`agents::topical`: `kind: message`, no channel, conversation
  `topic:<topic>:<chain top>`, answering `<topic>#<number>`, prompt from
  `topics::context::prompt` with the topic and chain only). Its answer is
  posted under that reply once, even after a stop (`say_in_topic`), as the
  agent, by `Records::answer`: the daemon says it on the asker's leave, and
  the agent's own scopes are not asked (it may hold no `records:write`); its
  own commands still are, so the prompt is made for each agent asked and
  offers only the commands its scopes run (`context::May`: `page show` with
  `records:read`, `page reply` and `page make --under` with that and
  `records:write`), says its answer is said for it and not to post it, and
  where it may not read says that what it is given is all it has. An error, an empty answer, or an answer that could
  not be said is said there by the factory instead ("`<agent>` could not
  answer: …", "… gave no answer.", "… answered, and its answer could not be
  said here: …"), each once, and counted as `agent.topic.answer`. An agent's
  reply in a topic gives no other agent a turn.
- A page is always named by its path: an agent in a reply is told its path and
  the titles of the pages directly under it, never their text (`About::path`,
  `pages`, twenty named and the rest counted, from `Topics::whereabouts`, also
  in `GET /api/pages/{id}`). An inbox line of a comment on a page shows its
  current path (`OnRecord::path`, in `studio::named`); the client re-reads the
  box on `topic.moved` and `topic.revised` where it has such a line.
- **A reply may ask for a picture or a simulation** (card 791; the owner,
  2026-12-02: somebody confused by Simulate asks an agent in a comment, in
  plain words). An agent asked in a reply on a page, which may read and
  change records, is told last before the reply for it that one can be asked
  for, of the section the reply is on, and the command that does
  (`page/visualise.md`, or on a page of no project `page/visualise-factory.md`,
  whose visual an agent of the factory makes (card 870, A2), with `page/visualise/section.md` or, on the page as
  a whole, `page/visualise/page.md`: files of `behaviours/std/prompts/`, the
  page's project's own first; `topics::asked::visualise_told`, `About::asks`).
  The section is the innermost heading the words commented on stand under, or
  else over them on the page, of the reply or, where it is on no words, the
  reply its chain began with (`section_asked`). It answers that it is being
  made, which is said for it as any answer.
- **Asked so, the visual is the reply's.** `POST /api/pages/{id}/visuals`
  from an agent asks `Agents::page_in_hand` which page and reply its newest
  running turn of a page answers (`topic:%`, its `reply_to`); on that page
  the visual keeps the reply (`Visual::reply`), and the blueprint that makes
  it runs as the agent with `blueprints:run` and `agents:write` added where it
  lacks them (`asked::GRANTED`, `granted`), for that apply alone: an agent
  holds neither (`AGENT_SCOPES`), and asking anywhere else it is refused as
  before. `--changes` is what the commenter asked to see, kept as the
  visual's `asked` and told its agent (`visualise/asked.md`, `std/visualise`
  6 and after). Asked again by anybody not answering there, it keeps no reply.
- **How it came out is said under that reply**, by the factory, once:
  `Topics::follow_visuals` hears `topic.visual` from a cursor kept in the
  journal (`topics`/`visuals-said`), so one made while the daemon was down is
  said as it starts, and says nothing where the factory said the same there
  already (`said_back`). Made, it links to the page and says where on it
  ("The simulation of \"Load\" asked for here is ready in [Scaling
  out](topic:@-topics-1), beside that section and in the Visual tab of the
  page's drawer."); not made, why (`came_out_line`). Checked by the API
  suite's `visualasked.rs`, the CLI suite's `visualised.rs` (the real command
  run by the stand-in) and the topics suite's `asked.rs`.
- **A library's document is asked for a visual as a page is** (card 836).
  A comment naming an agent on a document tells it the same words and command,
  with the document's id. The visual is made by the project's tutor and kept
  as a file of that project.
- No `topic:` link names a document, since its id holds a `:`. So the line
  under the comment names it by title instead ("is ready in this document,
  \"Scaling out\", …"). Nor is the agent offered a link to the document itself
  (`context::cite`). The API suite's `docvisual.rs` checks both, and that one
  kept from the document cannot have an agent read it for them.

### Links and sources

- A link to a project's library names its project's id, `[words](library:<project>)`, or
  `library:<project>/<name>` for one of several (card 1474). `library:<project>` leads to the
  project's one library, or of several to `docs`, else the first by name (`chosen`).
- It is read by `kernel::topics::libraries` (`library_link`) and by `prose.ts` through
  `libraryLinkOf` in `pagelinks.ts`, case for case with `crates/kernel/tests/cases/librarylinkcases.json`.
  A project renamed or its folder moved keeps its id, so the link still leads there.
- In the client it is `LibraryLink` (`views/pagelink.tsx`): the library's mark and the words,
  opening the library's page, found among the pages read (`libraryLineOf`). One the reader
  cannot read is `CANNOT_OPEN_LIBRARY`. A site draws its words alone (`topicsite.ts`).
- In the editor it is a link as any other (`normalizeLink` keeps it whole), opened when pressed
  (`openLinked`). `[[` writes a library chosen by its project (`linkAddressOf`). The daemon
  reads it as a page's name too: `page show library:shop`, `/api/pages/library:shop`.
- A link to a page is a Markdown link to its id, `[words](topic:<id>)`, or
  `topic:<id>#<reply>` for a reply: read by `kernel::topics::linked`
  (`links_in`, `link_of`) and by the client's `prose.ts` through
  `pageLinkOf` in the classic client's `src/pagelinks.ts`, case for case with
  `crates/kernel/tests/cases/linkcases.json`. Nothing in code is a link, nor a picture's marks.
  Something new that reads links reads them there.
- Which pages link to a page is read, not kept: `Topics::linked`
  (`crates/topics/src/linked.rs`, `GET /api/pages/{id}/linked`) reads every
  topic's `body` and `summary` in one `Collections::cells` query and looks
  for the id (2,000 pages of 4 KB: about 25 ms, about what listing them
  takes). It asks `records:read` through `find`, as reading the page does;
  when topics come to be kept from some readers, it leaves out what the
  reader may not read. No table step was added for it.
- What links to what across a workspace (pages, documents, cards and records) is read the same way, as it is asked
  for, by `Topics::graph` (`crates/topics/src/graph.rs`, `GET /api/workspaces/{id}/graph`): a page's links by
  `links_in`, a document's by `pages::made::links`, each thing held to whoever asks as reading it is. The client's
  side is *A workspace's graph* in `client.md`.
- In the client a link is `PageLink` (`views/pagelink.tsx`), found among
  the topics read (`topicsread.ts`) by its id, its title as it is now in
  its `title`. One the reader cannot find (removed, or they hold no
  `records:read`) is `CANNOT_OPEN`, and the words written for it, most
  often the page's title, are never drawn; until the topics are read it is
  `a page`. A hover preview finds a link by `a.page-link[data-topic]` and
  the page's line (summary's first line) in `topics.value`, or reads it
  whole by `GET /api/pages/<id>`.
- Footnotes (`[^label]`, and `[^label]: …` on a line of its own) are read
  by `prose.ts` as `cite` spans and `note` blocks and numbered by
  `notesOf` in the classic client's `src/cited.ts` (first use, then unused); drawn by `Cite`
  and `NotesList` (`views/cited.tsx`). `Prose` lists a text's sources at
  its end, unless `notes="apart"`: a topic's post, whose References are
  drawn by `ArticleEnd` (`views/articleend.tsx`), with Linked from, mounted
  once at the end of the article in `views/topicpage.tsx`.
- The block editor keeps both: links as any link (`normalizeLink` leaves a
  `topic:` address whole), footnotes as two nodes of its own
  (`write/markdown.ts`, with two markdown-it rules, no package), typed by
  input rules and numbered by decorations (`write/noted.ts`); `[[` in it is
  `write/linked.ts`, and in a reply's box `TagBox` (`page`).
- The agent's prompt always asks for footnoted sources and links by id
  (`context::cite`); a topic has no setting to turn it off.

### Topics in the client

- Topics are a rail place of their own after Channels (`side` is `'topics'`,
  `SideView` in the classic client's `src/sidepanel.ts`; Alt and 2, `RAIL` in
  the classic client's `src/shortcuts.ts`; icon `signs.topic`). The channels' panel is called
  Channels (`CHANNELS_CALLED`); its store key is still `channels`.
- The Pages panel (`TopicsSide` in the classic client's `src/app.tsx`, `views/topics.tsx`,
  `views/wikitree.tsx`) is one tree of wikis in `position` order with their
  pages (`listedWikis` over `readTree` in the classic client's `src/wikis.ts`), each with its
  status; a wiki's project is said where its line is pointed at (its `title`),
  never in the line, where it read as the title again. A page holding pages is a fold
  (`TOPICS.page(id)`, dropped once the page is gone, `topicFoldsGone`); closed
  wikis are under a folded Closed (`TOPICS.closed`); each project's libraries are a line beside the wikis, one of
  several libraries folding them (`TOPICS.project`, card 1167). Each panel's Collapse all
  keeps the other's folds (`ofTopicsPanel`); `topicsUnfolded` is its Expand
  all. Fold names from the older two-node panel are dropped when read
  (`NODES_BEFORE`, `turnedNow`).
- It lists the panel workspace's topics (`spaceOfTopic`, `holdsTopic` in
  the classic client's `src/workspaces.ts`). Its search is `topicsFound` (over `topicItems` in
  the classic client's `src/panelsought.ts`): title, summary's first line, status, project, and
  the titles above it.
- For whoever may write records (`mayMakeTopic`) each line has a `+` (makes an
  Untitled page under it, `UNTITLED`, with an inline title field, `TitleField`)
  and a menu: New page, Rename…, Move to… (`views/wikimoved.tsx`, places from
  `movesFor`; for a wiki also other workspaces, behind `askMoving` with
  `wikiQuestion`), Open in a new tab, Move to Trash (with Undo). New page or New discussion (the `+`) at
  the head makes one in the panel's workspace.
- Lines are carried by the general tree carry (`useTreeCarry`; each page sets
  `data-place` and `data-outline`); a landing is one
  `POST /api/pages/{id}/move`, allowed only where `landing` says the daemon
  would accept it. Nothing is drawn ahead of the answer.
- Topics are read when the panel is first shown and again on `record.*` of
  `@`'s table and `topic.*` (the classic client's `src/topicsread.ts`), never with a body. A
  reading the daemon did not answer, or given up as the page is loaded again,
  says they are not read before it empties them (`topicsRead` first): emptied
  while they were said to be read, every page was gone to what follows them,
  and each page's fold and each page in Recents was let go of for good (found
  by card 787; `projectdocs.mjs`).
- A topic is a tab (`{ kind: 'topic', id }`, `views/topicpage.tsx`,
  `views/replies.tsx`, over the classic client's `src/topicpage.ts`, the classic client's `src/replies.ts`; not
  `topic.tsx`/`topic.ts`/`topic.css`, which are a channel's description). Its
  address is `/page/<words>-<number>` (card 1236, as Notion says a page): its
  title's words, small, letters of any script kept, cut at about 60 where a word
  ends, and its number (`n` of `@-topics-n`), or `/page/<number>` for a title of
  no letters (the classic client's `src/pageaddress.ts`, the daemon's `kernel::topics::address`,
  held together by `crates/kernel/tests/cases/pageaddresscases.json`). A wiki's page has the same
  flat form: its wiki is no part of it, so a move, or a rename, keeps the number
  and so the page. Addresses resolve among the topics read (`namedIn`): an id is
  its page; words written as a page's are (`pageNumberIn`) are the page of their
  number where there is one, whatever they say; else the page of that wiki of
  that title, then any page of that title. So an older `/page/<wiki>/<page>`,
  `/page/<title>`, `/topic/…` and `/page/<id>` still open, and the number wins
  over a title of before that is written as a page's words (`release-12` opens
  page 12 where there is one). A library's page has no words and number: its
  address is what it opens as (a document's is its file's, `/shop/docs/guides/install.md`),
  or `/page/<id>` where the topics are not read yet, never its title, which named no page
  read back (card 1383). Failing every page of a wiki, a library's page is found by its
  id, and a document by its title, so an address of before that named one so still opens.
  Several matches are listed as links. Once found,
  the bar says the address as it is now (`topicAsNamed`, `follow`, with
  `replaceState`, no step of the history), and so does Copy link. A project's
  published site places its pages by its own slugs (`design::topical`), apart
  from this. Topics are kept in Recents (`lately.ts`).
- A topic's page is an article or a thread, decided from the topic alone
  with nothing stored (`partsOf` in the classic client's `src/topicpage.ts`, with its cases):
  a tracked question (status open, answered or closed) is a thread
  whatever its body says, its body drawn between the answer and the
  pages (`ThreadPost`; Add post where it has none). Any other is an
  article where its body says something or it has a parent, or where
  Write an article was pressed (kept by the tab until something is saved).
  An article's page is the article alone (`Article` in
  `views/topicarticle.tsx`: summary, body, pages); a thread draws the
  summary and `Talk` (`views/topictalk.tsx`: answer, reply box, replies)
  with a question's post and the pages between. Nothing else is on the
  page: the rest is in the frame's drawer, opened by the gear last in the
  top row (`.topic-drawer-open`; the row, the gear and the drawer's tabs
  are those a document and a page run live have too, `views/pagetop.tsx`)
  and by the status badge by the title (at Details): `views/topicdrawer.tsx`, its plain values in
  the classic client's `src/topicdrawer.ts` with cases. Its tabs are Details (`StatusPick`,
  where it is, the page it is under with Move to… (`WikiMoved`), who made
  it, followers), Page (how its page is drawn where a site of its project
  shows it: template, width, cover and colours, each offered by the
  project's design library, `views/topicpagetab.tsx`; `design.md`, *A
  page's settings*), Comments (`Talk`, `paned`; an article's only:
  `panesOf`) and History (`History`), each counted as a card's are
  (`countSaid`). The page holds the topic and what is kept of the drawer by
  its tab (`useKept`: `pane`, `asked`, `revision`), since the drawer's own
  scope is let go of each time it is opened afresh, and says them to the
  drawer as it is drawn (`sayLive`); the drawer reads the revisions itself,
  for History's count. A drawer of a topic is known by `topicOfDrawer`. A
  reply asked for by an address or an inbox line is kept in view while what
  is above it is laid out (a post's editor loads after the replies, what
  answered it comes over them in Comments), until the reader acts on the
  page. The summary is drawn
  only where it says something or Add summary was pressed; saved empty, it
  goes. A stored choice (replies off, say) would be a field of `std/topics`,
  which factories hold until applied again: avoid one.
- The drawer's tab is kept by the page's tab (`useKept('pane')`), said in
  the bar while the drawer is open as `#comments`, `#history/<n>` or
  `#details` (`showingOf`, `topicShowing`, `shownNow`), and asked for by an
  address (`#comments`, `#comments/r-<seq>`, read also from `#talk` and
  `#talk/r-<seq>` as they were written before, `#history`, `#history/<n>`,
  `#details`; the topic alone puts the drawer away) and by `showReply`
  (an inbox line, a search hit, a link to a reply), through `topicAsked` in
  the classic client's `src/topicshown.ts`, taken up once the topic is read: `answerTo` says
  what it comes to (a reply of a thread is marked on the page, the drawer
  put away). A `hashchange` is taken at the address it changed
  to (`event.newURL`), since by then the bar may already have been put back
  to the tab showing.
- Body and summary are read by everybody (`Prose`) and, for whoever may
  change the topic, written in place, always, in the block editor
  (`DocField` in `views/topicdoc.tsx`), as Notion's pages are: there is no
  Edit, Done, Cancel or editing state. Each saves itself
  (the classic client's `src/topicsaving.ts`, with cases): `SAVE_AFTER_MS` (a second) after
  typing stops, at once on Ctrl or Cmd and S (the editor's `Mod-s`, or
  anywhere on the page: `pressOf` in `topicediting.ts`), and as the page is
  left (hidden, closed, the tab put away), with `keepalive`. What is typed
  and not yet saved is kept by the tab (`draft:<name>`). The head says how
  that stands, small (`Saving…`, `Saved`, `Not saved`: `savedSaid`), after
  the title at the end of the page's path (*A page's title at the end of its
  path*, `client-panels.md`, card 848). No row of tools stands over the
  page (the owner, 2026-12-17: "move this bar into design"): what is done
  to words is on the bar over them and by its keys, Comment is a button of
  the head beside Design, and what that bar lacks is in Design's Writing
  (`views/topicheld.tsx`).
- **A save** goes through `PATCH /api/pages/<id>` (`Topics::save`):
  `fields`, `base` (what each document began from, as the daemon keeps it)
  and `sitting`. Where the document was changed elsewhere meanwhile (another
  person, an agent's whole text through `record set`), the daemon puts the
  two together a line at a time (`kernel::merged`, the merge `shaped`
  uses). Where both changed the same lines differently nothing is written
  and both are never kept silently: the answer's `conflicts` hands back each
  such document, what it says now (`there`) and its places
  (`kernel::merged::places`), and the page asks which each place says
  (`views/topicchoose.tsx`, Yours or Theirs), saving nothing till then, and
  saves what was chosen from `there`. What the same sitting saved itself
  since its base is no change made elsewhere (card 847): the daemon keeps,
  for the life of its rooms (`live::Rooms::own`), what each document reads
  as after a sitting's save that was written as it was sent, and a later
  save of that sitting finding it there writes what it sends as it is. A
  page typed on while its save was on its way sends its next from what it
  sent, so without this a library's document, which the daemon reads back
  from its file in its own form, asked its one writer to choose between
  what they typed and what they typed a moment before. A save put together
  with a change made elsewhere is not taken so: the next is merged again,
  and the change is kept. A library document's words keep the spaces of
  their first and last lines (`pages::document::body_of`): a word and the
  space after it, saved as they are typed, are read back as they were
  saved. One save of a document is on its way at a time; `typedalone.mjs`
  checks both with saves held both ways. The editor writes back every block
  nobody changed as the very text it was read from (`keptDoc` in
  `write/kept.ts`, `keepAs` once the room's steps come to what is kept),
  and a block written again marks a character only where it would read
  otherwise (`escaped` in `write/markdown.ts`): a page opened and left is
  the same text byte for byte. A document that says what it began from
  saves nothing, forced or not: a sitting with no typing never saves. A
  change made elsewhere while nothing is typed is taken in as it is, its
  base with it: the page that saves puts it into the editor as its own
  steps, sent to the others. A page that goes says so before the page that
  takes its place (the same tab shown again) says it is here, and says
  nothing after (`topiclive.tsx`), so that a page gone is never the one
  that saves. `keptbytes.mjs` checks it; a save answered while more was
  typed saves again from what it sent (`afterSave`).
- **What the daemon keeps that the page did not type** (a change made
  elsewhere while nothing is typed, or what a save was put together as) is
  put into the editor as a change of only what differs (`replace` on the
  editor's handle: `findDiffStart`, `findDiffEnd`, not added to undo), so
  that nothing is drawn anew and the cursor stays. A format pressed on the
  bar is a transaction of the editor and nothing more; the editor is made
  once, as the page is.
- **One revision per sitting.** A page names its sitting afresh as it is
  opened and each time it is left (`sittingName`), and each save says it.
  What is saved again in the same sitting, by the same somebody, within
  `kernel::topics::SITTING_MS` (ten minutes) of the last, is kept in the
  same revision (`kernel::topics::folds`, with cases; `topic_revisions`
  keeps the sitting, a column added by a step at the end), and
  `topic.revised` is said only as a revision begins. The topic as it was
  made stays its own revision; a save by any other door is always one.
- **Written by several at once**, as Google Docs is (`views/topiclive.tsx`,
  `write/collab.ts`, `topics::live`). The daemon is the one authority over
  each document open, in memory alone: a room with the text it last saved
  (`base`, at version `based`) and every step sent since. A page joins
  (`POST /api/pages/<id>/live`), sends its own steps at the version it has
  (`/live/steps`: taken, or handed the steps it had not seen, which it puts
  under its own and sends again), and hears others' as they are taken
  (`topic.live.steps`, passed on, never kept). The steps are ProseMirror's,
  as JSON, which the daemon keeps and hands on and reads nothing of; the
  layer that puts others' under a page's own is ours, on
  `prosemirror-transform` (no other package). Of the pages that may write a
  document, one saves it (`leads` in `topiclive.ts`: the first by name of
  those here), as a page saves itself alone, saying the room and the
  version it saved (`live` of the save: `room`, `version`), and the room
  then holds that text as its base, which a page joining goes from. A save
  whose text holds steps of the page's own the room has not yet taken (a
  choice put in, a summary removed, a save the room asked for: each sends
  its steps and saves at once) says beside them what the document says at
  that version (`live.text`: its own steps undone, `confirmedDoc` in
  `collab.ts`), and that is the room's base; where that cannot be worked out
  it names no version and the room keeps the text it had (card 1063: named
  as the room's text, the text saved had a page that joined do those steps
  again, and save what came of it; `chosentogether.mjs`). Waiting for the
  steps to be taken first would not serve a room that takes none till it is
  saved, nor a page that is leaving. Where what a save writes would be read
  back as another document than the one the page has at that version
  (Markdown has no way to write lists one after another, which it reads as
  one list, nor an empty line in an item or at the end), the save says that
  document beside it (`live.doc`, `heldApart` in `write/markdown.ts`), the
  room hands it to a page that joins (`doc`), and the page goes from it, not
  from the text (`baseOf`; card 1209: from the text alone, a page opened
  after Enter twice in a to-do list and `[] ` typed there held one list
  where the others held three, and words typed at the start of an item went
  in four places earlier, in the item before; `togetherlines.mjs`). The
  steps up to a save are kept a while (`KEPT_BEHIND`), so that a page still
  behind the save is handed what it has not seen as any page behind is,
  and is not told to join afresh (card 1005: told so, a page put the saved
  text back over what it had typed, and its next save took the words out of
  the document); a page that finds the room past it as it asks again sends
  no steps at the version it has to be handed them (`catchUp`). A save
  naming a room let go of (the daemon started again since) changes nothing
  of the one there is now. A
  whole text saved by any other door (an agent's) is put together with the
  page's by that page's save, and what it came to is sent to the others as
  steps. A page that joins is never handed a room whose text was written
  over since with nobody left in it (card 1687): the room keeps what the
  page was kept as when it last knew, and where that is no longer so, and
  nobody was heard from for a minute, it is made afresh from what is kept.
  A page that went without saying so (its browser closed at once) is
  counted in it for that minute: what it would bring is waited for two
  seconds (`BROUGHT_WITHIN_MS`), and then the room is made afresh. Steps sent before the rewrite
  do not show that anyone is still there. Steps sent after the rewrite keep the room and its unsaved edits. A page
  in a room made afresh joins it as any page does whose room is gone.
  `pagerewritten.mjs` checks it.
  Who is here, and where their cursors and selections are, is said
  as it changes and every `HERE_EVERY_MS` (`/live/here`,
  `topic.live.here`, passed on to readers of the topic alone, never kept):
  their faces at the head, each in a colour of the palette by who they are
  (`inkFor`), and their carets with a flag naming them and their selections
  in the editor (`cursors` in `collab.ts`, mapped to the page's version
  through the steps taken since). Events of `topic.live.*` are no change of
  the topic (`topicOfEvent`), so nothing reads it again for them. Started
  again, the daemon has no rooms: a page that sends to one is told to join
  afresh, saves what it shows first (put together with what was saved; a
  save on its way is waited for, and what is typed meanwhile saved too), and
  carries on; so does a page whose steps from the room no longer go onto
  what it has. Where the room is from another text than what it saved, it
  goes from the room's text, its base that text and never what it saved,
  and the page that saves puts what was saved in as its own steps, so that
  nothing it saved is taken out. `together.mjs` checks it with two people,
  and `typedalone.mjs` two typing at once.
- **Comments on chosen words of an article**, as Google Docs has them
  (`views/topicwords.tsx`, on what a library document's comments are made
  of: `anchored.ts`, `views/anchored.tsx`, `write/selected.ts`). Comment
  on the bar over words chosen, or Ctrl or Cmd, Alt and M, opens a card
  beside them in the page's right margin (`views/topicmargin.tsx`), where
  every comment has a card at its words' height inside the article that
  scrolls, so that it follows its words as the page scrolls and as lines
  above change; the later of two that would overlap stands under the
  earlier, and one that would meet a box of the article's stands under it
  (`stacked` in `anchored.ts`, with cases). Only the card being written in
  has a box to answer in. Where the page has no room beside the text (a
  phone, a narrow page) or its drawer lies over it, a card opens in the
  drawer's Comments instead, and the editor leaves the margin to the page
  (`pageMargin` of `Writer`); what
  is said there is said on the topic's record (`POST
  /api/records/<id>/comments` with `anchor`), so it is a reply in Comments
  too, quoting its words (pressed, the page is brought to them, chosen) or
  saying they are no longer there; an answer in its card is said in reply
  to the first of it, and drawn under it there. The words are marked by the
  editor while what was said on them stands open, and never written into
  the text. Resolve (on the card, or in Comments) is said as a comment of
  its own on the words with `resolved: true`, Reopen with `false`, the last
  that says either being how they stand (`resolvedOf`, `resolvedChains`,
  with cases): nothing said before is changed, and a resolved comment stays
  in Comments. Only an article's words take comments, and only from whoever
  may change the topic. `wordcomments.mjs` checks it.
- **Words anywhere on the page take comments** (`views/pagewords.tsx`): its
  References, a table, a diagram or a box drawn in the article, its info
  box and series, its note at the top, its summary. Each such part says
  what it is (`data-part`); words chosen in one have the same bar with
  Comment alone, and Ctrl or Cmd, Alt and M. The comment is anchored as an
  article's is, with the part it is in (`part` of `kernel::anchor`, with
  cases), found again there as the page changes, and marked by the
  browser's highlights (`CSS.highlights`, nothing of the page changed); a
  press on a mark opens its card, which stands beside its words in the
  margin as an article's does (`elsewhere`), in the drawer where there is
  no room. The summary's editor tags its comments `summary`. A picture,
  chosen or pressed, says it takes no comment. Only whoever may change the
  topic may comment, as anywhere on it. `pagewords.mjs` checks it.
- **Underline and Strikethrough** are on the bar over words chosen, kept as `++` and `~~` (the owner, 2026-12-02);
  a card's box still has neither (`write/tooled.ts`).
- **A comment changed where it is drawn** (`views/changing.tsx` over `changed.ts`, its cases in `changed.test.ts`):
  its menu (Edit on one's own; Redact and Delete for whoever holds `admin` and `elevated:erase`, offered as held once
  elevated) and the box in place of its words, the one being changed kept in one signal so that a thread read again
  keeps what is written. Drawn by `CommentLine` (the margin, a document's drawer, a pin, a mockup), `replies.tsx` (a
  page's Comments) and `journey.tsx`'s `Line` (a card's and a record's Comments). One deleted says who deleted it, when
  and why, and is in no count the client keeps. `useJourney`, a page and the inbox read again on `comment.*`.
  `changedcomment.mjs` checks it.
- **Comment beside Design** in an article's head (`comment` in
  `views/topicpage.tsx`), to whoever may change it: with words chosen in
  the article it runs `comment.add`, as the bar over them and Ctrl or Cmd,
  Alt and M do; with nothing chosen it opens the drawer's Comments, its box
  given the keyboard, to say something of the page as a whole. A press
  keeps the keyboard in the article. Under 480px it is its mark alone, as
  Follow is (`topicpage.css`). It ended the row of tools that stood
  over the page until that row was taken away. `commenttool.mjs` checks it.
- **Design's Writing** (`Writing` in `views/designpanel.tsx`) holds what
  that row offered and the bar over words chosen does not: Block of code,
  with its keys. Pressed, it asks the page (`askTool`, `TOOL_ASKED` in
  `write/blockasked.ts`), which uses it on the document last written in,
  where its caret is (`useHolding` in `views/topicheld.tsx`).
  `commenttool.mjs` checks it.
- **A whole passage takes a comment.**
  Words chosen over several blocks (paragraphs, a list, code) are an
  anchor whose `quote` is the passage, a line for each block
  (`kernel::anchor`, at most `MOST_PASSAGE` characters; `passageOf` and
  `passageFound` in `anchors.ts`, with cases): found again by its lines in
  order, under the same headings first, then by its first and last lines
  where something between changed; marked over every block, its card
  beside its first line (`rangeOf`). There is no Ask apart from Comment
  (the owner's word, 2026-12-01): an agent named with `@` in a comment
  answers under it as a named agent does. `passagecomment.mjs` checks it
  with a stand-in tutor.
- **A comment shows an agent working on its answer** (the classic client's `src/replying.ts`
  with its cases, `replyingkept.ts`, `views/turnsunder.tsx`): under the
  last comment of a conversation an agent was asked in, followed from
  `agent.turn.queued`, `.started` and `.finished` as they come (a turn says
  its conversation as it is queued or begun: a topic's chain or thread of
  comments on words `topic:<topic>:<its first>`, a card's comments
  `card:<card>`, a channel's thread `thread:<its first message>`; its end
  says only which turn): waiting its turn; answering, with a turning mark
  and how long so far (the page's own clock, which asks nothing); nothing
  once it has answered; why it could not, with Try again, which says the
  last thing a person said there again; and, at once, where everybody named
  is an agent that is stopped or leaving, that nobody named will answer.
  In a card in the margin, the drawer's Comments, a card's Comments and a
  channel's thread. `turnsunder.mjs` checks it with stand-ins.
- **Threads fold** (the classic client's `src/threadfold.ts` with its cases,
  `views/threadfolded.tsx`): a thread of more than two comments, or with
  one of about more than eight lines, starts folded to its first comment
  and "N more", its newest and any naming whoever reads (`@` and their
  handle) staying in sight where they stand; unfolded it has Fold under
  it. A long comment starts cut to its first lines with Show more, but
  where it names whoever reads. Drawn so in a card in the margin and in
  a document's drawer (`ThreadCard`), and in a topic's Comments
  for a chain begun on words (`replies.tsx`; other chains keep folding
  past their third reply). What somebody turned from how it starts is
  kept in this browser under their account (`threadfoldkept.ts`, at most
  400), by the thread's record and first comment, so the margin and the
  drawer fold together. The command `comment.fold` (no key of its own;
  the palette, or one bound in System › Hotkeys) turns the thread that has
  the keyboard or the card being written in. A press on a fold does not
  make its card the one written in. `threadfold.mjs` checks it.
- A thread seen open (whole for being short, or opened) is not folded by what is said in it next, by
  anybody: it stays open until it is folded or the page is opened again (`sawOpen` in
  `threadfoldkept.ts`; the owner, 2026-12-02). `threadfold.mjs` checks it.
- **Naming somebody in a comment.** Every box a comment or a reply is
  written in (a new comment on words, a card's answer, a library
  document's, a record's in its drawer) is the composer's `TagBox`
  (`AddComment` in `views/comments.tsx`): `@` offers who can be named,
  arrows and Tab or Enter choose, Escape puts the list away before
  anything else hears it, and the name is written as the composer writes
  one, so the daemon tells them in their inbox as it does a mention
  anywhere; in a topic's, every agent and `[[` for its pages. A comment's
  words are drawn as a channel's message is (`Prose`): links, links to
  pages, code, emphasis and names as mentions. Groups are not offered, as
  the composer offers none. `commentnames.mjs` checks it.
- **Visuals** (`views/topicvisual.tsx`, `visuals.ts`, `topics::visuals`,
  `kernel::topics::visual`, the blueprint `std/visualise`). Simulate on the
  bar over words of an article (it costs one agent turn, which its tip
  says; nothing runs until it is pressed) asks one of the page's project's
  agents (the agent in the role `tutor`, or one named) for a moving picture
  of them: `POST /api/pages/<id>/visuals` keeps the visual with the page,
  in its `visuals` (a model field its keeper alone writes), as being made,
  its file named `visuals/<page>-<n>.html` in the project, and starts
  `std/visualise` as whoever asked. The blueprint asks the agent in the
  words of `std/prompts/visualise.md` for one page of HTML that stands
  alone and plays like a short explainer, takes the page out of its answer,
  writes it as the file (`fs.write`) and says how it came out
  (`topic.visual`, an action, kept only while it is still being made): made,
  with who made it and what it cost, or not and why. The drawer opens at
  Visual: what is being made and by whom, then the visual in a frame of its
  own (a project's page, sandboxed) that the drawer plays, pauses and
  scrubs through by `postMessage` and that says where it is; a strip of
  what it is of, who, when and the cost; Ask for changes, Make again, Put
  in page (a line under the passage that draws it running), Full screen
  and Remove (its file into the Trash); Made again by chooses another of
  the project's agents for Make again and Ask for changes. **A page of no
  project** (card 870, A2; `topics::attached`) has its visual made by an
  agent of the factory's (`std/visualise` 7 applied in no project: a tutor
  of no project, or one named), kept as an attachment of the page (it has no
  folder; `Visual::attached`, one name per asking, the one made before into
  the Trash as it is made again, and found by its name as the step is asked
  again where the daemon stopped before it went, `topic.visual.before`
  reading it for Ask for changes), and played in the box any attached page is (`ViewFrame` from
  `/api/attachments/<id>/view?whole=1`, no padding of its own) by the same
  protocol; one whose attachment was taken away by hand says so, with Make
  again and Remove. Made again by offers the factory's agents there, and Put
  in page is not offered. With every tutor passed over as whoever asked may
  not ask them, it says what they hold (`passed`), not that there is none. While it is made it is watched
  (`views/visualmaking.tsx`, `making.ts`): its agent's turn is of a conversation of the asking's own
  (`visual:<page>:<visual>:<asked at>`), by which the client follows the turn's own events from its start (`watching.ts`, since its first
  words may be said before the drawer is drawn)
  (`agent.turn.queued`, `started` and `finished`, and `agent.output`, what its program printed as it
  went, each but the last saying the conversation: for a packaged program each piece of text as it is written and each tool as it is reached for,
  for a bare command its whole answer once it ends), and says the stage it is at (reading the passage,
  planning what to show, drawing, checking it plays), the plan its agent begins with (`Plan:`, one to
  three sentences, as `visualise.md` asks), a sketch of the page drawn with no script from what is
  written so far, or a skeleton of the plan, how long it has taken and, once the turn ends, what it
  cost (a turn's events say no cost before its end); Stop (`POST /api/pages/<id>/visuals/<v>/stop`,
  `mw page visualise <page> --stop <v>`) says it was stopped and by whom and stops the blueprint,
  which ends the turn. However else its run fails (its agent's turn above all: a program out of what
  its account may spend, or signed out), `std/visualise` 5 says it was not made, with the first line of
  what failed (`on_fail`, `kernel::topics::visual::why_of`), and its instance stopped by its id
  (`mw stop`), that it was stopped (`stops`); 4 said neither, and a page asked for one stood as
  being made for ever (card 745). What was left so is said failed as the daemon starts, before
  anything is taken up (`Topics::left_making`): a visual being made whose instance is over says
  what that ended with, and one with none, that it was stopped; a second start finds none. Made while watched, it plays at once. What the turn prints says its conversation too
  (`agent.output`'s `thread`), so a page that came to it after it began follows it from the next
  thing it prints.
- **Visuals picked as a page is written** (`topics::picked`, `kernel::topics::visual::Written`, `std/visualise`'s
  `kind: pick`, `write/visualmarks.ts`). There is no blueprint that writes a page: an agent writes one with
  `mw page make` or by saving it, as anybody does. So the factory hears `topic.revised` said by an agent
  (`follow_writers`, one page after another) and, where the page's project says its writer picks visuals
  as it writes (on, three at most a page, unless it says otherwise), starts `std/visualise` to pick, as the
  factory, keyed by the page. The setting (a project setting since card 688) is the one row
  of the project's table `page-visuals` (`kernel::topics::visual::TABLE`, the model `page-visuals` whose
  `fits` checks `on` and `most` from 0 to 10 at every door), beside its board, given as the board is made
  and to a project from before as the daemon starts with what the journal kept of it
  (`follow_boards`, `Topics::given_written`), mirrored in the project's `pages` settings file, and changed
  as any row is: a cell of the table (beside the board so as to be no line of its own, and no table of the
  board's Details either: `SETTINGS` in the classic client's `src/sits.ts`), the file, `GET`/`PUT
  /api/projects/<p>/visuals` and `mw page visuals <project> [on|off] [--most N]`, the drawer's Visual and
  the palette's *Visuals picked as a page is written* (`views/visualsetting.tsx`, for the project in
  front), each saying beneath it that asking for one at will is never limited; Search finds its row by
  its name. `std/visualise` 4 reads the row (`rows.read`) as it picks, told how many the page has
  (`have`). A page written again meanwhile adds none. The writer is asked, after its text (its turn queued behind the
  one writing it), in `visualise/pick.md`, for as many passages as the page lacks of the most, two lines each
  (`PASSAGE:` its words as the page says them, `SHOWS:` what it shows and why that helps); each named is
  asked for through `topic.visualise` as Simulate asks for one, anchored to its words as the page reads
  them (`read_as_shown`, `anchor_of`), under its heading (`placed`), with what it shows kept on the visual
  (`shows`, in the strip, and in the words its agent is asked in, `visualise/shows.md`). Any blueprint asks
  through the same action (card 748): `simulation: true` for a simulation, `heading` for a section, whose
  words are the section to the next heading as great (`kernel::topics::visual::section`, as the client's
  `partOf` hands them; a heading the page has not is refused, naming those it has), or `on` for words as a
  comment keeps them; each then goes through `Topics::visualise` as a person's asking does. A person asks the
  same of a page by `mw page visualise <page> --pick` (`POST /api/pages/<id>/visuals/pick`). In a project
  with environments every one of these runs under one (card 1162): the one named (`--environment`,
  `environment` in the body), else the project's only one, else refused naming them
  (`environments::held::taken`, `Engine::environment_taken`), before anything is kept; `topic.visualise`
  asks under the environment of the instance that calls it. Picked as a page is written, where the project
  has several, nothing is asked and the page says so once among its visuals, as a failed one of kind
  `pick` (`kernel::topics::visual::unpicked`), never made again. A passage
  with a visual made has a play mark after its words in the editor (words asked for with no place, as
  `mw page visualise <page> <words>` asks, are found where the page says them), which opens the drawer's Visual at it,
  and is a stop of `] v`. Put in page stays the person's choice. A heading's or a diagram's menu asks
  for a simulation of its section (a real-world scenario its ideas are dials
  of) and, once one is made, See it in action opens it. Words chosen again,
  or a section shown again, open what was made for them. `visualise.mjs`
  checks it with the stand-in as the tutor; no real agent is ever run in a
  check.
- Whoever may only read has the article read, with link marks beside its
  headings. `liveedit.mjs` checks it all.
- **Typed in place** (card 1221, P2): a `section`'s, a `columns` block's and a `cards` block's words are blocks of
  the editor, not a drawing (`write/laidread.ts` reads one, at the top of the text or of a part of one, closed, read as
  its layout and its id among the keys it hides, as a `layout_block` holding a `layout_part` a section, column or card;
  `laidframe.ts` says which and what of each is its frame). Its fence, language and keys are kept on the block, and
  `kept.ts` writes one nobody changed as the text it was read from, and one that changed with that text's frame (its
  opening and closing lines, its keys, the lines `---` between parts) and each part kept as a document is, only its
  changed blocks written again; blocks of a part written whole are written close (a heading's words on the next line),
  a rule in a column `***`. A block of code keeps its fence (`fence`), longer only where what it holds needs it
  (`fenceFor`). Drawn by `write/laidview.ts` with the page's classes (`.laid`, `.laid-column`), its id worn as
  `data-block`; Edit as text there is a box of its text as the page holds it (`blockTextAt`), Done replacing the block
  with what it says as one change. `laidkept.test.ts` takes every layout block of `blockidcases.json` and the guides
  through byte for byte; `typedinplace.mjs` types in a section and a column, and two people in one column.
- **Drawn as read while it is written**, as Notion and Obsidian's live
  preview do (`write/drawn.ts`): a table, a diagram (`mermaid`) and a box
  are drawn in the editor as the page read draws them (the table by `Prose`,
  links, marks, full width, Chart and its chart; the diagram by its
  renderer; a box the article draws apart as a line saying where). Its text
  shows only when asked for (card 696: a press that turned a table into its
  text was a surprise): Edit as text at its top right (shown as it is
  pointed at or chosen; always, under it, on a phone), Enter with it
  chosen, or `block.text` (Ctrl, Shift and E) for the drawing the caret is
  beside, puts the caret in its text (in a table, where the cell last
  pressed is written), with Done over it. It is drawn again on Done,
  Escape, the caret leaving it, or the editor losing the keyboard until it
  comes back with the caret still in it; a diagram is drawn under its text
  as it is typed. A press on a drawing chooses it whole (outlined by the
  ring) and writes nothing; the arrows choose a drawing beside the caret the
  same way and go on past it, so nothing opens by being arrived at; a letter
  typed with one chosen is dropped, and Delete takes it away as it would a
  picture. A caret put into a hidden text by anything else (undo, Vim)
  chooses it whole, or shows its text where that change made or changed it
  (the `/` menu's box, a paste). Words dragged over in a drawing stay chosen
  and have Comment over them (`views/pagewords.tsx`). Its
  text is only put out of sight by a decoration: nothing of the document
  changes, so undo, writing with others, comments on words and saving go on
  as they did, the text kept byte for byte. A project's page on a line of
  its own, pictures and a page's links were drawn in the editor already;
  footnotes are their marks and numbered notes there, and the References
  are drawn after the article. `tablesdrawn.mjs` checks it.
- History reads `GET /api/pages/<id>/revisions` (each with `who`, named as
  a record's history names people, and `through`, a blueprint's instance)
  again whenever the topic's `updated` changes. What it works out is plain
  values with cases in the classic client's `src/revisions.ts` (`historyOf`: newest first,
  what changed, which earlier one a revision says all of again, shown as
  restored), and the difference in the classic client's `src/worddiff.ts` (lines first, then
  the words of each run that changed, Myers' way, written here; a run with
  nothing in common but spaces and marks is said removed whole, then added
  whole). Restore sets title, body and summary through the same `PATCH`,
  which makes a new revision: no route of its own. Replies are
  a tree with a box under each (`tree`, `startsFolded`: chains longer than
  five fold after the third, never the one with the answer); the answer is
  shown first in Comments while the topic stands answered.
- A page shows its path above its title (`crumbsOf`), an editable title for
  whoever may change it, and the pages directly under it with *+ New page*
  (`freshPages` in the classic client's `src/topicshown.ts`). It is re-read for events of itself,
  of pages above or under it, of pages moved to or away (`movedHereOrAway`),
  and where the read topics show other children (`underOf`). An inbox line of
  a reply opens it with its drawer at Comments at that reply (`showReply`).
- A page's status is chosen in its drawer's Details by whoever may change
  it (`StatusPick` in `views/topicdrawer.tsx`, a `RowMenu` of
  `statusChoices`: the four, Answered only by marking a reply, and Not
  tracked for none); with none it shows Add status there and nothing by
  the title, and its replies offer no Mark as the answer (`mayAnswer`). The panel says a status beside a line only where it
  is answered, closed or standing (`statusSaid`).
- **A page's icon** is its `icon` field, a model field of `topic`
  (`typed::models::TOPIC`, set aside so it is no column of a view to begin
  with; a table an earlier version made is given it as the model's is
  read): an emoji, or the name of an icon of the client's set (Lucide's
  names, `book-open`), which may say a colour of the theme's after a colon
  (`book-open:blue`, `kernel::topics::ICON_COLOURS`, the board kinds'
  colours, drawn as `.tag-<n>`), or nothing for the plain page's. An icon
  of the set with no colour and the plain page's are drawn in the colour of
  the text, monochrome (the owner, 2026-11-30); an emoji is as it is. The
  picker offers the colours on its Icons tab. The daemon keeps
  what it is given and knows no set; `kernel::topics::icon_said` (with
  cases) is what `mw page icon <topic> <emoji|name|none>` holds a word to,
  and `pageIconOf` in the classic client's `src/pageicon.ts` reads the field the same way,
  drawing anything else as the plain page's. It is changed as any field is
  (`PATCH /api/records/<id>`, `record set <topic> icon=…`), a line of the
  row's history (`changed its icon from nothing to 📘`) and no revision.
  It is drawn by `PageIconDrawn`/`FieldIcon`/`TopicIcon`
  (`views/pageicon.tsx`, a square of the size asked whatever it holds) in
  the tree, on the tab, in the crumbs, before a link and in its card, in
  Pages in it and Linked from, in `[[`, a search's hits and an inbox line;
  and large above the title (`TopicHeadIcon`, `views/topicicon.tsx`): for
  whoever may change it a button that opens `IconPicker` with `emoji`
  (Emoji and Icons tabs, `crates/emojis/shipped/emoji.ts`, a box, Remove); with none, Add
  icon in room kept above the title, shown where the head is pointed at
  (always under a finger). In the tree a page's line is drawn as a line of
  a project's tree is (`marked`, *A line's toggle and mark* in
  `client-panels.md`): the box that folds it where it holds pages (a plus,
  a minus while unfolded), its room where it holds none, then its icon,
  then its title; the icon is never swapped for anything (the owner,
  2026-11-30). For whoever may change the page the icon is a button of its
  own (`TreeIcon`, `views/treeicon.tsx`, `Change the icon of <page>`) that
  opens the same picker under it; the title still opens the page, the box
  still folds it, and a carry begins only on the title. For anybody else
  the icon is part of the title's button. Where its reader chose chevrons
  (*Tree folds*, `folds` of their appearance, `client.md`), a page that
  holds pages shows its icon in its fold's square instead
  (`.page-fold-mark`), which turns into the chevron while its row is
  pointed at or its arrow has the keys, as Notion's does, and a page that
  holds none its icon where a line's mark is; under a finger the chevron
  is always what is there. The tree's lines run to one square at every
  depth either way (`joined.mjs`), and nothing moves. Checked by
  the classic client's `scripts/pageicons.mjs`.
- **A page's cover** is two model fields of `topic` (`typed::models::TOPIC`,
  both set aside from views): `cover`, what is drawn, and `cover_position`,
  a number from 0 to 100 for how far down the picture its band shows (the
  middle where empty). Apart rather than one text because a library's path
  may hold any letter, so nothing after it could be told from it; because
  the position is held to its range as a number; and because moving the
  band is its own line of history (`changed its cover position from 50 to
  30`). `cover` is `attachment:<id>` (one of the topic's own attachments,
  `ratt_…`, so read by whoever reads the topic), `library:<path>` (a
  picture of its project's files from the top of the project, read as the
  library is; refused on a workspace's page), `gradient:<name>` or
  `colour:<name>` (`kernel::topics::cover`, with cases; the client's
  the classic client's `src/pagecover.ts` reads it the same way and draws anything else as
  no cover). Every door that writes a record asks the model
  (`Model::fits`, `typed::models::values_refused` in `Records::add`,
  `checked` and the rows laid in) and refuses anything else; `checked`
  also asks that an attachment named is the topic's own
  (`Records::attached_own`). Nothing in it is ever an address to fetch.
  `mw page cover <topic> <gallery>|--file F|--library P|none [--position
  N]` (a file is attached first). Drawn on the page only, never in the
  tree: `TopicCover` (`views/topiccover.tsx`, `pagecovers.css`) a band as
  wide as the page, 240px (160px on a phone), `object-fit: cover` at the
  kept position, the icon's row over its foot (`.is-covered`, which lets
  the pointer through to the cover's buttons beside the icon); Change
  cover, Reposition (drag, arrow keys; Save position, Cancel) and Remove
  where it is pointed at (always under a finger, at its top on a phone,
  out of the icon's way); Add cover (`AddCover`) beside Add icon, shown as
  it is. `CoverPicker` has Gallery, Upload (file, paste or drop,
  `POST /api/records/<id>/attachments` first) and Library (the pictures
  under the project's `documents` tables' folders, `libraryPictures`). It
  sits under the head that is held while the page is written (z-index 4),
  and the Contents column under it. Checked by the classic client's `scripts/covers.mjs`,
  the API suite's `topiccovers.rs` and the CLI's `topics.rs`.
- New fields the panel lists are in `TopicLine` read in `lineOf`; new things
  its page shows are read in `wholeOf`. Checked by the classic client's `scripts/topics.mjs`,
  `wikis.mjs`, `wikidrag.mjs`, `pagemoved.mjs`, `topicpage.mjs`, `wikipage.mjs`, `cited.mjs`.


### Words of an article read beside a page (card 1272)

A link of a page opened beside it shows the article the factory read of it (`POST /api/articles`, `paging::articled`).
The article is no record: it is a file of the factory's under `articles/`, by the key of its address, kept for
whoever opens it from a page they may read. So what is said on its words is said **on the page whose link opened
it**, as a comment on words of a part of the page that is not its text (`kernel::anchor`'s `part`): `article:` and
the article's key (`kernel::onarticle::part_of`, which `POST /api/articles` answers as `part`). That keeps the
comment with what already decides who reads it (the page: its place, its table, who may comment there), lists it
in the page's Comments with the rest, and needs no new store, event or table; the page says its address, so the
key leads back to it (`linked_as`), and a comment on an article the page says no link to is refused (`say_on`).
An address that the page no longer says leaves the comment where it was, said of an article it no longer has.

In the drawer (`views/articlewords.tsx`), words chosen in the article have the bar with Comment alone over them, as
a page's References do (`pagewords.tsx`, whose finding of words it uses); what was said on them is marked by the
browser's highlights (`commented-article`); a mark pressed, or a thread in *Comments on this article* after its
words, opens its comments at the drawer's foot (`ThreadCard`, the article in sight over it). Among the page's own
Comments it quotes its words as any comment on words does, and pressed opens the article beside again; the client
finds the address by the same key (`articlepart.ts`), and says the words gone only once the page says the link no
more. From a terminal:
`mw record comment <page> --on <quote> --article <url> <words...>`.

An agent named there is asked as on any of the page's words (`agents::topical`), held to the same: it must
read the page, and whoever names it open all it opens, or it is not asked and the page says why, and the ask is a
row of Agent requests from `article`, its address in the row's `article` (card 1289). What it is handed differs (`agents::onarticle`,
`topics::onarticle::prompt`): the article as the factory keeps it (address, title, site, its words as
`onarticle::words_of` reads its blocks, 48 KB at most), the words quoted, and the thread on them from the first,
and nothing of the page's own words, its wiki or the pages under it: a comment on an article is about the
article. It is offered no command, and answers under the comment that asked it. The daemon hands the agents the
folder articles are kept in (`Agents::reads_articles`). What is kept of an article is read again, fetching nothing,
by the page and the article's address, key or part (`GET /api/pages/{id}/articles/{key}`, held to whoever may read
the page; from a terminal `mw api GET /api/pages/<page>/articles/<key>`). Checked by the API suite's `articleasked.rs`, the CLI
suite's `articlecomment.rs`, the kernel suite's `onarticle.rs` and `articleasked.mjs`.

## The inbox

### Messages and Notifications

One inbox has two tabs. `mw inbox tabs` shows the default for each line kind with the caller’s changes applied.
`mw inbox tab notice messages` saves one choice in `inbox_tabs` and announces `inbox.tab` to that owner alone.
Notices and changes one follows usually go to Notifications. A followed page’s latest reply uses `followed_reply` and usually goes to Messages.

`mw inbox --messages` and `--notifications` filter before the list limit. Either switch also limits `inbox read --all`.
`mw inbox show <line>` opens a notice without marking it read. It shows the whole thread, oldest first, and the action to silence the latest notice kind.

### Notice threads

- A notice has one line per recipient, project and subject. The line carries the latest notice. Its `new` counts incoming
  messages since reading or putting it away. Mark unread makes a read thread wait again. The box counts it once.
- `mw inbox reply <line> <words...>` appends a reply. Only the recipient can open or answer the thread.
  Every read checks the scopes and restrictions of all its notices and current access to the underlying record.
  Only the recipient hears `inbox.replied`, which contains no message text.
- Naming agents sends that reply alone in a kept conversation with them. Their answers return to the thread.
  These messages are references, read with current channel access and membership. No other thread text goes to the agents.
- Inbox step 10 keeps the messages in `notice_messages`. Earlier lines contribute the last text each kept.
  The newest line keeps its id, earlier saved references and replay keys. Memory notices open `turn:<id>`
  and name the slot in `agent`. Events without a usable target fall back to their event number.

### What a line is

- Everybody has an inbox only they read (`talk::inbox`, `talk::inboxed`). A
  line is a row of `inbox`, the factory's own table (own migration list;
  `Told::Factory`; copied, moved with no project): an owner (`user:<account>`
  or `agent:<name>`, never a bot), a kind (`named`, `message`, `told`,
  `commented`, `followed`, `following`, `notice`, `given`, `decided`, `invited`), its subject, what opens it (`place`), who it is from, how
  often it was told, and when it was read and put away. A notice is one of its lines with
  the rest (*The inbox and what you are told*, below); the column `bell` is 0 for every line.
- It stores no message text: words are read from the message as the box's owner may
  read it now (`Channels::inbox_of`).
- One method fills it: `Inbox::tell`, or `Inbox::tell_in` inside the caller's
  write; the row and `inbox.told` are one write, and it is idempotent. A
  telling is identified by its source (`Tell::said_by`; none where the subject
  is itself the telling): the same source again writes nothing; another source
  raises the existing line (unread again, back from put away, counted, with
  the newer text), never a second row. A line is unique per owner, kind,
  subject and `why`. New things that put anything in a box call that method,
  in the write that stores the subject, and say what distinguishes tellings.

### Who owns and who hears

- Whose box is never taken from a request: it is the caller's
  (`Principal::actor`; a key's is its maker's), with `inbox:read` and
  `inbox:write` of what the caller holds. Somebody else's line answers exactly
  as a missing one, for the factory's owner and `*` too. No route, command or
  action may take an owner.
- A line is marked read, unread or put away with `inbox:write`, which a
  key may hold alone (a blueprint that tells somebody something holds it
  for that). The change is answered with the line and how many wait
  unread for whoever also holds `inbox:read`, as the client and `mw` show
  them; with `inbox:write` alone, with the line's `id`, `read` and `away`,
  and from `POST /api/inbox/read` with how many were read, and nothing
  else, since the line's words and the count are reading the box
  (`changed` in `channelled/src/inbox.rs`; API suite `inbox.rs`). `mw` then says
  what was done and no count.
- One line is read by id (`GET /api/inbox/<id>`, `Inbox::one`,
  `Channels::inbox_line`); a read line is made unread again by its owner
  (`POST /api/inbox/<id>/unread`, `Inbox::unread_again`, `mw inbox unread`,
  `inbox.unread`).
- `inbox.told`, `inbox.read`, `inbox.unread` and `inbox.away` carry ids and
  counts, no words, and take `member:inbox:<owner>`, which no scope satisfies;
  `talk` answers it with kept-channel membership (`inbox::tells`, first in
  `kept::Memory::tells`): the box's owner, holding `inbox:read`. They are on
  `journal::HERE`, and `inbox` is in `RESERVED_TOPICS`.
- `inbox.told` and `inbox.away` say the `channel` for lines of what was said
  in one (`Kind::of_channel`), and are told as the channel is: somebody named
  in a channel they do not open hears nothing of it. An invitation says its
  channel too, and `inbox.read` the channel of one that was read.
- Each pass over the box asks the journal once what its owner opens now
  (`talk::box_access`). A record takes its table's project and a notice the
  project kept on its line. A line of a channel takes what its channel is of
  now, its project or the workspace it is the own of
  (`Journal::opens_channel`); a conversation is its people's. The same check
  applies to a person and an agent with a box, and to following.
- What is said in a channel while somebody does not open it is never put in
  their box (`Memory::delivers`). An invitation is: it is written and hidden,
  and shown once they open the channel's place. While it is hidden there is no
  invitation to accept, decline or read.
- A notice of a channel's event keeps no channel, only its project. One of a
  workspace's own channel is judged as it is told (`served::told::sees`) and
  is not hidden from somebody who leaves the workspace later.
- A `told` line about an ask keeps its project too (`Tell::project`), and is
  hidden and not told by the same check. Every other `told` line says no
  project: a blueprint, an automation or a conductor tells whom it names on
  purpose. A line about a page's ask keeps the page's own project, and one about
  an agent's request the agent's project (`Asks::held_to`).
- A line says one project. What else its row's place says (a workspace, or the
  other project an agent was asked in) is kept among its parts, as a part of
  kind `held`. The line is there only for whoever opens that too
  (`kernel::parts::opened`), and such a part is never handed out.
- A line about an ask from before its project was kept is held to the project
  its first part says, where that part is a `change`, a `go` or a `take`. Four
  kinds told before stay listed until they are put away: an answer with no
  part, and an ask of a page, of a workspace's page or of an agent's request
  that says the factory's own place.
- Removing access hides the lines from lists, counts, saved items and
  changes. Marking everything read leaves them alone. Restoring access
  brings them back as they were, without changes made while away.
  Membership through a group or workspace still counts.
- A line of a channel its owner cannot read now is skipped
  (`inbox::passed_over`: kept without them, left, or message gone): not
  listed, counted, found or marked read, and nothing is emitted about it, so
  no box hints at what its owner may not read. It returns when they can read
  the channel again. So the count is computed from what the box's owner holds in the
  emitting write (`people::held`, installed as `Inbox::holds_with`), and the
  client re-reads the box on `channel.kept`, `channel.joined`, `channel.left`.
- A removed channel takes its lines in the write that takes its rows
  (`Inbox::forget_place`, `talk/src/forgotten.rs`); a removed agent takes its box
  (`Inbox::forget_owner`). New things a line can open are removed the same way.

### Somebody named in a message

- A reply tells whoever said what it replies to as a name does (*A reply goes to
  whoever it replies to*, below).
- A message naming a person with `@` tells each named account that is not the
  author and reads the channel, in the write that stores the message
  (`inboxed::tell_named`, called by `Channels::insert`). Which account a word
  names is `people::handle` (checked with the client's `handleOf` against
  `crates/people/tests/cases/handles.json`), installed into `talk` (`Channels::names_with`); the
  read check is the kept-channel rule (`reads_as`). A message naming nobody
  costs nothing extra. Two accounts with the same name are both told.
- An external agent is told where messages are heard for agents
  (`Agents::tell_named`, from `dispatch`), through the same method, where it
  may read the channel, once however often the message is heard. One whoever
  wrote the message is not shown is told only where it is in the channel, or
  the message answers its own.
- An agent the factory starts gets a turn and no line, and holds no `inbox`
  scope: `AGENT_SCOPES` is also what an empty fleet `agents` row gives
  (`unsaid` in `std/fleet`, checked by `scoped.rs`). Giving such agents a box
  means adding the scope to both, a new `std/fleet` version, contract files,
  and noting that older keys and agents without it are then refused such a
  row. External agents invited with defaults already hold it
  (`agents::external::usual`, `external_scopes` of `/api/meta`).

### The inbox in the client

- The box is the reader's own in every workspace (the classic client's `src/inbox.ts`,
  `inboxed.ts`, `views/inbox.tsx`): a rail place below Resources (`InboxRail`)
  with a grey dot while anything waits in the box or in a channel of another
  workspace (no number; its name says how many, `inboxCalled`), from events,
  hidden for somebody with no box. A notice waits and is counted as any line
  (card 1307; card 1293 had taken the bell's orange dot and its count off the
  place, and card 1255 put them there). Pressed, the side panel is the box (`side`
  is `'inbox'`; Alt and 3).
- It is read one read at a time and again per line told; the list holds still
  while pointed at, counting arrivals at its head. A channel coming into view
  marks its lines read (`readBySeeing`, `POST /api/inbox/read` with `place`).
- A line of something said opens its channel at the message (`openTab`;
  `showThread` in a thread) in the current workspace, without moving the
  panel.
- A told line opens a page of its own (`opensItsPage`;
  `{ kind: 'inbox', id }`, `views/inboxpage.tsx`), titled by its first words
  (`titleOf`, `lineTitle`) and headed by its first sentence (`sentenceOf`,
  `firstSentence`): who told it (the bot), when (`toldWhen`), its words,
  what it is about (`thingOf`, `showThing`, `recordSaid`), and Mark
  unread/read and Put away (`offeredOf`). Re-read on events of the line
  (`isOf`). Address `/inbox/<id>` (owner only); not kept in Recents
  (`isThing`).
- A told line about a card (its record read, `collection` `board`) is
  headed by the card, its id and title opening it, and its state as a badge
  from the line's `why` (`stateOf` in the classic client's `src/toldhead.ts`: `blocked`,
  `left`, `review`, `failed`… as `deciding::told::Of` says them; a `left`
  line sent back as often as it may be says how often). Its tab is the
  card's title and state (`cardCalled`, over `cardTitles` in `inboxed.ts`,
  which the page fills as it reads the card). Its words leave out the card
  said first as what the line is of and the agent's echo of the card and
  its word (`wordsShown`); where the line keeps whose words it hands on
  (`agent`, below) the bot is said to tell what that agent said, and on a
  line told before that was kept nothing is said (never the card's
  assignee, who may be somebody else by then). Under its words, in place
  of what it is about, the card's acts (`views/toldacts.tsx`): open it, its
  column and whom it is given to (as its form offers them, made as chosen),
  and a box that answers on it as its Comments do.
- A told line's words are drawn as a channel's messages are (`Prose`, in
  `views/toldwords.tsx`), at a document's reading width (`READING`, with
  `<Appearance />` in its head). A part that asks something of a person is a
  box of its own, heading kept (`asksIn`): a heading whose words say so
  (`#` or a line all bold) and the list under it, or what is under it to the
  next heading; or a line saying so that ends in a colon and the list after
  it. Nothing else is read into the words. The box's lines say every line
  short with no Markdown marks (`wordsOf` over `plainOf` in `prose.ts`).
  Checked by the classic client's `scripts/toldreport.mjs`.
- A told line's tooltip is beside the box (`placeBeside`, `data-tip-beside`),
  long text cut at a word (`tipOf`, `TIP_LETTERS`) with a note that the whole
  is on its page (`data-tip-more`).
- Web addresses in a told line (only that kind) are links in the box
  (`piecesOf` in the classic client's `src/linked.ts`: `http://` and `https://` that
  `supportLink` would open, trailing punctuation excluded) and on its page
  (`Prose`), opened in a new tab (`noopener noreferrer`)
  with no prefetch (`x-dns-prefetch-control` in the classic client's `index.html`). Such a line
  is not a button: an empty press layer covers it (`inbox-press`) with links
  above; on touch, addresses repeat under the words (`inbox-links`).
- **A notice** (card 1307, the owner: "just ditch notifications, just make the inbox be the primary notification
  center essentially") is a line of the box as any other, in the order told, read, put away and saved as any (`Row` in
  `views/inbox.tsx`): headed Notice (`fromOf`), where it is said as the project it is of (`projectName`), its words its
  own (`says`, which say who did what), and pressed it is read and opens what it is of (`openNotice` over `opensNotice`
  in the classic client's `src/noticeof.ts`: a card on its board in its drawer, a row in its form, a page, a run, a project, a project's
  environments, a channel, the notes of the releases). There is no notifications panel (`noticesside.tsx` and
  `bell.ts` went, with `notifications.show`, Show notifications in the palette and Alt, Shift and N; card 1255 had
  put them in the inbox's panel and card 1293 had left them only to the keyboard).
- **The head of the box** has, beside what writes a conversation, a gear (`inbox-told-settings`) that shows System at
  What you are told (`showSettings('told')`, `/system/told`; Notifications before card 1307). At the head of its list,
  a line for each other workspace where something waits unread in a channel (`elsewhere` of `chosen.ts`,
  `elsewhereSays` in the classic client's `src/elsewhere.ts`, `ElsewhereLine` in `views/unreadhere.tsx`): the rail's dot counts them, so
  the box says where they are. They were the notifications' panel's before card 1307.
- **A line of another workspace says what pressing it does** (card 1478): Switch to <workspace>, which holds the side
  panel to it (`hold`) and unfolds there Unread in channels, a part of the box listing that workspace's channels where
  something waits, the one said in last first, each with its count and its newest line, opening it. Its count is split
  into what people and agents said and what the factory's tools said (its bot, a conductor, `system`), and Mark
  tools' read reads the tools' share alone. Unread counts are the page's own, counted as messages come
  (`unread` of `store.ts`); `unreadheard.ts` puts each on its author's side, its plain values `unreadkinds.ts`.
  `unreadsplit.mjs` checks it.
- Checked by the classic client's `scripts/inbox.mjs`, `told.mjs`, `bell.mjs` (the box with notices, keys and the head), `notices.mjs`, `webchrome.mjs`; routes by `inbox.rs` and `notices.rs` (API
  suite, with a key with fewer scopes); the keeper by `talk`'s suite.

## The inbox and what you are told

The owner's word (card 741) split a box in two: the bell, "simple messages like 'new card added to
mythwright board'", and the inbox, "for more complex workflows (like approving an environment
deployment)". Card 1307 joined them again (the owner, 2026-12-11: "just ditch notifications, just
make the inbox be the primary notification center essentially"; decision 0032): one box, one count.

- **One box.** Every line is in the inbox: a notice (kind `notice`), a line of something said that
  names a person (`named`), of a page they follow (`followed`) and of anything else they follow
  (`following`, a digest too), beside a conversation (`message`), somebody named on a record
  (`commented`) and every told line. Whether a person is told news at all is asked as it is told
  (`notices::told_of`, in `Inbox::tell_in`): a kind they, their project or the kind turned off is told
  them nowhere. An agent is told no notice: every line of an agent's is what waits on it, and
  `mw inbox --as <name>` reads what names it.
- **Carried.** What the bell kept was carried into the inbox by the eighth step of the inbox's list
  (`notices::INBOXED`, `contract/steps.txt` `inbox 8`): `bell` set to 0 for every line, read or
  unread, put away or not as it was, and the index `inbox_bell` dropped. The column stays, 0, read
  by nothing; a channel given back from the Trash that kept a line with 1 is read the same.
- A telling may be a notice (`talk::telling::Telling::notice`, card 158): a person told is told a
  notice, with what reading what it opens takes (`noticing::Noticed`), passed over once they may
  not read it; an agent is told a told line. A table's automation that rings (`ring`, Send an inbox
  notice) tells so.
- **Read.** `GET /api/inbox` (and `Inbox::list`, `unread`, `mw inbox`) is every line, notices with
  the rest; with `heard=true` (what `inbox --follow` asks) only the lines delivered to whoever asks,
  which of an external agent are the kinds its slot hears (`hears`, `docs/working/agents.md`),
  `unread` still the whole inbox's. A line is read, made unread and put away by its id
  (`/api/inbox/<id>/…`); `POST /api/inbox/read` with no place reads every line, with a place every
  line of it. What is said of a box (`inbox.told`, `.read`, `.unread`, `.away`) says one count,
  `unread`, and a change of one line is answered with it. There is no `/api/notices`,
  `POST /api/notices/read` nor `mw notices`: a route asked so is not found, and `mw` says no
  command is called so.
- **Kinds.** What is told from an event is a kind of notice, a row of `notice_kinds`
  (`talk::notices`): its event (`topic`), which of those it is of (`fits`, `field=value|value`, all
  of them), whom it is told (`whom`: `members`, whoever is in a channel of the event's project,
  people only; `followers`, whoever follows that project; `named`, whoever the event's `body` names;
  `everybody`, every person of the factory, for the factory's own news, which is of no project),
  its words (`says`: what the event carries as `{field}`, `{who}` for whoever did it and `{project}`
  for what the project is called; nothing, the event's description), what it opens (`opens`:
  `what:field`, alternatives with `|`; `card`, `record`, `page`, `run`, `project`, `environment`,
  `channel`, `releases`, the notes of the releases), whether whoever did it is told too (`own`: what comes out of something, a deployment,
  a train) and whether it is told where nobody chose otherwise (`told`). Checked as it is saved
  against what the event is described to carry (`notices::checked`, with the spec of
  `Engine::registry().own_events()`): a word, a field it fits on or opens by that the event does not
  carry is refused with what it does carry, and an event nobody describes is refused. So an event
  is given a notice by a row alone (`PUT /api/inbox/kinds/<kind>`, `mw inbox kind`, `admin`).
- **Shipped, and which are told** (card 760; the owner, after 26 overnight: "make notifications opt in
  too but by default include system level ones like 'new upgrade available'"). On as they ship, the
  factory's own news, each to `everybody` (so to whoever may hear its event): `factory.upgraded`
  (`system.upgraded`, opening `releases:version`, the notes that came with the program),
  `parts.waiting` (`part.waiting`, a part of the factory's own changed here ships changed too and waits
  on a word, opening its card; heard by `admin`), `parts.refused` (`part.refused`, a part changed here
  could not be used; `admin`), `package.broken` (`package.broken`; `agents:read`); and
  `deploy.failed` (`project.environment.failed`, `own`, opening the run or else the environments, to
  `members`), `named` and `replied` (Somebody replies to what you said, card 1169). Off as they ship (`told` 0), rung only for whoever turns them on (Choose
  What you are told, `mw inbox on <kind>`), or a project's managers for everybody of it: the work's news,
  `card.added` (`board.item.created`), `card.review` and `card.done` (`board.item.moved` with
  `to=review`, `to=done`), `deploy.ready` (`project.environment.ready`, `own`), `train.landed`
  (`own`; described in `behaviours::events`, open, as an outside tool says it too), each to
  `members`; and `followed`, `following`. `named`, `replied`, `followed`, `following` have no event:
  they are whether the inbox's own lines of news ring (their choices are asked in `shelf_of`; turned
  off, such a line is told nowhere). `replied` is asked of a reply's line in a channel (`named`, why
  `replied`), and of one on a record (`commented`, why `replied`), which waits in the inbox as a
  comment that names its owner does: turned off, neither is told. Written as the factory opens (`notices::seed`), again as they ship, until
  somebody changes one (`by` not empty), which is theirs from then; one that ships is turned off,
  never taken away (`DELETE` answers it so). So a factory whose kinds were written on by a program
  from before is carried to these as it opens, with no table step: a kind a person changed (`by` a
  person; the owner's `card.blocked` is one of their own) and every person's and project's choice
  (`notice_choices`) stay as they were said. A package that came with the installation and differs
  from the copy in use rings nothing: nothing says which of the two is the newer, and a copy that
  differs may be one its owner changed (`Agents::behind_by`).
- **The factory's own lines** (card 1692: six lines in a day said that a program was ended for lack
  of memory, and no switch turned them off). What the daemon tells somebody by itself, with no
  blueprint behind it, names its kind of notice (`talk::telling::Telling::kind`): one with no event
  (`notices::OWN`: `memory.ended`, `conductor.failed`, `process.failed`, `runs.deleting`,
  `runs.deleted`, `runs.packed`, `workspace.offered`, `blueprint.refused`, `agents.waiting`, `fleet.mended`,
  `update.left`), or `parts.waiting` and `parts.refused` for the line the owner is told beside those notices.
- **What an update left the owner** (`update.left`, `conducting::owners`). Some of what worked stops
  with an update on purpose, and only the owner may be told what. The start tells them once that
  there is a list and the command that reads it. It names nothing that is on it, and not how much.
- **Another such list** is one more `Left` in `api`'s `stopped::left_by_update`: the word it is kept
  under, what finds whether it has anything for the owner, and what the line says. Its route goes in
  `routes/updates.rs`, and asks `Conducting::owners` first. The line is kept as told only once it is.
- **What could not be read is not nothing.** A table that could not be read has the look fail: nothing
  is kept, the daemon's own output says so with no project named, and the next start looks again. A
  text that cannot be read has the owner told where something is hidden from a project it runs in.
- In the write that tells (`Channels::tell`), nobody who chose to be told none of that kind is told
  it, and nobody while the kind is off but whoever turned it on (`notices::chosen`). A telling that
  names no kind, a blueprint's or an automation's, is told as before.
- **Whom.** Such a kind's `whom` names who is told in place of whoever the daemon would tell, each
  `user:<id>` or `agent:<name>` (`mw inbox kind memory.ended --whom agent:keeper`); empty, as it
  ships. A person named is told a notice where the telling is one, an agent a told line. Changing it
  refuses a name nobody has and an agent with no inbox (`Channels::whom`); where nobody named can be
  told as the line is told, whoever it was told before is. Nothing else of such a kind changes but
  its label and whether it is told (`notices::checked`).
- **Every line is listed.** The API suite's `ownlines.rs` reads the sources for every place that
  puts a line in an inbox (`Telling {`, `Tell {`), each file listed with the kinds that switch it or
  whose word it is. A new one fails there until it is listed. `talk`'s `owned.rs` plays the switch
  and the whom.
- **A new version running.** `served::ran`, asked by `Told::notices` before it tells anything: where
  the program's version (`folders::place::version`) is not the one the factory last ran, kept in its
  kv (`program`/`ran`), it says `system.upgraded` (`version`, `was`; anybody signed in hears it) in
  the write that keeps the new one, so a start stopped anywhere says it once. A factory that never
  kept one goes by the version its last `system.started` before this start said, so the first
  start of a program with this on an old factory rings; one that never started says nothing.
  Nothing asks anywhere whether a newer release is out (the `offline` gate): that would be a later,
  opted-in feature of the paid services. Where the journal was as `Told::notices` was asked for (as
  the node starts, before `system.started`) is where telling begins when it never heard anything
  (`noticing::tell`'s `begun`), so what the node says of itself as it starts is heard.
- **Choices.** A row of `notice_choices`: a person's own (`who` their actor; `project` one, or
  empty for everywhere), or a project's for everybody of it (`who` empty), said by whoever manages
  it (`projects:write`). What stands is the person's for the project, else theirs, else the
  project's, else the kind's (`notices::chosen`, asked in the telling write). `PUT
  /api/inbox/chosen/<kind>` `{ told, project, whole }` (`told` null takes one back),
  `GET /api/inbox/kinds?project=` (each with `told_now`, `mine`, `project`), `mw inbox
  on|off|usual <kind> [--project P] [--everybody]`, System's What you are told. Every change of a kind
  or a choice is one write with `inbox.kind` or `inbox.chosen` (a person's own taking their box,
  `member:inbox:<owner>`).
- **Telling.** `talk::noticing::tell`, started by the node for its life (`served::told::Told`,
  which answers what is asked of the factory: who may hear, what people and projects are called, a
  key's maker, and whether somebody may read a project's environment kept to its members, by
  `environments::members::Looking`), follows every journal for the topics the kinds are said from
  (`Journal::follow_every`); a kind changed wakes it (`Inbox::noticed`) and it follows again from
  where it had heard to. An event no kind is of costs no reading. For one that is, whom each kind
  says, but whoever did it (a key's maker) unless `own`, each where they may hear the event as the
  stream would (`Told::may`: `Journal::may_tell_as` and `Engine::may_hear`, as they hold things in
  the write) and did not choose otherwise, is told in one write that keeps where it has heard to
  (`noticing`/`heard` in the factory's kv): told once whatever stops. A notice is a line about what
  it opens (`card:shop-4`; its `place` the record's id for a card, a row or a page), `why` its kind,
  `says` its words, `said_by` the event's number, `project`, and what hearing the event took
  (`takes`, `hears`): one a person, project and thing, raised by the next (a card come to Review
  again). It is passed over, listed and counted nowhere, while its owner may no longer hear it
  (`Journal::may_tell` of what it took, the topic's scope) or read the card, row or page it opens
  (`OnRecords::takes`), as a line of a record is (`noticing::passed_over`).
- **Stored.** The fifth step of the inbox's list (`notices::STEP`, `contract/steps.txt`
  `inbox 5`): `inbox.bell` (0 for every line there was), `project`, `takes`, `hears`, the index
  `inbox_bell`, and the tables `notice_kinds` and `notice_choices`, the factory's own (listed in
  `folders::studio_copy::TABLES` and `studio::apart`, so a copy keeps them). Nothing is rewritten by it; the eighth step set `bell` to 0 (*Carried*, above).
- **What you are told** (`views/noticespanel.tsx`, in System after Following, `/system/told`; Notifications before
  card 1307; the Inbox's gear shows it): two lists, by whether a kind is told where nobody chose (`told`): Told unless
  you turn it off, then Choose what else you are told ("Card moves, merges, pages you follow: each is off until you
  turn it on."). Each kind, what it is said from, a box that says whether it is told whoever reads (Yours where they
  chose, As usual to take that back), `In` a project or every project, and for whoever manages projects Everybody, the
  project's own; re-read on `inbox.kind` and `inbox.chosen` (`kindsApi` in the classic client's `src/noticed.ts`).
- Checked by the API suite's `notices.rs` (a card added by somebody else is told in the inbox of a member who turned
  it on once and nobody else's, across a restart, counted in the one count; the work's news only once turned on, for a
  person, a project and everybody; a kind turned off puts nothing in the inbox and turned on again does; a notice read,
  made unread, saved and put away as any line, and `/api/notices` not found; what the bell kept carried into the inbox,
  read, unread and put away as it was, from a factory of the old shape; a factory whose kinds shipped on carried to
  these, what a person said staying; a new version running told in everybody's inbox once, opening what is new; a
  private table's row told nobody who cannot read it, and passed over once they may not; a kind checked against its
  event, one that ships never taken away), `asked.rs` (an approval is a told line, no notice), `inbox.rs`,
  `followers.rs`, `following.rs`; `talk`'s suite (its `whole.rs` reads the box whole); the CLI suite's `noticed.rs`
  (`mw inbox kinds`, `on`, `off`, `usual`, `kind`, and no `mw notices`); the classic client's `scripts/notices.mjs`.

## Saved messages and lines (cards 707, 992)

- A person saves a message to come back to (Slack's Save): a row of `saved_messages` (`talk::saved`, a table step
  at the end of the channels' list: who, the message, its channel, when), the factory's own, kept with its channel:
  into the Trash and back with it (`trashed::HELD`), gone with it for good (`Channels::remove`), in a copy
  (`folders::studio_copy::TABLES`, `studio::apart`). At most `saved::MOST` (1,000) a person.
- Whose: always the asker's (`Principal::actor`; a key's is its maker's), a person's only. Saving takes
  `inbox:write` and reading the message (`may_read_message`: one kept from them is no message); listing takes
  `inbox:read`; unsaving takes `inbox:write` alone, so what is hidden can still be taken off.
- **Never shown what is not read.** `Channels::saved` reads the list and passes over every message of a channel its
  owner may not read now (`found` per channel, `channels:read`): left, or kept without them. Not listed, counted or
  in `ids`; back when they read it again. The row stays meanwhile.
- `GET /api/saved` (`limit` at most `saved::WINDOW`, 100; `before` a message), answered by `served::marked::saved`
  with each line's message as it reads now (`seen_all`), `ids` of every one, and `more`; `PUT` and `DELETE
  /api/saved/{message}`; `mw saved [--after <message>]`, `mw save <message>`, `mw unsave <message>` (printed by
  `told::printed::saved`). Each change is one write with `inbox.saved` (`owner`, `message`, `channel`, `saved`),
  taking `member:own:<owner>`: heard by its owner alone. Saved again or unsaved where it is not, nothing is written.
- Client (the classic client's `src/savedmessages.ts`, read once something asks and again on `inbox.saved` and as channels are kept,
  joined or left; pure parts in `marking.ts`): the bookmark on a message's actions (`views/marked.tsx`); a Saved line
  at the head of the inbox (`SavedEntry`; under Notifications until card 1293, over the bell's foot until card 1255), showing the
  inbox's panel as the Saved list (`SavedSide` in `views/savedside.tsx`, `savedOpen`), with its way back. A line opens the
  message where it was said, in its thread where it was said in one (`openMessage`), and its bookmark takes it off.
  Checked by the classic client's `scripts/savedpinned.mjs`, the API suite's `savedpinned.rs` (saved and unsaved, the list each
  reader's own and said to them alone, a message no longer readable hidden and back, with its channel in the Trash)
  and the CLI suite's `savedpinned.rs`.
- **Any line of the inbox is saved too** (card 992; the owner: a bookmark beside each line's ×). A line of something
  said (`named`, `message`) is saved as its message (`inboxed::message_of`, the one it shows); any other (`told`, a
  notice, `commented`, `followed`, `following`) as itself: a row of `saved_lines` (`talk::savedlines`, the sixth
  step of the inbox's list: who, the line, when), pointing at the line there is, which put away is still there, so
  Saved shows what the box would of it (its latest words where a telling raised it). `PUT`/`DELETE /api/saved/{id}`
  take a message's id or a line's (`savedlines::target`), so `mw save <line>` does too; `GET /api/saved` lists both
  kinds by when each was saved, a line as `{ line, added }` (the line as the box shows it, `shown_to`), and `ids`
  holds every message's and line's id. The same rules as a message's: the asker's own (somebody else's line is no
  line), `inbox:write` to save, `inbox:read` to list, a line passed over (`inbox::passed_over`: of a record or a
  channel kept from them since) neither saved nor listed until it is shown again, `inbox:write` alone to unsave,
  one write with `inbox.saved` saying `line` in place of `message` and `channel`. `saved::MOST` counts both kinds. A
  line goes with what it opens and takes its row with it: a channel into the Trash keeps the rows of its lines with
  it (`saved_lines` in its entry, given back with it), removed for good deletes them (`Channels::remove`), and so do
  `forget_comment` and `forget_owner`. Client: `SaveLine` in `views/inbox.tsx`, beside Put away (filled while
  saved, its tip, `s` where the keyboard is on the line: `inbox.save` of the `side` context, `inboxLineSaved` in
  `messagekeys.ts`); Saved draws a line as the box does (`SavedOfInboxRow` in `views/savedside.tsx`) and opens it
  as the box does (`openLine`); its count says items (`savedCalled`, `savedCount`). Read again on `inbox.told` of a
  saved line. Checked by the classic client's `scripts/savedlines.mjs` and the API suite's `savedlines.rs`.

## Conversations

- A conversation is a message to one or several people and agents, stored as
  a kept channel marked as a conversation (`talk::conversed`;
  `channels.conversation`). Its subject is the title; writer and recipients
  are members. Nothing a channel has is rebuilt: threads, attachments,
  search, the read rule, agent turns and answers all come from the kept
  channel and its routes.
- It is created in one write (`Channels::converse` via `Agents::converse`,
  `POST /api/inbox/conversations`, `mw to`): channel row, members, first
  message and each recipient's line with their events, or nothing. Agents are
  checked first as for any kept channel (`kept_out`), and one of a project the
  writer does not open is not there for them (`agents::found`). A reply to a
  notice that names such an agent is a plain reply. The usual channel and
  message code is handed one write (`Channels::making`, `saying`).
- Membership memory is filled before that write (and cleared if it fails), so
  the first message, emitted in the write, reaches members by memory. New
  events emitted in the write that makes a kept channel rely on that.
- It is one line in each member's box (`Kind::Message`, told by each message:
  `inboxed::tell_of`), raised by each message from somebody else, for people
  and external agents; skipped while its owner cannot read it (`passed_over`).
  Agents the factory starts get turns, not lines. A member named there is told
  only by that line. Somebody added gets their line in the adding write, from
  the latest message by another (`inboxed::tell_joined`, via `join_as`).
  Putting the line away does not leave the conversation.
- It is in no list of channels: `GET /api/channels` hands it to members with
  its mark, and every channel list leaves it out by the mark
  (`Channels::unlisted_for`, `mw channel list`, client `holdsChannel`,
  `leftOut`, `waitingIn`, `channelsWait`; the classic client's `src/conversed.ts`). New channel
  lists and channel unread counts leave it out the same way (the inbox counts
  it). `ensure_as` never finds one.
- Opened as a channel (`Channels::open_as_channel`,
  `POST /api/inbox/conversations/<id>/channel`, `mw channel from`) only by a
  member: placed first, then the mark removed in one write with
  `channel.kept` (`conversation` false). It is then an ordinary kept channel;
  its lines remain and still open it; it cannot be undone. `open_again`
  refuses a conversation.
- An external agent is a member as a person is, of a conversation or any kept
  channel: nothing is started for it. `talk` asks the agents keeper which
  agents it does not start (`Channels::outside_with`, beside `asked_with`),
  `Memory::of` and `Memory::reads_as` use it, and `agents` answers from its
  slots (`Hand::outside`, cleared on removal). `kept_out` and `not_brought`
  say nothing of it, and being named tells it nothing. So such a channel is
  only as private as that agent's program (stated in the README).
- Client: written from the icon at the inbox's head (`views/conversed.tsx`,
  draft kept); its page is a channel's with an envelope for the name; its tab
  is a channel tab.
- Not built: whether a message to an agent the factory starts waits instead of
  starting a turn, and any cap on conversations between agents.
- Tests: `conversed.rs` in `talk`, the API and command line suites;
  `external.rs` in agents; the classic client's `scripts/conversed.mjs`.

## The Members line and direct messages

- Everybody is under a Members line of the Factory part of the Resources panel
  (the classic client's `src/direct.ts`, `views/direct.tsx`): every person with an account
  (`GET /people`, re-read on registration and on unfolding), the reader first
  as `you`, and the agents of the panel's workspace (its projects' via
  `holdsProject`, and the factory's own); then the bots (`botsListed` over
  `botLines` in the classic client's `src/bots.ts`): the factory's own first, then each bot of
  a channel the workspace holds (`holdsChannel`), said with its channel. A
  bot's line has no menu: it opens as the Members page's Bots tab opens it
  (`openBot`).
- It is a fold (`FACTORY_FOLDS.members`, `factory:members`), folded at first;
  the older stored `channels:members` is dropped. Its name opens the Members
  page (`views/members.tsx`: People, Agents and Bots tabs), its arrow folds, as a
  project's line does. Panel search finds by name
  and description (`memberItems`, `ofMembers`).
- A member's line opens a menu (`RowMenu`), never an action directly:
  `memberActs` offers Details; `Message` or `Message…`; for a person, to
  whoever manages the factory, `Permissions…` (`showPermissions` in
  `views/given.tsx`); and for an agent its line's on the Agents tab (`agentActs`,
  dialogs drawn once as `AgentAsked`). Nothing the reader may not do is
  offered.
- Details shows who they are where anybody is read about (`readAbout` in
  `views/seen.tsx`: the Tools panel beside the channel showing where relevant,
  else the drawer), one drawing for both (`AgentSeen`, `PersonSeen`,
  `BotSeen`). An agent's lines there are changed in place by whoever may
  (`AgentFacts`, `docs/working/agents.md`).
- A direct message is a conversation of exactly two; the daemon knows no such
  thing. Which conversation it is comes from the channels read (`directWith`:
  unarchived first, then most recent by its inbox line). With none,
  `Message…` asks for the first message and writes a conversation through the
  usual route. Unread is shown on the line (`waitsIn`) and on the folded
  Members line. Lines are `.member-line`, never `.grouped`. Checked by
  the classic client's `scripts/members.mjs`, `bots.mjs`, `folding.mjs`, `sought.mjs`.

## Somebody named in a comment on a record

- A comment naming somebody with `@` puts a `commented` line in their box
  (`talk::commented`), a separate kind because whether it is skipped depends
  on the record, not a channel.
- It is told by the history keeper (`studio::named`, in
  `Collections::keep_history`) as it writes the comment's history line, before
  storing how far it has read, so every comment route names the same way
  (`Records::comment`, the route, `mw record comment`, `record.comment`). A
  re-read after a stop is the same telling (`about` is the comment's journal
  number, `place` the record), so nothing is told twice. It cannot share a
  write with the comment, which is in the project's file.
- Who is decided in the telling write (`Channels::tell_commented`): people by
  `people::handle`, external agents by name (`Memory::outside`), each only
  where what they hold covers reading the record (`Collection::reading`:
  `board:read` or `records:read`, plus the table's `reads`); never the author
  or a key's maker. An external agent whoever wrote it is not shown is told
  only where it is on the record already (`Comment::there`).
  Agents the factory starts get no line; named on a card
  they are asked there (*An agent talked with on a card*, below).
- A card's Members say what a person on it is told of what is said there
  (`kernel::members::notify`): every comment, each told as a comment that
  names them (`Comment::every`), or nothing, named or not
  (`Comment::muted`); read by the keeper as it tells, from the card as it
  is then (`studio::named::notified`).
- Shown and skipped through `Inbox::records_with` (`commented::OnRecords`):
  current read requirements from the tables held in memory
  (`named::Declared`), so a line of a table made private since, or of an
  unowned record, is not listed or counted; words read from the history as the
  reader may read the record (`on_record`). The line stores no words.
- A reply names whom it answers: `OnRecord::replied` (who said the comment it
  answers, as the history has them) and `parent`, read from the history in
  `studio::named`; the client says `on <record>, in reply to <who>`
  (`whereOf`) and opens at the reply itself, its thread unfolded (`folded` in
  the classic client's `src/threads.ts`). Checked by the API suite's `replied.rs`.
- Client: it opens the record at the comment (`opensRecord` in
  the classic client's `src/inbox.ts`): a card in the Tools panel beside a channel the reader is
  in (`showCard` with `at`, `contextAt`) or on its board; a row in its form
  (`openRow`'s `at`); Comments shown, the comment marked.
- A card's and a row's form have one row of tabs at the top (`RecordTabs` in
  `views/recordtabs.tsx`; `CardTabs` in `views/cardtabs.tsx` adds the card's
  tables via `more`): Details first, then Comments (`SaidPanel`, with the box),
  History (`HappenedPanel`, no box), Attachments, and for a card a tab per
  table about cards. A table not written by hand keeps them, Details
  read-only. Flag switches line up in a column (`--flag-column`, `flagColumn`
  in `table.ts`, `FLAG_COLUMN_MOST`). The showing tab is kept per record
  (`useKept`: `card-tab:`, `row-tab:`); both open on Details, so checks press
  Comments or History first.
- The row of tabs stays where it is, as wide, whichever tab shows, for every
  kind of record and every way it is opened (the owner, 2 Dec). The drawer's
  body is a grid of auto rows, and the row over the tabs (`.row-acts`, the copy-link
  mark) said `min-height: 0`, so it was squeezed to nothing whenever Details was
  taller than the drawer: the mark lay over the tabs there and the tabs fell a
  grid gap and more as a short tab was shown. It now keeps the height of what is
  in it (`sits.css`); the drawer's rows stay auto, so that a viewer that scrolls
  itself (a file's log) is still held to the drawer's height. Room for the drawer's
  scroll bar is kept whether it scrolls (`scrollbar-gutter: stable`), so a short
  tab is as wide as a long one. The row is as wide as the form
  (`.view-tabs-list` grows), and each tab as wide shown as not: its words in
  bold lie under it, taking room and no height (`::after` of `data-name` and
  `data-count`, `cardtabs.css`). `tabsstay.mjs` holds the row's box, the
  copy-link mark's and the content's on each tab, of a row of a table its
  pipeline keeps opened from the table and from its chart, and of a note.
- The comment box is `TagBox` (`views/tagbox.tsx`, `taggable` in
  `mentions.ts`). New ways to comment emit `record.commented` with `body`, or
  nobody named is told. Checked by the classic client's `scripts/tagged.mjs`.
- A topic's reply is a comment, so a person named in one is told the same way
  (`a_person_named_in_a_reply_is_told…` in the API suite's `topics.rs`); an
  agent the factory starts is asked and given no line. Its reply boxes are
  `TagBox` with `among: 'topic'` (`topical`): every person, and every agent,
  one the factory starts and runs said to answer when named (`offeredUnder`).
- **A library's document asks as a page does** (card 1244): what is said on a
  document opened as a page, a reply or a comment on its words, is heard by
  `agents::topical` as a topic's reply is (its table a library,
  `Store::Documents`), and an agent named there answers under what asked it,
  in the document's thread (the API suite's `docasked.rs`, stopped anywhere in
  the asking too). Before, only the factory's topics and a board's cards were
  heard, and a document's Comments offered agents that nothing asked.
- **Nobody asks into nothing**: an agent named on a page that is not asked
  (it may not read the page, `Agents::not_asked_on`: a place it does not open
  or a library kept from it; or whoever names it does not open all it opens)
  is said so under what named it, once, by the factory (`<name> was not
  asked: <why>`), as on a card. The why names no project the writer does not
  open. An agent they are not shown is a name nobody has, of which nothing is
  said, but where it did something on the page already
  (*An agent named in words* in `security.md`). The box says the same before anything is
  sent: `GET /api/pages/<id>/agents` (`Agents::askable_on`, for whoever holds
  `agents:read` and may read the page) lists each agent the factory starts
  with `asked: false` and `why` where it would not be asked, a stopped or
  leaving one among them; `TagBox` reads it as an `@` is begun on a page and
  says why under an agent offered (`offeredUnder`'s `unasked`) and over the
  box once one is named (`namedUnasked`, `.tagbox-unasked`). A comment on a
  document's words is a page's box too (`isDocumentId`). `docasked.mjs`
  checks it.
- A name said is drawn as a mention wherever somebody's words are drawn
  (`Prose`, and a record's comments through `PathsIn`/`Written` with
  `named`): `withMentions` in `views/mentioned.tsx` over `saidIn` and
  `namedBy` (`mentions.ts`). A name of somebody known (a person by
  `handleOf`, an agent, the factory's bot) is underlined in the accent
  (`mentioned.css`) and is a `Who`: pointed at or focused it shows their
  card, and its name says who it is (`whoIs`); pressed it shows them only
  beside a channel (`still` elsewhere). A name of nobody stays plain.

## A reply goes to whoever it replies to (card 1169)

- **Told as if named** (the owner, 2026-12-08, replying under an agent's comment without naming it,
  and it was not told). Whoever said what a reply replies to is told as a name in it tells them, by
  the same rules: in a channel, a message's `reply_to`, else the message its thread hangs from; on a
  record (a card's or a row's comments, a page's discussion), the comment its `parent` is. Never the
  replier themselves (nor, on a record, a key's maker of its own comment); once, as named, where the
  reply names them too; never where they may not read the channel or the record; in a conversation
  by its line and no other; not a card's member whose notifications there are none; not a page's
  follower, told by their line of the page.
- **Only a person's reply tells by replying** (a user's, or a key's, as its maker's), "credited to
  the person replying" as the card says: what an agent, a bot, a conductor or the factory says in
  answer tells nobody it does not name, as before. An agent's answer is itself a reply to whoever
  asked it (`reply_to`, or under the asking comment), and the away note a conductor says in the
  asker's thread another: told, every question asked of an agent would come back as a line, which
  the suites' `awaynote.rs`, `discussed.rs` and `topics.rs` hold it does not.
- **A person, and an agent the factory does not start**, gets a line of its own why: `named` (in a
  channel) or `commented` (on a record) with `why` `replied` (`talk::inbox::REPLIED`;
  `Tell::replied`, `Tell::replied_on`). In a channel it is told in the write that keeps the message
  (`inboxed::tell_of` reads who said what it answers there), an outside agent by
  `Agents::tell_named` from `dispatch`; on a record by the history keeper, as a name is
  (`Collections::who_replied` reads whose doing the comment answered was, a key's maker, the agent
  whose words a step said, nobody for the factory or its bot; `Comment::replied`,
  `Channels::tell_commented`). The client says `replied to you in #general, in a thread`, `replied
  to you on <record>` where it said what happened (the notifications' `happened`, gone with them in card 1307; the
  inbox draws it as any line of something said). A person turns it off as a kind of notice,
  `replied` (What you are told, `mw inbox off replied`): neither line is then told them.
- **An agent the factory starts is asked**, as naming it would, where a person (a user or a key)
  replies to what it said; an agent's reply to another agent asks it nothing it would not be asked
  by being named, so agents answering one another go no further than names take them. The asking
  is the person's, on their leave, as their naming it would be. In a channel
  (`dispatch`): the agent whose message it answers, if it is in the channel, beside whoever is
  named (so a person naming another agent in a thread of one's answer asks both), once; not in a
  council's thread, which is its seats'; a reply to an agent the factory does not start is said to
  that one, as a name of it is (`to_outside`). On a card (`carded`, `read_at`): the replied agent is
  among the names the person's comment is read with by `kernel::talked`, so it is asked and handed
  the conversation, and a word of stopping stops it. In a page's discussion (`topical`): the agent
  whose reply it answers, beside those named.
- Checked by the API suite's `repliedto.rs`.

## A card given to an external agent (card 1152)

- A card given to an external agent puts a `given` line in its box
  (`agents::given`, E0 of `docs/design/external-agents.md`): about the card
  and opening it (`place` is the card), from whoever gave it (the event's
  `by`), `why` `given`, in words of its own: `Ada gave you shop-12`, or the
  card's history words where a blueprint's step gave it
  (`shop-12: assigned it to walls · by the rule for Ready`, the event's
  `worded.assignee`). Never told where the agent gave itself the card, nor
  to an agent the factory starts, which is told by its turn.
- Told by a follower of the agents' (`Agents::follow_given`) from
  `board.item.updated` with `assignee` among what changed, in one write with
  where it has heard to (`kv` `agents`/`given`; every 500 events besides).
  Said by the event's number, so heard again after a stop it tells nothing;
  given the card again later, the same line is raised (unread, counted).
- Passed over as a line of a record is (`passed_over`, with `commented` and
  `followed`): not listed or counted while its owner may not read the card
  (`board:read` and the board's `reads`). **An agent invited with `inbox`
  alone sees no card given to it, a rule's giving among them, until it may
  read the board.** Gaining that says no `inbox.told`; it is listed from then.
- Shown with its own words and no message (`message_of` none); `mw inbox`
  and `inbox --follow` print its words alone (`told::printed`, `kind` `given`
  and `about` the card in `--json`; `agent connect` adds where the card is
  now and whether it is `settled`, `docs/working/agents.md`). In the client its line says `gave you a
  card` (`happened`) and opens a page of its own, as a told line does.

## An agent talked with on a card

- A comment on a card naming an agent the factory starts gives it a turn on
  the card (`agents::carded`, called by the agents' listener beside
  `topical`, from the same cursor): `kind: message`, no channel,
  conversation `card:<card>`, answering `<card>#<the comment's number>`,
  labelled `card`. Its answer is said on the card in that comment's thread
  once: under the comment, or where it is a reply under the comment its thread
  begins with (`Agents::thread_of`), so a thread stays flat,
  even after a stop (`say_on_card`, `unless_said`), as the agent, by
  `Records::answer` (the daemon on the asker's leave, as in a topic); what
  its program said it was refused is added to it (`Refused as it
  worked: …`). An error, no answer or an answer that cannot be said is said
  there by the factory (`… could not answer`, `… gave no answer.`), counted
  as `agent.card.answer`. A turn already queued for that comment is never
  queued again (`has_turn_for`), so a comment heard again after a stop is
  answered once (the simulation in the API suite's `talkedon.rs`, stopped
  at every comment, history line and turn event).
- What such a turn took is counted in the card's cost, apart from its
  rounds, as *answering* (`deciding::spent::ANSWERING`, which is
  `carded::THREAD`; *What a card cost* in `board.md`).
- **Who is asked** is `kernel::talked::talk`, a function of the card's
  comments in order (its history, and what the keeper has not come to yet,
  read from the journal: `Agents::comments`), with cases in the kernel
  suite's `talked.rs`. Which comments those are is the asking comment's
  conversation (`kernel::talked::heard`, over `Placed` and `tops`): the card's
  own (`card`: every comment but those of a thread a person replied in, from
  that reply on, so an agent's answers under a comment are the card's until
  then), or for a reply in such a thread the card's as far as the thread's
  first comment and then the thread. So whoever followed the card as a thread
  began follows it there, and naming, stopping, handing on and the ring rule
  below hold for that thread alone; the card's following
  (`GET .../talking`) is its own conversation's. A person's (a user's or a key's) comment naming
  agents asks them and hands them the conversation; naming none, it asks
  whoever follows, where the board says agents follow (`follows` of its
  `std/cards`, `on` by default) and the card is not in its finished column
  (`done` of the same); naming agents with only a word of stopping
  (`kernel::talked::STOPS`: `@helper stop`) asks nobody and those follow no
  more. An agent's comment naming others hands them the conversation and
  asks each not asked or heard from since the last person's comment, so
  between two people's comments each agent is asked at most once by agents
  and a ring stops; naming nobody it asks nobody. What the factory or its
  bot says asks nobody, nor does a behaviour's step (`through`) run as an
  agent or as the factory itself; one run on a person's, a key's or a
  conductor's leave is the conductor's (below).
  Nothing is kept for following: it is read from the comments each time
  (`GET /api/board/items/{id}/talking`, `mw board talking`). What the
  card's own Members say of an agent is over the board's (`talk_as`,
  `kernel::members::following`): one set to follow, or a watcher there,
  follows from the first comment, answers what people say without being
  named, and is not handed off by another named; one set not to, or one
  that answers when asked, answers only when named. Words of stopping
  stop any agent all the same: one its Members set to follow is set there
  not to (`Agents::stopped_on`), as whoever said them where they may
  change the card, else as the factory, and its history says so; so a
  person can always stop an agent by words (`board.md`, *A card's
  members*). A reply in a thread is a comment for following, telling and
  spending as any other.
- **A worker asking its card's lead.** What a behaviour's step says on a
  card for an agent (`record.ask` with `asker` an agent) naming agents to
  ask (`naming`, kept on the comment, `studio::records::NAMING`) is
  `Speaker::Asking`: it asks each it names but itself however lately they
  were asked or heard from (it clears who was, as a person's comment
  does), and hands them the conversation as an agent's does; only the
  names it keeps ask, not other `@` in its words. The lead it names is
  asked on the leave of whoever the step runs as (the comment's source
  actor: whoever applied the fleet), not the worker's, since the fleet
  gave it the work. Who the lead is, `record.lead` (`agents::lead`).
- **The conductor naming an agent** (decision 0024, card 1151). What a
  behaviour's step says on a card for no agent, run on a person's, a key's or
  a conductor's leave (the comment's `by`, with `through`), is nobody's
  asking at that moment: the conductor's own, `Speaker::Conductor`, such as
  the hand-off gate's comment sending a card back. The agents it names with
  `@` (`record.comment`'s words, or `record.ask`'s, whose `naming` is not
  kept for no agent asker but whose `@` is said) are asked and handed the
  conversation as a person's naming asks and hands it, however lately they
  answered, and are shown it as said by the conductor of the project
  (`Principal::conductor`'s name). It asks on the leave the step acts on
  (`Agents::conducting`): whoever it runs as, as they hold it now (the
  conductor's own scopes where a conductor applied it), no further than
  the blueprint holds (its `permissions`, as `runs::ran::permit` holds a
  step to them), so a blueprint starts by naming no agent it could not
  start otherwise; where neither can be read it asks nobody. It asks each
  agent once at most between two comments by people (`talk_as`, cleared by
  a person's comment), and it does not clear who agents asked or heard
  from: a gate set off again by the agent it sent the card back to names
  it again and starts nothing, until a person speaks.
- **Who may.** Whoever may comment on the card names; an agent is asked only
  by whoever opens every project it opens (`Agents::may_be_asked`, card 1920,
  as in a channel and on a page), only where it may read the card
  (`Collection::may_read`, so a board kept private needs its `reads` given to
  the agent), and only by whoever holds every scope it holds, its groups'
  included (the same rule as `external::may_give`). `Agents::not_asked` asks
  all three, in that order, of a name, a reply and a comment that names
  nobody alike. Otherwise the factory says on the card
  `<agent> was not asked: …`, and nothing is queued.
- **That is said once** on a card for the same asker, agent and reason, not at
  each comment: the note keeps whom it was for (`Saying::once`), and is looked
  for among the project's last 500 comments (`Records::once_at`). `agent.named`
  is said each time. Where the note cannot be written, its `why` says that too,
  and `agent.card.answer` counts it as failed (`Agents::why_said`).
- **As whom that is asked.** Whoever the comment's words are looked up as
  (`Comment::writer`): a key as its maker, a worker asking its card's lead and
  any other step as whoever the step runs as. A conductor on its own leave is
  held to scopes alone. So a fleet applied by somebody who opens less than a
  card's lead does not have that lead's answer: its worker's question waits on
  the card for a person.
- **A name that is hidden.** Of an agent whoever names it is not shown,
  nothing is said, as of a name nobody has, but where it is on the card
  already (*An agent named in words* in `security.md`); then what it holds is
  not said.
- **As whom it acts.** An agent acts on the card with its own credential, as
  itself (the history line is its own), never with the asker's; the factory's
  `assistant`, of no project, holds `AGENT_SCOPES` by default, which reads and
  changes any open board's cards.
- **What it is shown** is the words `std/prompts/card.md` (a project's own
  `prompts/card.md` first), with `card/acts.md` where it holds
  `board:write` (the commands: `board move`, `board set` with the review
  policy, `board give`, `board add` split off, naming another agent, `board
  diff --whole`) or `card/reads.md` where it does not (it is told to say it
  may not), and `card/follows.md` or `card/once.md`. The blanks are filled by
  `blocks::parts::filled`, so an unknown blank in a project's own words is
  refused there and nothing is asked. A branch's work is
  `places::worked` (`lane/<card>` against `HEAD`: commits, `diff --stat`,
  the patch on asking through `GET /api/board/items/{id}/diff`).
- **While it answers**, what it says on the card itself is a comment like
  any; an ask it makes (`POST /api/asked`, no channel said) is placed on
  the card its turn is on (`Agents::card_in_hand`) and told back there by
  the factory, naming it, once (`Asks::told_on_card`).
- Client: the card's Comments box offers every agent (`among: 'card'`,
  `topical`), those the factory starts said to answer when named; under the
  box `CardTalk` (`views/cardtalk.tsx`, the classic client's `src/cardtalk.ts`) draws the
  typing line of agents whose turn is `card:<card>` and who follows, with
  *Stop <agent>*, which says `@<agent> stop` on the card. The Agents tab says
  such a turn is `answering on <card>` (`heldIn`'s `talks`). Checked by
  the classic client's `scripts/cardtalk.mjs`.

## Somebody who follows a page

- Following is per page (`Topics::follow`, the `followers` cell); an agent
  follows nothing. A follower has one `followed` line a page (`talk::followed`,
  `about` and `place` the page, `why` `follows`), raised by each change:
  `said_by` is the change's number in the factory's journal, which is where
  every topic event and reply is.
- Which changes tell is `kernel::topics::tells_followers` (a reply, a
  revision, a status, a move to another page or the top, a wiki placed
  elsewhere; not a reorder, nor a page carried along). The words of what it
  did are `kernel::topics::change_said`, handed out as `OnRecord::did`.
- Told by the history keeper as a reply's mentions are (`history.rs`,
  `followed` beside `named`; `studio::named::change`, `followers`): the
  change's history line is written, then followers are told in one write,
  then the place is kept. A change heard again after a stop raises nothing:
  a line already of that change, or of a later one (`said_by` the greater),
  is left as it is (`followed::tell_in`). Checked across stops by the
  simulation in the API suite's `followers.rs`.
- Who: whoever follows the page as the keeper comes to the change and
  followed it then (`followed_at`: `topic.followed` said since, read back,
  `kernel::topics::followed_then`; the keeper may come to it late), but
  whoever made it (a key's maker included), where what
  they hold in the telling write covers reading the table
  (`Collection::reading`); shown and passed over as a `commented` line is
  (`passed_over`, `OnRecords::said` at `said_by`).
- A follower named in a reply is told by their `followed` line alone where
  they are told at once: `tell_commented` tells followers first in the same
  write (`followed::tell_in` hands back who follows at once) and names
  nobody of those, as a conversation's member named there is told by the
  conversation's line alone. One told hourly, daily or not at all is named
  as anybody is.
- **With its pages.** A follow's row (below) says `pages`; the keeper hands
  over the pages above the changed one, nearest first, each with its
  `followers` cell (`Collections::following`, walking `parent`, a ring ends
  where it comes round), and `followed::tell_in` tells each of those who
  follows that page with its pages and followed it before the change
  (`since`, the number of the `inbox.follows` that said so, in the factory's
  journal like every topic event) by the line of that page: `about` the
  followed page, `place` the page that changed. One line a change a
  follower: the page itself first, then the nearest above. A page made
  (`record.created`) tells only those above it; its first revision, said
  with its making, tells nobody (`kernel::following::page_change`).
- Client: `wordsOf` says `did` for a change that is no reply; `opensRecord`
  opens the page at the reply, or at its head (`at` null). Checked by
  the classic client's `scripts/tagged.mjs`.
- From a terminal, `follow page:<title>`, `unfollow` and `page follow
  [--not]` are checked by the CLI suite's `topics.rs`: a reply of
  another tells, one's own does not, and nothing after unfollowing.

## Following anything, and how often

- **Rows.** `follows` (talk's migration list `follows`, the factory's own,
  `talk::following`): who, `kind` (`page`, `board`, `table`, `library`,
  `channel`, `project`, `kernel::following::KINDS`), `thing` (a page's id,
  `<project>/<table>`, a channel's or project's id), `pages`, `often`
  (`once`, `hourly`, `daily`, `off`), `at` (`HH:MM`), `since`, `told`,
  `made`. A page is followed by its `followers` cell still; its row says
  how, written before the cell on follow and gone after it on unfollow, and
  a page followed by the cell alone (an earlier version) is at once and
  alone (`GET /api/following` fills it in). Each change of a row is one
  write with `inbox.follows`, heard by its owner alone. Whoever follows is
  asked whether they read the thing in that write (`reads_thing`). A project
  takes `projects:read` and membership. A table or channel also requires
  access to its project alongside its own reading rules. An agent follows nothing.
  Routes: `GET`/`POST /api/following`, and
  `POST /api/pages/<page>/follow`, which goes through the same
  (`channelled::follows::followed`). `mw follow|unfollow|following`.
- Following a project the person cannot open answers as for a missing
  project. The list hides follows they can no longer read before looking
  up titles. A hidden follow stays in place. Delivery checks access before
  queuing a change and again when a waiting digest comes due.
- **What changed** in anything but a page is heard by `talk::followers::tell`
  from every journal (`record.created|updated|removed|commented`,
  `channel.message`, `project.renamed|placed`; which things each is of is
  `kernel::following::thing_change`, how a row is called by its table's
  kind is `worded`). A change of nothing followed (`Held::anybody`, kept in
  memory as rows are written) costs no reading. One that is followed is
  told in one write that also keeps where the listener has heard to
  (`following` / `heard` in the factory's kv): told once whatever stops.
  Who may: `channelled::followers`, the journal's one question with the event's
  `takes` and `Engine::may_hear` of its topic, as the follower holds things
  in the write, and `reads_thing`; nobody of their own doing (a key's maker).
- **At once**, anything but a page: one `following` line a thing (`about`
  and `place` `<kind>:<thing>`, `why` `follows`), raised by each change;
  each change is a row of `follow_changes` naming the line, and `says` is
  what those rows sum to (`kernel::following::line_said`) since the line
  was last read (a read or put-away line's rows go as the next change comes).
- **Digests.** Hourly or daily, a change waits as a `follow_changes` row with
  no `line` (a page's from the history keeper, `followed::tell_in`, guarded
  by `told`; anything else's from the listener). `talk::followers::digests`
  asks what waits (`Channels::waiting`), works out when each is due
  (`kernel::following::due`: the next whole hour after the first change, or
  the next `at` in the follower's zone from `people::Clocked::zone_of`,
  else UTC, by `behaviour::at`), tells what is due as one line in one write
  (`Channels::digest`: `about` `<kind>:<thing>#<due>`, `why` `digest`,
  `said_by` the due time; its rows take the line, those made after the due
  time wait for the next; what the follower may not read now goes untold),
  and sleeps on the daemon's clock until the next is due or a change comes
  to wait (`Held::wakes`). Nothing waiting, no line; stopped anywhere, what
  waits is told after the start, once.
- `following` lines are passed over while their owner does not read the
  thing (`passed_over`, `reads_thing`); `GET /api/inbox/<line>/changes`
  lists a line's rows with what each record is called now.
- The writer updates `studio::named`'s copy of the tables on commit
  (`Writing::once_kept`), before anyone hears `collection.ensured` or
  `collection.forgotten`. The history keeper takes the revision before
  reading the journals. After replay it publishes only at that same revision.
- `Inbox::one` checks ownership first. For a record comment, a page
  followed or a non-channel follow, delivery required read access.
  Only the owner asking directly can learn that access was lost.
  `Inbox::held` checks their full permissions in the same database call.
- A key gets `404 not_found` for a hidden line, even if it once read it.
  A restricted session gets the same answer while the owner retains access.
  An agent using its own credential asks as the owner of its box.
- A loss of access answers `403 inbox_closed`, “What this line is about
  is no longer open to you.” `mw inbox changes` prints that sentence.
- A channel line can be hidden from the beginning. It answers
  `404 not_found` while hidden, as do missing lines and somebody else's
  lines. Where delivery does not establish access, keep the same refusal.
- Checked by the API suite's `following.rs` (a wiki with a page added later,
  a table and a channel, hourly and off on a `ManualClock`, once across a
  restart, what may not be read) and the kernel's `following.rs`.

## A page's question answered (card 1237)

- **A `decide` block** of a page's body (`kernel::topics::decide`, cases shared with the client in
  `crates/kernel/tests/cases/decidecases.json`) is a question's choices, two to the factory's `decide.most` split by `|` (card 1479), with `group:`, `name:`, `asks:`,
  `who:` (`people`, the usual; `agents`; `anyone`) and `many:` (`yes`: several choices are one answer, kept in the
  block's order between ` | `, `chosen` listing them; `no`, the usual). Its id is its `name`, else its question (the text block
  just above it as the page reads it: a paragraph, a heading or a list item, marks off, a link's address and a
  footnote's marker left out), written small (its first eight words of letters and digits joined by `-`), made
  unique by `-2`, `-3` in page order. So text written above or below moves no answer; the question's own words
  changed make another question, which `name:` keeps. The client reads the same from the editor's document
  (`decidesIn` in the classic client's `src/decide.ts`: the textblock before the code block, a rule or a block of code there
  leaving none) and hands the block to its drawing through `textOf`, which is given the document and the block's
  place (`write/drawn.ts`).
- **Kept beside the page, never in it** (`topics::decided`): rows of `topic_decided` (the keeper's own table, the
  topics' fifth step, factory's journal, copied with the topics' tables and apart as the factory's), one an answer
  (`nth` by block): a choice, a comment or both, `question` as it was, `by`, `at`. A block's answer is its last
  choice still among its choices; every row is its history. Nothing writes the Markdown: an answer is no edit,
  races no live writing, and makes no revision. A page forgotten from the Trash takes its rows
  (`Revised::forgotten`).
- **Who answers** (`decide::refused` and `decide::asked`, shared with a message's questions): whoever may read the page and say something on it (`records:write` and the table's
  `may_change`, as a comment on its words). Asked first, after the block is found and before any scope: a block
  for `people` is never answered by an agent (`answerable`: an agent acts as itself, never as a person), one for `agents` by agents alone, `anyone` by both; a block written wrong (`wrong`) by nobody. A comment with no choice answers nothing (card 1290): a person or an agent may say one under any block (`answerable`'s `choosing` false), so an agent a block asks replies under it, kept in its history as the agent's (`by` `agent:<name>`, `choice` null); its choice there is refused in the same sentence.
- **One write**: the row, `topic.decided` (`topics::events`, heard by `records:read` and the table's `reads`)
  and a `decided` line in each told box. Told: whoever made the page (`created_by`), each word of `asks` and each
  who said something on the block before (its rows' `by`, so whoever asked under it hears a reply),
  resolved before the write as a told line's words are (`Channels::whom`, one word at a time: a word naming
  nobody tells nobody and refuses nothing), never whoever answered; in the write, each only where what they hold
  then covers reading the page's table and `inbox:read` (`Inbox::held`). The line is `about`
  `<page>#<block>`, `place` the page, `from` who answered, `why` `decided`, its words `decide::said` (`Ada chose
  Yes on “Ship it?” in Plans`, a comment after a colon), `said_by` `<page>#<block>#<nth>`: one line a block,
  raised by each answer. Passed over as a line of a record is (`passed_over`, with `commented`, `followed`,
  `given`) once its owner may not read the page. An external agent hears the kind (`slotted::hears::KINDS`).
- **Shown**: `mw inbox` prints its words (`told::printed`); the client's line says `answered a question`
  (`happened`) and opens the page (`openLine`). `mw page show` prints each block (`decided_line` in
  `commanded::topics`), `mw page decide` answers one. Routes `GET /api/pages/<page>/decided`,
  `POST /api/pages/<page>/decide` (`paging::decided`).
- **Drawn** (`views/decideblock.tsx`, `decided.ts`, `decide.css`): a `.pills` radiogroup of its choices (no
  orange), who chose and when in small faint words beside it, Comment opening a box (for an agent on a block for
  people too: a reply, `mayReply`), comments listed, an agent's marked `agent` (`.decide-comment-agent`), History
  folded; read once a page shows a block and again on `topic.decided` and `topic.revised` of it. In the editor
  the drawing's unseen Edit as text keeps clear of the choices. Where the page is read and not written (`Prose`
  with `pages`), each block is read in its page first (`readPlaced` in `decide.ts`: its `decide` and `tabs`
  fences matched in order with the page's blocks of code, left as written where they cannot be), so whoever only
  reads it sees its answers, comments and replies (card 1290). A block in a channel's message is pressed there too
  (card 1372, *A question asked in a message* in `channels.md`); one drawn from words alone is its choices with
  nothing to press. The `/` menu's **Choices to decide** puts one in. More than four choices (card 1377) are a
  grid (`.decide-grid`, `gridOf` in `decide.ts`): two columns up to eight, three past that, two on a phone; the
  first ten keyed 1 to 9 and 0 (`keyOf`, shown in a faint `kbd`), the arrows, Home and End moving among them as
  they are laid out (`movedTo`, the columns read from the grid as drawn). Checked by the API
  suite's `decided.rs`, the CLI suite's `decided.rs`, the kernel's `decide.rs` and the classic client's `scripts/decide.mjs`.

## Long lists of choices (cards 1479, 1480)

- **The factory's settings of its questions** (`kernel::topics::decide::Limits`, kept in the factory journal's `kv`
  as `decide`/`settings`, `talk::decided`): `decide.most`, the most choices a block offers (100; 2 to 1000);
  `decide.find_after`, past how many it is drawn with a box to find one (12); `decide.group_after`, past how many
  choices under no heading the conductor suggests headings (10; 0 for never). `GET /api/decide/settings` for
  anybody signed in, `PUT` for `admin`, said as `decide.tuned` (heard by anybody); `mw decide --settings`, `--set`.
- **Read with the setting**: a page's and a message's blocks are read by `decides_within` and `decide_of_within`
  with `decide.most` as it is kept, so a block past it is `wrong` in a sentence that names the setting. The
  client reads the settings once and on `decide.tuned` (the classic client's `src/decidelimits.ts`, `holdMost` in `decide.ts`).
- **Groups**: a line `group: <heading>` puts the choices after it, to the next, under that heading; one before the
  first is under none. A group of no choices, or a choice offered twice in a block, is `wrong`. Each block is
  handed out with `groups` (`[{ name, choices }]`), and a choice is named by its words, its group's and its words
  (`Colour/Red`, `Decide::choice`) or its number.
- **Drawn long** (`views/decidelong.tsx`, `sectionsOf`, `found` in `decide.ts`): a block with groups, or with more
  choices than `decide.find_after`, is drawn as sections under their headings, each a grid, a group folded past
  six with `N more`; past the setting a box above them finds choices by their words or their group's. The keys 1
  to 9 and 0 press the first ten shown, the arrows move within a section's grid and on to the next, Home and End
  go to the ends; in the box, Down goes to the first found and Enter presses it. Checked by the API suite's
  `msglong.rs`, the kernel's `decide.rs`, the classic client's `src/decide.test.ts` and the classic client's `scripts/decidelong.mjs`.
- **The conductor's soft rule** (`std/conductor` 6, `behaviours::conducts::grouped`): it hears `channel.message`
  said by an agent, each in its own turn, in its own place (a project's, or the factory's for a channel of none).
  Where a block offers more choices under no heading than `decide.group_after`, it answers under the message,
  addressed to the agent, in its told text `conductor/group-choices.md` (`{agent}`, `{count}`, `{after}`), through
  `conductor.reply`. The block stands and is answered as posted. Its setting `group_choices` turns it off for one
  conductor; the factory's `decide.group_after` at 0 turns it off everywhere. 5 is kept; `conductedraced.rs` races
  6 against 5.

## A page's tabs (card 1275)

- **A `tabs` block** of a page's body (four marks round it where it holds blocks of code) is tabs, each `## `
  heading one, holding what is under it to the next (the classic client's `src/tabsblock.ts`, `tabsIn`): words before the first,
  or no such heading, is wrong, said under its code (`own.undrawn`).
- **Its words are the page's.** Which lines of a page are code is read in one place on the daemon
  (`paged::topics::tabs::seen`): a tabs block's lines are words, a block of code in it is code. So its headings
  are found by `kernel::topics::visual::{headings, section}` (a section under a tab's heading ends with the block
  at the latest), its links count in Linked from (`linked.rs`, a case in `crates/kernel/tests/cases/linkcases.json`), search says
  the heading a passage stands under (`sought::heading_at`, which never minded blocks), and a library written out
  as pages has every tab one after another (`pages::made`, `tabs::opened`). In the client `opened` makes its
  blocks the page's for Contents (`headingsOf`) and sources (`notesOf`).
- **Drawn** by `proseDrawn` (`tabbed`): each tab's heading counted among the article's (its slug on the tab,
  `data-section`), what is under it drawn as the article's blocks; `Own.tabs` is `views/tabsblock.tsx`, a WAI-ARIA
  tablist (arrows move, Enter or Space choose), every panel drawn and all but one `hidden`, each with its heading
  `.tabs-printed`, shown only in print (`tabsblock.css`). The row scrolls across where its tabs are wider than the page and
  never up and down (card 1484): a tab is as tall as the row, its line under it standing on the rule. Where no `tabs` is given (a page on a site,
  `topicsite.ts`) every tab is drawn one after another under its heading. The tab chosen is kept per reader in
  this browser under their account (`tabchosen.ts`, keyed by page, the tabs' names and how many blocks of the same
  names come before it). In the editor the block is typed in place (below), and `/tabs` puts in three, the caret in
  the first. Contents: an entry for a tab chooses it, one inside a hidden tab opens it first
  (`revealTab`); the section being read is of what shows. In the editor, Contents (`sectionsIn`) reads each
  tab's button followed by the headings of its panel (`[role=heading]`, or the editor's own in a typed tab, not its
  printed heading), so an entry for one in a hidden tab opens it there too. Read, the open tab's link mark (`TabDrawn.beside`, `headingMarks`) stands
  beside the row (`.tabs-top`), its link the tab's slug, which `useSections` takes to the tab and chooses it.
- **Written in place in the editor** (card 1486): a tabs block at the top of a page is a `layout_block` of
  `tabs` (`laidframe.ts`'s `tabsInside`, `write/laidread.ts`), each tab a `layout_part` keeping its heading line
  as written (`tab`), its words the editor's blocks, written, pasted and shared live as any. `write/tabsview.ts`
  draws the row as the page does (same classes and roles, the choice kept by `tabchosen.ts` with the page read's
  key) over the tabs' panels, the others `hidden`; the caret taken into a hidden tab shows it (`tabsFollowed`).
  Its tabs are changed where they stand (card 1529, `write/tabsrow.ts` over `write/tabsedit.ts`, with cases): renamed
  by a double press or F2, added by the + after the last, moved by dragging or the tab's menu, removed by that menu,
  which asks where the tab holds anything. Each is one change of the page. No two are called the same, since the tab
  chosen is known by its name. The block whole as text is Edit as text in its grip's menu, as every drawn block's is
  (`laidText`, `drawnTextAt`; `linesOf`'s `text`). Written
  back (`laidwrite.ts`'s `tabsLines`), each tab is its heading line and its words; one untouched keeps its text,
  and the empty lines it ended with, byte for byte (`write/tabstyped.test.ts`). A tabs block in a part (in a
  column), or in a tab, stays a block of code; one in a tab is drawn as its code with why (`tabsPlaced`'s `nested`).
  A question in a typed tab is found where it stands (`decidesIn`'s `at`) and read by the page as before.
- **A `##` heading written in a tab is a tab** at once (`write/tabsplit.ts`, `tabsSplitting`): in the text every
  second-level heading of a tabs block begins a tab, so once its words are written and the caret leaves it (Enter, a
  click, a paste) the tab is split there, the heading the new tab's name and what stood under it its words. Nothing
  moves while it is typed; an empty one stays; another writer's change splits nothing (`write/tabsplit.test.ts`).
- **Two blocks of the same tabs in the editor** keep their choices apart as read mode does: the editor's drawing is
  handed the block's `same` (`sameBefore`, counting top-level tabs blocks of the same names before its position)
  in its text (`tabsPlaced`), which `RENDERERS.tabs` reads (`tabsPlacedOf`) and adds through `Prose`'s `shape`.
- **A question in a tab** (`decide`) is the page's: the daemon reads a page's lines for its blocks through
  `tabs::seen`, the tabs' marks an edge no question is read across (`decide.rs`, `TABS_EDGE`); the client's
  `decidesIn` walks a tabs block's text as a document, each block found `within` it at the block's position, in
  the page's order, so ids agree (cases in `decidecases.json`); in the editor `tabsDrawnText` puts each block's
  reading in place of its words, so it is drawn answerable (`drawnOf`, placed). Checked by the API suite's
  `decided.rs`, the kernel's `decide.rs`, the classic client's `src/decide.test.ts` and the classic client's `scripts/tabsblock.mjs`.
- **Tabs inside a tab are refused, alike on both sides**: `tabs::seen` reads a tabs block opened inside another as
  code (no heading, link or question of the page), and `proseDrawn` shows it as its code with why
  (`own.undrawn`, `NESTED`). Refused rather than drawn nested: nested tabs would need a stack in `seen`, the
  tabs' Contents and choices kept per depth and `revealTab` through each level, for a layout no page asked for.

## Blueprints telling somebody: `inbox.tell`

- A blueprint tells somebody with a `told` line (`inbox.tell`,
  `crates/talk/src/telling.rs`) through the one method, keeping the
  blueprint's words, from the bot.
- It runs as whoever applied the blueprint and reads nothing for the
  recipient: it takes the applier's `inbox:write`, and `about` and `place` are
  ids nobody resolves. So a told line is never skipped and its words are shown
  regardless; only opening the subject is checked, by existing routes
  (`showThing` in the classic client's `src/views/inboxpage.tsx`). Nothing may read a card,
  record or channel in order to tell of it as somebody else.
- Whose words it hands on, where they are an agent's (`agent` of
  `inbox.tell`), is kept with the line (`Line::agent`, the `inbox` table's
  fourth step) and raised with it: `std/told` 8 hands on `agent` of
  `tells.whom`, which is `agent` of a `card.left` (described in
  `behaviours::events`; `std/working` 21 and on (18 to 21 kept) says it where why is its agent's
  words, not where there was nobody or it is an external agent's) or who
  asked. A line told before says nobody's. Checked by `waited.rs` (a card
  given to another agent after it was left blocked) and `talk`'s
  `telling.rs`.
- Whom: whoever applied the instance (`applier`; a key is its maker), an
  actor, or a handle, resolved in the telling write (`Channels::names_with`,
  `Inbox::held` over `holds_with`). A word naming nobody, or a bot, refuses
  the whole telling first; somebody without `inbox:read` is skipped and listed
  in `passed` (agents the factory starts, for now). An agent of a project the
  applier does not open is a name nobody has (`telling::Hides`, card 1888),
  but in a line of the factory's own (`Telling::kind`), which hides nobody.
- A re-run step tells nothing (`said_by` is run, step and `ActionCx::doing`);
  another telling of the same subject for the same `why` raises the line.
  A line names only the telling that raised it last, so each it named
  before is kept beside it (`inbox_raised`, `crate::raised`), and a telling
  done again after another raised its line still tells nothing: a card's
  wait told by `std/told` and by its chain's first rung, the first under
  way when the daemon stopped, was told a third time (card
  1007, `telling.rs`). Those rows go with their line: deleted where it goes for
  good, taken into the Trash with its channel (`inbox_raised` in the entry,
  given back with it) and gone once the Trash is emptied (`savedlines.rs`
  of the API suite).
  Whatever tells the same thing from two places at once makes them take turns,
  as `std/told` does (`one_at_a_time`).

- `std/pipeline` 9 tells whoever applied it, why `missed`, of a row of the clock that came due and
  ran nothing (card 1573): about the row where its pipeline cannot be run, about the process where
  what keeps the clock failed (its own `run.failed`, `slipped`). It requires `inbox:write` as it is
  applied, so the telling is never what is refused.

### A fleet's telling: `std/told`

- `std/told` ships as a JavaScript behaviour (`behaviours/std/told.js`,
  version 6), each of the text's handlers one of what it hears under the
  same name (`on.waited`); the text stays reachable as `std/told@5`
  (`docs/working/behaviours.md`, *As built: plans, features, told lines and chains*). So does
  the chain (`std/chain` 3, `std/chain-wait` 6).
- `std/told` is attached by the fleet (`uses`), not spawned: it hears the
  fleet's failures as the fleet does (`scope: target`, the guards of
  `trouble`, `let_be`, `slipped` with `target.id`), never its own.
- Its other handlers hear the project's events by `for:` (`card.asked`,
  `feature.asked`, `card.left`, `feature.planned`, and `card.planned` where it
  says `waits`). A new thing a fleet tells of is an emitted event, a handler
  and a block case, never a look at rows.
- Whom is the rows of `tells`, declared beside the board (`whom`, taking
  `inbox:write`; `of`); the recipient and sentence are a block
  (`deciding::told`, `tells.whom`).
- Handlers for what waits for a person let a failed telling fail their run
  (reported by `slipped`); handlers for failures let it pass.
- Where whoever applied the fleet may put nothing in an inbox, it says so once
  in the fleet's channel and stops itself (`gone`), to be attached again by
  the next apply. Both it and the fleet ensure the fleet's channel;
  `Channels::ensure_as` gives both the same one.
- A card that waits for nobody runs none of this (`tells.rs`). A fleet an
  earlier version started attaches nothing until applied again. Checked by
  the classic client's `scripts/told.mjs` and `telling.rs` (simulation).

### A card that asks is told by naming

- `asked` posts the question on the card (`record.ask`, `questioned.rs`) as
  whoever asked (an agent via `decided`; an A/B test via the bot, `asker`),
  naming with `@` each person or agent the `tells` rows give
  (`Channels::whom`, `people::handle` or agent name). The speaker is the bot or
  the agent, never whoever applied the fleet, who is told where named. The step
  records its asking (`once`) and posts once even after a stop.
  The card's lead is named first where its stage names one (`naming` of
  `card.asked`, which `std/told` 7 hands to `record.ask`), which asks it
  there (*A worker asking its card's lead*, above).
- No told line is emitted for it: being named is the telling, limited to
  whoever may read the card. Asked of nobody, it says so (`otherwise`,
  `unasked`) and where the fleet reports (`untold`).
- A card's Details shows whom it waits on (`questionOf`, `waitingOn` in
  the classic client's `src/journey.ts`) and leads to Comments with the box focused (`answerIn`
  in the classic client's `src/cardasked.ts`); the repeated `card.asked` line is under History
  (`saidAgain`). `feature.asked` is still a told line. Checked by
  `review.mjs`, `tagged.mjs`.

## A told line's parts

- What a told line shows beside its words is the blueprint's choice (`parts`
  of `inbox.tell`), stored on the line as told, checked and filled in
  (`kernel::parts::read`). What a part evaluates to is computed when read and
  pressed, never stored (`GET /api/inbox/<line>/parts`, in
  `api/src/routes/reviewed.rs`, over the `told` crate).
- One thing is stored: a part listing a column's cards keeps which cards the
  column held when told (`kept`, `kernel::parts::keep`), so the line keeps
  listing them after they move. It is read just before the telling write
  through what the studio installs (`Channels::columns_with`), never in that
  write, because the factory's thread never waits on a project's. A raised
  line keeps the column as it is then. Kept ids are not handed out as such
  (`kernel::parts::shown`): each is read as the line's owner may read the board, and
  a card the line was not told of cannot be pressed from it.
- A `cards` part is read with the reader's authority (`board:read`). Pass or
  fail is `POST /api/inbox/<line>/parts/<n>/cards/<card>` as the presser:
  `board:write` first, then `kernel::parts::press` (still listed, a reason
  where asked for, and never an agent on a card it worked on or is assigned).
  Fail moves the card with the reason (`Board::move_said`). One that stands where failed ones go already, or, of a
  label's part, before that on its board, stays where it is: `card.failed` is written with the words
  (`Board::fail`), which its history says, whoever asked may hear, and its agent is told next time it has the card
  (`kernel::parts::discussed`). Pass records
  `card.approved` (a history line, not a comment) in the write that moves
  it to `pass_to` (`Board::move_approved`) or presses `pass_press`
  (`Board::press`), or alone where the part says neither
  (`Board::approve`), each refused with nothing written where the card
  was moved since the pass looked at it. Nothing is stored on the line.
  `card.approved` is described in `studio`'s `events.rs`; `card` is not in
  `RESERVED_TOPICS` because blueprints emit it.
- What each card came to is worked out, never stored (`Cards::decided`, `kernel/src/parts/decided.rs`, with
  cases) from its history since the line was told. A review's approval (`through`) counts only when followed
  by a move to `pass_to`. Other approvals count at once.
- A move from the original column to `fail_to` means failure, with the note saying why. A move to
  `pass_to` means a pass. Other destinations decide nothing. A failure in place (`card.failed`) stands
  until the card moves on.
- The column the line found a card in is the part's. Of a label's part it is the one the card first left since
  the line was told, or is in still; a card given the label later is the line's from then on (`was` and `now` of
  `board.item.updated`).
- Each card carries `decided` (`verdict`, `who`, `actor`, `ts`, `why`, `stands`) and `waits`; the part carries
  `left`, and the answer `answered`, true once no card waits. A card brought back, or a line told again, keeps the
  last verdict with `stands` false, and waits again.
- Whoever draws it shows a switch between Pass and Fail, set to the verdict that stands. It may be set the other way
  while `may` is true, which is whether the press is allowed. A fail is not set until its reason is said.
- A history line is written after the move it is of, so a page reads the parts again on `collection.history`.
- Three more kinds are read as the reader may read what each is of, saying why
  in place where not (`told::read`): `rows` (a project table's rows by id or
  cell value, chosen by `kernel::rows::read` as `rows.read` does, `saying`
  taking `{ in: [...] }`; read via `Records::list`, so private tables show
  none); `runs` (of an instance, of a key, or of an environment,
  `environments::last::runs`; `blueprints:read`); `measures` (`fleet:read`,
  latest beside the median of the last few, `kernel::parts::measured`,
  counted, never scored).
- A part may name its `tab` (`kernel::parts::tabs`, `tabsOf` in
  the classic client's `src/toldread.ts`): untabbed parts go on the first, called Details where
  there are others; one tab draws no tab row. The page draws parts from what
  the daemon reports (`views/reviewed.tsx` over the classic client's `src/reviewed.ts`): Pass
  and Fail only where allowed. The cards are a table where it has the room
  its cells ask for and a card under its title where it has not, measured as
  a table as it is drawn and as its part is resized (`useGivesWay`, card 991:
  a fixed width was too little where ids or columns were long, and Pass was
  cut off beside the drawer); the line's frame is a rule on the page's own
  ground, so nothing of another ground stands between it and the drawer.
  Checked by the classic client's `scripts/reviewed.mjs`, `toldtabs.mjs`.
- A new part kind is a kind of `kernel::parts` with cases, a row of `INSIDE`,
  and an arm in `told::read` with the authority reading it otherwise takes; a
  new press action is a case of `press`.
- What was said on a card for its agent is `record.said` (`studio::said`, over
  `kernel::parts::discussed`), which `std/work` appends after the note of
  `lane-round.md`; that prompt has no blank of its own for it, because a
  project's earlier round links it and is checked against its blanks.
