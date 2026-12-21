<!-- public -->

# A library

A library is a project's documents: the Markdown files of one folder,
listed, written in, commented on, searched, and read as pages. It is a
table like a board, but its records are not kept in a database or in
files the factory made. They are the files already in the folder.

A library is also a wiki in the factory's one tree of pages: its folders
and documents are the pages under it, each document still the file it is.
[Pages](pages.md#a-projects-library-documents-as-pages) says how.

## Making a library

```sh
mw apply std/docs --project shop                       # the folder `docs`
mw apply std/docs --project shop --param folder=notes  # another folder
mw apply std/docs --project shop --param folder=.      # the whole project
mw apply std/docs --project shop --param fields_kept=beside  # tags kept beside the files
```

The project then has **Docs** beside its board in the side panel.

A project added by hand gets `std/docs` applied for it, unless its
library was turned off (`--without docs`, or the switch in the dialog
that adds a project). Any other project has no library until you apply
it. Stopping the instance does not touch any file.

`std/docs` is a few lines around the action `collection.ensure`, which
a blueprint of your own decides as it is:

```js
{ key: "handbook", do: "collection.ensure", with: {
  name: "handbook",
  store: "documents",          // the Markdown files of a folder, as they are
  at: "handbook",              // the folder; unless said, the one named like the table
  fields: {
    title: { type: "text", required: true },
    body: { type: "text" },
    path: { type: "text" },
    owner: { type: "actor" },
  },
  history: {
    "record.created": "{actor} wrote it",
    "record.updated": "{actor} changed its {changed}",
    "record.commented": "{actor} said: {body}",
    "record.removed": "{actor} took it away",
  },
} }
```

## What a document is

- **Any file ending in `.md`**, in the folder or in any folder under it.
  Folders that are never listed (`target`, `node_modules`, `.git` and the
  like) are skipped, and a link that leads out of the folder is not
  followed.
- **Its title** is the heading it begins with (`# Installing it`). HTML
  comments before it, each on lines of its own (`<!-- public -->`, or a
  `<!-- … -->` of several lines), are passed over: a guide that begins
  with one is called by the heading after it. A file with no heading at
  the top is called by its file name.
- **Its body** is the rest of the file.
- **Its `path`** is where it is in the library: `guides/install.md`.
- **Any other field its table declares** (`tags`, in `std/docs`) is kept
  in a settings block at the top of the file: between two lines of three
  dashes, one field per line.

  ```markdown
  ---
  tags: ["how-to", "first steps"]
  ---

  # Installing it
  ```

  A document has the block only when something is in it. Lines in the
  block that are not fields of the table are left exactly as they are,
  and so is a line that already says what the document now says. The
  block is read leniently: `tags: [how-to, first steps]` is the same
  list.
- **Or beside the file**, where the library says so: `fields_kept: "beside"`
  on its `collection.ensure`, `--param fields_kept=beside` of `std/docs`.
  Its fields are then kept in the factory's own data, a row for each
  document that has any, by its id, and nothing is written into a file
  for them: a repository's documents look on its host's pages as they
  always did. A file that has a block still has it read, and a field its
  block says is written there (the block stands over what is kept beside
  it). A library switches by being declared again so (`mw apply std/docs
  --project shop --param fields_kept=beside`): no file is written by
  that, and a field a file's block says stays there. Switched back to
  `file`, what was kept beside the files is no longer read, and is there
  again if it is switched to `beside` once more.
- **Whether it is public** (the `public` field of `std/docs`, which says
  what `std/site` writes out) is the file's either way: `public: true` in
  its block, or a first line `<!-- public -->`, which a repository's page
  of the file does not show. Turned on, a file with no block is given that
  line, and turned off it loses it; nothing else of the file is written.

Nothing is added to a file to make it a document. A file written in an
editor, by an agent, or arriving with a change to the project is in the
library the next time the folder is read.

## A document's id

A document's id is where it is: `<project>-<library>:<path>`, with the
path's `.md` dropped and `:` between its parts. `guides/install.md` in
Shop's `docs` library is `shop-docs:guides:install`. So it is the same
document on every device with the same files, and after a restart.

**Move it through the factory.** `mw page move shop-docs:guides:install
--under shop-docs:howto` (or a drag in the Pages panel) moves its file,
and what was said on it and the links to it go with it to its new id. A
file moved by another program is a different document: what was said on
it, and what its library kept beside its file, stay with the old id, and
a file given back there has them again. You cannot change a document's
`path` field.

## Writing and changing documents

In the client, the library's page lists the documents by folder. A
document opens as a page ([pages.md](pages.md)): written in place, its
Markdown under **Source**, and the page it would be published as under
**Preview as published** in its Details. **New** makes a file named after its
title, in the folder you choose, with the title as its heading. A
document with comments has a comment mark at the end of its line saying
how many; the mark opens the document with its comments showing (see
[Comments and history](#comments-and-history)). **Aa** at the head of a
document is how it reads for you (its text's size, Standard or Wide, and
light or dark), kept with your account, as on any page.

From a blueprint or the terminal, a document is a record like any other:

```sh
mw record add shop docs title="Release notes" path=guides/releases
mw record set shop-docs:guides:releases tags=news,first
mw page discussion shop-docs:guides:releases on
mw record comment shop-docs:guides:releases "Is this the place for 0.2?"
mw record show shop-docs:guides:releases
mw record remove shop-docs:guides:releases
```

`record.add` names the file after the title when no `path` is given, and
never writes over a document that is already there.

## Pictures and other files

A library holds more than its documents: any file in its folder is part
of it, and the library's page lists each folder's other files under its
documents, with how large each is. (A library that is the whole project,
`folder=.`, lists only the files that are with its documents: in a
folder that holds one, or in the folder beside one.) Pictures and files
come in the way they do in a channel, by pasting or dropping them, and
are kept as plain files that any other program reads too.

### Pasted or dropped into a document

A picture or any other file pasted or dropped into a document, written
in place or in its **Source**, is kept **beside the document, in a folder
named as the document is** without its `.md`, and written in the text
where the caret was, each on a line of its own:

```markdown
# Installing it

![](install/map-of-the-floor.png)
[wiring.pdf](install/wiring.pdf)
```

That is what `guides/install.md` is given: its files go in
`guides/install/`, the folder is made the first time, and the document
names each from where it is, as Markdown names a file beside it. So the
pages the library is read as, the pages it is written out as, an editor
elsewhere and an agent reading the folder all find them. A picture is
written as a picture and drawn where it is, in the document and in
**Preview as published** alike; anything else is a link by its name, which opens the file.
Several can be pasted or dropped at once.

- **What is taken.** Anything a channel takes. A PNG, JPEG, GIF, WebP,
  AVIF or SVG is a picture; an SVG with script in it is kept as a file
  and linked, never drawn. A picture copied from a program in a kind no
  browser shows (a BMP or TIFF from the clipboard) is made a PNG as it is
  pasted. Anything else (a PDF, a video, a sound, an archive, a drawing
  program's own file) is kept as it is.
- **What it is called.** The name it came with, made safe to keep on any
  system and to write in an address: spaces and the letters a system or
  Markdown would take for something else (`<>:"|?*()[]{}#%`) become `-`,
  no dot or dash is left at either end, a name a Windows device has
  (`CON`, `NUL`) is given `-file`, and the ending is written small. A
  picture pasted with no name of its own is called by when it was pasted
  (`pasted-20261129-091634.png`). Where the name is taken in the folder,
  the next number goes before the ending (`map-2.png`): nothing is ever
  written over.
- **How large.** At most 32 MB a file, which the daemon says
  (`most_file_bytes` of `/api/meta`). A larger one is refused before
  anything is sent, saying how large it is and what the most is. While a
  large one is on its way, a line at the foot of the page says how much
  of it has gone. Files are sent one at a time.

The same is one request for any client or script, which writes the file
and says so (`project.file.changed`, with who brought it) in one step:

```sh
curl -X POST --data-binary @map.png -H 'content-type: image/png' \
  "http://127.0.0.1:7700/api/projects/shop/files?folder=docs/guides/install&name=map.png"
```

The answer says where it went (`path`), what it is called, how large it
is, and how a page shows it (`shown`: `picture`, `video`, `sound`, `pdf`
or `file`).

### Dropped on a folder

Files dropped on a folder in the library's page go in that folder, and
are listed there at once; dropped elsewhere on the page they go in the
folder being looked at, and dropped on the library's line in the side
panel, in the library's own folder. They are named the same way.

### A file opens as itself

Pressing a file in the library, or a picture in a document, opens it in
its own tab:

- **A picture** fitted to the room it has, with **100%** to see it as
  large as it is, **−** and **+** between, and how large it is in pixels.
  **Previous** and **Next** (or the arrow keys) step through the pictures
  of its folder in the order of their names; `0` fits it again, `1` is
  100%, and a double press goes between the two.
- **A PDF** in the browser's own viewer.
- **A video or a sound** in the browser's own player, which can start
  anywhere in it.
- **A 3D model** (`.glb`, `.gltf`, `.obj`, `.stl`) drawn, to be looked at
  from any side: drag to turn it, the wheel (or a pinch) to come nearer,
  and drag with the right button (or two fingers) to move it. **Reset
  view** (or `0`) sees it again from where it was first seen, **Fit** fits
  the whole of it to the room it has from where it is seen now, and
  **Floor** shows or hides the floor under it. A line says how large it is
  along its own axes and how many triangles it has
  (`2 × 1 × 0.5 m · 12 triangles`): a glTF is in metres by its standard,
  and an OBJ or an STL, which say nothing of their units, in units. It is
  drawn among the page's own colours, dark or light, in a light set that
  takes no side. A `.gltf` reads its buffers and pictures from beside it, by
  the addresses it names them by (`ship.bin`, `textures/hull.png`), as a
  document names its files; one that names a file at an address elsewhere,
  or one that is not there, is not drawn, and says which. Compressed glTF
  (Draco, meshopt, KTX2) is drawn too, decoded by decoders that are part
  of the client. An OBJ is drawn in one grey: its materials file is not
  read. An STL stands on its Z, as a model to be printed does. A model that
  cannot be read says why, and one this browser cannot draw (no WebGL 2)
  says so; each offers **Download**.
- **Anything else** by its name and size, with **Download**.

A file open this way that another program saves over (a model exported
again from a 3D program over the one in the library's folder, a picture
saved again from a drawing program) is read and drawn again where it is,
with nothing reloaded: a model seen from where it was turned, zoomed and
moved to, a picture at the zoom it had, a video or a sound from where it
was played to. So is a glTF when a file beside it that it reads (its
buffer, a picture of it) is saved again, and a picture's tile in a
gallery. A large file that a program is still writing is drawn once it is
whole: the daemon says how large a file is each time it changes, and what
was read is drawn only where it is that large. A model or a picture that
cannot be read as it is now stays drawn as it was, with why over it, until
it is saved again. One that is deleted, moved or renamed says so in its
place, and is shown again if it comes back. Only files in a library's
folder (or a project's mockups) are followed as they change; any other is
read again when the project's files are next looked over.

A text file opens to be read as before. Nothing a file holds runs on the
page, and nothing is fetched from anywhere but the daemon: each is handed
over as what its name says it is, told not to be guessed at, and (but for
a PDF, which the browser's viewer opens apart from the page) sandboxed.

### Galleries

A folder with pictures or 3D models has **Gallery** under its files. It
opens the folder by itself, with **Files** and **Gallery** at its head: the
gallery is every picture of the folder as a large thumbnail and every model
as a tile with its name and what kind of model it is, by name, and pressing
one opens it over the page as large as it can be, with the same ways to
look at it and to step to the others. A model's tile is a mark, never a
drawing of it: nothing is drawn of a model until it is opened. Its folder's name at the head of
its files opens the folder by itself the same way, and **Every folder**
goes back to the whole library.

A document that uses pictures has **Pictures** at its head, with how many:
the same gallery, of the pictures it uses, in the order it uses them.

Thumbnails are the pictures themselves drawn small by the browser, so a
folder of very large pictures fetches each whole as it comes into view;
nothing is made smaller on the daemon.

What draws a model (three.js and its loaders) is a part of the client of
its own, fetched from the daemon the first time a model is opened, so a
page that opens none never loads it.

### Kept private with the library

Everything brought into a library is in its folder, so a library kept
private (`reads`, below) keeps its pictures and files private too: they
are read only by whoever reads its documents, and by nobody else in any
way, as listed files, as files read, as the pictures of its pages, by
searching, in what is said as they are written, or from behind the wall
of an agent working in the project. Nobody who may not read the library
can put a file in it either.

## A page that runs, among the words

A link to an `.html` file of the project, on a line of its own, has the
page run there, as the factory serves it: `[The simulator](../web/index.html)`
under a write-up shows the simulator itself, with a bar over it and a
foot to make it taller by, and the same link in a sentence opens it in a
tab. The line stays the link, its words the page's caption over it:
pressed, it opens the page run in a tab of its own, as the bar's **Open
in a tab** does, and with Ctrl or ⌘ in a tab of the browser's own. A link
to the page by its address (`/shop/run/web/index.html`) is the same. What
a page may reach, and the rest, is in
[Mockups](mockups.md#any-page-of-a-project).

## Other views of a library

The library's page lists documents by folder. Anyone who reads it can
save other views of the same documents beside that, one tab each, as on a
board: a table (a row per document, its fields edited in their cells), a
gallery, or a calendar (by the day each was made, or by a date field the
library declares). A list, the library's own among them, can be
gathered by its tags from **Layout**: a band for each tag, a document
with two tags in both, as Notion gathers by a multi-select, and those
with none under a band of their own. Any view can be filtered to some
tags (**Filter**, under the view's tabs), as any table's view is. A saved view belongs to the
library, so the next person to open the page has it too; which view you
are looking at is kept in your browser. The same holds for any table a
blueprint declares, and for a project's mockups.

### Opening a row into what names it

In a table or a list, a row can be opened into the records of other
tables that name it. For example, a document of `quarters` whose settings
say `year: life-years:2026` is listed under 2026 in the table of years,
and opens in turn into the months that name it.

Nothing needs declaring for this but the fields that name another record
(`year: { type: record, of: years }`). It goes as deep as records name
each other. A field may name several records
(`spans: { type: records, of: years }`, written
`spans: ["life-years:2025", "life-years:2026"]` in a document's
settings); such a record is listed under each of them.

Under an opened row, **+ New** writes a record that names it: a quarter
of that year, which is a file placed where its title says.

`examples/period-notes/period-notes.js` lays out a person's notes this
way: years, quarters, months, weeks and days, a library each
(`mw blueprint load examples/period-notes/period-notes.js`, then `mw
apply period-notes --project life`).

### One tree in the side panel

Tables that name one another are one line of their project in the side
panel, as Notion shows sub-pages: the five tables of notes by period are
**Notes**, which unfolds into the years, a year into the quarters that
name it, and so on down to the days. A table is drawn under the table
its first field that names records (`record` or `records`) names, so
any tables linked that way are a tree: projects, their milestones and
those milestones' tasks the same as periods. The line is called by the
folder its tables keep their files in together (`notes/years`,
`notes/days`: Notes), or else by its top table, and can be renamed like
any line of the side panel. Its name opens the top table; **Tables**,
at the end of the tree, opens each of the others.

Each line's name opens the record: a document as its file. The `+` at a
line's end writes a record under it that names it, as **+ New** does
under an opened row: a week under a month. Nothing moves on disk for any
of it; each table keeps its own folder.

### Relations on a document

A field that names a record is a relation. Wherever it is shown, it says
what it names by its title and opens it when pressed; wherever it is
changed, it is chosen from that table by typing some of the title, not
by writing an id. At the top of Details in a document's drawer (and over
its text where it is peeked at in the drawer) are its properties: the fields its library declares, a day's **Week** among
them, each a row of its name and its value, as Notion has a page's. One
that says nothing says **Empty**. Pressing a value changes it there:
**Public** is a switch, **Tags** are chosen from the tags the library's
documents have, or a new one is typed in, a choice from its options, a
text or a number is written in place and a day picked. Choosing another
week writes `week: "life-weeks:2026-w47"` into the file's settings (or
beside the file, where the library keeps its fields there), and the day
is under that week from then on. A property cannot be changed while the
document has unsaved changes, nor by somebody who may not change the
document, and it says why when pointed at.

A library kept private keeps its records out of the tree too: whoever
may not read the days sees the tree end at the weeks.

## The newest, pinned

A library (or any table) with a date field can have its newest row pinned
at the top of Resources: **Pin the newest** in the Pin group of its
Settings (the gear at the end of its head), one line for each date it has where it
has more than one. The pin is drawn with that row's title and opens it,
and as a later row is added (tomorrow's daily note, written by you, a
blueprint or an agent) the line is that row at once, with nothing pinned
again: one pin serves every day, and the same of weeks or months by
theirs. A row that says no date is never the newest. The pin is yours
alone, kept with your other pins, and shows nothing of a table you may no
longer read. **Unpin the newest**, in the same place, takes it away.

## Kept private

A library may say who reads it, with `reads: private:journal` on its
`collection.ensure`. Its
documents are then read only by whoever holds that scope: the factory's
owner, who holds every scope, and anyone given it. Someone who may only
read the project cannot read them in any way: not in the library, not as
files in its folder, not as pages, not by searching, and not from behind
the wall of an agent working in the project. To let an agent read them, give it
the scope in its row (`holds`), or with `scopes` when it is added.

This does not hide them from anything that reads the disk as the user
who runs the daemon: a program started with no wall, or a command a blueprint
runs.

## Comments and history

Writing, changing and removing a document through the factory, and
anything said on it, each add a line to its history, worded by
what declared the library (its `history`), as a card's is. That includes saving in the client's editor:
the change is the document's, and whoever saved it is named.

**Changes made by another program are not history lines**, because
nobody saw who made them. The change is in the library at once and the
search finds it; whatever keeps the project's history (git, for example)
has the rest.

### A document's page

In the client, a document opens as a page of a wiki does. Its top row has
where it is at the left (its project, each folder, and its name) and how
saving stands beside that; at the right, **Pictures** where it has any,
**Share** where its library marks documents public, **Source**, then
**Aa** (how it is read), its address, its pin, and the gear.

It is written in place, always: there is no mode to choose and nothing
to press to keep it. What is typed is saved a second after typing stops,
at once on Ctrl and S, and as the page is left for another or the window
is closed; the top row says **Not saved** where a save failed (it is
tried again by the next typing or Ctrl and S), and nothing otherwise.
**Source** shows the Markdown as the file says it, written in and saved
the same way; pressed again, it is the page again.

The gear opens the drawer beside the page, with three tabs:

- **Details**: first its properties (its title, then the fields its
  library declares), how a site draws it (**Page**), then its
  **Discussion**: a document is a page, whose
  discussion is off until it is switched on here (or with `mw page
  discussion <document> on`); until then nothing is said on it as a whole,
  and what is said on a few of its words is taken as always. Then what the
  document is: where it is, its library, its size,
  when it was changed and by whom, whether it is marked public, and how
  many comments it has. Under that, what can be done with it:
  **Preview as published** (the page it would be published as, until
  **Preview** at the top row is pressed again), **Duplicate**,
  **Export as Markdown**, **Copy path**, **Copy link**, the project's
  activity and measurements, and **Delete this file…**.
- **Comments**: every comment, with who said it, when, and the words,
  newest last. While its discussion is on, a box (*Say something on this
  page*) sends one with **Post**, or Ctrl and Enter. A comment marked public says so here, as its
  history line does. The page cannot mark a comment public; to post a
  public one, use the terminal or a blueprint
  (`mw record comment <document> --public <words...>`). The comments are
  the history lines that are something said. The tab says how many.
- **History**: each commit that changed its file, with who made it and
  its first line.

Drag the drawer's edge to widen it. It opens again on the tab you left it
on, and comes back with the document's tab. On a phone it takes the
whole screen.

In the library's list, the mark at the end of a document's line says how
many comments it has, and stays current as comments are made. On a
document with none, the mark shows only while its line is pointed at or
the mark has keyboard focus. Either way it opens the document with its
drawer on its comments and the cursor ready to add one. The counts are
read once for the whole library
(`GET /api/collections/<project>/<library>/commented`), not per document.

### Comments on a few words

A comment can be about a few words of a document. Select words within
one block of a document; when you let go, a small bar with **Comment**
appears over them, and what you then say is about those words.

Other programs write the file too, so nothing of the comment is kept in
it. What the comment is about is kept with the comment, in its history
line (`anchor` beside the words), and sent with its event
(`record.commented`). The anchor holds the quoted words, a few words
either side, and the headings over the block. Each part is checked when
written and has a limit: 400 characters quoted, 40 either side, six
headings. From a terminal:

```sh
mw record comment shop-docs:guides:install --on "the second step" --before "Then run " --under Installing --under "On Linux" Which one is that?
```

The page finds the words again by searching the text as it is now, in
this order (the classic client's `src/anchors.ts`, with its cases):

1. the words with their neighbours, under the same headings;
2. the words alone, under the same headings;
3. the words anywhere, choosing the place whose neighbours are most like
   the kept ones;
4. otherwise, not found.

Found words are marked in the document and its **Source** alike, by colour only:
pointing at a mark moves nothing. Pressing a mark opens its comments,
with a line to add another on the same words, and the mark is drawn as
the open one while they show. They open beside the text, at the height
of the words.

When the page is too narrow for that with its column centred, it makes
room: while the document has comments on its words, its column sits
further left (and narrower only where it must), so a pressed mark already
has its room, stays under the pointer, and nothing moves when the
comments are put away. When even that would leave too narrow a column (a
narrow tab, a phone), they open at the top of **Comments** in the drawer.

Every comment on words is listed in the drawer's **Comments** too, saying
what it is on. A comment whose words are no longer found says what it was
about and that those words are gone. It is never dropped. **Preview as
published** draws no marks: every comment is listed in the drawer, each
saying what it is on.

A Markdown file that belongs to no library is written in place the same,
and its drawer has **Details** alone: nothing is said on it and no
history is kept of it. Which document a file is depends only on where it
is, as above.

Comments are not part of the document's file, and none of them is
written out when the library is written out as pages.

### Records, cards and watching

Because a document is a record, anything that works on records works on
it. A card can name one (a `record` field with `of: docs`), and
`std/watch` reports in a channel what happens to one document, or to all
of them:

```sh
mw apply std/watch --project shop --param collection=docs --param channel=general
```

## Noticing file changes

Every library's folder is watched: the operating system reports changes,
and nothing polls (see [architecture.md](architecture.md), *Being told,
not looking*). When something changes, the project's files are scanned
once, as after a run, and the change is reported as usual
(`project.file.changed`). The search and every open page follow that
event.

When the system cannot watch (its limit on watched folders is used up),
a change is found at the next scan of the project's files: after a run,
or with `mw project scan`.

## Reading a library as pages

The daemon serves every library as web pages:

```
http://127.0.0.1:7700/library/<project>/<library>/
```

- **The front page** is the folder's `README.md` or `index.md` if it has
  one; otherwise a list of what is in it, by folder. Each folder inside
  the library has a front page the same way.
- **The contents are beside every page**: the library's folders and
  documents, with the current page marked. They sit at the page's left
  where there is room, and under it on a phone, with **Contents** at the
  top of the page linking there. They are links and nothing else. A
  folder is shown by its front page's title, or else its name.
- **Order** comes from a list in the head of a folder's front page: its
  documents (by file name, with or without `.md`) and folders (by name,
  with or without a trailing `/`):

  ```
  ---
  order: [install, usage, more/]
  ---
  ```

  The list can also be written one item per line under `order:`, each
  starting with `-`. Anything not in the list comes after it: documents
  first, then folders, each by title. Names in the list that do not exist
  are skipped. A folder with no front page is ordered by title
  throughout, and its contents list follows the same order. The rule is
  one function, `kernel::contents`, with its cases.
- **Each document** is the page that publishing would make of it (the
  same code as **Preview as published**), so `guides/install.md` is at
  `/library/shop/docs/guides/install.md`. Links between documents, and
  pictures beside them, work as written in the files.
- **Nothing in a page runs.** A document may contain anything, so its
  page is sent with a policy that allows no script and fetches nothing
  but pictures from the library.
- **Only for whoever may read the project's records**: someone signed
  in, or a credential that holds `records:read`. None of it is public.
- **Kept inside the folder.** A path containing `..`, a path from the
  top of the disk, and a link in the folder that leads out of it are all
  refused.

In the client, the library's page opens this with **Share**, then
**Read as pages**; a document's page opens its own page with **Share**,
then **Open as a page**. Both menus can copy the address too.

## Writing a library out as pages

The same pages can be written out as plain files, for any web server:

```sh
mw apply std/site --project shop                        # the documents that say they are public
mw apply std/site --project shop --param publish=all    # every document
mw apply std/site --project shop --param to=public      # into `public`, not `site`
```

`std/site` writes the library out once, into a folder of the project
(`site`, unless `to` says another), and again whenever a library file is
added, changed or removed, for as long as it runs. A blueprint of your
own can do the same with one decision, `library.export`.

In the client, **Share** on the library's page has **Write it out as
pages**, which applies `std/site` with nothing said. It is offered to
whoever may start a blueprint. From then on **Share** says where the
library is written and opens the instance that writes it.

### What gets written

- **Only published documents.** A document says it is published in its
  settings block:

  ```
  ---
  public: true
  ---
  ```

  Nothing else of the library appears in the output. `publish: all`
  writes every document. A library made by `std/docs` keeps `public` as
  a field, so it can be set like any other. In the client it is the
  **Public** switch under **Share** on the document's page, which the
  daemon writes into the file. The switch is closed while the page has
  unsaved changes, since it would write the file under them.
- **The files**: `index.html`, the front page; a page per document
  (`guides/install.md` becomes `guides/install.html`); an `index.html` for
  each folder with a written document (its `index.md` or `README.md`, or
  else a list of its contents); the pictures and files those pages use;
  and one style sheet, `page.css`. Each page is the page the daemon
  serves, made by the same code, with the contents beside it in the same
  order (listing only what is written).
- **Every link leads to a file that exists.** Links are written relative
  to the page, so the folder works at any address, under any path, and
  opened straight from disk. A link to an unpublished document, to a
  missing file, to somewhere outside the library, or from the top of an
  address is written as its plain words, and each one is listed in the
  step's output (`left_out`: the page, the link, and why). Links to
  other sites are kept as they are.
- **A picture or file is copied only when a written page uses it**, and
  only if it is a kind that is shown or kept and never run: pictures,
  PDF, and plain data (`txt`, `csv`, `json`, `toml`, `yaml`). An `svg`
  that contains script is left out. A picture on another site is not
  fetched; it is written as its plain words.
- **Nothing in the output runs, and nothing is fetched from elsewhere.**
  Each page says so itself, so a browser holds it to that whatever
  serves it. Raw HTML in a document stays in its page as written, but a
  link or picture written that way is not followed or copied, and script
  written that way does not run.
- **The folder is written whole or not at all.** It is built beside its
  final place and moved there when done, so whatever serves it sees
  either the old pages or the new ones. A page that has not changed
  keeps its old write time.
- **Only an export's own folder is replaced.** An export lists what it
  wrote in the folder (`.exported`). A folder that holds anything not on
  that list is left exactly as it is, and the export fails, naming the
  file: move it out, or choose another folder.
- **Beside the library, inside the project.** The folder is given from
  the top of the project. A folder outside the project, inside the
  library's own folder, or around it is refused. So a library that is
  the whole project (`folder=.`) cannot be written out until it has a
  folder of its own.
- **Who may**: whoever may read the library and write the project's files
  (`records:read` and `projects:write`).

### Putting it on a host

The output is a folder of files and nothing more, so it goes wherever
static files go: copy it to a web server's folder, give it to a service
that serves a folder, or keep it on a branch or repository that one
serves. It works under any path of an address with nothing to configure.
Hosting it is not something the application does. If the folder is
inside a repository and should not be part of its history, add it to
`.gitignore`, or write it into a folder that already is.

When several files change at once (a change to the project bringing
many documents), the library is written out once per file, one after
another. The first does the work; the rest find the folder already as it
would be written and leave it.

## Not built

- Hosting the output, and a list of what would be published before it
  is. See [roadmap.md](roadmap.md), *Publishing*.
- A project's own page template: every page is drawn one way.
- Searching within the output; a site map or a feed.
- A check of the output against names that must not appear in it.
- Following a file moved by another program.
- A library kept anywhere but in a project's files.
- Thumbnails made smaller on the daemon: a gallery fetches each picture
  whole.
- Files larger than 32 MB: each file is read whole into memory as it is
  written and handed over.
- Listing a library without reading every document in it: a very large
  library is read whole each time it is listed.
