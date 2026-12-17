# The web client: tables, views and comments

This file covers how the client draws a project's tables: the table page and drawer, tables that
sit beside another, tables not written by hand, column groups, scope-list cells, order and band
views, windowed reading of large tables and live updates, column icons, column heads and their
menus, column widths, columns people add, comments on records and documents, comment counts, and
how what somebody may ask of the factory is shown, and a board's own search, filter and sort.
Read it before changing anything under `ui/src/views/records.tsx`, `laid.tsx`, `windowed.tsx`, `windowing.tsx`, `colwidths.ts`, `rowschoose.tsx`, `chosenbar.tsx`,
`headmenu.tsx`, `shaping.tsx`, `viewfind.tsx`, `viewtune.tsx`, `filtermenu.tsx`, `sortmenu.tsx`, `colourpart.tsx`,
`drafted.tsx` or the document comment panel. General client rules are in `client.md`; the side panel and page head in
`client-panels.md`.

## A table in the client

- A table a blueprint declares is shown only as a table (`ui/src/views/records.tsx`): rows,
  cells, rows added and removed. It knows nothing of what its rows are about and must not come
  to.
- It is drawn the same in the drawer (`aside`, `openAside`). A table that sits beside another is
  opened there from that one's page, and one row of any table is opened into its form from
  wherever it is named (`openRow`). The drawer has no Tools panel, so the table's head there has
  buttons for what a tab's page has in its panel (Tables, Layout).
- **Its head says its name alone** (`tableCalled`), as Notion's database title does, never its project's before it
  (card 1112, the owner: "nephilim nephilim · 1 nephilim"); the project is the path above it (`Trail` in
  `views/sametab.tsx`, `Nephilim › Nephilim`), a short line at the top of the table's page, the Tools panel standing
  beside both from the top (`trail` of `RecordsView`; a table shown in another's place keeps the path the frame draws). Its tab keeps `project table`, but where
  the two are one word. Its rows are counted and added in its own words (`rowWords` in `sits.ts`), but a word that would
  only repeat its project's id or name is none: such a table's rows are rows (`1 row`, `+ New row`, New). Its own
  words are a plural its title or its name ends in (`A/B attempts`, `test-runs`); a word is never made plural, so a
  title that ends in no noun is counted as rows (card 1291, the owner read Bugs found's `373 founds`). No table
  declares a word for its rows of its own.
- **Its name is one line** (card 1291, `head.css`): whole where its line has room, cut with an ellipsis where it has
  not, its whole name said where it is pointed at; never broken word by word into a tall block. The name's button
  stands 4px out to the left and may be as wide as the heading and those 4px (held to 100% it was 4px short of its
  words and broke the last onto a line of its own, with room beside it).
- **A table not written by hand names what keeps it** at its head (card 1291, `views/keptby.tsx`, `keptBy` and
  `keptWhy` in `byhand.ts`; the owner read `written by what keeps it` as saying nothing): what it is for, where it
  says so of its own (not the words the daemon gives a table a pipeline made, `ownAbout`), then `Kept by the pipeline
  Bugs found` or `Kept by` a blueprint's process, each name a link opening that process in the table's place, found
  as its Automations part finds it (`useFeeders` in `rowsource.tsx`). Pointed at, it says plainly that nobody adds,
  changes or removes a row there by hand.
- **Its name is renamed in place in its head** (`views/tabletitle.tsx`, card 1111), as a page's title is (card 848,
  `Title` in `pagewhere.tsx`): pressed, or Enter on it, it is a field holding the name chosen, as wide as what is
  written in it; Enter, or leaving it (a press anywhere else, which need not take the keyboard), keeps what is
  written, Escape leaves it as it was. It goes by Rename…'s route (`PUT`/`DELETE …/title`), emptied it is called its
  name again, and the side panel, the tab and the drawer follow as they do a rename there. Whoever may not rename it
  (`mayArrange`) reads it with nothing to press.
- **On a card** (`.panel`, as Activity's Processes is) the line drawn over a table's head where what scrolls begins and
  the room at its right edge are the card's ground (`--grid-ground`, card 1102), never the page's darker one: that
  ground once showed as a stray dark line at the card's left edge where its table began.
- What a table is for, as its blueprint says (its description), is the tip of its name, and takes
  no line under the head: the owner, 2026-12-02, had the line under the search taken away.
- In the drawer, Escape is first for what is open inside the table (a cell being edited, what a
  head button opened, a column's menu, the icon panel) wherever the caret is, and closes the
  drawer only when nothing is open. The table takes that Escape before the frame (`opens`, at
  the window on key down; `firstHere` when the caret is in the table). Whatever opens in a table
  closes on an outside press and is a word of `OPEN`. It starts listening a moment after it is
  drawn; a check waits before Escape.
- The views of a table that is not a board are one thing (`ui/src/views/laid.tsx`): a page
  supplies its own look (a library's list, mockups' gallery) and is given the view tabs, saving
  and other layouts. A new page of a table uses it, never a second switcher.
- **A view's tab has a menu** (`ViewsHead` in `views/laid.tsx`, over `ui/src/viewmenu.ts` with
  cases), opened by the right button, by Shift+F10 or the menu key on a tab that has the keyboard,
  and by a finger resting on it (`LONG_PRESS`): Rename (the name written in the tab itself, the tab
  keeping its box, its words where they were and the row's one line under it, the field no edge of its own on the
  pointer's grey and as wide as what is written in it, `.view-tab-naming`, card 839; Enter or
  leaving the field keeps it, Escape leaves it; refused, unchanged, where another view is called
  that), Duplicate (a copy, `copyName`, laid out and held as the view is, and looked at, the
  reader's own), Share with everyone (of one's own private view), Copy link (`viewLink`: the table's
  page at that view), Settings (the Tools panel at its list, the keyboard on the view's name, where the page has that
  panel, `onTool` of `ViewsHead`; the layout popover in the drawer) and Remove, not offered for the table's last view,
  and at its foot who sees the view. The view it is opened on is looked at first, since each line acts on
  the view looked at, as the layout panel does. Its lines are the side panel's row menu (`offer`),
  whose keys are listened for as it is drawn and let go of as it goes (a layout effect), so that an
  Escape pressed at once is its own and the next is what its line opened.
  `viewmenu.mjs` checks it.

## Views are private or shared, and a change is yours until saved

- **A view is shared or private** (`visibility`, with its `owner`; `typed::whose`). Shared is
  everybody who may read the table: every view a blueprint declares, every view from before (a step
  of the studio's tables made each shared) and one its owner shared. Private is its owner alone: the
  factory's other people never see it, its name included, and no agent does (`Collection::seen_by`,
  asked by every route that hands a table out, `api::routes::views::seen`). A view somebody makes
  (Add a view, Duplicate) is private and has a lock in its tab (`ViewTabs`); **Share with everyone**
  in its menu shares it, for whoever may change the table. Names are the table's: one only somebody
  else's private view has is made free (`Mine 2`), never refused, which would say the other is there.
  Saving, sharing and removing a view take what saving one always took.
- **A change to a shared view is the reader's own until saved** (`ui/src/drafts.ts`, with cases; the
  daemon keeps it with their account, `people::drafted`, so it follows them to every browser). Its
  filter, sort, columns, layout and lanes, from the layout panel, the column menu, the view row's
  Filter and Sort, a column's own lane, anywhere: each change goes through `sendChange` in
  `views/drafted.tsx`, into the draft for a shared view (none where it comes back to the view as
  saved by what it means, `sameAs`: a table laid out as a board again goes by the choice it went by,
  since a table, a list and a gallery keep `by`, `goes`) and saved for one's own private view, a new view or a
  rename. A table is handed
  out with the reader's drafts beside its views (`drafts`), drawn in their place (`asDrafted`), and
  a window of rows is read as the reader has the view (`windowed::Asked::drafted`).
- **A bar says so** (`DraftBar`): "Only you see these changes", with **Reset** for anybody and **Save
  for everyone** for whoever may change the table (`mayChoose`), which writes the view as any save
  does. Somebody who only reads the table keeps their own changes from the layout panel and the view
  row, with no Save; the column menu's view lines stay with whoever may save a view.
  It stands at the right end of the view's row of tools (`end` of `TuneRow`), just before New and the Layout gear,
  one quiet line (card 1113, the owner: "right side buttons look weird and jumbled"): the lock, its words, Reset and
  Save for everyone as quiet buttons, the row's one orange button being New. It is drawn over the row's own room so
  that the chips and the table under it never move as it comes and goes; where the row has no room for that line
  beside its own (the Tools panel open on a narrow window, a phone) it measures so and folds into a … with the lock
  just before New (`view-drafted-folded`), whose menu says the same and offers Reset and Save for everyone: nothing of
  the row wraps. A filter's chips coming under the row move the table, which is what the reader asked for.
- The view menu says once, at its foot, who sees the view (`whoSees`), and that private is private
  from the factory's other people, not from whoever runs the machine.
- One model: the board's filter and sort are a draft like any other (`board.chosen`, kept by the tab,
  is gone). `drafted.kept` (heard by its owner alone) has every page read the tables again.
  `privateviews.mjs` checks it.

## Tables that sit beside another

- A table may say it sits beside another table of its project, and which of its fields says what
  a row is about (`beside` and `about` of `collection.ensure`, `studio::shown`, kept in the
  table's row). It is how the table is shown and nothing else: it lets nobody in, keeps nobody
  out, and nothing in the daemon acts on it (no route, check or event asks what a table sits
  beside). Setting it takes what declaring the table takes (studio and API suites' `shown.rs`).
  `std/fleet` sets it on its three tables (`beside: board`; `stages` also `about: column`).
- Client logic: `ui/src/sits.ts` (which table one sits beside, trusted only where that table
  exists and following it does not loop; what a row is about: its field, else the row's name).
  Drawing: `views/sits.tsx`.
- Such a table is not listed in the side panel (`tablesOf` in the store). One whose `beside` names
  a table its project has not got (a fleet's tables with no board) sits beside nothing and is a
  line of its own, as any table is, so it is never out of reach. A project's settings kept as
  tables (`SETTINGS` in `sits.ts` and `typed::parts`, by their model: Visuals picked, what
  commands are shown, automations, and since card 1190 its pipelines that fill, `fill`) are no
  line of their own and no table beside the board's, board or no board: each is reached as the
  setting it is (the pipelines that fill on the Pipelines line and page, `inside.mjs`). The page it sits
  beside lists it under Tables with its row count, as lines of the Details of its Tools panel
  (`TableDetails`, `besideLines` in `ui/src/gear.ts`), of the gear of a gallery of mockups, or, in
  the drawer, a `Beside` button (`ViewsHead`), and opens it in the drawer, from where it can become
  a tab.
- Where that page lays records out in columns, a column's head shows its name and count, with
  one small mark where any row is about the column (`ColumnSetUp` in `views/columnset.tsx`, over
  `setUpOf` in `ui/src/columnset.ts`, on the board and in `ColumnsLayout` of `views/laid.tsx`),
  and a dot on it where a row holds the column's cards until pressed (read as the board's
  buttons are, `cardactions.ts`).
- Pressed (or Enter, Space), the mark opens a `RowMenu`: a heading per table (`tableCalled`),
  each row about the column with a few faint words under it (`under`: `oneOf`, plus its first
  two non-empty cells), and for tables whose rows describe what the factory's bot does with a
  column, that rule as a sentence (`stageSays`, `actionSays`; tables recognised by the fields
  they declare, `staged` and `pressed`, never by name; empty cells described as `fill` of the
  stages in `std/arrangement` fills them, and nothing claimed that the row does not say). Each
  opens its form. At the menu's foot is a line to add one row of each listed table about the
  column, for whoever may write records and holds what the table takes (`ColumnAsked`, drawn
  once in the frame).
- **A board's columns have one button each, always there** (`ColumnMenu` in
  `views/columnmenu.tsx`, in place of the mark there), opening one menu: **Rules**, what the
  daemon says the bot does with the column's cards (`GET /api/board/{project}/rules`, read
  once and again after a card, an agent's turn or a fleet row changes, `useRules`; each a
  sentence beside the bot's face, with Pause or Resume and Change this rule for whoever may
  write the stages, each naming the row, and Add a rule for the column), what a rule that
  brings cards to the column says, and the other tables' rows about it as above, each table
  with its line to add one for the column; **Filter** (label, kind,
  assignee, part of, each a menu of its own of switches, and words), and **Sort** (as placed,
  newest, priority, due). Filter and sort are the column's `lane`, kept with the board's view
  (`lanes` of the view, `ui/src/lanes.ts`, `typed::views::Lane`), saved as any change to the
  view is. The button has the dot while a rule of the column is paused, something beside the
  board holds its cards until pressed, or the column is held to some (`marked` in
  `ui/src/rules.ts`); the count then says `3 of 12`, with a press that shows them all; under the
  name and the count, on a line of its own, is what the rules say of it (`head`): a few
  words, and only where it tells something (`1 worker free`, `All 2 workers busy`, `Paused`; not
  how many wait in the column it takes from, which that column says; nothing while nothing is at
  work or waiting; worded by
  `deciding::rules::said`, with its cases in the `deciding` suite). It opens on a press, the menu key or Shift+F10, and a long press, as a view's tab
  does (`opensMenu`, `LONG_PRESS`). The client words none of the rules itself. The same filters
  and orders for every column at once are the view's Filter and Sort under its tabs (*A board's
  search, filter and sort*), on top of which a column's lane applies.
- The client knows no stage, agent or segment for this and reads no table by name: something new
  that goes with a table declares `beside`. One exception: a fleet declared by an older version
  declares neither word, so Send back finds the rows that say where a card goes by what sits
  beside the board and is about its columns, falling back to the table called `stages` only
  where nothing does (`sendingBack` in `ui/src/sentback.ts`).
- Rows are read once for every place that draws them (`rowsOf` in `views/within.tsx`) and again
  when one is added, changed or removed.
- What sits beside something existing leaves the side panel, so a board, a library and mockups
  are refused `beside` (`Shown::fits`). `beside.mjs` checks all of it.

## Relations

- A field that names records of another table (`record`, `records`) is a relation, as Notion has
  one: wherever it is shown it says what it names by what each is called (`knownBy`), and
  wherever it is changed it is picked from that table (its `of`), never by writing an id. One
  picker does it everywhere (`RelationPick` in `views/relation.tsx`, what it asks and offers in
  `ui/src/linkpick.ts` with cases): a table's cell, a record's form, a card's form and a
  document's properties. It is no choice among tags: what is linked is listed plainly, a line
  each by what it is called, its name pressed for the Go to menu and its × removing it; under
  them an **Add** box (`Add a card`, `Choose a kind` for one). Before anything is typed it
  offers the rows of that table last edited (`/rows?sort=edited&down=1`); typed, what the
  table's own Search finds (`/rows?find=`), and first a row whose id is what was typed or whose
  number is (`12` for `shop-12`, `/rows?ids=`). How many of each is `PICKING` (`recent: 5`,
  `found: 8`), one setting each; typing is read a moment after it stops (`TYPING`). The arrows
  go through what is offered, Enter adds (with nothing typed, only once the arrows moved: a form
  opened with the caret there keeps its Enter), Escape closes, Backspace in the empty box
  removes the last. It never reads the table it names whole (`linkpick.mjs` counts the page's
  requests).
- Nor does a page that shows a relation: what it names is read by id as it is first named
  (`useNamed` in `views/others.ts`: `named` asks through `want` for an id not read yet, the ids
  of a moment in one `/rows?ids=`, and says one `gone` only once the daemon said it is not
  there). A row kept is read again when it changes or is taken away, everything kept when the
  table is declared again or its files change. A board's own cards are in hand, and the small
  tables a board names (its kinds, sprints) are read whole by the card's form (`useOthers`).
- A card's form calls the board's own relations to its cards what people call them, unless
  somebody called the column something else: `after` is **Waits on** and `fixes` is **Fixes**, each
  with a line under it saying what it does (`ui/src/cardfields.ts`, `says` of `FieldInput`); `kind` is
  **Kind**, `part_of` **Part of** and `release` **Release**, held first among what the board keeps
  (`inFormOrder`), Release left out while the board has no release and the card names none
  (`releaseUnmade` in `ui/src/releasing.ts`; the form reads the releases itself while the board it
  was opened from had none, `useFilled`, so one made since is offered); and
  the picker says a card is found by typing part of its title. `blocking` is **Blocking**, the
  reverse of Waits on, which the daemon keeps in step (`board.md`).
- **A blocked card** (`ui/src/blocked.ts`, with cases): what it waits on that is not in the board's
  last column, read from the cards in hand and, of a board read a window at a time, what the
  answer says of a card it waits on that was left out (`ends`, `called`). On the board it carries a
  quiet mark, `blocked` (`.card-blocked` in `cardmarks.tsx`), naming them on its own lines within
  the card as it is pointed at or has the keyboard; its drawer says *Blocked*, each blocker a link.
  Every door that moves a card by hand (let go on the board, `m` and a letter, the drawer's column)
  goes through `moveBlocked` (`views/blockedask.tsx`): asked first where the board says `warn`
  (`BlockedAsk`, Cancel or Move it anyway), told after as a notice where it allows it; refused by
  the daemon, its sentence is the notice and the card is put back where it was. The card's own review fields,
  left empty, say as their placeholder what applies and where that comes from, read once with
  the line under the form that says the card's review (`useReview`). `waitson.mjs` checks it.
- What it names is opened from where it is named (`openNamed`): a document as its file, a card on
  its board, any other row in its table's form. In a record's form (a row's page, a card's) it is
  shown once, listed in the picker: a linked row's name is a button (`link-pick-name`) that,
  pressed or given Enter or Space, opens the one menu (`rowmenu.tsx`) with **Go to card**
  for a board's card and else **Go to** what the table calls one of its rows (`goneToAs`, by
  `rowWords`); its × still removes it, and a press in that menu is a press in the drawer for its way
  back (`pressedAt`). Among a document's properties each is a link (`RelationLinks`); in a
  table, a relation's cell is a link too: its
  words underlined (`cell-linked`) open what they name, and a boxed arrow at its end while the
  cell is pointed at (`grid-open-named`) says the press goes elsewhere, never the row's own Open.
- **At its Details, in the table's place** (card 1096): a card opens on its board, and any other
  row over its table, at its Details whatever tab was last showing there (`atDetails` in
  `relation.tsx` sets the drawer's kept tab), through `placeFrom` with the card as its `hint`
  (`sametab.tsx`): in the window in the tab of the table it was pressed in, in a browser in place,
  with Ctrl or ⌘ in a tab of its own; a card pressed in a channel opens beside it as before. Of
  several (`records`, a train's Cards) each item in the cell is pressed alone (`data-id` of its
  chip, `openedFrom` in `windowed.tsx`), in a cell people write and one they only read alike, and
  the boxed arrow is there where it names one; among a row's properties that are only read
  and a document's properties each is a link (`RelationLinks`) with the arrow a link
  that opens a page has (`relation-link-arrow`). `relationopen.mjs` checks it.
- A link read beside its page (cards 966, 1019) that is word for word a text of a row of a table of
  the page's project shows that row at the top of the drawer, as Notion's side peek shows a database
  page's properties (card 1048, `views/linkedrow.tsx`, decided in `ui/src/linkedrows.ts` with cases):
  its table and name, which opens it, and its fields drawn and set by `DocProps` (`row="row"`, the
  fields `shownFields` lets through: not the text that is the link, its name, a button or a page of
  words), each label's tip the column's description. Asked of `GET /api/pages/{id}/rowed`, read again
  as a row of the project is added, changed or taken away. Nothing where the link is no row's; where
  it is several rows', a line saying so and each row's name, and none set from there. The drawer
  scrolls as one, the row first and then the page (card 1137): a framed page is as tall as the
  drawer shows (`100cqh` of the drawer's body, `article.css`), so scrolled to it, it reads as in a
  tab, its own scroll inside; it cannot be as tall as the other site's page, which the client has no
  way to measure. The drawer's head is its one line (cards 1214, 1218): the » and the site at its
  left and, at its right, **Properties · N** (only where the link is one row's; its tip names the
  table) and **Open in browser** (on a phone the » last, as every drawer's there), the page or the
  article right under it. Properties opens the row's
  properties under the head and closes them again; they are closed until the browser has opened them
  (card 1212), and kept as left for the next link opened (`client.linked.folded`: `1` closed, `0`
  open). The frame is named by `aria-label`, never `title`, which the browser
  draws where the pointer that opened it rests.
- A document's properties are at the top of **Details** in its page's tool window (card 840, the
  owner's move from a panel at the page's right: `views/topicdrawer.tsx`; the rows `views/docprops.tsx`,
  decided in `ui/src/docprops.ts` with cases), a group of their own under a quiet heading
  (Properties), then how its page is drawn on a site (Page, what the Page tab held before the owner
  folded it into Details: `views/topicpagetab.tsx`, a colour for each part of its template labelled
  `<part> colour`), then Discussion, In, Under and Made and the file's lines, each group apart from
  the one before by room and a rule, every label in the one column (842); the drawer's tabs are
  Details, Comments and History, and one kept or asked for at Page (`#page`) is Details; Public is said there alone, not again among the file's lines
  (`publicAbove`). Nothing of them is on the page: no toggle in its top row, and the text starts under
  the breadcrumb with nothing between. The command `page.properties` (Alt, Shift and R) opens the tool
  window at Details, or closes it where it is open there already (`propsasked.ts`: the page in front
  says it has properties, `data-props`, and hears the asking as an event of its element). The word that
  kept the panel shown or hidden (`properties` of `people::appearance`) went with it: a setting kept
  with it is read without it, and it is refused as anything else not said of how one reads. Drawn for
  any record opened as a document (a library's document, whatever its library). The properties are
  the fields its library declares beyond `title`, `body` and
  `path`, each a row of its name and its value as Notion shows a page's, an empty one saying
  **Empty** in the faint tone. Pressing a value changes it in place: a flag is a switch, any other
  field the cell's own editor (`Editing`), a list offered every value the library's documents hold
  there (`offeredFor`) with new ones typed in. A relation is chosen as everywhere; one is a press,
  several are written as the picker is left. Every change goes through the record (`PATCH
  /api/records/<id>`), and the daemon keeps it where the library keeps the field: beside the file
  (`fields_kept: beside`, `studio::alongside`), in the file's block where it says it, or, for
  `public`, as the file's first line `<!-- public -->` (`pages::document::marking`, nothing else
  of the file written); the page reads the file again where it changed. Nothing is changed while
  the page has unsaved changes, nor by a reader without `records:write` and what the library
  takes (`closedWhy`), each saying why on hover. The head's comments and block are set aside from
  what is written in blocks (`splitHead`), so the mark is never shown as words.
- A list view, the library's own folder list among them, can be gathered like a table (`group`,
  `goes`): a band for each thing a field names, a record that names several in each (`Bands`).
  Its layout panel offers what two rows in hand share (a library's tags, `groupable` with the
  rows); the library's page lists each band's documents by folder, and held to some tags
  (`only`) lists only the documents, none of the other files.
- **A relation of pages** (`of: ['@pages']`, `typed::fields::PAGES`; card 751) names pages, not rows
  of a table of its project: a wiki's page (`@-topics-12`) or a library's document
  (`learn-docs:practice:rates`), anywhere its writer may read it. `@pages` is no table's name (a
  table's name is a slug, with no `@`), so `of: pages` is still a project's table called that. Not
  held to the table's workspace: pages are the factory's own (`@`) and are read by whoever reads
  records, and the page a row comes from (a quiz's question from a learning wiki) is often in another
  workspace than the project. The daemon asks, of each page newly named, that the writer may read it
  (`Collections::may_name_page`, beside `may_name`): a wiki's page as the topics are read, a document
  as its library and its file are (`may_read_path`), and refuses one that is not there and one kept
  from them in one sentence. A library and its folders are no page a relation names.
- In the client it is drawn and picked from the pages it has whole already, as the Pages panel lists
  them (`topics` of `topicsread.ts`), and nothing more is asked: `usePagesNamed` in `views/others.ts`
  hands `Named` an entry for `@pages` (`pagesNamed` in `ui/src/pagerelation.ts`, with cases) that says
  `hidden`, so `named` calls a page not among them a hidden page (`HIDDEN_PAGE`), never by its title
  and never asked for by id: a page taken away and one kept from the reader are the same to them. Each
  is its icon and title (`NamedWords` in `views/pagenamed.tsx`), a link that opens it as the Pages
  panel does (`openNamed`, `tabOfPage`); a hidden one is no link. The picker (`RelationPick`) offers
  the pages last changed before anything is typed and finds by title (`pageOffers`: an id typed,
  then titles that begin with it, then those that hold it), each with its icon. A column's Change
  type and a new column offer **Pages** first among what a relation names (`KindNeeds` in
  `views/shaping.tsx`). `pagerelation.mjs` checks it.
- A row is opened into the rows of the tables that name it (`within.tsx`), and the side panel
  draws tables that name one another as one tree (`client-panels.md`, *Tables that name one
  another*). Neither is declared: a relation is all there is. `records.mjs`, `nested.mjs` and
  `notestree.mjs` check it.
- **A linked row opens in place** (card 1185; the owner, of a shop's products, whose listings were each a
  name alone, wanting Product › Etsy › its title, description and tags without leaving the table; card 1186 the keys,
  the hint, which fields, and "edit only in the details panel"). Every row listed under the row it names has its own expand (`within-turn`, Enter on it
  as on any button); its name opens it in its drawer over its table, as a relation's link does (`openNamed`, *Open this
  listing*), a document as its file. Closed, a line says its row's title after its name, faint and cut at the line's
  end, where the line does not say it already (`hintOf` in `ui/src/linkedopen.ts`). Opened, it shows its
  properties as its drawer does, by the same component (`OpenedHere` in `views/linkedopen.tsx` over `DocProps` and
  `PropLines`, under the table's groups), read only there (`opens` of `RowOf`), and under them what names it in turn,
  so the tree goes on. A value is never changed in place: pressing it, or Enter on it, opens the row's details over
  what is open (`openRow`) at that field, its editor open (`askField`), where it is changed as any row's; **Edit**
  under the fields opens them too. What is changed there is drawn again in place. A long text shows its first four lines, cut where a line ends and never inside a word, with **Show
  all** where there is more (`Words` of `docprops.tsx`, `fold`, measured as drawn and as its room changes). Fields that
  say nothing fold behind **Show N empty**, shown in their places once it is pressed (`empties`); a required one stays.
  Keys: Tab goes across the fields, Enter on one opens the details at it with the caret in its editor (a long text's
  box too), and Escape among the fields closes the row, the caret back on its arrow (`onClose` of `OpenedHere`), but
  while details are open, whose Escape it is. In any row's details, Enter or Escape in an editor puts the caret back
  on the value, and Tab out of a long text keeps it. Which
  fields show, and in what order, is what a view of its table shows (`ui/src/linkedopen.ts`, with cases): the table's
  first view as the reader has it, their own changes to it among it, or the view the section's menu was set to
  (`SectionView`, the section's name over its rows while one is open, *Fields of listings shown*); the field by which
  it names the row it is under is left out, as are what its line says it by (`knownFields` in `table.ts`), buttons,
  words written as a page, what every row has, and a document's text and place. No other list of fields is kept: a person
  says which by changing that view. What is open (`client.within.opened`, by the row it is under, the section and
  itself, the newest 400) and the view each section shows (`client.within.view.<project>.<table>.<field>`) are the
  reader's, kept in the browser. The same is open in a table, a table on a page (`pagetable.tsx`), the library's
  list, and among a row's properties where its table shows the relation on it (`NamedLines`, an expand beside each
  link, what is open drawn under the property with its name); under a table's line it is as wide as the table shows,
  not as it is (`--room`, the width of `.grid-scroll`), held at its left as the table is scrolled sideways. **+ New**
  under a row is offered only to whoever may add a row to that table. `nested.mjs` and `rowfields.mjs` check it.
- **A linked series as a small chart** (card 886; the owner, 2026-12-03, wanting a build's resource usage as a graph in its
  Build times row). A relation shown on the rows it names may be shown there as a chart rather than chips: its column's
  menu has **Shown as** once Show on is on, a list of lines as the menu's others are (`ShownAs` in
  `views/shownchart.tsx`): A list or A chart, then the chart's Kind (Lines, Points, Bars), what it goes Along and what
  goes Up, each a line the arrows reach. A chart is first guessed (`shownGuess` in `ui/src/shownchart.ts`, with cases):
  lines along the table's first number (seconds into a build) where it has another to draw, else along a day or words,
  up every other number. It is the field's `shown_chart`, a view's chart as `typed::charted::Chart` says one, of the
  naming table's own columns (`PATCH …/fields/{field}` with `shown_chart`, `null` to list them again,
  `mw table column … --show-chart <json>|off`), checked as a view's chart is, kept when the table is declared again and
  let go of a column taken away. In a row's form and a page's Details the rows are drawn under the property's label the
  form's whole width (`NamedChart`), by the one chart drawing (`Panels`, 150 px a panel), each number a panel of its own
  (`apart`): a table's numbers say no unit, and CPU and memory up one axis would be read on one scale. A point says its
  row near it and opens it pressed; a row written comes in as the rest of what names it does. `namedchart.mjs` checks it.

## Cells that say where a file is

- A text column whose words say where a file is (`opensFile` in `ui/src/machinefile.ts`: as
  somebody chose, `file_chosen`, else as declared, `file`) has **Open** beside each cell's words:
  a quiet grey box at the cell's end while it is pointed at, as a relation's arrow is
  (`.grid-open-file`), always shown at a phone's width, and beside the field in the row's form
  (`.field-open-file`, `FieldInput`). It is said, never guessed from what the words look like:
  words that look like a path are as often a branch or a command, and asking the daemon about
  each would tell people which files are there by what it refused.
- Whoever may save a view says it of any text column, a declared one too, from the column's menu
  (*Opens a file*, `FileLine` in `views/shaping.tsx`; `PATCH …/fields/<field>` with `file`; not offered for what a record is known by, which is its name), as
  a label is: it gives nothing, and a table declared again keeps it.
- What Open opens is one function (`opened`): a path in a project's folder is that project's
  file; one said from where it is, a file of the table's project; any other a file of this
  machine, in a tab of its own (`machine`, `views/machinefile.tsx`), read from the folders the
  factory's owner said in System (*Files of this machine*, `views/machinefolders.tsx`); see
  `client.md`, *A file of this machine in a tab*. `logtab.mjs` checks it.

## Buttons

- **A column may be a button** (`kind: button`, card 801; `typed::button`, `ui/src/buttons.ts` with cases,
  `views/pressed.tsx`, `views/buttonform.tsx`): it holds nothing (a write that says something there is refused,
  `fields::fit`; CSV has no column for it) and is pressed from each row. What a press does is the field's `button`: it
  **opens** the file a text column says (`opensFile`'s `opened`: a file of this machine read raw, one of a project as its
  file), the row or page a relation names, a web address made from the row's cells (`linkOf`, each cell made safe in it;
  only `http(s)://`, never the drawer, which shows only what is the factory's), or the row (nothing said is that, in
  the drawer); each in the drawer, the same tab (`openTab`: in place in a browser) or a new tab (`window.open`; the
  desktop window opens it in place). Or it **does** one thing of an automation's Then (`StepEditor`), done by
  `POST /api/records/{id}/press/{field}` (`automations::pressed`) as whoever pressed it and with what they may do, the
  row's turn held, a set saying `pressed` in its `record.updated`; an agent is asked as a person asks one, named in the
  project's channel. Pressed, the button is disabled until the press is answered, and what came of it is a toast.
- **Several in one column** (card 882; the owner: "lets make it so we can have one column with multiple buttons (icon
  buttons preferably but I guess we shouldn't force a user to pick that)"): what a press does (`button`) is one
  button, or a list of them (`typed::button::Buttons`, one to six, each with its own `label`; a column of one is kept
  and written as the one), side by side in each cell in that order (`buttonsOf`, `ButtonCell` in `views/pressed.tsx`).
  Each is drawn as its words, its icon alone or its icon and words (`icon`, `shows`; `shownAs`), its words always its
  tip and its name to a screen reader. One is pressed by which it is, counted from 1 (`POST
  /api/records/{id}/press/{field}/{which}`, `mw record press <row> <column> <which>`). The column's menu's *What a press
  does* lists them (`ButtonEdit` in `views/buttonform.tsx`): each pressed to say what it does under the list (with
  *Shown as* Words, Icon or Both, and its icon chosen in the column icons' picker), moved up or down, removed; Add a
  button at the foot. The Pipelines page's Sync now and Pause are one Actions column of two icons.
- **A button's other face** (`face`, `typed::button::Face`; `facing` in `buttons.ts`): on a row whose column `field` says
  one of `is`, it shows other words and another icon, and does what it always does. The Pipelines page's Pause reads
  Resume, with a play icon, on a pipeline whose State says Paused (`ACTIONS` in `pipelinerows.ts`). Kept and checked by
  the daemon as any of what a button says, so a table of one's own may say it too (`--button`, a blueprint's `button`);
  the column's menu offers it nowhere yet.
- **Set in their cells** (card 882; "button alignment is off here"): every button on its row's middle at one inset
  from its cell's left in every row, each of words as wide as any other whatever it says, an icon alone square
  (`.row-buttons` in `buttons.css`). `buttoncols.mjs` checks it by the boxes.
- **A heading hidden** (card 882; "optionally for a button column if a user wants to remove the header"): a button
  column's menu offers Hide heading and Show heading, kept with the view (`unheaded`, a list of columns, a table's
  alone: `kernel::columns`); the head shows nothing at rest, as wide as it was, its name there where pointed at to
  press for its menu, and the column's name still what its buttons are called.
- **Held at the right edge** (`pinned`; `.grid-button` in `ui/src/buttons.css`): a button's cells and head are drawn
  after every other column (and after the `+`), `position: sticky` at the scroller's right, the last at the edge and each
  before it as far in as those after it are wide (`--right`, `heldAt`), each column as wide as its buttons and, where
  its heading shows, never narrower than its heading's word wants (`--bw`, `columnWidth`, `--button-head`: a column of
  two icons headed Actions is not cut to "Ac…"), on every table and at a phone's width; the last paints the scroller's room at its right in its own
  ground, so nothing scrolled under it shows beside it. The view's order
  says which button is first among them; nothing is inserted beside one. The table's body is a stacking of its own
  (`z-index: 0` in `table.css`), so nothing held in it is drawn over the drawer a press opens.
- **Made and changed** where a column is: Add a property's kind Button with *What a press does* under it, and the
  column's menu's *What a press does*, for whoever may change the table's columns; on a table whose rows are not
  written by hand (`useButtonsAdded`) the `+` offers a button and nothing else, and a button's menu duplicates and
  deletes it, since a button changes no row by being there. Its menu has Hide and nothing else of the view
  (`lines` with `button`): it holds nothing to sort, hold, group or count. A blueprint declares one in a field's
  `button`. The row's form has the button where the field is.
- **Process logs** is the first: in the drawer, a row of views (Log, today; `Pressed`) over the file read raw
  (`MachineFile` with `drawn`): at its end, found in, Wrap, Copy (what is read of it), followed as it is written, the
  drawer's open-out opening it in a tab of its own. A folder the factory does not read is refused in the daemon's
  sentence, which says where to add it; a file gone is said plainly (`refusal`), as is one taken away while it is read.
  `buttons.mjs` checks it.

## Tables whose rows are not written by hand

- **A table filled from telemetry** says what it keeps in its own gear, at Telemetry (card 1206,
  `views/tabletelemetry.tsx`; `docs/working/projects.md`, *A table's Telemetry*): its signal,
  services, filter, columns and their masking, and how long its rows are kept.

- `by_hand: false` of `collection.ensure` (kept like `beside`; `studio::shown`; `true` is stored
  as nothing said) marks a table whose rows are written by what keeps it (a row per command run,
  simulation scenario, deploy). Board, library and mockups are refused it.
- **The daemon holds it** (card 785, `typed::kept`, `studio::keeping`): a row is added, changed
  or taken away only by a step of the instance that declared the table, of one it started
  (`Engine::within`), of another instance of the same blueprint (each run of `std/run`), or of a
  blueprint that ships (`std/…`, `kept::SHIPPED`: a pipeline, `std/fill` or `std/connect`, fills a
  table made before it; an A/B test's entries are written by the stage it lays, `std/contended`;
  a council's sessions by `std/council-session`); by the factory's own doing that no step asked
  (`Principal::system()`); and by the door of a table with a page of its own, for whoever acts
  there (`Records::keeping`: a pin put on a design, resolved or moved, through `POST
  /api/projects/{id}/design/pins`). Anybody else (a person, an agent, a key, a script, a
  project's own blueprint that does not keep it, a form of a site, an approved ask, a press) is
  refused (409) at every way a row is written (`Records::add`, `keep`, `write_also`,
  `removing`), in a sentence naming the pipeline or blueprint that keeps it and what to do
  instead (`kept::refused`). Something said on a row, a file attached or taken away, is no write
  of it, and is taken as on any row.
- **Mending a wrong row** is through what keeps it, or a deliberate act: `?override=true` of
  `POST …/records`, `PATCH` and `DELETE /api/records/{id}` (`kept::Over`, `Records::mending`),
  `--override` of `mw record add | set | remove`, which takes `columns` (`kept::may_mend`, as
  saying who writes the rows does; an agent holds it only where it was given it). Its event says
  `mended`, the row is stamped as last edited by whoever mended it, and the line of its history
  names them with ` · by hand, over what keeps it` after it (`kept::SAID`). Moving such a row to
  the Trash is a mending too: a kept row is taken away only so, by somebody who may change the
  columns, and recorded as theirs; giving one back from the Trash or deleting it for good takes
  the same (`trash::could_delete`). What keeps a table takes its own rows away as before. The
  client offers none of it: mending is a deliberate act from `mw` or the API.
- In the client it is one function (`offered` in `ui/src/byhand.ts`, with cases): no new row
  (the toolbar's New, `+ New`, inline add); no cell or form field to change (cells are text, ticks are
  disabled, fields closed with a reason, no Save, no carrying a row to another column or day);
  no column changes (`useColumnsChanged` in `views/shaping.tsx`: no rename, no Change type,
  Options, Insert, Duplicate or Delete; the `+` after the last head adds a button and nothing
  else, `useButtonsAdded`, since a button changes no row, and a choice's Options are offered for
  its options' colours and order, `huesBy`, since a colour gives nothing); no CSV import. Everything about
  how somebody looks at it stays, and a row can be opened, and is read there as what happened:
  every field as words (`views/readfield.tsx`, `readAs` with cases): a choice as its chip, a row or
  page it names as a link, an address as a link, a long text or a document as text, wrapped, a
  file's path with the way to open it, a tick as Yes or No, nothing as Empty; no box, no
  toolbar, no Save and no Remove (`removes`: what happened is not taken away here, and what keeps
  the table takes away what it no longer has), the sentence that says why under the fields.
  Comments, History and Attachments are as any row's: a table a pipeline fills, like one made from
  the side panel, keeps what is said on a row and what is attached to it (`typed::through::HISTORY`;
  one made before is given it as the daemon starts, `setup::grown`). Its head says so, naming what keeps it (`keptSaid`, `views/keptby.tsx`).
- Who made and last edited such a row is the factory's bot for what wrote it where the factory
  wrote it for a pipeline or the blueprint that keeps the table (`system:Build times`, said
  `conductor · Build times` by `whoSaid` with the bot's name as it is now, `calling`; its history
  lines `conductor (Build times) added it`, `whoNow`), in the drawer's foot, the Created by and
  Last edited by columns and a card's face (`data.md`, *What every row has*). `credited.mjs`
  checks it.
- Whoever may change a table's columns (`columns` beside writing records, the check of adding a
  column: `looked_at` and `shapes` in `studio::added`) may say the same of a table of plain records
  that is not declared so, such as one made from the side panel: Details, *Rows written by*
  People | What keeps it (`writtenLine` in `views/tabledetails.tsx`), `mw record kept <project>
  <table> by-hand|kept`, `PUT /api/collections/{project}/{name}/by-hand`. It is kept as
  `by_hand_chosen: false` beside `by_hand` (`Shown::written_by_hand` is either), said by
  `collection.by_hand` in the same write (`studio::byhand`), and carried across declarations
  (`added::carry`). The client draws the table at once and follows the event elsewhere (`switched`).
- A table its blueprint declares `by_hand: false` is refused being said written by hand (409, in a
  sentence naming the blueprint, found by the declaring instance), and People is closed in the
  menu, rather than taken and set back at the next declaration: a switch that holds until the
  blueprint next declares would look like it worked and then quietly not. The blueprint's own
  declaration is what changes it.
- Something new the client offers that writes a row or the table's shape asks `offered`.
  `byhand.mjs` checks it.

## Column groups

- `groups` of `collection.ensure` is a list of headings, each with its fields in order (kept
  like `beside`). It lives on the table, not on each field, because a blueprint's fields are a
  map that reaches the daemon in name order, so only a list can give the order. A field in two
  groups, or one the table lacks, is refused.
- Client: one function (`banded` in `ui/src/groups.ts`, with cases): the field a record is known
  by first, ungrouped fields as before, then each group in order; a group with nothing visible
  is no band. `TableLayout` draws a band of headings over the heads (two sticky rows, a divider
  where a group begins), and a row's properties have a heading per group (`PropLines` in
  `views/records.tsx`). A table without groups is drawn as before.
- **Nothing of a row shows over the heads** (`headstrip.mjs`). The heads stick at the top of what
  scrolls (`.grid-scroll`), which has no room of its own above them. That top is often a part of a
  pixel down (the row of tools above is as tall as its text), and an engine that composites clips the
  rows at one pixel line and draws the heads from the next. So the page's ground lies over that line
  from outside what scrolls (`.table-body::before`, `table.css`): a head's own `::before` did not
  close it, in Chromium or in WebKitGTK. The heads under a band of headings stick at
  the band's height, which follows the density, less 2 px (`groups.css`).
- `std/fleet` declares five groups for `agents`; `stages` declares none.

## Cells that are lists of scopes

- A cell holding a list of scopes is shown and edited by area. The client recognises it by what
  the field declares (`takes: each`, arriving as `takes_each`, with `unsaid`): `isScopes` in
  `ui/src/scopes.ts`, never by a field being called `holds`.
- In a table the cell is short (`briefly`: `the usual` where the row says nothing and the field
  says what that means, else the areas and a count). Pressed, it opens one panel over the cell
  with a line per area, the same table the Tools panel draws (`HoldsTable`), changed a line at a
  time, each change writing the whole list (`afterLine`); the panel stays until closed
  (`views/scopes.tsx`), is moved to be seen whole within the table's scroller, and scrolls
  inside itself if taller. A row's form has the same under the field's name.
- Nobody is offered what they do not hold (the option is shown disabled with a reason), and a
  row that already gives something the reader lacks says it is not theirs to change, since the
  daemon checks each scope a row gives against whoever changes any cell of it (`lacking`).
- An empty list means the row says nothing and so is given the usual set, not nothing: the last
  scope cannot be removed there, and the panel says so; returning to the usual is its own
  button. The Tools panel writes the same cell, and both follow the record's event. `beside.mjs`
  checks it.

## Which card an agent's turn is about

- Which card an agent's turn concerns is read from the conversation the turn belongs to, by one
  function (`heldIn` in `ui/src/heldin.ts`, with cases), using the conversation names the daemon
  uses (`spent::CONVERSATIONS`). So what an agent is said to be doing (`ui/src/doing.ts`),
  whether it is writing in a channel (`ui/src/typing.ts`), what a card cost and an agent's
  history agree.
- An agent the factory does not start has no turns: what it has in hand is the cards assigned to
  it that are in progress on its project's board (`inHand` in `ui/src/external.ts`). Something
  new an agent can have in hand is a case of `heldIn` with a conversation named for it.

## Order and band views

- Records by what comes first, and records in bands by what they name, are two things a view
  declares, for any table: `kind: order` with `by` (the field in which a record lists which
  others come before it) and `done` (the choice whose last value means done), and `group` for a
  board, an order or a table (`studio::View`, checked in `View::check`; `std/board` declares
  `order` beside `board`).
- Which column a record is in is one function of the rows (`ordered` in `ui/src/ordered.ts`,
  with cases for a chain, a diamond, a ring, a missing dependency, and something done in the
  middle); which band is another (`bands`). `ui/src/views/ordered.tsx` draws both, for the board
  and any table (`laid.tsx`); neither knows a card.
- A record is done at the last option of its choice and begun anywhere past the first. The head
  of "can be begun" counts those at the first option and says where the rest are.
- A card's `part_of` names another card of its board (a `record` of `board`), its `kind` a row of
  the board's `kinds`, and its `release` a row of the board's `releases`. A band is named by what the record of that id is called (`bandCalled`, the
  board's own rows in `named`); a view is offered to be gathered by a relation to its own table
  where two records share a value of it (`groupable`), and held to any relation a record fills
  (a filter), each said by what it names (`calledIn` in `views/layouts.tsx`).
- **A board's releases** (`board.md`, *Releases*): a card's face says the release it goes out in
  beside its kind (`.card-release`, `views/cardkind.tsx`), nothing where it names none; the board
  is held to one by its Filter and gathered by Release as by any relation, as by Kind. Laid out as a
  table, the board has no Release column until a release exists (`releaseUnmade` over its columns
  in `views/board.tsx`). A row of the table the
  board's `release` names (`releasesOf`) is a release, whose form has its own page over it
  (`views/releasecards.tsx`, the `review` slot of `One` in `records.tsx`, as a design's review has):
  where it stands, its cards counted by column and listed under each, read from the board once and
  again on `board.item.*`, and **Mark released** (the day, today unless changed, and an optional git
  tag, written as one change). The row is followed on `record.updated`, since the form is of the
  row as it was opened. `cardreleases.mjs` checks it.
- **A board of one card type** (card 1032; `ui/src/kindviews.ts`, with cases): Add a view lists, under its
  layouts, a board for each of the board's types (`more` of `ViewTabs`). Picked, it is a private view laid out as a
  board, filtered to that type and named in the plural (Tasks); a type whose hierarchy lets it be part of others is
  gathered by Part of. Where a view is held to that type alone, the item opens it instead. `kindboards.mjs` checks it.
- **By a text column** (card 1094, as Notion has it): every text but the one a record is called by
  is offered in Group whether or not rows are in hand (`groupable`; a table read a window at a time
  has none), each of its words a band in order of the words, and the rows that say nothing last under
  `No <column>` (`noneCalled`; any other kind keeps `Ungrouped`). The title, and a list, are offered
  where two rows in hand share a thing of it, as before. A table draws at most `MOST_BANDS` (100)
  bands that hold something, and the band of none, and counts the rest at its foot, `and 5 more
  groups` (`drawnBands`, with the daemon's `more_bands` past its own 500). A number or a date is not
  offered: each value its own band is no use, and bucketing them as Notion does (ranges, days, weeks)
  needs the daemon to band by a bucket, which it does not yet. `groupedtext.mjs` checks it.
- **A text's bands follow the view's sort** (card 1195; the owner, of Spans' Traces, whose first band was the trace
  whose id came first, not the newest). Where the view is sorted, the band of each word of a text comes where its first
  row stands under the sort: sorted by when, newest first, the newest trace first. Where it is not sorted, by its words
  as before; a choice keeps its options' order and a record its number, which are orders of their own. The client's
  `bands` takes the rows in the sort (`sorted`, `bandsFollow`, for a table in hand, `useDrawing` of `windowed.tsx`); the
  daemon keeps, as it counts a view, where the first row of each band stands in the view's order (`firsts` of
  `Counting`, `follows` and `ordered_bands_by` in `windowed::window::figures`; a text is never counted off an index).
  No separate order of the groups is offered (Notion's group sort): a view says it by its sort. Spans' Traces is
  sorted by Start, newest first, so its latest trace comes first and each trace's spans the latest first.
  `groupedtext.mjs` checks it with spans of three traces.
- What is folded (a band, the done column) is the reader's, kept in the browser. Where no record
  says anything in the grouping field, no band is drawn.
- Where everything not done can be begun there is one step, and its cards flow in rows across
  the available width (`ordered-wide`); with several steps, each is a column. A card is never
  wider than its column: the column is a one-track grid told the column's width (`.cards`), and
  a card's marks wrap. `ordered.mjs` checks it by boxes, with labels on the cards.
- A view may be grouped by a field holding several values (a card's labels): the record appears
  in each value's band, drawn once per band but one record, so moving it in one band moves it in
  all.
- A view of any kind may be filtered (*A view's filter and sort*, below). The page shows what
  the filter keeps (`filtered` in `ui/src/filtering.ts`) and counts it under the chips (`3 of 12
  rows`). The order is still worked out over all records, so one waiting on a hidden record names
  it. It is saved with the view, so a board filtered to a label is a tab of its own.
- Something new a view can do is a key of `View` and a line of `goes` in `ui/src/table.ts` (what
  carries over when the layout changes). The board's page is at its line limit; what it draws
  comes from separate files.

## A view's filter and sort

- **A view's search, Filter and Sort sit in a row of their own under its tabs, on the left**, as
  Notion has a view's tools (`TuneRow` in `views/viewtune.tsx` after the search of
  `views/viewfind.tsx`). On a board Add card stays at the right of the row of tabs, and the page's
  own buttons (Analytics, Follow, the icons) above them. They act on the view showing alone, in
  every way it is laid out (board, table, list, gallery, order, calendar, study). Every table page
  with view tabs has the same row (`ViewsHead` in `views/laid.tsx`): a project's table, a library,
  mockups; in the drawer too.
- **Filter** drops a panel down under it (`Dropdown` in `views/dropdown.tsx`: over the page from
  the frame, under the button or over it where there is no room, kept inside the window, a dialog
  that takes the keyboard, keeps Tab inside itself and is put away by Escape or a press outside,
  the keyboard back on the button). It lists every column, those every row has among them, narrowed
  by what is typed, gone through by the arrows, chosen by Enter (`ColumnPick` in
  `views/filtermenu.tsx`). One chosen is a new condition, opened at once in its editor
  (`FilterEditor`): the column, what it is to be (a `select` of what its kind offers) and what it
  is given: words or a number (sent a moment after the last key, and at once on Enter or leaving
  the box), a day (Today, Yesterday, Tomorrow, Past week, Past month, This week, This month, Next
  week, or an exact date), the things the column holds as switches (narrowed by typing where
  there are many; `me` first for somebody), or how far back (a time every row has), and Remove.
- **Each condition in force is a chip** under the row (`Due: is on or before Today`, `Label: ui,
  ops`); pressed, it opens its editor under it; its × removes it; `Add filter` at the end adds
  another. All of them hold at once (Notion's "and").
- **Rules joined by "or" are a filter group** (card 1227), as Notion's advanced filter is: Filter's
  list of columns ends with **Add a filter group**, which adds a group "any of" with one rule and
  opens its builder (`GroupEditor` in `views/filtergroup.tsx`). A line a rule: the first says
  Where, the second chooses And or Or for the whole group, each after it says that word. A rule is
  `FilterEditor` with its column chosen in it (`onField`, `ViewRule` in `viewtune.tsx`) and no
  Remove of its own; the line's × removes it. **Add a filter rule** adds a rule, **Add a filter
  group** a group inside joined the other way, three deep at most (`MOST_DEPTH`). The group is one
  chip, `Any of 2 rules` (`groupSaid`), its whole said where it is pointed at (`partSaid`); pressed,
  it opens the builder. The Tools panel's Filter has the same lines and builder (`viewparts.tsx`).
  A rule given nothing yet is left out of its group, so one empty rule never shows every row.
  `viewgroups.mjs` checks it.
- **Sort** drops down what the view is sorted by, one column after another (`SortEditor` in
  `views/sortmenu.tsx`): each line a column, its way (Ascending, Descending) and a ×; `Add a sort`
  adds the next column not used; `Delete sort` takes all of them away. A line is carried by its
  handle (pointer events, so a finger too) or moved by the up and down arrows on the handle,
  which keeps the keyboard. With nothing sorted, Sort lists the columns to choose one from, and never an editor of
  nothing: the last sort taken away, it is the columns again (card 1062); with sorts, the panel is as wide as what it
  holds (`fit` of `Dropdown`), 340 px at most. A chart offers no Sort (card 1060).
  One chip says all of it (`Points ↓`, `2 sorts`), as Notion's does, and opens the same panel.
- **New at the row's right end** (card 885; the owner, 2026-12-03: "lets make an add record button at the top right
  across from the search / filter / sort buttons (on the same line)"), as Notion's New: `NewButton` in
  `views/viewfind.tsx`, handed to `ViewsHead` as `onNew` and drawn by `TuneRow` as `adds`, the primary button as tall as
  the row's tools. It says New, whatever a row is called (card 1313, the owner: `newSaid` in `sits.ts`), and is called
  after the table's rows where it is read out or pointed at (`newNamed`: New build, New document, New mockup, New row
  where a row is all a row is called; the drawer it may open keeps *New <row>* as its heading) and stands in every layout, at the same place: on
  a table it writes a row at the foot as `+ New` there does, elsewhere (a chart, a calendar, a board, a list, a gallery,
  a graph, a study) the new row's name is asked above what is laid out (`NewRow` in `laid.tsx`); Enter adds it, Escape
  gives it up. Only where people write the table's rows (`offered` of `byhand.ts`): a table its pipeline or blueprint
  keeps has none. The page head has no button of its own for a new row. A draft's note (`DraftBar`) stands just before
  it, measured from it, and goes under the row where there is no room. A board's page keeps its Add card at the right
  of its tabs, which opens the card form in the drawer. `tablenew.mjs` checks it.
- **The editors are drawn by whatever holds the view's filter and sort**: the dropdowns here, and
  the Filter and Sort lines of the Tools panel (`views/viewparts.tsx`), which draw the same
  components with the same props (`fields`, `rows`, `say`, the conditions or sorts, and what changes
  them): nothing of the filter is kept in them but what is being typed. Both hold the view's filter
  and sort through one hook, `useTuned` in `views/viewtune.tsx`, over one signal by the view's `at`,
  so a condition made in the panel is a chip under the view at once and one made from a chip is a
  line in the panel: one state, never two copies.
- **What is chosen is a change to the view**: the reader's draft of a view everybody sees, kept
  with their account (*Views are private or shared*), until Save for everyone in the bar
  (`DraftBar`) keeps it with the view, or Reset goes back; saved at once for one's own private
  view. What is chosen stands in the chips and the editors at once, until the view comes back saying it
  (`own` of `useTune`), so a second change made before the first is saved is made on the first; a check
  waits for the rows, not the chip. The words of the search are no part of a view and stay in the browser
  (`ui/src/viewtools.ts`), kept by the page's tab and the view (`<project>.<table>.<view>`).
- **The filter is kept as conditions**, the view's `filter`: `[{ field, is, value }]`
  (`typed::views::View`, `windowed::window::filter::Condition`), every one to hold; a part may be
  a group, `{ any: [...] }` or `{ all: [...] }` (`windowed::window::grouped::Clause`,
  `ui/src/filtergroups.ts`), so a filter saved before groups were reads unchanged. The daemon
  evaluates groups in the window's own statement (`Held::Group`, an `OR` in SQL); a group of one,
  or joined as the parts around it, is spread among them, so an index may still gather by one.
  The cases of groups are `ui/src/groupcases.json`, read by the windowed suite's `grouped.rs` (in
  memory and as SQL) and by `filtergroups.test.ts`. `mw record filter` writes one as JSON. What each kind of column offers,
  in its order (the first is what a new filter starts with), and the words a day may be said by
  are one table, `ui/src/filtering.json`, which the daemon reads too: changing what is offered is
  a change of that table. What each condition means is code twice, `windowed::window::filter` and
  `ui/src/filtering.ts`, held to the same cases (`ui/src/filtercases.json`, read by the windowed
  suite's `filtered.rs`, in memory and as the statement, and by `filtering.test.ts`). A condition
  given nothing to go by holds nothing back.
- **A day said by a word is worked out for whoever reads, when they read**: the days it comes to
  in the zone their account's clock says (`worn` of `clock.ts`), sent with each reading of a window
  (`zone`); a saved view held to `today` shows today's rows tomorrow. A date field is compared as
  the day it says; a time every row has (`created`, `edited`) from the moment the day begins
  there.
- **A view saved before a filter could say more** says `only` (for each field, the things a record
  must hold one of; for a time how far back). It is read as the conditions it comes to
  (`View::conditions`, `fromOnly` in `ui/src/viewfilter.ts`: `any` of the things, `since` the
  widest reach), shows the same rows, and is written as `filter` the next time it is changed
  (`goes` writes `only: null`). A blueprint may still declare `only`, or `filter`. A board's `sort`
  from before (`newest`, `priority`, `due`) reads as the columns it comes to (`created` down,
  `priority`, `due`), and is written as `sorts`; where a board's sorts come to one of those, its
  long columns are still read a window at a time in that order (`orderOf`), and otherwise the board
  is read whole and sorted here.
- **The column menu's Filter** puts the menu away and asks the view's Filter for a condition of
  its column (`askFilter`), opened at once under Filter; one there already is opened. Its Sort
  ascending and Sort descending sort the view by that column alone (`sortedBy` in
  `ui/src/columns.ts`), as Notion's do; pressed again, as the rows were added. The palette's Filter
  this view and Sort this view press the buttons of the view in front (`view.filter`, `view.sort`).
- **A column's own lane applies on top** on a board: its filter holds the view's cards to fewer,
  and its order stands over the view's. A lane that says no order follows the view's (`laneCards`'
  `whole`; nothing, where the view's sorts come to no order of a lane, and the cards come in the
  view's order); `withLane` keeps a lane's order only where it differs from the view's.
- **The search**: a magnifier opens a box; what is typed narrows the cards to those with every word
  (in any case) in their id, title, details, labels or whom they are given to, by name or as written
  (`soughtIn`, over `matching.ts`). Each column's count then says `n of m` (`ColumnCount`, `sought`),
  the page head says how many of all, and the words are marked on the cards' faces (`Marked`,
  `marks`). A band folded by the reader and an order's folded Done are shown while words are typed
  (`opened` of `Bands` and `OrderLayout`); a band with nothing found is not drawn. Ctrl+F goes to the
  box where nothing is being typed into and the board is in the pane that has the keyboard
  (`asksToFind`); the box takes the keyboard as it is drawn (a layout effect), so a check types at
  once. Escape in the box is the box's alone: it clears it and puts it away, the drawer staying.
- **A table's search is a chart's** (card 877; the owner, 2026-12-03: "the chart filter / sort / search is the muted
  I'm looking for but the table is weirdly bright"). A table read a window at a time has the same magnifier and box
  (`RowsFind` in `views/rowsfind.tsx` draws `FindBox`), not a field with an edge: its words are looked for by the daemon
  a moment after the last letter (at once where nothing is left), how far it looked said beside it. The row's Filter,
  Sort and magnifier are the muted grey (`--dim`) with nothing set, no edge and no ground, the words' colour pointed at,
  open or set, the same button for button in every layout. Ctrl+F opens it where nothing is being typed into, and not
  from what lies over the page (the drawer, a dialog), which may find in its own. `tablequiet.mjs` checks it.
- **A line in the syntax of issue trackers' search becomes the view's filter** (card mythwright-36; the owner,
  2026-11-16: the board follows the model people know from issue trackers). In a view's search (`FindBox`, the board's
  and every table's, where it stands in a row of tools: `QueryLine` of `ui/src/queryline.ts`, given by `TuneRow`), a
  line that says a qualifier (`qualified`: `is:open label:bug assignee:@me no:assignee -label:ops kind:bug`) is read on
  Enter by the daemon, `GET …/rows?view=<view>&q=<line>&limit=1`, which answers what it read beside the rows (`query`:
  the conditions, `find`, `unread`). The conditions are added after those in force (`withRead`, each once) as any
  change of the view is, so they are chips and the reader's own until Save for everyone; the line's words that are no
  qualifier are left in the search; what could not be read is said beside the box (`.view-find-unread`, *Not read: …*)
  until something else is typed. The reading is the daemon's alone (`typed::queried`, with cases in the studio suite's
  `queried.rs`; what a word names, a kind by its title, a person by handle or email, found by `acting::queried` as the
  reader may read it): `is:open`/`is:closed` (a board's status none/any of its last column), `no:`/`has:` (empty,
  filled), `label`, `type`/`kind`, `milestone`/`release`, `column`/`status`, `reason` (`closed_as`), `parent`
  (`part_of`), `blocked-by` (`after`) and any column by its name or label; a list of things is `any` (`none` with
  `-`), words `contains` (`lacks`), numbers and days `>=`, `<=`, `>`, `<` or plain, a flag `true`/`false`. The rows
  route with `q` holds the window to the same (`typed::queried::held_with`, the view's own conditions first, nothing
  saved), which `mw board <project> --query` reads. API suite `queried.rs`, CLI suite `queried.rs`, client check
  `queryline.mjs`.
- **Search and filter find cards that were not read.** A board laid out in columns has only each
  column's first window in hand (`longcolumns.ts`); words typed in its search, a filter, sorts that
  come to no lane's order, a column's own filter or bands read the board whole once from the
  daemon, and the page narrows what it has then as it always did.
- `viewfilter.mjs` checks the dropdowns, chips, each kind's conditions, sorts, Save for everyone
  and a reload; `boardsearch.mjs` the board's search; `boardspeed.mjs` finds a card of Done that was
  never read; `viewtools.mjs` checks where the row stands and that each view keeps its own search
  and changes.

## The Tools panel beside a table

- **A table's, a library's and a board's page have a Tools panel beside them**, of the kind a
  channel and a document's comments have: `TableTools` in `ui/src/views/tabletools.tsx`, over
  `ui/src/tabletools.ts` with cases. It is opened by the gear at the end of the head's row (`tool`
  of `TableActs`, handed to `PageActs`, called Page settings, its tip Settings; the owner, 2026-12-03: "make the side
  panel a gear icon"), at its list by a view tab's
  Settings (`onTool` of `ViewsHead`) and by the palette's `tools.settings`, Settings of this page (both give it the
  keyboard, `askTools`), and at Layout by the drawer's popover's Open in the panel. Such a page's
  head has no Layout button (the owner, 2026-12-01): the layout is a line of the panel; a table in
  the drawer, which has no panel, keeps the button and its popover.
- **It is one list, Settings, with no tabs** (card 724, after Notion's view settings; called Details until card
  1106, the owner: "when hovering the gear icon it says settings but the panel says details", so its head, the
  region its list is and the palette's command say Settings, and the panel itself is Page settings, as the gear is): the view's
  name written in place at the top, read as its name and not as a search box (card 1089, `.tools-name`: no edge or
  ground of a field at rest, its weight and size, the pointer's grey over it, a quiet ring while written in), then a group per heading, each heading over its lines, each line
  quiet with its mark, its name and at its end how it is or what it opens (`TableDetails` in
  `views/tabledetails.tsx`). In one order: **View settings** (`viewLines` in `views/viewparts.tsx`:
  Layout, Property visibility where the layout shows some columns or a board's cards some of what
  every row has, Filter, Sort, Group where the layout gathers rows and something can gather them,
  Load limit for a table and a board, Conditional colour for a table, a list, a gallery and a board,
  Chart where the page hands one, Copy link to view, Remove this view where it is not the last);
  what the page has of its own (a board's A/B testing); **Table settings** (Board settings, Library
  settings: a board's Card types, a table's Rename…, Edit properties, Automations (where what
  declares it is too, card 158), View archived rows); Data; Tables; the board's tools; Pin; Activity;
  Last edited. Left out as lines that do nothing: Turn into, Linked
  events, Connections and Customize page layout. **Dependencies** (card 726) is a line of View
  settings after Group, On or Off for any table (`DependenciesPart` in `views/viewparts.tsx`): off,
  it turns them on (`turnOnDependencies`, two columns **Blocked by** and **Blocking**); on, it says
  which they are, and of a board offers what moving a blocked card to Doing does, Allow, Ask first
  or Refuse (`STARTS` in `ui/src/blocked.ts`), checked as the page has the board once the daemon
  says so. A timeline would draw them as arrows between spans; there is no timeline (a calendar
  puts a row on one day), so nothing is drawn there.
- **A line with more opens a part in the list's place** (`opens`, a path: `filter`, `filter/2`,
  `edit/points/type`), headed by its name, with the way back at the panel's head (`Back to
  Details`, `backOf`); a part may open one of its own, a step deeper. Escape, and Backspace where
  nothing is written, go back a step, the keyboard on the line that opened what it left
  (`data-line`, the path the line opens); the arrows, Home and End go through what can be pressed
  (`steppedTo`), from the view's name too; Enter opens a line. Something that asks for the panel
  by keys has it take the keyboard (`toolsFocus`); a page read again with it open is not moved to.
- **Each part draws the page's own controls**: Layout and Property visibility are `LayoutPanel`
  held to what the line is about (`part`); Group a line per field that gathers and None; Filter a
  line per condition (opening `FilterEditor`), its ×, and Add a filter (`ColumnPick`); Sort
  `SortEditor`, or `ColumnPick` where nothing sorts it; Chart the page's chart; Card types what the
  board's settings hold. Edit properties (`EditPart` in `views/tableparts.tsx`) lists the columns,
  each opening what its head's menu offers for it, drawn by the same parts of `views/shaping.tsx`
  with their own way back left to the panel (`bare`): its name in place, Change type, Options,
  Duplicate property, What filling it takes, Delete property, by `shapes` for the same people; and
  Add a property opens `AddColumn` under it. Automations (`AutomationsPart`, card 158) is first how
  its rows get here (`views/rowsource.tsx`: "People write its rows" where they do, and each process
  that feeds it by its name alone, opening its page in the table's place; each pipeline that keeps it to its last days by what it keeps,
  and Keep its last days… to whoever may set pipelines, card 887; what Source of Details opened; the blueprint, its last run and the Activity lines'
  Analytics, Activity and Measurements are shown in the table's place under a path back, card 799,
  *Tabs* in client.md; and a table a pipeline fills names the process that fills it, by its name alone, card 904, which
  opens that process's page in the table's place too, a run of it likewise), then what acts on its rows: its automations
  (`views/automations.tsx`, `automations.ts`), each its sentence with a switch (drawn in the
  words' colour, not the accent), Edit, Duplicate and Delete, and when it last acted and on what
  (which opens that row), what is wrong with it in red; New automation opens the editor at
  `automations/new` (`automations/<id>` for one there is): a name, When, If (the view filter's
  own `FilterEditor` and `ColumnPick`), Then (an inbox message, an inbox notice, a channel, a property set
  where people write the rows, an agent asked, each with its words and the properties to put in
  them), a limit an hour, the sentence of what it will do, and Try it on a row (the newest or one
  chosen, nothing sent). What is being made is kept while the page is (`drafts`), so Escape loses
  nothing. Whoever may not change records reads them with no switch, Edit or New automation. For
  a board, after them, the rules of its columns as the daemon says them (`useRules`, each opening
  its row of the stages) and the rows of the project's `triggers` that run a pipeline when a card
  comes to a column. A table of automations is a setting (`sits.ts` `SETTINGS`): no line of its
  own under its project. The factory's bot, where it is read about (the Bots tab, its page beside
  a channel), lists the automations of tables the reader may read (`views/botautomations.tsx`),
  each opening its table's panel at Automations. Archived rows (`ArchivedPart`) is what of the table is
  in the Trash (a row of it; a library's documents by its folder), each given back where the
  reader may, and the Trash.
- **Every change is a change to the view as any is**: the reader's draft of a view everybody sees
  (`DraftBar` under the view says so) until saved for everybody, saved at once for one's own.
- **It stands from the top of the page's area, as tall as the view**, and takes room beside the
  whole page, its head too (`TableWith` wraps the page's `.split`: `.table-with` holds `.table-main`,
  which holds the page, and the panel; what the page draws of its records is its `.table-body`
  under the head). The head narrows beside it and wraps there (`.table-main > .split` is held to its
  column), the row of tabs over the page is as it was, and the table stays in sight so that a change
  is seen as it is made. It slides like the Tools panel (`useSlid` with `TABLE_SLIDES`, `drawer.css`), reports rest
  (`.table-tools[data-rest]`), is widened by its edge (its width `besideWidth` in
  `views/besidewidth.ts`, which the document's panel uses too), and on a phone lies over the page
  as the drawer does: at the list the way back at its head is to the table, in a part to the list.
- Whether it is open and where it is are the page's tab's, kept in the browser by the tab's key
  (`toolsKept`, `client.tabletools`: `{ open, at }`; a tab of before is read as its part, Details
  as the list), so they hold over the page being read again; closing the tab lets them go
  (`keepTools(key, null)` beside `keepSought`). Not in the drawer: a table there has no room
  beside it, and no button.
- **Its Chart draws the rows the view shows** as a written table's chart is drawn
  (`ChartView`, `charts.ts`, *Kinds of block in somebody's words* in `client.md`), held as the view
  filters them and in its sorts, each column it shows a column of the chart
  (`rowcharts.ts`, with cases): a number a number, a date its day, a choice's values each a place
  in the order its table declares them, even one nobody chose; a list (a card's labels) counted
  by each of its values, a row in each it holds; a field naming records or somebody by what each
  is called, as its cell says it (left out where the page cannot say). A table with a choice is
  first drawn as a bar per choice counting its rows. Counted, each value's rows come with its
  share of every row (`Share`, drawn only where chosen; a list's shares come to more than the
  whole), and are read as a table instead where the reader says so (Shown as Chart or Table,
  `views/counttable.tsx`), each share with a bar as long as it. Its rows may be held to those
  added in the last 7, 30 or 90 days (Added, by `created`; the same reaches a view's filter has,
  `stamps.ts` `REACHES`). It is drawn from the rows in hand, so only of a table of `WHOLE` rows
  or fewer, and again as they are read again. What the reader chose is kept in their browser by
  the table and its view. A project's table's page hands one (`RowsChart` in
  `views/rowschart.tsx`), and a board's (`ChartOfRows`, card 946: its insights), which counts by
  its columns' field and reads as a table at first, and is read whole while it is open; not a
  library. A view laid out as a chart has no such line: what it draws is the view's (below).

## A view's conditional colour

- **A view's rows and cells are coloured by rules** (card 725, after Notion's conditional colour): the
  view's `colours` (`typed::coloured::Colouring`, `Colouring` in `ui/src/tinting.ts`), in order, each a
  condition of the filter's own kind (`field`, `is`, `value`: what `filtering.json` offers its column, and
  `filtering.ts`'s meaning of it, so a rule and a filter never differ on what a row meets), a `colour` and,
  to colour one cell and not the row, that cell's column (`cell`, any column, the condition's own at
  first). The first rule a row meets colours the row; of the rules that colour a cell, the first it meets
  colours that cell, over the row's colour. A rule given nothing to go by colours nothing (a filter's holds
  nothing back), as does one of a column, a cell or a colour there is not.
- **The colours are the theme's own quiet set**, by name: grey, amber, green, blue, red, purple, rose,
  olive (`TINTS`, the same in `typed::coloured`, held equal by a test), each a tag's colour of the theme
  (`.tint-<name>` in `ui/src/tints.css`) mixed into the ground the row or card stands on, so that its words
  read as they do on the plain ground, in light and in dark (`condcolour.mjs` holds 4.5 to 1). The accent
  is none of them: it is what the page asks of the reader. A new rule is given the first colour no rule
  uses yet (`nextTint`).
- **Said in words**: a coloured row, cell, line or card has an accessible description (`aria-description`)
  saying which colour and by which rule (`Row coloured red: Result is failed`, `Seconds coloured amber:
  Seconds > 300`, `tintSaid`); a line or card that stands for the row says its row's rule, then those of
  the cells it shows (`tintsSaid`).
- **Drawn in a table, a list, a gallery and a board**: a table's row and cell (opaque, so that a column that
  stays as the rest scroll sideways is coloured too; a cell being written in keeps its own ground), a
  list's line, a gallery's card, a board's card (the cards of a table's view laid out as a board in
  `laid.tsx`, and the project's board's in `boardcolumn.tsx`), and a cell's value where a line or card
  shows it. A calendar, an order, a study, a chart and a layout a page draws itself (a library's list
  by folder, `own` of `ViewsTools`) colour nothing, and offer no line for it.
- **Worked out once a row, as rows are read**: `tinter` makes the rules ready once (each condition's test
  for the reader, `testOf`) and keeps what each row comes to by the row (a `WeakMap`), and `useTint` keeps
  that function while the rules and the columns are the same. A table drawn a window at a time
  (`windowed.tsx`) asks it as it draws a row, which it does only for a row read in or changed
  (`Kept`), and has it among what every row is drawn from (`shape`), so that rules changed draw every row
  again once; nothing of it is asked at a frame. A board's cards are drawn again only where what colours
  them changed (`same` in `boardcolumn.tsx`). `boardrows.mjs` holds the scroll to its budget.
- **Set up from Details**: the line Conditional colour (with `None`, or how many rules) opens a part
  (`ColoursPart` in `views/colourpart.tsx`): a line for each rule in order (its colour, its condition in
  words, `Whole row` or the cell it colours), its arrows moving it up or down, its × taking it away, and
  Add a rule, which lists the columns (`ColumnPick`) and opens the rule made. A rule opened is its condition
  drawn by the filter's own editor (`FilterEditor`, its Remove saying a colour rule), what it colours (the
  whole row or a column's cell) and its colour as a row of radios. Every press is a change to the view as
  any is, held as the filter is (`useTuned`, which keeps what was chosen until the view says it back): the
  reader's draft of a view everybody sees until Save for everyone, saved at once for one's own.
- **The daemon keeps and checks them** (`typed::coloured`): read as a page sends them or a blueprint
  declares them (`views.*.colours`, `docs/blueprints.md`), checked as the view is declared or saved
  (`View::shows`: a column there is, a condition its kind has, a colour of the set, a cell that is a
  column, at most 20), each refusal a sentence, never as it is kept; a column taken away takes its rules
  out (`View::forget_whole`), and a choice's option called something else or taken away is followed in
  what the rules go by (`options_changed`), as the filter's is. A view laid out another way keeps them
  (`goes` in `table.ts`, less the rules of a column that is gone).
- `condcolour.mjs` checks it.

## A view laid out as a chart

- **A chart is a layout of a view** (card 728, after Notion's chart views), beside Table, List,
  Gallery, Calendar, Graph and Study: `chart` in `typed::LAYOUTS` and `LAYOUTS` of `ui/src/table.ts`, offered
  wherever a table's views are (`Laid`) but on a board's page, whose cards a table of them draws.
  What it draws is the view's `chart` (`typed::charted::Chart`, `ChartSaid` in `table.ts`): its
  `kind` (bars, lines, scatter, stacked), `x` (a column, or `created` or `edited`), `time` (where `x`
  is a date, the text column of the time of day on it), `y` (columns of numbers, at most eight),
  `colour` (a choice, text, somebody or a flag), `count`, `log`, and the range each axis is held to (`y_from`, `y_to`,
  `x_from`, `x_to`). It is kept however the view is laid
  out, as a table keeps what a board went by (`goes`), so a chart laid out as a table and back is the
  chart it was. A blueprint may declare one (`views.*.chart`, `docs/blueprints.md`). What it names is
  checked as the view is declared or saved (`View::shows`), each refusal a sentence, never as it is
  kept: a column taken away is taken out of it (`Chart::forget`), and the view stays.
- **It is set up under Layout in the Tools panel's Settings**: choosing the Chart tile shows its
  settings in the same part (`ChartSettings` in `views/chartpart.tsx`, handed as `chart` of
  `LayoutMenuProps`, so the drawer's Layout popover has them too): the kind, X axis, Time of day where
  the x axis is a date, Count, the y axis's columns as chips, Colour by and Log scale. Each change is a
  change to the view as any is (`changedChart`, made in its turn from what the change before left):
  the reader's draft of a view everybody sees until Save for everyone, saved at once for one's own.
  A view that says nothing is first drawn as points of its first number field over its first date,
  coloured by its first choice (`chartGuess`), else as any table is first drawn.
- **Time along the x axis** (`ui/src/charttime.ts`, with cases): a date is its day; a date and the
  time of day written beside it (`6:00:00 PM CET`, `18:05`, `6 pm`) are one time (`joined`), read on
  the wall clock it is written in, the zone after it left as words, so that a point stands at the hour
  its cell says; when a row was made or edited is brought to the reader's clock (`wallOf`). There is
  no field kind of a date with a time: the stamps are times already, and a table written by a script
  keeps a day and a time of day, which the view joins; a kind of its own would need an editor, a
  filter, a sort and a migration of every such table for what the join already reads. The axis is
  ruled by the shortest step that keeps to about as many rulings as there is room for (`timeScale`):
  minutes, hours (`6 PM`, midnight said as its day), days and weeks (`Nov 23`, weeks on Mondays),
  months (`Nov`, January as its year) or years. Lines and points are placed by time; bars along a date
  are a bar a day, as before.
- **A point's colour by a column** (`tonesOf` in `ui/src/charts.ts`, `toneOf` in `views/chartmarks.tsx`): each value a series
  in the order its table declares them, then the rest in the order of their words (numbers in them by
  their value, by one collation in every client), what says nothing last, past seven the rest one
  series, Other, in the page's quiet colour; so a value has the same colour and shape however its rows
  came (card 1198: before, the rest went as they came, and the newest row's took the first colour); colours from the chart palette (`--chart-*`, light and dark) without its
  orange, which is the page's accent; each value its shape of point too. Drawn as lines, each
  value's line joins its own rows in order along the x axis, passing over the others' rows between
  them and broken only where a row of its own says nothing (`own` of a series, `passedOver` in
  `charts.ts`, card 1097: before, a line was broken at every other series' row, so rows of several
  values along a time drew no line at all). `chartlines.mjs` checks it. The legend is headed by the
  column and names each value. Pointing at a point says its row (`Tip`): its title, its place along
  the x axis, each value up the y axis and the colour column's; pressing it opens the row
  (`onPick`). The table layout stays the way to read exact values.
- **A tip only near a mark, and zooming into a range** (card 879; the owner, 2026-12-03: "no matter where i point my
  mouse i get a tooltip" and "if i wanted to basically see the top and bottom as 75 and 150"; `ui/src/chartzoom.ts`, with
  cases). A chart says a row only where the pointer is near one of its marks: a point within `NEAR` (12 px) of its middle,
  a bar within `SLACK` of its edges and never less than `LEAST` tall, and along a line the nearest place along the x axis
  as a crosshair finds it, but only over the plot; nothing over empty plot or the axes' words. A press opens a row only
  where it is near a point. The plot takes the keyboard (the page's ring): the arrows, Home and End go from mark to mark
  left to right, the tip said for each, Enter opens its row, Escape puts the tip away. A box dragged over the plot zooms it
  to that range, x and y (one axis where it was dragged along one alone, `DRAGGED`), drawn anew with the marks settling in
  by their opacity, not where less motion is asked for; a double-click, `0` or Reset zoom puts it back. An x axis of
  words is zoomed to the places the box took in. Every chart has it, a written table's too. A view laid out as a chart
  may hold either axis to a range (`y_from`, `y_to`, `x_from`, `x_to` of `chart`; along a time a day with the time of
  day or not, `2026-11-22T09:30`), set under its settings' Range (Auto lets both go) or kept from a zoom by Keep range in
  the panel's head, a change to the view as any is. A held axis starts and ends where it is held (`heldScale`), its ends
  named and the round values between ruled where they do not crowd them; what is past an end is cut off there, never
  piled on it. The panel's head says Held or Zoomed and to what. An x range is drawn only where the x axis places its
  points (lines and points along numbers or a time); bars along words are zoomed by a box alone. `chartzoom.mjs` checks it.
- **Zoomed by the wheel** (card 989; the owner found the box "a good start but hard to get exactly what i want";
  `wheelIs`, `zoomedAround`, `pannedBy`, `placesAround`, `placesPanned` in `chartzoom.ts`, with cases). Ctrl (⌘ on a
  Mac) and the wheel over a panel, or a trackpad's pinch, which the browser sends as the same, zoom its x axis round
  the pointer, the value under it staying under it (`NOTCH`, a quarter a notch), never narrower than `LEAST_SHARE` of
  all it reaches and, out as far as that, no zoom; the chart keeps that wheel from the page, whose own zoom it would be.
  Shift and the wheel, or a swipe sideways, pan it while it is zoomed, within all it reaches, and go on to the page
  where nothing is zoomed. A plain wheel is always the page's, so a chart never keeps it from scrolling. An axis of words
  zooms and pans by whole places (`PLACE_PIXELS` of the wheel each), never to fewer than two, or not at all. It is the
  box's one zoom: said Zoomed in the head, kept by Keep range and ended by the same Reset, double-click or `0`. The
  marks settle in after a box, not at each turn of a wheel, where they would flicker.
- **The chart's bar** (card 990; `views/chartbar.tsx`, which holds `Panels` now, `chartcommands.ts`, `chartsaved.ts`
  with cases). A row of its own over the panels, its bar at the top centre, so that it covers no point; shown while the
  pointer is over the chart or the keyboard is in it (always where nothing hovers), fading in only where motion is
  welcome. Each is a small drawn button with a tooltip that says its keys, read from the keymap: Zoom in, Zoom out and
  Reset (the panels' one zoom, `Works.act`: each panel's own, all at once, round its middle, an axis of words by a
  place); what a drag does (zoom into a box, pan, the values under the pointer following it, or choose the points in a
  box, said `N chosen` in the head, the rest faint, Escape or Reset letting them go); which axes a box, a pan and a press
  zoom (x, y or both; the wheel's is the x axis's, or the y axis's alone); the log scale, kept with the view where the
  page keeps one (`onLog`: a view's draft, or a written table's reader's choice; not offered for stacked bars or a
  relation's small chart); Series, a menu of each series shown or hidden, as the legend's own buttons do (one is always
  drawn; the y axis is drawn over those shown); Copy, the points in range (or those chosen) as CSV with a line a place
  in order along the x axis (`pointsCsv`); Save as PNG and SVG, the panels, titles and legend drawn as on the page with
  the theme's colours written on each element (`chartSvg`), named by the chart; and Full screen, the page's own where it
  has one round more than the chart (a written table's), else the chart's. Each is a command in the `graph` context,
  which is the keyboard on a workspace's graph or on a chart's plot (*On a graph or a chart* in System › Hotkeys); the
  chart's zooms are the graph's own commands (`+`, `-`, `0`) and the rest its own (`z`, `p`, `s`, `x`, `y`, `b`,
  Shift+arrows, Shift+L, `c`, Shift+P, Shift+S, `f`). Narrower than `FOLDS` (560 px), as on a phone, the bar keeps
  its zooms and folds the rest, series too, into More. A relation's small chart among a row's properties has no bar, its
  marks alone saying anything there (`namedchart.mjs`), and its keys all the same. `chartbar.mjs` checks it.
- **The zoom said and set, and the ranges typed** (card 1060; `views/chartlevel.tsx`, `views/chartrange.tsx`,
  `chartlevel.ts` with cases). Beside Zoom out a box says the zoom as a percentage of all the axis reaches (100%; half of
  it 200%; an axis of words by its places; a log axis by powers of ten), of the axis the bar zooms (both: the x axis's),
  as the first panel is (`Works.level`): each panel tells the bar as it is drawn over another range (`Tools.zoomed`), so
  the box follows the buttons, the keys, a box drawn, the wheel and Reset (100%). Typed, with or without %, Enter zooms
  about the middle of what is shown (`Works.zoomTo`, held to the chart's limits), Escape puts back what was there, a
  word is said wrong; the wheel over it is a press of Zoom in (up) or out (down) a notch, the page not scrolled. Named
  `Zoom, 150 percent`. The line that says what a panel is zoomed or held to is a button that opens its ranges: an x and a
  y from and to, each of its axis's kind (a date and time, a number, a place of words; a log axis above nothing), first
  saying what is drawn, an empty box that end of it all; Enter zooms there, Escape leaves it, a range that is no range
  is said and not applied. In full screen the bar is on Exit full screen's line, its middle at the button's, clear of
  it and shown (`charts.css`); a written table's chart, whose first line is what it is drawn by, has that line there.
- **A chart view's tools** (card 1060). A view laid out as a chart has no row of filter, sort and search: its Filter
  and its search are on the chart's bar at its end (`ChartLayout`, `useTune(…, sortless)`), a filter's chips under the
  bar, and Sort is offered nowhere for it; the row keeps only New and the draft's note, where there are those. Bars
  along words are put in an order of the chart's own, in its settings (*Bars in order*: Axis, or Value, high to low;
  `order` of the view's `chart`, `barsOrdered`), and a chart view saved with a sort keeps it. `chartlevel.mjs` checks
  both.
- **Rows are read with a bound** (`views/chartlayout.tsx`): a table of `WHOLE` rows or fewer is drawn
  from the rows the page holds, filtered and searched as the view is; one larger is read by the chart
  itself a window at a time (`useChartRows`, at most 200 a window, as the view has it, the reader's
  draft too), the latest by its x axis first (`latestFirst`), no more than `CHART_MOST` (2,000), and
  the chart says *Drawn from the 2,000 most recent of N rows by Date*. Within the last day it reads,
  rows are ordered by the time of day as text, so which of that day's rows come in may be a few off.
- `chartview.mjs` checks it.
- What the view is sorted by orders every layout of rows in hand (`Laid`), not a table alone; an
  order goes by what comes before what.
- `tabletools.mjs` checks the panel from the top by its boxes on a table, a list, a board and a
  library, each kind's Details, the command, and a phone; `toolslist.mjs` walks the list by keys and
  by pointer, opens Layout, Filter, Sort, Group and Edit properties from it, makes a draft there,
  and does it on a phone.

## A view laid out as a graph

- **A graph is a layout of a view** (card 809, the owner's word: a table "able to be translated
  into a node graph"), beside Chart: `graph` in `typed::LAYOUTS` and `LAYOUTS` of `ui/src/table.ts`,
  offered where a table has a field that names records (`record`, `records`) or a view is one
  already (`layouts`), wherever a table's views are (`Laid`) and on a board's page (cards that wait
  on cards). The rows the view shows, filtered and searched as any layout, are things; what each
  names is a line: a row of its own table the view shows, else a thing of another table drawn once
  beside the rows (`rowgraph.ts`, with cases; a thing beside is known by `~<table>:<id>`).
- **Gathered by a field** (`GROUPED` holds `graph`, `goes` carries `group`), each row is drawn in
  the colour of the first thing it is gathered under, and what is beside the rows in a colour of its
  table's; there are the four colours of things the workspace's graph has (`KIND_INK`), and a legend
  over the stage says which is which, with how many.
- **It is drawn by the one stage** (`views/graphstage.tsx`, out of the workspace's Graph page:
  the worker's layout, the flat painter, the names, pointer and keys), so a table's graph and the
  workspace's are laid out and drawn alike: dragged to move it, the wheel or a pinch to zoom, and
  − / + / Fit beside the legend (`graph.zoom-*`, `graph.fit` of `graphcommands.ts`, as their keys
  do); the arrows go from thing to thing and Enter opens it. A row pressed opens as a row of the
  table does (`onOpen`), a thing of another table as its relation's link does (`openNamed`). Where
  each stood is kept by the tab under the view (`rowgraph.<at>`), as is the thing chosen; a row the
  page was asked to show (`current`) is the one chosen. Flat only: 3D is the workspace graph's.
- `pipelinetable.mjs` checks it on the Pipelines page.

## A table on a page

A table block on a page (card 905, B2; `views/pagetable.tsx`) is drawn as the table's own page draws the same view
(card 1316, the owner: an inline database looks like the database, as Notion's does): the one `Laid` and
`TableLayout`, with the view's columns in the table's order (`columns`), its widths, filter, sort and colours, its
rows called what the table calls them (`2 tasks`, `rowWords`), each cell as the table's page draws it and changed in
place where the table is written by hand, its column heads and their menu. Over it the table's title, a link that
opens the table at that view; no frame but the table's own lines, and none of the page's own rules for a table
written in it (`page.css` leaves out `.grid`). A block that says `view:` shows that view (`useViews`' `held`),
whichever its reader looks at on the table's page; one that says only `layout:` shows the first of the table's views
laid out so, and where the table has none, a view of its own kept in the browser (`listviews.ts`). Its text is the
editor's Edit as text away, at its head's right end, shown as it is pointed at (always on a phone), never its head.
What a page's table lacks of the table's page: the bar of the view's tabs, filter, sort and search over it (the view
is changed on the table's page, or by the column heads here), rows chosen together, and reading a window at a time
(it reads every row). `pagetable.mjs` holds it to the table's page by boxes at 1280 and 390.

## Lists that are no table

- A list of things the daemon keeps no table of is laid out by the one table view all the same
  (card 809, the first: a project's pipelines; card 784's plan for the rest). It is handed to
  `useViews` as a table with fields and rows of its own making (`listTable` of `ui/src/listviews.ts`)
  with a door its views are kept by (`KEPT_HERE`): this browser, the reader's own, every change
  saved as it is made (`sendChange` with a door: no drafts), nothing shared, nothing every row has
  and nobody writes (no stamps). Its `of` says `list`, so nothing of its columns is chosen or changed
  (`useChoosing`, `useShaping`, `useButtonsAdded` give nothing), and it is drawn with `byHand:
  false`: a row's title opens it (`cell-opens`, as in any table whose rows are not written by hand).
- A file being connected (`/api/connect`, card 808) is a row of the Pipelines list until it is a pipeline that
  filled its table: Kind File, connected once, its file as its source, State Waits for you while its proposal
  waits (else Connecting), opening the smart connect drawer where it is approved (`showConnect`), so that
  nothing waits in the inbox alone.
- What its rows name is a relation to things of its own (`@sources`, `@tables` of the pipelines,
  `pipelinerows.ts`), so a cell says each by name, a filter offers them and the graph links them;
  `openNamed` opens a `@tables` thing as that table's tab (`tableTab`) and nothing for a source.
- A row a page was asked to show is marked (`current` of `Laid` and `TableLayout`: `aria-current`,
  the client's grey of a thing chosen, brought into view once).
- A board's Card times and a table's Who did what, on its Analytics, are such lists too (card 774,
  `cardrows.ts`, with its cases): `@card-times` and `@who-did.<table>`, named with `@` so that no table
  of the project is called the same. Who did what's who is an `actor`, drawn with its face (the
  factory's bot by its own, `faceOf`). A row of Card times opens its card.
- **A length of time** (`duration`, a kind a list's columns have and no table's) holds milliseconds:
  drawn as a card's times say one (`took` of `util.ts`, `.cell-length`), sorted as a number, marked by
  an hourglass, summed, averaged and its least and greatest at the foot of its column as lengths
  (`figures.ts`, `kernel::columns::fits`), and filtered by the family `length` of `filtering.json`
  (longer than, shorter than, at least, at most, empty, not empty), given as people write a length
  (`2h`, `90m`, `1d 4h`: `lengthOf` of `filtering.ts`, `kernel::duration` in the daemon's
  `windowed::window::filter`), with its cases in `filtercases.json`.
- A list may say which of its rows open in place and what opening one shows (`within`, `opens`, `turnSaid` of the
  table; open rows kept by the tab, `openedAs`, first open `openFirst`), and draw a column's cells of its own making
  where its words are more than its kind draws (`drawnBy`: a link, a length of milliseconds), filtered, sorted and
  searched by the row's value all the same. A run's steps are such a list (card 899, `client.md`).
- Views of a list kept by the daemon, for everybody, wait for card 784 (a small crate of list views).

## A table studied as flashcards

- A view of any table but the board may be laid out as **Study** (`study`, beside table, list,
  gallery and calendar; `views/study.tsx`, over `ui/src/study.ts` with its cases). It asks the
  rows the view holds that are due, one at a time: due where its due day is today or before in
  the reader's zone, or where it says none (a new card); those with a day first by their day,
  then the new ones in the table's order, as `mw study` asks them. A row is asked by what it is
  called, large; Show answer (Space) draws the answer as Markdown (`Prose`); Again, Hard, Good,
  Easy (1 to 4) write the grade into the row and move on; its head counts `12 due · 3 done`;
  with none left it says `Nothing due. Next on 5 Dec.` The keys are listened for once and go by
  the study as it is drawn now (a ref): a listener put back after each drawing answered a key
  pressed before its effect ran with the study as it was before (no answer shown), which the
  check met.
- What answers a row is the view's `by` (a text or document of the table, chosen under Answer in
  its layout panel; `answerOf`: else `answer`, else `body`). Which fields are its due day and
  grade, and the four words of a grade, are what the schedule applied to the table says
  (`std/spaced`'s params, read once from the project's instances and again as what runs there
  comes and goes, `studiedBy`), else `due`, `grade` and again, hard, good, easy.
- It knows nothing of when a row is next due: the schedule hears the grade and writes the day.
  With none applied it says so and offers **Apply the schedule** (for whoever holds
  `blueprints:run`), which applies `std/spaced` to the table under `spaced-<table>` with the
  reader's zone; grading still writes the grade. A row graded is asked no more in that study
  whatever its day says.
- What the view is filtered to is what it asks; its Filter is under its tabs, as any view's.
- `study.mjs` checks it, at 1280 wide and on a phone, where the grades are two and two.

## Reading a table a window at a time

- A table laid out as a table, on its page and in the drawer, is read a window at a time
  (`ui/src/window.ts`, plain functions with cases; `rowsread.ts` reads; `rowsapi.ts` the two
  routes; `views/windowed.tsx` draws it and holds `TableLayout`; the window of rows, its room and its
  scrolling are `useWindowed` in `views/windowing.tsx`).
- **A row is drawn again only where it changed** (`Kept` in `windowed.tsx`): every row is drawn from
  its own row and from what the table is drawn with (`shape`), and anything new among the latter
  draws every row again. So whoever draws a table keeps both steady: a board keeps each card's row
  by the card it was made of (a `WeakMap`), and its `of`, `named` (new only where what a card is
  known by changed), `onOpen`, `onChange` and columns the same from one drawing to the next.
  Before that, each card changed drew every row shown two or three times, about 27 ms of the main
  thread a change here and far more in the desktop window, which left the row under the pointer
  lit well behind it while the fleet worked (card 955, `hovering.mjs`).
- **A row is a painting of its own** (`isolation` on a body row, `table.css`): lit by the pointer, it
  repaints itself and the row it left, not the page with them, a quarter of what a change painted
  before. A row whose cell is being changed is not one, so that the editor it opens is over the
  rows under it.
- Its keys are the WAI-ARIA grid's (`gridkeys.ts`): Tab stops once at the scroller, the cells
  are tabbed past (`tabIndex` -1) and gone through by the arrows and h, j, k, l, a move past the
  rows drawn scrolls the next in and goes to it as it is drawn. *Keys everywhere* in `client.md`.
- The daemon sorts by the view's sorts as the reader has it (sent with each reading as `sort`,
  `due,-points`, and the reader's `zone` beside it), applies the view's filter, groups and counts (`rows/counted`: head and foot counts, band
  counts, figures). The page draws the rows on screen plus `OVER` either side, with spacers for
  the rest, paged past `CAP` pixels (`paged`).
- What is read is kept by the tab, drawn at once when the tab returns and read again behind. The
  row at the top of the screen stays put as rows above it are measured, read or recounted
  (`shifted`).
- **What changes underneath is drawn where it is** (`ui/src/rowslive.ts`, with cases): ids heard
  in a moment are fetched at once (`ids=`); a row on screen is redrawn as it now is, marked
  where it would now sort elsewhere, struck where the view no longer shows it; added rows are
  counted where the view is sorted and appended where it is not (`appended`, numbered after
  every row so nothing on screen moves). A line over the rows says so, with Show, which reads
  again around the top row (`around`) and keeps it in place (`placed`).
- Nothing moves the rows but that press, the reader's own changes included (`mine`; rows they
  removed from the view are removed, `dropped`; a CSV import is read again). A window answered
  after a row it holds was heard of fetches that row again (`lately`, `Arriving` by arrival
  order). An asking about ids heard that is never answered (dropped on its way, as a browser
  drops what is in flight when the network changes) puts them back and is asked again, up to
  `SEE_TRIES` times running, then at the next word of a change (`heardAgain`): it took them
  with it, and a row changed twice in a moment stayed drawn as the first change left it
  (`quickedits.mjs`).
- **The reader's own change is drawn at once, and stays drawn** (`ui/src/rowsheld.ts`, with
  cases; card 678). Each cell changed in the grid is held from the moment it is changed and drawn
  over the row as read (`Reading.changing`, `drawn`): until its save is answered, and then until
  what is read of the row was written at that save or after it (`updated`), or says what it was
  changed to; a save refused lets it go. Drawn as read until the row was asked about again, the
  cell went back to what it said for a moment, a second change of it began from that and lost the
  first (F2, End, more words), and a reading asked before a save and answered after a later one
  drew the row as the first left it (`quickedits.mjs` makes each order with `page.route`).
- Search is in the table's row of tools (`views/rowsfind.tsx`); there is no box that goes to a row
  by its id, nor Ctrl and G for one: the search is enough. A table declared
  again is re-read whole shortly after.
- **Whatever still needs every row reads them only while the table has at most `WHOLE` rows**
  (`rowsread.ts`): other layouts, the column menu's hold options, a row naming another row of
  its own table. Past it nothing reads the whole table, other layouts say so, and CSV export and
  import read every record only when pressed (`every` of `TableActs`).
- The board's table has all its cards in hand: it sorts and gathers them itself (`useDrawing`,
  once for each order, not at each frame) and draws them a window at a time as any table is
  drawn. Drawn whole, three thousand cards were laid out again (some 65 ms) and hit-tested at
  every step of the wheel and every row the pointer crossed.
- A row is drawn again only where it or what every row is drawn from changed (`Kept`): scrolled,
  only the rows coming into the window are drawn.
- Pointing at a row lays nothing out: its ground is the style sheet's `:hover`, and its Open (and
  a relation's) is always laid out and only shown then (`visibility`, never `display`, which laid
  the whole table out again at each row the pointer crossed, and at each row that scrolled under
  a pointer at rest). Nothing in the table listens to the pointer.
- **No style rule says one element after another of a bare element** (`tr + tr td`, `td + td`,
  `span + span`, `* + *`): put `:not(:first-child)` instead. Chrome cannot tell which elements such
  a rule is about, and every row drawn had its style worked out again each time a row was put in
  or taken out of the window (some 4,800 elements and 12 ms at each step of the wheel, against 63
  elements and under a millisecond). One whose element before is known by its class
  (`.prose-text + *`) costs nothing.
- `boardrows.mjs` holds the frames of the wheel and the pointer to a budget at three thousand
  cards.
- A check that reads rows after a sort or hold waits for them (`sortedAs` in `headed.mjs`).
  `bigtable.mjs` checks all of it.

## Rows chosen and acted on together

- **A table's rows are chosen as Notion chooses them** (card 1091; `ui/src/rowschosen.ts`, plain values with cases;
  `views/rowschoose.tsx` in the table; `views/chosenbar.tsx`, the bar). A table's own page (`records.tsx`) lets them be
  chosen where it is laid out as a table; another page that draws a table (a library, a board) hands it no `choose`, and
  nothing is chosen there.
- A box stands at the start of each row's first cell, laid out always and shown (`visibility`) where the row is pointed
  at or has the keyboard, and on every row once any is chosen (`grid-choosing`); the head's first column has the box that
  chooses every row, shown while the table is pointed at, and on a phone only once a row is chosen (nothing points
  there: a box on every table at rest was over its first column's head). The box has room of its own
  (`--choose-room`): the first column's head and cells begin after it, so that nothing pressed lies under it, and what
  they say stands as far into them as in any other column. Pressed, a box chooses its row or lets it go, and the run begins there; Shift with a press on a box
  chooses the run from there to it (in one band; rows of it not read are read where they stand, `read`); Ctrl or Cmd with
  a press anywhere on a row adds or takes it, and the cell is not opened; Shift with a press on a row, once something is
  chosen, chooses the run. On a phone a finger resting on a row (`LONG_PRESS`) chooses it, and while any is chosen a tap
  chooses. By the keys: Shift and Space chooses the row the keyboard is on, Shift and Up or Down goes on a row and carries
  the run to it, Ctrl or Cmd and A chooses every row, and Escape lets go where nothing in the table is open and no row's
  form is over the table. A row chosen says so (`aria-selected`, on the lit row's ground).
- **The head's box chooses every row the view shows, not the window drawn** (`EVERY`): it is kept as every row but those
  let go of since, counted from the daemon's count, and only read, a window of 200 at a time, once something is done to
  them (`chosenIds`, `chosenRows`). Rows chosen one by one are read by their ids, 100 at a time, where their words are
  wanted. Another view, filter, sort or search lets go of all of them, and a row taken away by anyone is let go of.
- A row is drawn again only where it is chosen or let go of: whether it is chosen is among what its `Kept` is drawn from,
  and what its box does is read from a ref as it is pressed, never from what it was drawn with.
- **The bar** stands over the foot of the table, in its middle (across the foot on a phone), so that nothing of the table
  moves as the first row is chosen. It says how many are chosen and offers, each where the reader may do it to every row
  (a table of the factory's own database, written by hand, that is no board, and whose records they may write):
  **Set…** (a column, its value as a form takes it, and Set on N), **Delete** (into the Trash as one thing, with Undo,
  which gives them all back), **Copy** (a line of the columns' heads and a line a row, a tab between cells, `asText`),
  **Export CSV** (the chosen rows as a table's CSV is written), **Open each** (the first chosen row's form, with the way to
  the next and back at the drawer's head, `RowSteps`) and × to let go. A table kept outside the factory, or whose rows
  what keeps it writes, offers Copy and Export CSV alone.
- What deletes or sets is one request for every row (`POST …/records/batch`, `rowsApi.batch`), which the daemon checks row
  by row and refuses whole, never a request a row. `rowschosen.mjs` checks all of it.
- A board's cards are not chosen yet: moving a card is the board's own event, with what each column's rules ask of it,
  and a batch of moves and deletions of cards checked together is a route of the board's of its own to come.

## The scrollbar beside the rows

- A table's vertical scrollbar runs beside its rows alone, never up over its head (card 977): its track is held in
  by the head's height, measured as it changes (`--grid-head`, `views/windowing.tsx`), through
  `::-webkit-scrollbar-track`. That draws the table's scrollbars by those rules, so `.grid-scroll` says
  `scrollbar-width: auto` over the client's thin one, and draws them as thin. The head stays as the rows scroll, and
  comes sideways with them. `scrollbar.mjs` holds it.

## The row whose drawer is open, found and marked

- The row whose form is open in the drawer is its table's current row (card 976): marked in whatever lays the
  rows out (a table's row, a list's line, a gallery's card, a board's card) by `aria-current`, the mark following
  the drawer from row to row. The drawer says which row it is of (`page.row`, which `openedRow` in `rowfound.ts`
  reads), opened from the table as from an address.
- Where the row is not drawn (an address opened in a new tab or from a link, a row deep in a table read a window
  or a page at a time), the table asks the daemon where it stands in the view's sort, filter and search
  (`around`, `rowsread.ts`'s `goTo`) and is brought to it. Where the view leaves it out, the top of its form says
  so and why (`outSaid`), with Show it: the search cleared, or the filter that keeps it out opened. It is never
  scrolled to a wrong place.
- The mark lies over the whole row, its frozen cells too, and sweeps in once from the row's left edge to its right (a
  `scaleX`, 450 ms, easing out) and holds; there at once for whoever asks for less motion. `rowfound.mjs` holds it
  2,000 rows deep, with three moments of the sweep.
- It is a layer in each cell (`td::after`), never one of the row's own (card 1024): WebKit (the desktop window on
  Linux, Safari) makes nothing placed in a table's row hold to the row, so a row's layer lay over the nearest box that
  is placed, the whole table under its toolbar, and the row was not marked. Each cell's layer is scaled from the row's
  left edge (`--from`, set on the cells by `sweepFrom` in `rowfound.ts` as the row is marked), so that together they
  come across as one; under the cells that stay (z-index 1), over each one's words. `rowshade.mjs` holds it from the
  table and from the side panel, by the screen's pixels.

## A row's page

- Every row of a table people write has a page under its properties (card 1114, decision 0022, `views/rowpage.tsx`,
  `rowpage.ts` with its cases), as Notion's database rows are pages: in its Details, under its properties, the client's
  page editor (blocks, `/`, pictures pasted in), saving itself and written by several at once as a
  wiki's page is (`useHolding`, `useLive`, `DocField` named `page`), over what names it, its stamps and Remove. Its
  words are read with the row alone (a window says only `paged`), and again as the row is written elsewhere.
- It is drawn wherever the row opens: in the drawer beside its table as a side peek (its line, its Open), and as a page
  of its own in a tab (`{ kind: 'row' }`, `RowTab`, its title and its table at its head, at `/<project>/<table>/<id>`,
  or `/<project>/tables/<table>/<id>` for a table called as a project's page is), which the drawer's Open in new tab
  and Ctrl or Cmd (or the middle button) on the row's Open open. The tab is called what the row is, as last read.
- Whoever may not write the row reads its page; a table whose rows only what keeps it writes (a pipeline's) shows its
  form read and its page read under it. A board's card, a wiki's page, a library's document and mockups have their own
  pages; a table kept as files or by a store service has none. Client check `rowpage.mjs`.
- **A table's line says where its row's page says something** (card 1131): a quiet page mark at the end of its title
  cell (`.grid-paged`, its tip *Its page has something written in it*, `PAGED_SAID`), from the window's `paged`, put
  away as the line is pointed at and its Open shows there. Client check `rowprops.mjs`.
- A row whose drawer says its own page (`{ kind: 'row' }`) is still the row its table marks while the drawer is open
  (`openedRow` in `rowfound.ts`, with cases; `rowfound.mjs`, `rowshade.mjs`).

## A row's properties, changed in place

- **No Save on a row** (card 1131), as Notion's database pages and a library document's peek (card 872): a row
  opened in the drawer or its tab (`Whole` in `views/records.tsx`) shows its fields as properties (`PeekProps` with
  `row`, `DocProps` and `PropLines` in `views/docprops.tsx`), a line each of its name and its value, in its table's
  column order, every group a heading across both columns (`banded`), what names it after them (`NamedLines`), then
  its page, its stamps, its id and Remove. Each value is pressed and changed where it is with its table cell's own
  editor (`Editing`): words and numbers on a line kept on Enter or as the caret leaves; a choice one press; a list
  chosen from or typed into; somebody chosen from the factory's agents as a cell chooses them (`peopleHere`); a day
  from the client's calendar; a yes or no a switch; a relation picked as everywhere, one at a press, several as the
  picker is left; a list of scopes in the cell's panel (`ScopesEdit`), each line written as it changes; words over a
  line, and a document field, in the box a document is written in (`WriteBox`), kept as the box is left, never a letter
  at a time (something may be following the table); a button pressed as in its cell (`ButtonCell`); a file's path
  with its Open beside it. Pressed anywhere else, a value is left and what was chosen kept. **Escape** leaves it as it
  was and is the editor's alone: the drawer stays open (`stopPropagation` before the keymap's `drawer.close` hears it).
- **Every property is as tall as its value**, wherever properties are drawn (`PropLines`: a row's drawer and tab, a
  document's peek, the row a link is over the page it opens, card 1187): words over a line wrap inside the value's own
  row, under no other (`.doc-prop .doc-prop-value` in `rowpage.css`, which a rule scoped to `.row-props` once kept to the
  row's drawer, so the link's side view drew a Why of three lines over the line under it), cut with an ellipsis after
  four lines; a long word breaks only where it is wider than the column (`overflow-wrap: break-word`, never `anywhere`,
  which lets a value shrink beside what stands next to it until its words break a letter a line). A list's chips go
  to the next line whole.
- **A chip is never broken inside** (card 1181): a `.tag` keeps its words on its one line (`white-space: nowrap`),
  one longer than its room is cut with an ellipsis (`.tag-words`, `Tag` in `views/tag.tsx`) and says its whole words
  as its title, and only that one: a chip whose words are whole says nothing more than itself, as card 999 has a word
  nothing describes say nothing (`chipTitle`, `titledWhereCut` in `ui/src/chiptitle.ts`, card 1199: one observer of
  every chip's size, shared by the page, says it as each is drawn and as its room changes; a title on every chip
  broke `described.mjs`); chips side by side (`.cell-tags`) keep their width and wrap whole where the line wraps, or run past a
  cell's edge where it does not. `unbroken.mjs` holds it in a row's tab, its drawer and its table's line.
- A change is one `PATCH /api/records/<id>` of the one field (the daemon holds the record's turn, `Collections::changing`,
  as for a cell); the table draws it as the reader's own (`reading.mine`, `onWriting`), and a table read whole reads
  again. **Refused**, it is said as a cell's is (`attempt`'s toast, the daemon's sentence) and the value put back as the
  row holds it (a switch turned back too). What is written elsewhere meanwhile is read again (`record.updated`).
- Closed fields stay as they were: a reader without `records:write` or the table's `takes`, a field whose `takes` they
  lack (`closedFor`, an agent's setup), or an agent's own setup row (`closed`) see each value with why on hover; a table
  only what keeps it writes reads each as words (`ReadValue` in `views/readfield.tsx`, `readAs`), with no Remove.
- **A required field that says nothing** says so under its value, *Every <row> has to say something here*
  (`unsaidOf`), in the bad tone, as the daemon would refuse the row without it; emptying one is refused as above.
- **A new row is made without Save** (`rowmaking.ts` with its cases, `views/rowmaking.tsx`). As Notion makes a database
  row once it has a title, `+ New` (and the toolbar's New) writes the title in the line and the row is made at Enter.
  Where its table asks more of every row (a required field besides its title, `asksMore`), a row made by its title
  alone would be refused, so it is held in the drawer as *New <row>* with the title typed and its properties changed
  in place as any row's (no button, which acts on a row that is there), each required one that says nothing said so,
  and made the moment the last is given (`stillNeeded`, `given`: what says nothing is left out). Refused then, why is
  said and what was given stays; closed before, nothing is made. Made, the drawer becomes the row, with its page. Why
  not a row made at once with what it needs unset: the daemon holds a required field to every write
  (`typed::fields::check`), and a row it could not have kept would be a row nobody may change until it is mended; the
  client asks for what the table asks before the row exists, as a cell's refusal would have said after.
- A board's card keeps its own form and its Save for now (`cardform.tsx`, `cardinputs.tsx`): its fields changed in place
  as a row's are is a piece of its own, after this one.
- **A table's properties in an order people choose** (card 1138), as Notion's: each property of a row (its drawer, its
  tab), of a document and of a link's row has a grip at the left of its name (`.carry-grip`, drawn on hovering its line
  or with the caret on it, always on a phone), and so has each line of Edit properties (`EditPart`). Held and moved up
  or down, the lines stand as they would while it is carried (`useCarrying` in `views/carrylines.tsx`); let go, the
  column is put there for everybody (`placeColumn` in `shaped.ts`, `PATCH …/fields/{field}` with `after` or `first`,
  worked out by `spotOf` in `placed.ts` with cases), said of the order the reader sees (`standing`). Alt and an arrow
  on a grip moves it a line. What a record is known by stays first and has no grip; where the table says groups, which
  are its declaration's, a row's properties have none (Edit properties still has). There is one order for the table,
  kept by the daemon (`typed::placed`, the table's `order_chosen`, its fields handed out in it): `columns` in
  `table.ts` keeps it, where one is chosen, in place of its order by kind, so a row's properties, its form, a new
  row's, Edit properties, a library's and a board's cards and every view that says no order of its own (a new one)
  stand in it; a view that says its own keeps it. The table comes back in the new order as `collection.fields` says
  it changed; nothing is polled. `mw table column <project> <table> <field> --after <column> | --first | --last` does
  the same. A press is no carrying (card 1211): the line is carried once the pointer has gone `CARRIED_PAST` (4px)
  from where the grip was pressed, and a press let go before that moves and saves nothing; Escape while it is carried
  puts it back; the order is saved once, as it is let go, and drawn so until the table comes back in it. Where each
  line is is read from its name and its value (`spanOf`, `placeAt` in `placed.ts`): a property's line (`.doc-prop`)
  draws no box of its own, and read by its own box every line was above the pointer, so a line pressed went to the
  bottom before it was carried. The grip is placed in its own list (`position: relative` on the `dl`), which scrolls
  with the drawer: placed outside it, a grip stood where its line had been before the drawer scrolled. It has a gutter
  of its own (card 1210): its box 12px wide and 6px clear of the name, in the 20px every list of properties has at its
  left; a page's Details in the drawer, which has 14px, and a link's row in the side view, which has 10px inside its
  box, move over to 24px where their properties have grips. On a touch screen (`pointer: coarse`, card 1223), where
  a grip is always shown, its box is the phone's own button, 34px each way, its mark in its middle, and its gutter
  22px wider (a list of properties moves over inside itself, Edit properties' line keeps 40px): at 12 by 20 a finger
  missed it (`phonetables.mjs`). Client
  checks `propsorder.mjs`, `docprops.mjs`, `linkrow.mjs` (the side view), reading grips by `scripts/grips.mjs`.

## A view read a page at a time

- **A view says how many rows a page shows, or Off, or nothing** (`pages`, Notion's load limit; cards
  727 and 798): a number, nought (`OFF`), or no `pages` at all. What each comes to is `pageSize` in
  `ui/src/paging.ts`, with cases: a size is a page of that many; Off is no pages; **nothing said, a
  table is paged as its reader's own setting has it, 50 rows as it usually is, and a board's columns
  are not paged**. A board or a library laid out as a table is a table. Where there is one page no
  pager shows.
- **The default is the reader's**, kept with their account as how the client looks for them is (`rows`
  of their appearance, `people::appearance`: `25`, `50`, `75`, `100`, `off`; `client.md`, *Appearance*),
  chosen in System under Appearance, *Rows per page*. A view that says its own is not changed by it.
- **Off is told from unsaid by being nought.** A program from before Off was said reads nought as it
  reads nothing: scrolled, never paged. A view saved as None before is one that says nothing: None was
  kept as no `pages`, as a view that never chose is, so the two cannot be told apart and both now
  follow the reader's setting. A view laid out another way keeps what it says (`goes`).
- It is the Load limit line of the Tools panel's list, for a table and a board, opening a part of
  Default (a table's: the view says nothing again), Off, 25, 50, 75 and 100 per page and Another number
  from 1 to 200 (`views/loadpart.tsx`), and **the control beside every pager** (`views/pagesize.tsx`:
  `50 per page`), which drops the same part down (`Dropdown`): it takes the keyboard at what is chosen,
  Tab goes round it, Escape and a choice give the keyboard back. For a board's columns Off is saying
  nothing. 200 is what one reading answers (`typed::views::PAGES_MOST`, `windowed::window::MOST`);
  the daemon refuses anything else in a sentence. Chosen, it is a change to the view as any is: the
  reader's draft of a shared view until Save for everyone, saved at once for one's own; a
  blueprint may declare it (`views.*.pages`).
- **Off is still lazy**: a table is read a window at a time as it is scrolled
  (*Reading a table a window at a time*), a board's columns their first window and Show more. Nothing
  reads the whole table because there are no pages.
- **Paged, only the page is drawn and read.** A table's bands are each held to the page they are
  on (`pagedDrawing` in `views/pagedrows.tsx`): a band is as many rows as its page has, its rows those
  from where the page begins, and every window asked is held inside the page's ends (`bounded`, the
  `span` handed to `want` in `rowsread.ts`), so a page of 50 is one reading of 50 at its rank. A row
  changed underneath is read again where the page is, never about the row at the top, which would
  read past it. The pager (`Pager`: Previous, `Page 2 of 120`, Next; `of at least` while the rows are
  still being counted; the page's number a small field, card 878, `PageTyped`: a page typed there is gone to by Enter,
  one that is no page there is, `pageTyped` in `paging.ts`, let go of quietly and the number shown again, as Escape
  and leaving it do; no edge until pointed at or typed in) stands at the table's foot where the view gathers by no column, and beside
  each band's head where it does. A page turned is seen from its top.
- **A row added on another page is brought into view.** Added by the table's own New row, its page is
  turned to and it is scrolled to, where it is on a page not shown (`added` in `windowed.tsx`: read
  about by `goTo`, or found among the rows in hand; `placed` is held to its page's rows). A row opened
  by a link, the inbox or a search is opened into its form over the table, as ever, whichever page shows.
- **Nothing else is paged by it**: a CSV, the counts and figures at the columns' feet, search, charts, a
  board's Analytics, the other layouts, `mw` and the API read every row as they did. Only the table's
  drawing and the windows it asks go by the page.
- **A board's columns are paged alike** (`views/boardpages.tsx`): each column shows a page and has the
  pager at its foot in place of Show more. Read a column's window at a time, the board comes with each
  column's first page (`first=` the size), and another page of a column is read by itself by the rank
  of its first card (`GET /board/{project}/columns/{column}/cards?at=&limit=`, `windowed::lane::window_at`),
  in place of what of the column was in hand (`pageTaken` in `longcolumns.ts`, which says the page in
  the board's `pages`, so a board read again is known to have each first page). Read whole (searched,
  held to some, gathered), a page is cut from the cards in hand.
- **A card that comes to a paged column goes where its rank puts it** (`pageCards` in
  `longcolumns.ts`, with cases): the board knows which cards were read as each column's page
  (`held`, from the board's reading, `heldOf`, and from `pageTaken`). A card that came since is shown
  where it falls among them; before them all it belongs to a page before (shown only on the first),
  after them all to a page after (shown only where nothing is past the page, the column's `after`).
  It is counted at once, the column's count and the pager's `of N` with it, and is seen on its page
  once that is read. A page never shows more than its size: one coming inside it pushes the last on.
- **Which page is the reader's**, kept by the tab (`usePages`, `useKeptPages`), never the view's, and
  goes back to the first once the view shows other rows: another filter, sort, size, group or view,
  or other words in its search (`sought` of `TableLayout`, handed by `Laid` and the board; a board's
  columns by its search's words).
- **Alt and Page Down, Alt and Page Up** turn a page (`view.page-next`, `view.page-prev` in
  `commandspecs.ts`): of the board's column or the table's band the keyboard is in, else the view's
  first pager.
- A list, a gallery, a calendar and an order are not paged: they draw the rows in hand, which is a
  table of `WHOLE` rows or fewer.
- `paged.mjs` checks it.

## A day chosen

- Every date field of the client is chosen with its own calendar, never the system's date field (card 849:
  `views/daypick.tsx`, `DayPick`; the days in `ui/src/days.ts` with cases): a table's cell, a record's and a
  card's form (Due), a document's properties, a filter's exact date, an automation's value and a release's day.
  The day reads as any other value does (`Dec 3, 2026`, in the reader's way, at the words' own size, weight and
  colour) with a calendar's mark before it; pressed, a `Popover` under it holds a box a day is typed in
  (`dayRead`: `2026-12-19`, `Dec 19`, `19 Dec 2026`, `tomorrow`; numbers alone in another order are no day), the
  month's head with arrows for the month and the year, six weeks from Monday (the day chosen lit grey, today
  ringed, never the accent), and Today and Clear. The days go by keys as a menu's lines do: the arrows a day or
  a week, Page Up and Down a month (a year with Shift), Home and End the week's ends, Enter chooses, Escape
  closes with nothing changed; the keyboard goes to the day moved to once its month is drawn. A cell being
  changed opens it at once (`opened`), and closing it with none chosen leaves the cell. `daypick.mjs` checks it.

## A calendar's day

- A day of a calendar (`Calendar` in `views/table.tsx`) is its number at its cell's top right, today's in the
  accent's circle, and under it the rows on that day, each a chip 3 pixels from the next. The first stands 4 pixels
  further from the number (`.cal-date + .cal-card`, plain pixels and so the same in every density: card 838), so it
  never sits close under today's circle. `calendarday.mjs` holds it by the boxes in Compact, Balanced and Roomy.

## Created and last edited

- What every row has and nobody writes (`created`, `created_by`, `edited`,
  `edited_by`; `data.md`) is four columns of any table (`STAMPS` in
  `ui/src/stamps.ts`, with cases): fields marked `stamp`, headed Created,
  Created by, Last edited and Last edited by, read from the row
  (`valueOf`) and never written (a cell is read, the form has no input, the
  column menu has no icon, name or shape lines and says who keeps it).
- Which a view shows is its `stamps`, carried with every change of it
  (`goes`); they are never among `hides`. A new view shows Created and
  Last edited (`AT_FIRST`). A view that says nothing was made before a view
  could, and shows none; they are turned on under Columns shown or
  Properties shown like any column.
- In a table they are columns among the others: ordered, frozen and
  widened by name, sorted by the daemon, and held to from their menu: a
  time to the last hour, day, week, month or 90 days, somebody to Me or whoever the
  rows name (`holding`, `thingSaid`). On a board's card face they are
  quiet lines (`CardStamps`: `Updated 2h ago`, `Created by Ada`), turned on
  and off under Properties of the board's layout panel. A row's and a
  card's form says them under Details (`StampsDetails`). A time says how
  long ago (`since`) and, pointed at, exactly when in the reader's zone
  (`exactly`), as the history does. Something said on a row reads the row
  again (`rowsread.ts` follows `record.commented`). `stamps.mjs` checks it.

## Column icons

- A column's icon is the field's, for everybody, and is a name: declared (`icon` of a field,
  `studio::icons`) or chosen by somebody looking at the table (`icon_chosen`, via `PUT`/`DELETE
  /api/collections/<project>/<table>/fields/<field>/icon`, which needs what saving a view needs
  and answers a hidden table as missing). Never per person or per view; nothing of it is in the
  browser.
- A chosen icon stands over the declared one and lives in the table's row with its fields (so
  copies and moves take it), carried by field name when the table is declared again
  (`added::carry`, inside `Collections::keep`'s write from the row as it then is). A removed
  field takes it away. The row's parts are written separately: an icon change writes the fields,
  a view save the views, each in its own transaction (API suite `icons.rs`). It emits
  `collection.icon`, followed by every open page (`ui/src/store.ts`).
- The daemon knows no icon set: a name is a short word (`icons::name`). The drawing is the
  client's (`drawingOf` in `ui/src/icons.ts`: chosen over declared; an unknown name, or one
  whose set has not loaded, is drawn as the field kind's mark).
- The set is `lucide-static`, a build-only dependency, compiled in and never fetched
  (`icons:set`, a module `ui/build.mjs` makes; `ui/scripts/iconset.ts` decides what is built).
  It is a separate chunk loaded only when a picker opens or a field naming an icon is drawn
  (`wantIcons`). Icons whose name or search words spell a package, its program, or a line of
  `extensions/reserved` are left out (read where the `providers` gate reads them; the build
  fails if it cannot read them). The set's notice is kept as a comment in the built chunk.
- A column's mark is always drawn by `FieldMark` (`ui/src/views/mark.tsx`): in a table's head
  and on the first line of the head's menu. Whoever may save a view gets it as a button on that
  menu line (`IconPick` in `views/iconpicker.tsx`, `mayChoose`), which opens the icon panel
  under the head; others see the icon only. The panel is fixed on the page's body where `placed`
  puts it, and draws a few hundred icons at a time. `icons.mjs` checks it.

## Column heads and their menu

- A column has one thing to press, its whole head (`ColumnHead` in `ui/src/views/headmenu.tsx`):
  pressed (or Enter, Space) it opens the column's menu; held and dragged sideways past a few
  pixels it carries the column. The menu is one frameless panel on the page's body, placed under
  the head by `placed`, and is a word of what Escape is first for in the drawer (`.headmenu`).
- Which lines it has is one function (`lines` in `ui/src/columns.ts`, with cases), with only
  lines that work today. Lines that change the columns themselves are in the next section and
  drawn by `views/shaping.tsx`.
- **Sorting is everybody's**: Sort ascending and Sort descending sort the view by the column alone,
  a change to the view as any is (the reader's draft of one everybody sees), for whoever may read
  the table.
- Every other line changes the view (a shared one as the reader's draft until saved for everybody), and
  is offered only to whoever may save one (`mayChoose`): Filter, which opens the view's Filter on a
  condition of the column (`askFilter`; offered for every kind `filtering.json` names), group rows by it (`group`;
  `useBands`, `BandHead` in `views/ordered.tsx`), a figure at its foot (`figures`), freeze up to
  it (`freezes`), hide it (`hides`), move it (`columns`). Each is a `Change` computed from the
  view as it is and saved in turn (`InTurn`).
- A switch of Property visibility (a column shown, what a board's cards say) is drawn as it was
  pressed until its save is answered (`pressed.ts`, held by `LayoutPanel`): the view as last heard
  of, redrawn in that time by the answer to the press before or the tables read again, still said it
  was off, and a switch pressed a moment after another went off again for as long as its save took
  (card 743).
- The four column keys of a view are plain values checked in `kernel::columns` (`Columns`,
  flattened into `studio::View` as `shown`): `columns` (order; unknown names skipped, never
  refused), `freezes`, `figures` (column to one of `FIGURES`, checked against the column's kind
  by `fits`), and `widths` (column to width). `freezes` and `figures` are refused when a view is
  declared or saved (`View::shows`), never when kept, so a saved view outlives a column it
  names. A width is ignored when read if not whole or outside `NARROWEST` (60) and `WIDEST`
  (2000). All three apply to tables only. A removed column takes its width with it (`forget` in
  `studio::added`).
- Client functions: `banded` keeps columns in view order inside each group, never across groups;
  `carried`, `stepped`, `landing`, `frozen` and `staying` in `ui/src/columns.ts` decide drops
  and sticky columns; `ui/src/figures.ts` computes figures, counting and never scoring (empty
  text and empty lists count as nothing; the mean of no numbers is no figure). `goes` in
  `ui/src/table.ts` carries order to table, list and gallery, and freezing, figures and widths
  to tables only.
- **Frozen columns** use `position: sticky`, offset by the widths before them as the stylesheet
  adds them up (`left: calc(<sum>px * var(--size) - var(--side))`, `useColumns` in
  `views/colwidths.ts`): every column's width is known (see *Column widths*), so nothing is
  measured to place them, measured from the scroller's edge (`--side`, `--foot` on
  `.grid-scroll`). Only as many stay as leave `ROOM_LEFT` for the rest (`staying`, against the
  room's width, the one thing watched, by a `ResizeObserver`); none at phone width, where the
  table is laid out by its content. Each cell that stays is marked `stay-<n>` by the column it
  begins at. Where the frozen edge falls inside a group,
  its heading splits into two cells (`headings`). Freezing is by column name, so carrying a
  column across the edge joins or leaves the frozen set.
- **Carrying a column** moves nothing until let go: the head is drawn fainter, a line shows
  where it would land (`.grid-drop`, placed each frame from positions measured at the start),
  and nobody is told until release; releasing where it started, or Escape, tells nobody. A click
  after a carry opens nothing (`carriedNow`). A finger scrolls instead; the menu's Move left and
  Move right, and keyboard moves in the layout's column list (`listed`, `steps`), do the same.
- Every table page follows `collection.views` (`ui/src/store.ts`), so a view saved on one page
  is drawn on another. A reading of a project's tables overtaken by a local change is not kept
  and is read again (`tablesChangedHere`).
- `ui/src/api.ts` and `views/table.tsx` are near their line limit: view tabs and the layout
  panel are in `views/layouts.tsx`, and something new a head does goes in its own file.
  `headed.mjs` checks all of it.

## Column widths

- **A width belongs to the view, for everybody, and is stored at the usual text size**: whole
  pixels the page draws times `--size` (`--cw` on the column's cells, `.sized` in
  `ui/src/widths.css`). A group heading spans its columns.
- **At a desk a table is laid out by its columns' widths** (`table-layout: fixed`, `.grid.fixed`
  in `widths.css`, card 1315), as Notion's are: a `<colgroup>` has a `<col>` a column, each saying
  its width (`--cw`), and an empty column after the table's own (`.grid-fill`, a cell in every row,
  before the `+` and the buttons, which stay at the right edge; `wide` counts it) takes what is
  left of the room: a narrow table's columns are never stretched to fill it. A column the view
  says nothing of is as wide as it was first drawn by its content: laid out once as wide as what
  is in it (`.grid.measuring`, `width: max-content`: as wide as the room allows, the room was
  shared out among the columns) when rows are drawn or there are none to draw, measured at the
  usual size and kept by the tab (`rows.natural`, `useColumns` in `views/colwidths.ts`), so it does
  not narrow or widen as rows pass or are read in. A column the view says a width of and then
  forgets (double press) is measured again. On a phone's layout none of this holds: the table is
  laid out by its content, as before.
- It is dragged by an edge at the right of the head (`WidthEdge` in `views/widths.tsx`,
  functions in `ui/src/widths.ts` with cases), shown only to whoever may save a view and only
  where there is a pointer (`hover: none` draws none). The edge is not part of the head's
  button: a press on it never opens the menu or carries the column. It lies across the line
  between two heads, seven pixels before it and three after (the line is the next head's left border), its middle more than a pixel inside its own head (on the line, or half a pixel from it, the hit test found the next head): the head before
  the one pointed at is lifted a step within its kind (`:has(+ th:hover)` in `widths.css`), so the
  half over the next head is caught from either side, and so is a head whose own edge is pointed
  at (on the line itself hover and the hit test can differ by part of a pixel). The last head's
  edge stays inside it, so nothing reaches past the table's end, and so does one before the `+` or
  a button's column, which are drawn over every head (card 1314).
- While held nobody is told (`held.ts`), and it is held lightly (`holdingColumn`, card 1314): one
  element laid over the page (`.edge-cover`) keeps the pointer's shape and keeps frames from
  taking the pointer, `selectstart` is refused, and tips are hushed. A column's width changes
  nothing beside its table, so none of `holding`'s work for the panels' edges is done: no
  `edge-held` on the document (whose `.edge-held *` restyled the whole page, tabs kept drawn while
  away with it, in the frame the edge was taken), no lists kept in place, nothing left out of
  being laid out. The width goes onto the column's `<col>` once a frame (one element restyled,
  the table laid out by its columns again: card 1315); Preact sets the `<col>`'s `--cw` as a
  property of its own, so a redraw in between leaves the width written. The cells that stay after
  a column that stays are moved by one rule each (`stayingRules`: `left` said outright, over what
  the cell says), put into one sheet kept on the page as the column is first moved, with a mark
  Preact does not own, and changed in place at each frame after (`CSSStyleRule.style`): no sheet
  made or read again a frame, and no row drawn again. A property the cells read instead (handed
  down through the rows; or registered as not handed down, said by a rule or on each cell) had
  every cell drawn, or all in the cells that stay, worked out again at each frame. While held the
  table is held at least as wide as it was taken hold at (`min-width`), the empty column taking
  what a column gives up, so a column made narrower with the table scrolled to its end stays
  under the pointer (the room scrolled shrank under it, and every column moved with it, 58 px);
  let go, the table is let be as wide as its columns where that moves nothing, and otherwise held
  so until the reader scrolls back far enough for it to (`loosen`). Released, it is
  saved once as a `Change` and what was written stays until the save is answered; a capture the system
  takes lets it go where it was (`onLostPointerCapture`). Releasing where it started, or Escape,
  saves nothing; a double press clears the width; arrow keys on the edge change it by `STEP`,
  each step saved.
- A column read a window at a time keeps its width as rows pass because every column's width is
  known (above): the least width it was once kept at, and the pause of it while an edge was held, are gone.
- `widthslow.mjs` holds the frames, slowed eight times: no row or table drawn again on any table,
  frozen columns among them, a handful of elements restyled a frame, and the edge under the
  pointer on a narrow table, on one scrolled to its end, and on one whose words wrap (the dearest
  to lay out again; a line drawn over the table while held, the width put on once let go, is not
  needed while it holds).
- In the phone layout widths are not applied. `Heads.change` resolves when the save is answered
  (`laid.tsx`, `board.tsx`). `widths.mjs` (run by `headed.mjs`) checks it.

## Columns people add

- A table's columns belong to the people who look at it as well as to its blueprint
  (`studio::added`, plain values in `kernel::added`, which is unrelated to `kernel::columns`, a
  view's settings). Three things are kept on a `Field`, in the table's row: `added` (a person
  added it: the table's, not any declaration's), `label_chosen` (a display label for any
  column), and `of_chosen` (a chosen order for a declared choice's options).
- **A column's name is identity and never changes**: it is the key in every record, file, view,
  `groups`, `about`, a blueprint's `rows.read` and `${…}`, and a model. Renaming a column sets
  its label, shown over the name in headings only (`heading` in `ui/src/table.ts`,
  `added::heading`); the menu says what blueprints and files call it. The name is made once from
  the first label (`kernel::added::name`: lowercase letters, digits and `_`, starting with a
  letter), numbered where taken or reserved (`RESERVED`); no two headings of a table are the
  same.
- A declared field is not changed here: its kind, options and existence are the declaration's
  (`theirs` refuses, saying so). People may relabel it, choose its icon and order its options.
- A column somebody adds never gives or guards anything: no `takes`, `takes_of` or `takes_each`,
  never `required`, `quiet` or `hidden`, and one of `kernel::added::KINDS` (which excludes
  `actor`); a `record` or `records` column names a table the adder may read. A test checks that
  the field `add_column` makes declares none of these.
- **The `+` that adds one** (`AddHead` in `views/shaping.tsx`), the narrow column after the last, is held to the
  table's right edge while it is scrolled across (`position: sticky`, before the buttons by `--right`, card 1088), as
  Notion keeps it in reach: in sight at the start, the middle and the end of a wide table, on a desk and a phone.
- Changing which columns exist (add, retype, remove, a choice's options) takes its own scope,
  `columns`, beside what saving a view takes. Members hold it; agents do not unless their row
  says so. A label and option order take what saving a view takes. A hidden table answers as
  missing; libraries and mockups are refused.
- **When the table is declared again** (`added::beside`, called in `Collections::ensure` before
  checks; `added::carry`, inside `Collections::keep`'s write): added columns stay after declared
  ones with their values; chosen icons, labels and orders follow by field name; a field the
  declaration drops loses what was chosen of it; a declared field with an added column's name
  takes over, with values where `refit` passes and refused where it does not. An option the
  declaration adds to a person-ordered choice goes after the one it follows
  (`kernel::added::ordered`). `Board::make` hands back what it read as a declaration, and
  `beside` strips what is people's and restores it from the row, so nothing becomes declared by
  being read back. Something new kept on a field that is people's is carried in `carry` by field
  name; something new that builds a `Spec` from a table's fields needs nothing, since `ensure`
  calls `beside`.
- **Each change is one write that emits its event** (`reshape`, through `Journal::write` of the
  journal that keeps the table: `collection.fields` with `did`; `collection.views` where a view
  changed; `board.columns` for a board's column order). The row is read, changed and written in
  that write, fields and views separately, so concurrent view saves, icon choices and
  declarations lose nothing (studio and API suites' `added.rs`).
- What a change must check of the records (whether each fits a new kind, `fields::misfits`;
  whether an option to remove is still chosen) is checked before the write, and the write is
  refused if the column changed since (`moved_on`). So the page submits a box once, not on Enter
  and again on blur.
- Rows kept in the journal's database change in the same write: a new column starts empty, a
  removed one is removed from rows (`json_remove`), a renamed option is rewritten (`json_set`)
  with no `record.updated` per row. Rows kept as files or by a store service are not rewritten:
  a renamed option is reported with how to proceed, and a column is not added under a name the
  files already use. Retyping is accepted only if every row fits; nothing is converted. An
  emptied cell is empty text, which every field takes as nothing (`fit` in `fields.rs`).
- A view outlasts a column (`forget` removes what views said of a removed column; `tidy` removes
  a view the fields no longer allow, never the table's last). A column added from the page
  carries its position in the view it was added in, in the same write (`Place`). An added column
  is in no group.
- **A board's columns and its `status` options are one order**, arranged from the board's page
  (`Board::set_columns`) or the column's menu, kept as `of_chosen`; applying the board's
  blueprint again no longer resets it. Columns added there are the board's own (`of_added`,
  computed by `kernel::added::added`); declaring again or taking a new `std/board` version keeps
  them in place with their cards, removes only what a declaration offered, and inserts new
  declared columns after the one they follow (`kernel::added::offered`). Every way of adding a
  board column goes through that door (`mw board columns`, the route, the board's page; API
  suite `added.rs`, `columned.rs`). A column's colour is its `status` option's (declared by
  `std/board` for the columns that ship, chosen over that from an option's colour menu or
  `mw board columns --colour`), drawn by `hues.ts` as any option's; `board.md`, *A column's colour*.
- A fleet's three tables accept added columns like any table (`segments` reads only the cells it
  names; `rows.read` hands a row whole); API suite `added.rs` works a card through after the
  fleet is applied again.
- Client: `ui/src/added.ts` (plain functions with cases: `shapes` for which menu lines,
  `mayShape` for who may, `placing` for where an inserted column goes, `filling` for what
  filling a column takes, `whose`), `ui/src/shaped.ts` (the requests), and `views/shaping.tsx`
  (drawn inside the column menu, frameless; the form a column is added by, `AddColumn`, is drawn as the side panel's
  menus are since card 884, below). Every open page follows `collection.fields` and
  re-reads rows, since renaming an option or removing a column emits no per-row event.
  `columned.mjs` checks it.

- **The form a column is added by is in the client's look of today** (card 884; the owner, 2026-12-03: "this probably
  needs to be reviewed and revised to match current styling"): its panel drawn as the side panel's menus are (`.row-menu`:
  ground, edge, corners, shadow), its kinds lines of those menus (as tall, as far in, their icons in the same grey); every
  field and select in it, the column's name among them, the client's one field (`input` and `select` of `style.css`, card
  854), at one inset of 8 px from the panel's edges and one width; Opens and Does of a button the client's segmented
  control (`.pills`); every label and hint one size in the faint grey; Add column the client's primary, over a rule at the
  foot. In `shaping.css` (`.colform`) and `buttons.css` (`.buttonform`, which a button's column menu draws too).
  `colformlook.mjs` checks it against the client's own, put beside it for the measure.

## The colours of a choice's options

- Each option of a choice is drawn in a colour, as Notion's option colours: one of ten named
  colours (`typed::hues::HUES`, `ui/src/hues.ts`: default, grey, brown, orange, yellow, green,
  blue, purple, pink, red), each a token of the theme's stepped for dark and light
  (`--hue-<name>` in `hues.css`, from the chart palette's `--chart-<n>` with grey and default the
  page's quiet ones and a brown of its own). One may be orange: it is the person's choice.
- Kept on the field: `colours` as the declaration says them (`colours: { failed: red }`,
  `typed::hues::declared`, of a choice and options it offers only), and `colours_chosen` as
  somebody chose them, which stands over `colours` and is carried when the table is declared
  again (`chosen::given_back`, with a chosen icon and label). Both are left out of the field
  where empty, so a field kept before colours reads unchanged and needed no table step. An option
  neither says a colour of is drawn in the one its word comes to (`pills.ts`), as before.
- Chosen through the column route (`PATCH …/fields/<field>` with `{"colours": {"failed": "red"}}`,
  `null` letting one go back to as declared; `Change::Colours`, `collection.fields` with `did:
  coloured`), by whoever holds `columns`, **of a table not written by hand too**: a colour gives
  nothing. A renamed option keeps its colour (`hues::renamed`).
- A pipeline's contract says them of a choice (`colours = { passed = "green", failed = "red" }`),
  checked as it is set and declared with its table (`settings::fills::declared`);
  `examples/insights` gives `failed` red and `passed` and `up` green.
- Client: a chip is drawn by its field (`Tag` with `field`, `chipClass`) in the table, a list, a
  gallery, a board's column heads and its cards, a band's head and a filter's chips; a row's form
  marks the chosen option's colour at its select's edge (`hue-said`). The colours are chosen from
  the column's Options (the menu's, and Edit properties in the Tools panel; offered for a choice of
  a kept table too, with nothing else of what changes its columns) and from beside each option of
  a cell's dropdown (`Select`'s `onHue`; each option is named by its word alone, `aria-label`, its tick
  and its colour's button no part of its name): the button with its swatch (`HueOpen`) shows the colours
  in the list's place (`HuePick`, in `views/huepick.tsx`), so nothing more floats over what
  already floats. Where the table declares a colour of an option and somebody chose another, the
  colours begin with **As declared** (card 818), with the declared colour's swatch, which sends
  `null` and draws it as declared again (`declaredUnder` in `hues.ts`); it is not offered where
  nothing is declared or the chosen colour is the declared one. A chart coloured by a choice draws each option's points and legend in its colour
  (`hues` of a choice's `Column`, a `Series`' `hue`, `toneOf`), the palette's in order where none
  is said. `hued.mjs` checks it.

## What a column and a choice's options mean

- A column may say what it is for, and of a choice each option what it means and a longer name
  than its word (card 999: a lane's `c` that is processors 16–23). Kept on the field as its colours
  are, flat among its keys (`typed::described::Described`, flattened into `Field`): `description`,
  `descriptions` and `labels` as declared (`collection.ensure`'s `description: "…"`,
  `descriptions: { c: "…" }`, `labels: { c: "Lane C" }`, of options a choice offers only, words at
  most 500 and 80 letters), and `description_chosen`, `descriptions_chosen`, `labels_chosen` as
  somebody chose, which stand over them and are carried when the table is declared again
  (`described::given_back`, beside `chosen::given_back`). A chosen one that is empty says none
  where the declaration says one; `null` lets it go. All are left out where empty, so a field kept
  before reads unchanged and needed no table step. The row keeps the option's word: filters,
  pipelines and rows are unchanged.
- A column may also say, as declared only (card 1092, kept the same way and left out where empty):
  `label`, the heading it is called by where its name is a word a person does not say (`heading` of
  `ui/src/table.ts`: what somebody called it, else this, else its name), at most 80 letters;
  `shown_if: { on: [every] }`, that a row's form shows it only where each field named holds one of
  the words given (`ui/src/shownif.ts`; a field whose value is said is shown still, every column is
  a column of the table still, and nothing is held to it); and `offers: blueprints`, that whoever
  fills it is offered the project's own blueprints beside the words it suggests (`useOffered` in
  `views/table.tsx`, from `blueprintsheld.ts`). A form's field has its description as its tip, and a
  choice's options their labels. A type saved from the table keeps all three (`described::written`).
- Chosen through the column route (`PATCH …/fields/<field>` with any of `description`,
  `descriptions`, `labels`; `Change::Described`, `collection.fields` with `did: described`) by
  whoever holds `columns`, of a declared and a kept table too, as a colour is: it gives nothing.
  `mw table column … --description <words> --describe c=<words> --option-label c=<words>`.
  A renamed option keeps what is said of it (`described::renamed`); Save as type writes what is
  chosen over what is declared (`described::written`).
- A pipeline's contract says them of a field (`description = "…"`, `descriptions = { c = "…" }`,
  `labels = { … }`), checked as it is set and declared with its table (`Filled::said`, in
  `settings::fills::declared` and a file's `sources::actions::declared`).
- Client (`ui/src/described.ts`): the head's tooltip is the column's description, as Notion shows a
  property's on hovering its name, drawn over the head and never over its rows (card 1461, `views/headtip.tsx`; the
  browser's own `title` tip sat over the first row), and heard as the head's description, and its menu has it under the name (`views/describing.tsx`,
  `ColumnDescription`: a box for whoever may change its columns, `describedBy`; words for anybody
  else). An option opened from beside it in the column's Options (`HueOpen`) shows its longer name
  and meaning over its colours (`OptionAbout`). A chip (`Tag` with `field`) says the option's longer
  name and meaning hovered (`optionTitle`) wherever it is drawn: a cell, a card, a band's head, a
  filter's chips; a cell's dropdown and a filter's list of values put the longer name beside the
  word, and a band's head too; a chart coloured by the choice says it after the value in the legend
  and hovered (`about` and `labels` of a choice's `Column`, a `Series`' `about` and `label`); a
  form's question says the column's description where the form says no help of its own, each option
  with its longer name and the chosen one's meaning under it (`forms::read`). `described.mjs` checks it.

## Comments on records and documents

- What is said on a record is a comment; what happened to it is its history. The daemon keeps
  one thing, the history, and a comment is a history line that is something said (`comments` in
  `ui/src/journey.ts`, with `happened` for the rest; every line is in exactly one).
- **Each line is drawn with whoever it is of**: their picture beside their name, the same face
  as in a channel, both one button that opens where they are read about (`readAbout`: the Tools
  panel beside the showing channel, else the drawer). Before what happened, the picture alone.
  Who that is is one function (`speakerOf` in `ui/src/journey.ts`, with cases): who said or
  asked it, the factory's bot where a blueprint's step did, an agent by name, nothing pressable
  for an unknown name. An asker that is a record (an A/B test asking on its card, `recordOf`) is
  drawn as the bot speaking for it, with the record named after and pressable. The picture's
  letters come from CSS (`data-letters`), so copied text is just the words.
- **A document's comments are in its drawer**, opened by the gear at the end of its top row as a
  topic's is (*A page's top row* in client-panels.md; `DocDrawer` in `ui/src/views/doctools.tsx`,
  over `ui/src/doctools.ts` with cases, in the `file` tab). Three tabs in a topic's order: Details
  (path, library, size, last change and by whom, public mark, comment count, link to history, and
  what can be done with the file); Comments (every comment, oldest first, each on words saying
  what it is on and whether those words are still there, with the line to add one; the tab says
  how many); History (as `Lines` draws it).
- Which tab shows and which mark's comments are open are kept by the document's tab (`useKept`);
  the drawer is the shared one, kept by the tab it was opened beside as any drawer is, widened by
  its edge, and the screen on a phone. Anything that asks for a document's comments by name (the
  mark on its line in the library, the `comments` hint of an address, a block's Comment) opens it
  on Comments with the keyboard in the input.
- Which record a file is, is one function of the project's tables as read (`documentAt` in
  `ui/src/library.ts`, with cases): the first listed library whose folder holds the file,
  matching the daemon (`Collections::document_at`). A file that is no document gets none of
  this. What is being typed is kept in the store under the record (`say:<record>`).
  `library.mjs` checks the drawer.
- **A record's Comments are drawn by thread**, as Notion keeps a discussion (`SaidPanel` in
  `ui/src/views/journey.tsx`, over `threadsOf` and `folded` in `ui/src/threads.ts`, with cases):
  each comment that answers nothing, then the replies whose chain begins with it, flat and oldest
  first, ruled at the left (`.comment-replies`), each saying `replied`. Past three (`SHOWN`) the
  earlier replies fold behind `N more replies` (`moreCalled`), so that the newest stay in view; a
  thread holding the comment a line of the inbox opened at is unfolded. Where the form hands
  `reply` (a card's to whoever may change it, a row's always), Reply sits under each thread and
  opens a box of its own (`ReplyBox` in `views/replybox.tsx`: `TagBox` with the record's `among`,
  given the keyboard, Ctrl and Enter to send, Escape to put it away, draft kept as
  `reply:<record>:<comment>`), which says what it writes as a reply to the thread's first comment
  (`api.say` with `parent`). No line of the panel is an `li` but a comment's, so a check counting
  `.talked-panel li` counts comments. Checked by `ui/scripts/cardtalk.mjs`.
- A thing with no client page of its own (a mockup, whose page is its author's scripts) has
  comments in the drawer before its history (`Commented`); nothing is drawn into a mockup's
  page. A new place that shows what was said on a record uses one of these, and says Comment and
  Comments. A card's drawer keeps its own words and is where the `public` mark is offered; a
  document's comments offer none.

## Comments on a document's words

- A comment may be on a few words, and **nothing of it is kept in the file**, which other
  programs write. What it is about is kept with the comment (`anchor` of `record.commented`,
  checked and bounded where written, `kernel::anchor`; `Records::comment_on`) and found again by
  searching the current text (`found` in `ui/src/anchors.ts`: the words with context under the
  same headings, then the words under the same headings, then anywhere, else not found; cases in
  `ui/src/anchorcases.json`).
- The block editor and the source read a document as the same blocks of plain text
  (`blocksOfDoc` in `write/selected.ts`, `blocksOfMarkdown`), each character mapped to its
  source position, so marks are placed there and no position is ever stored.
- A comment whose words are not found is listed in the Comments tab saying what it was about,
  never dropped (`saidOn` in `ui/src/anchored.ts`). The published page draws no marks; every
  comment is listed in the panel.
- A mark's comments open beside the text, at the words' height (`marginOf`), and at the head of
  the panel's Comments tab only where the page cannot make room (`aside` of `useThreads`). The
  page makes room (`roomy`, `margined` in `write/writer.tsx`): where the centred column leaves
  too little to its right, it shifts right as far as leaves `--room` (checked against `ROOM`)
  and narrows only as needed. **It does so before anything is pressed**, as long as the document
  has comments on words, so a pressed mark stays under the pointer and closing a card moves
  nothing. The open mark is drawn as open in both editors.
- Finding is the client's alone; if the daemon ever needs it, it is written there against the
  same cases. Code that changes a document's text needs nothing for comments: they follow the
  words. `selected.mjs` checks it.

## Block handles

- Each top-level block of a document written as blocks has a handle (`ui/src/write/handle.ts`;
  decisions in `write/handled.ts`, with cases: which block the pointer is at, where a carried
  block lands, what Turn into keeps, which menu lines, how a block comment begins).
- Hovered, a block shows a `+` and a grip in the margin to its left. They float in the editor's
  scroll box and are not part of the document, so nothing moves as they appear or as the pointer
  crosses to them; they exist hidden before anything is pressed. A narrow margin shows only the
  grip; one with no room shows neither.
- `+` adds an empty line below with the `/` menu open. The `/` menu (`blockMenu` in
  `write/prosemirror.ts`) has one line chosen and lit, which the arrows, Home and End move and the
  pointer moves as it goes over a line (not as the list scrolls under it), as the side panel's menus
  do; the line the keys choose is always shown whole, the menu scrolled only as far as that takes; its
  lines end their words in an ellipsis and it never scrolls sideways (card 841, `slashmenu.mjs`).
  It, and the pages `[[` offers, are put where the line they open at has room (card 1216, `write/atcaret.ts`): under
  the line where they fit, over it where they do not, and where they fit on neither side, on the side with more room,
  held to that room and scrolling inside themselves; the room is what shows of the window (under its fixed bar) and of
  whatever scrolls the editor, and the page never scrolls to make it. `offeredAt` (`mentions.ts`) decides, as it does
  for the composer's lists and a comment box's (`Floating`). `caretmenu.mjs`.
  Dragging the grip (pointer events, so
  touch works) moves the block: it fades, a line shows where it lands, Escape cancels.
- Pressing the grip (or Enter) opens the client's `RowMenu` (through `writer.tsx`): Turn into
  (the `/` menu's text blocks, current one marked), Duplicate, Move up and Move down where
  possible, Comment where the document takes comments (starts a comment in the side panel that
  names the block by its first words), and Delete.
  Ctrl+/ opens the same menu for the block with the cursor; Escape returns focus to the grip,
  then the text.
- Turn into loses no words: a multi-line block turned into a one-line kind becomes one block per
  line; lists keep their items. Every action is a normal document edit, undone and saved like
  typing; no route or event of its own. Typing hides the handle until the pointer moves. On a
  phone the page keeps room on the left for a finger-sized grip for the cursor's block, and
  there is no `+`.
- A comment belongs to the document, not the block; naming the block in its words is the only
  tie. `handled.mjs` checks it.
- A block of a section's, a column's or a card's words (a typed layout block, card 1221) has a handle
  too, beside itself (between the columns, inside a section's padding): it is moved into and out of
  sections and columns (`write/laidmoves.ts`, with cases: every place a block may go in the order they
  are read, the step Move up and Move down take, the move as one change). Carried, the line shows where
  it would go, inside the section or column, with no outline round it (the owner's word); the margin left of
  the page's words always points at a block of the page, unless the pointer is on its way from a block
  of a section to that block's grip, so a whole section or columns is carried from the margin. Move up
  and Move down step through the same places, into a section from beside it and out of it at either
  end; the last block taken out of a part leaves an empty line there (`&nbsp;` in its text, as a
  document keeps one). A page's article, in the flow of its page with no margin of its own, has its
  handle in the page's margin (the grip alone where only it fits, touching the words); on a phone a
  page that may be written keeps room at its left for the grip. Nothing is shown in what cannot be
  written. `laidmoved.mjs` checks it.

## Comment counts

- How many comments each record of a table has is one request per table (`GET
  /api/collections/{project}/{name}/commented`, `Records::commented`, `studio::commented`): one
  statement over the histories, limited to that table's records' lines (which sit together
  because a table's record ids share a prefix; ownership is still checked by
  `Collection::owns`). Nothing is stored for it, so copies and moves need nothing. It is visible
  only to whoever may read the table's records (`crates/api/tests/suite/commented.rs`). A list
  never fetches each record's history to count.
- The client reads it once per list and again when a history line that is something said is
  written for one of the table's records (`useCommented`, `commentedOn` in
  `ui/src/commented.ts`): on `collection.history`, emitted in the write that keeps the line,
  never on `record.commented`, which arrives first. A count has no ids, so it is re-read, never
  incremented, and of two readings in flight the last requested wins (`Latest`).
- The comment mark has its own room in every line and is only hidden where there are none, so
  nothing moves when it appears; without a pointer (`hover: none`) every mark is shown.

## What somebody may ask, shown by area

- What a person or agent may ask of the factory is shown by area (`ui/src/holds.ts`,
  `views/holds.tsx`): a line per area, what is held there in words, and what is not held. The
  areas and their actions are the daemon's (`kernel::principal::areas`, from the one list every
  scope is checked against, sent as `scopes` of `/api/meta`); the client lists none itself. A
  new scope is a line of `kernel::principal::SCOPES` and appears with nothing else done.
- For an agent that is a row of a fleet (found by what the fleet calls it, `rowOf`), a changed
  line writes the whole list into the row's `holds`, and the fleet follows the row; the page
  never changes such an agent's slot directly.
- An agent in no row (added by hand) is changed there too, by whoever may change agents
  (`mayChange`), sending only what it is to hold (`PATCH /api/agents/{name}`, `Agents::give`): a
  stopped agent stays stopped. Nobody gives what they do not hold (the one check in
  `Agents::ensure`).
- A changed agent holds the new list from its next request, even mid-turn: its credential is
  replaced, and its program reads the current one from its file on each request (`TOKEN_FILE`),
  never caching it.
- The sentence under the table says how it is changed and by whom (`saidApart`), and never names
  a flag without what follows it.
