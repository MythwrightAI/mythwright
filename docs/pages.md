<!-- public -->

# Pages

A **page** is what is kept: one piece of knowledge with a title, a body
and a summary at its top. A channel is a conversation, and what was said
an hour ago scrolls away. Pages stand under pages, to any depth, as a
wiki's do.

In short:

- **Make one** with **+** in the Pages panel or `mw page make`
  ([Starting one](#starting-one)). Put pages under pages to make a
  [wiki](#wikis-pages-under-a-page).
- **Switch its discussion on** where it is a question or a thread: replies,
  an answer, a status and followers ([Its discussion](#its-discussion)).
- **Write** tables, pictures, diagrams, code, links and sources, boxes,
  layout blocks, tabs and questions to answer, all as text an agent can
  write too.
- **A project's library** is a wiki in the same tree: its Markdown files
  are pages ([A project's library](#a-projects-library-documents-as-pages)).
- **Who may read and write** a page, and what an agent or a block of code
  may do there, is in one place: [Who sees what](#who-sees-what).

## A page and its discussion

A page may have a **discussion**, a forum's kind of talk. Replies stand
under what they answer, one may be marked the answer, and the page has a
status (open until answered or closed) and followers.

*Which database for the shop* and *Why the build is slow* want a
discussion. *How we name branches* is for somebody to look up later, and
needs none.

Use a channel to work something out as it happens. Use a page for what
somebody will look for later.

## Where they are

**Pages** has its own place on the rail, after the channels (Alt and 2).
Its panel lists the pages of the side panel's workspace. A page whose
discussion is answered, closed or standing says so. Pointed at, a wiki's
line names its project.

A closed page is drawn faint where it is. Closed wikis are folded under
**Closed** at the panel's end, which says how many there are. The box at
the panel's head finds a page by its title, its summary's first line, how
it stands or its project.

A page belongs to a workspace or a project, as a channel does. That says
where it is listed and nothing more: [Who sees what](#who-sees-what) says
who may read it.

## Starting one

In the client, **+** at the head of the Pages panel offers **New page** and
**New discussion**. Each makes an Untitled page in the panel's workspace,
the first without a discussion and the second with one. A page's menu in
the panel offers the same, under that page.

From a terminal:

```sh
mw page make "How we name branches" --body "Short, and after the card."
mw page make "Why the build is slow" --body "It takes minutes on every change." --status open
mw page make "Which database for the shop" --project shop --discussion
mw page list
```

- **Where it goes.** With nowhere said, a page is the usual workspace's.
  `--workspace <id>` names another, and `--project <name>` puts it in a
  project. It has to be one you open: somebody who is not in the usual
  workspace says where.
- **How it is named afterwards.** By its title, whatever its capitals, or by
  the id `mw page list` prints (`@-topics-3`).
- **Discussion.** A page has none unless `--discussion` or a status says so;
  a question is a discussion. [Status](#status-answered-closed-opened-again)
  says when to give one.

The factory's first page sets pages up, which takes `admin`: whoever
manages the factory makes it. After that, anybody who may write records
makes pages. Somebody else who tries first is told who can.

## Its discussion

**Switching it.** A page's discussion is switched on or off in its
**Details** (the gear at the end of its top row). From a terminal, use
`mw page discussion <page> on|off`, or `record set <page>
discussion=false`.

While it is off, **Comments** shows the same switch beside a sentence that
says so, to whoever may change the page. Switched on there, Comments become
the discussion at once, with a box to reply. The switch stays in view until
the tab is left. The two switches always show the same.

Somebody who may only read is told the discussion is off, with no switch.

**While it is off:**

- Replies to the page as a whole, marking an answer and following it are
  refused, each in a sentence that says how to switch it on.
- What was said is kept, and comes back as it was when it is switched on.
- Comments on a few of a page's words (*Comments on chosen words*) are the
  page's own, as a document's are, and are taken either way.

**The forum's views** list the pages whose discussion is on:

- `mw page list --discussions` lists them all;
- `--status open` lists what is asked, and `--status answered` what was
  answered;
- `--followed` lists what you follow
  (`GET /api/pages?discussion=on&status=open&followed=true`).

The inbox's Following lists the pages you follow whose discussion is on.

## Wikis: pages under a page

A page may hold pages under it, to any depth. A page with no page above it
is a **wiki**. A page under another keeps everything a page has: its post,
summary, discussion and revisions. It is where its wiki is: a page under a
project's wiki is the project's.

```sh
mw page make "Handbook"
mw page make "Deploying" --under "Handbook"
mw page make "Rolling back" --under "Deploying"
mw page move "Rolling back" --under "Handbook" --before "Deploying"
mw page move "Rolling back" --top
mw page show "Deploying"
```

- `--under` names the page it goes under; `--top` makes it a wiki of its
  own.
- `--before` names a page beside it that it goes before; without it, it
  goes at the end.
- Every page under it moves with it. A page cannot go under itself or under
  a page below it.
- A page moves only among its own project's (or workspace's) pages.
  `mw page move <page> --project P` (or `--workspace W`) gives it, and
  every page under it, to another. It then stands at the end of the pages
  there.

`mw page show` says where a page is and the pages under it. The Pages panel
draws the same tree: a page that holds pages folds. Drag a page under
another, or use **Move to…**.

## A project's library: documents as pages

A project's library is the Markdown files of a folder ([A
library](library.md)). It is a wiki in the same tree. The Pages panel lists
each project's libraries after the wikis of pages: a line a project, by its
name and mark, folded until opened.

- A project with one library has its folders and documents straight under
  its line. One with several has a line for each library.
- A library you may not read has no line, and nor has a project with no
  other library.
- Elsewhere (over a document's title, in links offered, in what links to a
  page, by `mw page list`) a library is named by its project and its name
  (**Shop Docs**), so no two read the same. The project's **Docs** line under Resources
  unfolds into the same pages.

### How a document is a page

- **Its folders and documents are the pages under it**, by name. A folder is
  the page of what is in it, unless a document beside it has its name:
  `howto.md` beside `howto/` is one page, with the folder's documents under
  it. That is also where a document's pasted pictures are kept.
- **A document stays its file, and is drawn as every page is.** It has the
  head, the editor, Contents, margin comments, visuals and drawer a wiki's
  page has. It is written in place by several people at once, and saves a
  second after typing stops. Only its file is written.
- **Its title is its file's heading.** An agent reads, writes and diffs the
  file as always. A file another program writes is the page the next time
  it is read.
- **It has what a file has too:** **Source** at its head (its Markdown,
  written in as a file), **Preview** as published, its pictures, and its file
  in its drawer's Details. Share shows where its library marks documents
  public, and its properties show under its title where its library
  declares any.
- **What it has of a page is kept beside the file**, in the factory's own
  data: its summary, icon, cover, discussion, status, followers, visuals and
  how a site draws it. `mw page icon shop-docs:guides:install 📘` writes
  nothing into `guides/install.md`. A block of settings at the top of the
  file (`icon: 📘`) stands over what is kept, as for any field.
- **Its discussion is off until switched on** (its Details, or `mw page
  discussion shop-docs:guides:install on`). Until then nothing is said on it
  as a whole, by any door; comments on its words are taken as always. Once
  on, it is followed, answered and given a status as any page is.
- **A library and its folders have no discussion**: each document has its
  own, and `mw page discussion shop-docs on` says so.
- **Its history is its file's.** History lists each commit of the project's
  repository that changed the file, by author and first line, with
  uncommitted changes first. Compare and Restore work as on any page. A
  project that is no repository has only the file as it is now.
- **New page** in a library page's menu asks the title, then makes a document
  in that page's folder (`guides/first-steps.md`, or the next free name).
  `mw page make "First steps" --under shop-docs:guides` does the same.

### Moving a document

Moving a document moves its file. Drag it in the Pages panel under another
page of its library, or use Move to… (`mw page move shop-docs:guides:install
--under shop-docs:howto`). The file goes into that page's folder, renamed on
the disk so git and every program see the move.

- The folder with its name (its pictures and the pages under it) goes with
  it.
- Its id becomes its new place's. What was said on it, what it has of a
  page, and every link to it go with it, by id or by path. Its own links to
  other files are written from where it is now. Each is written as any
  change of that page is.
- A document goes only under a page of its own library, never to the top or
  into a wiki of pages. Among those beside it, it stands by its name.
- A library and its folders are not moved: they are where their files are.

### Ids and links

A library's pages are known by their documents' ids. `shop-docs` is Shop's
`docs` library, `shop-docs:guides` its folder `guides`, and
`shop-docs:guides:install` the document `guides/install.md`. `mw page list`
prints each with its file, and `mw page show shop-docs:guides:install` reads
it.

Links are where they are written, and nothing is rewritten. A document
linking to a page (`[the rule](topic:@-topics-3)`) or to another document
by path (`guides/install.md`) counts among what links to it.

A page or a document links a document by its id, as it links a page:
`[installing it](topic:shop-docs:guides:install)`. Pressed, the link opens
the document as its file, and the document counts the page among what links to it.

A project's site names a document in a route as it names a page
(`"page": "shop-docs:guides:install"`), and the library as a wiki (`"wiki":
"shop-docs"`). The pictures beside a document's file are put out with it.
A published site shows only the documents marked public (`public: true`),
as every other way a library is published; the rest are left out and said.
The library's own page (its list and views) and the site read the same
documents, the list drawing each document's icon before its title.

## A page's icon

A page may have an icon: an emoji, or one of the client's drawings. It
stands before the title wherever the page is named, and large above the
title on its page. A page with none shows a plain page.

On the page, point at its head and press **Add icon**, or press the icon it
has. The picker has a tab for emoji and one for drawings, a box to find one
by name, and **Remove**.

```sh
mw page icon "Handbook" 📘
mw page icon "Deploying" rocket
mw page icon "Deploying" none
```

- A drawing is named as the picker names it, in small letters and dashes
  (`book-open`). It is drawn in the text's colour.
- On the **Icons** tab it may take a theme colour, written after a colon
  (`mw page icon Handbook book-open:blue`, or `--colour blue`). The colours
  are grey, accent, amber, green, blue, red, purple, rose and olive.
- An emoji keeps its own colours.
- The icon is the page's `icon` field: `mw record set <page> icon=📘` does
  the same. Each change is a line of its history.

In the Pages panel, a page that holds pages shows its icon. Pointed at, the
icon turns into the arrow that folds it; on a phone the arrow is always
there.

## A page's cover

A cover is a wide picture across the top of the page, which the icon
overlaps. It shows on the page only, never in the Pages panel. Point at the
head and press **Add cover**. The picker has three tabs:

- **Gallery**: gradients and plain colours from the theme, readable in light
  and dark.
- **Upload**: a picture from the computer, pasted or dropped. It is attached
  to the page.
- **Library**: the pictures of the page's project's libraries. A page of a
  workspace has no library.

Point at the cover for **Change cover**, **Remove** and, on a picture,
**Reposition**: drag it up or down, then **Save position**.

```sh
mw page cover "Handbook" dusk
mw page cover "Handbook" colour:blue
mw page cover "Handbook" --file harbour.png --position 30
mw page cover "Handbook" --library docs/pictures/harbour.png
mw page cover "Handbook" --position 70
mw page cover "Handbook" none
```

- The gradients are dusk, dawn, sea, forest, ember, orchid, slate and
  meadow. The colours are an icon's.
- The cover is the page's `cover` field: `attachment:<id>`, `library:<path>`,
  `gradient:<name>` or `colour:<name>`. Anything else is refused.
- The position is its `cover_position` field, from 0 (the picture's top) to
  100 (its foot). With none, it is the middle.
- Each change is a line of the page's history.

Who sees a cover, and why nothing is fetched for one, is in [Who sees
what](#who-sees-what).

## Its page

A page opens as a page of its own. Its address is its title's words and its
number (`/page/why-the-build-is-slow-3`), wherever it is in its wiki. The
number alone says which page it is. A link shared before a rename or a move
still opens it, and the address bar then shows the address as it is now.

At its head are its title and, where it has a status, how it stands (open,
answered, closed or standing). At its right, after Follow, the gear opens
its **drawer**, a tab each:

- **Details**: its title and properties; how a site draws it (**Page**);
  whether it has a discussion; where it is, and **Move to…**; who made it
  and when; who follows it.
- **Status**, in Details, is chosen by whoever may change it: **Not
  tracked** for none, or **Add status** where it has none.
- **Comments**, with a count (`Comments (3)`): only an article has it,
  since a thread's replies are the page itself. See [Replies](#replies).
- **History**, with a count (`History (12)`): each revision of what it says.
- **Visual**, where it has any: the moving pictures agents made of it.

Its status, pressed by its title, opens the drawer at Details. The drawer
opens again at the tab it was last open at.

On an article, **Comment** stands before Design, for whoever may write the
page. With words chosen in the article it begins a comment on them, as Ctrl,
Alt and M do. With none chosen it opens **Comments**, ready to write in.

In Comments, the reply that answered the page comes first while it stands
answered. Then comes a box that begins a new chain, then the replies as a
tree. With the discussion off, it shows the sentence and switch of [Its
discussion](#its-discussion).

### Article or thread

A page is one of two things, by how it stands and what it holds:

- An **article** is a page that is no tracked question (standing, or no
  status) whose post says something. Every page of a wiki under another page
  is one too, written or not. It shows its summary, its post and the pages
  under it.
- A **thread** is a question tracked as open, answered or closed, whatever
  its post says. Any other page with its discussion on and no post is one
  too. It shows its summary, the answering reply, a question's post, the
  pages under it and its replies.

A page whose discussion is off is always an article. Nothing else is kept to
say which a page is.

Every part shows only where it says something:

- **Add summary** at the head adds the summary, what is known now in a few
  lines. Emptying it, or **Remove summary**, takes it away.
- **Write an article**, on a thread that is no tracked question, makes it an
  article. An article saved empty that is no page of a wiki is a thread
  again.
- A question with no post offers **Add post**. A question taken off tracking
  (**Not tracked**, or Standing) whose post says something is an article.

A page made under a page (**+ New page**, or `+` on its line in the panel)
opens as its article, its title ready to write. A wiki made with **New
discussion** is a thread until something is written: its first reply is its
first post. One made with **New page** is an article at once.

### Addresses

A page's address opens its page with no drawer. What follows `#` opens more:

| Ends with | Opens |
|---|---|
| `#comments` | its drawer at Comments |
| `#comments/r-42` | the reply said at 42, marked and brought into view |
| `#history`, `#history/3` | History, or its third revision |
| `#details` | Details |
| `#s/rolling-back` | its article at the heading Rolling back |

An inbox line of a reply, a search hit on one and a link to one open the
page at that reply. On a thread, the reply is marked on the page itself.
The address bar says which drawer tab is open, and the tab is kept while
the page is open elsewhere.

### Contents and sections

An article with three headings or more has **Contents**. Its headings are
listed in order, each under the shallower heading before it, numbered (`1`,
`1.2`). Each entry is a link to its heading, reached by keyboard like any
link.

- **On a wide page** they are a column at the left that stays in view as you
  scroll, marking the section being read. A long list scrolls by itself.
- **On a narrow page** they are a folded box at the top, which folds again
  once an entry is followed.
- **Hide** puts Contents away in every article, kept with your account. A
  small **Contents** brings them back, as does Contents under Design's For
  you.

An article with fewer headings has no Contents, and nor has a question's
post on its thread.

**Each heading has an address**: the page's, then `#s/` and its words in
small letters with hyphens (`#s/rolling-back`). A second heading of the same
words is `-2`, and words in any script stay as they are. Pointed at, a
heading shows a link mark that copies its address.

To whoever may change the page, a heading also shows **Edit**. It opens the
article for writing with the cursor at that section; the whole article is
still one editor. **Save** or **Cancel** returns to reading at the cursor's
section. On a touch screen both are always shown, faintly. A question's post
has no section addresses: Edit at the head opens it whole.

### Writing in it

The summary and the post are read, even by whoever may change them, until
**Edit** at the head opens both in place. The summary also has a small Edit
of its own. One that says nothing yet (a new page, a new article, post or
summary) opens for writing at once.

- **Save** keeps what was typed and returns to reading. Ctrl and S keeps it
  and leaves it open.
- Until saved, the page says so, and keeps what was typed while another tab
  is shown.
- **Cancel** leaves it, asking first where typing would be lost.

### Design

**Design** at the head of the page opens its **Design panel** on the right,
in its drawer. On a phone it is a sheet at the foot, with the page above to
press a block on. Pressed again it closes; so do Alt, Shift and B, and the
palette's *Design this page*.

**For you** is how the page reads for you alone, kept with your account. It
is not in the Design panel: it is the first group of Details, which the
gear at the head of the page opens. It is the same on a library's
documents, and System has it under Appearance:

- text a size larger or smaller;
- width Standard (the usual measure) or Wide (the page's);
- the client light, dark or as your system asks;
- a long article's Contents shown or hidden;
- **Typeface**: Sans (the client's) or Serif (a book's), for an article's
  text, headings and title, but not a thread or the rest of the client;
- where its column stands.

A page peeked at in the drawer has Design in its head too. Its floating
panel's For you sets the text size there alone, and its This page has the
page's own rows. **Design it whole** opens it in a tab with the whole panel.

#### This page

**This page** is the page's own look, for everyone who reads it. Each
change is saved as made, as its words are; there is no Save. Its rows, the
same as the Page group of Details, are:

- **Web page**: On draws it as a web page, Off as a plain document
  (`mw page web <page> on|off`, the field `page_web`);
- its template, width, cover and colours ([How the page is drawn on the
  site](#how-the-page-is-drawn-on-the-site));
- **Scheme**: Light, Dark or Accent, the whole page on that ground in the
  scheme's colours;
- **Typeface**: Sans, Serif or Mono;
- **Text**: Small, Body, Large or Display, for the article's words.

Scheme, Typeface and Text come from the project's design library, and say
**The site's** where they say none. They are drawn at once, here and on the
site. One the library lacks is drawn as none and named among the publish's
notes. A reader who chose their own text size or Serif reads in theirs
here; a site always draws the page's.

With **Web page** on, the page is drawn here as a web page: in its library's
typeface, its column as wide as its width says, its sections edge to edge
and its columns as cards. With no width it takes the library's wide one,
unless you chose your own. Its words do not change. A site draws a page this
way whatever the switch says.

A project with no design library yet says so first, and offers **Make one**
(`mw design init`), its choices offered as soon as it is made. Until then
its blocks are those that ship. Whoever may
not write the page, or run blueprints, is told so instead.

#### Preview, the block chosen, Writing and Blocks

**Preview** draws the page at a phone's (390) or a tablet's (768) width in
place, or at a desktop's as it is. It is yours alone, and only while the
panel is open.

While the panel is open, a layout block pressed on the page is **the block
chosen**: outlined, and named by its kind, id and first words. One with no
id is given one, as a line `id:` in its own text ([A block's
id](#laying-a-page-out)).

The block chosen shows a section's, columns' or cards' style
([Its style](#laying-a-page-out)) as the library's tokens by name
(Background: Surface raised, Spacing: 8 · 64px, Text: Display, Scheme:
Dark), with Align and Columns as words.

- **Every width**, or one of the library's narrower ones (Tablet, Phone),
  says what holds there from a wider one (As wider).
- Each change is written into the block's own text: live for everyone, and
  undone as any change of the page.
- A key that does not read shows its sentence under it. One it has no row
  for (a section's `columns`, a width the library lacks) is under *Not
  drawn*, with **Take it out**.
- A library without the text sizes and schemes is offered **Add those that
  ship**, which puts them in its tokens.

No row of tools stands over a page. Bold, a heading, a list and a quote are
on the bar over chosen words and on their keys, and the kinds of line are in
the `/` menu too. **Writing** holds what that bar lacks: **Block of code**,
with its keys, used where the caret is.

**Blocks** puts on the page what its `/` menu offers and each component of
its design library, after the block chosen or at the caret.

### Branches

A **branch** is a concept of a page, kept as a page beside it under a name:
Calm, Bold. The Design panel's **Branches** lists the page and its
branches, marking the one *Open here*.

**Make** names a new one, from the page or from a branch (*From Calm*). It
copies the text and settings: template, width, cover, colours and the Web
page switch. Its title, icon and place are its page's.

A branch is a page in every other way. It is written in place, live, in a
room of its own, with its own History. It goes to the Trash and comes back
as a page does, and with its page. It is in no tree, no list, no site route
(a route naming one draws it as not there) and no search: it is reached from
its page.

A page with branches says so over its words (*2 branches: Calm, Bold*), and
a branch says whose it is.

- **Open** opens a branch where the page was.
- **Beside** draws it beside the page, each in its own editor (one over the
  other on a phone). From a branch, Beside shows the page or another branch.
- **Put away** takes it away.
- **Choose…** makes a branch's text and settings the page's, as one revision
  History names (*chosen from the branch Calm*). The others are kept, or sent
  to the Trash (*Send the others to the Trash*).

```sh
mw page branch Shop make Calm
mw page branch Shop make Bold --from Calm
mw page branch Shop
mw page branch Shop choose Calm --trash-others
```

A branch's id is a page's (`@-topics-12`), taken by `page show`, `record
set` and an agent's turn. An agent drafts a concept on a branch as it writes
any page. A branch's page and name are its fields `branch_of` and `branch`,
written only by these commands. A library's document has no branches yet.

## History

Each change of the title, the post or the summary is kept as a whole
revision, by whatever door it came through: the page, a table's row,
`mw record set`, a blueprint or an agent.

**History** lists them newest first. Each says who made it, when (the full
moment on hover), and what it changed: title, summary, article (or post, on
a thread). It names the blueprint where one made it.
`GET /api/pages/<page>/revisions` lists them oldest first.

- **A revision chosen** shows the page as it read then.
- **Compare**, on two revisions chosen by their boxes, or **Compare with the
  one before**, shows what changed, part by part. Added words are marked in
  one colour, removed words struck through in another, and each is said to a
  screen reader. Lines are matched first, then the words of each changed run.
- **Restore this version**, on any revision but the latest, sets the title,
  post and summary back after asking once more. The restore is a revision of
  its own, which History says restored the earlier one, so nothing is lost.

Who may read and restore history is in [Who sees what](#who-sees-what).

## Tables

A table is written in a post or a reply as lines: its headings with pipes
between them, a line of dashes, and a line for each row.

```
| Practice | Minutes a day | Studies |
|:---------|:-------------:|--------:|
| [Breath](topic:@-topics-4) | 10 | 12[^1] |
| Body scan | 20–45 | 7 |
```

It is drawn as a paper's tables are: a rule over it, under its headings and
under its last row, thin rules between rows, none between columns.

- A colon at the left of the dashes sets a column at the left, at both ends
  in the middle, and at the right alone at the right, figures lined up.
- A cell holds what a line holds: marks, links, links to pages and footnote
  markers. A pipe in a cell is written `\|`.
- A row with fewer cells has empty ones. The table ends at an empty line or a
  line with no pipe.
- A table wider than the column scrolls sideways in its own box, a shade at
  the edge with more.
- Tables are drawn wherever words are: a post, a reply, a message, an
  agent's answer.

While a post is written, a table (and a diagram, and a box) is drawn as it
is read. Its text shows only when asked: **Edit as text** at its top right,
Enter with it chosen (by a press or the arrows), or Ctrl, Shift and E beside
it. **Done** or Escape draws it again, and nothing else of the post changes.

An editor of tables by their cells is not in this version.

## Pictures and diagrams

A picture goes in a post or a reply by pasting, dropping, or choosing it:
**Picture or page** in the post's `/` menu, or the paperclip under a reply's
box. It is attached to the page and written on a line of its own:

```
![How a sale goes](attachment:ratt_1m88s7raa1k5p5we "side")
```

The words in the brackets are its caption, said under it. Chosen in the
post, a picture has a small bar: **Side** stands it at the side with the
words going round (across on a phone), **Across** stands it across the
column, and a box holds its caption. By hand, `"side"` after the address
does the same, and nothing there means across.

- **Pictures.** PNG, JPEG, GIF, WebP and SVG are drawn, at most as wide as
  the column. Pressed, a picture opens whole in its own tab. Nothing in an
  SVG runs, so a diagram drawn in any program that writes SVG goes in as one.
- **Films and sounds** play where they are written, put in the same way
  (`![The first film](attachment:ratt_…)`). See [Films and
  sounds](#films-and-sounds).
- **Attachments.** Everything attached is listed under **Attachments** in
  Details, each with its name, size, who added it and when, **Save** and
  **Remove**. Pressed, it opens over the page: a film or a sound plays there,
  the others are a step away. A file dropped there, or
  chosen with **Choose a file**, is attached without going in the text.
- **Diagrams.** A `mermaid` block of code is drawn as a diagram. See
  [Diagrams](#diagrams).
- **An attached page** (`.html`) is drawn in place as a view, in the box and
  with the rules a channel's views have ([Views](views.md)). **Open larger**
  shows it in a dialog and **Full screen** gives it the screen. It goes on as
  it was in each, since it is never loaded again.
- **A removed picture**, or one the reader may not see, is drawn as a line
  saying so. A picture's address is the attachment's id, which no revision or
  new title changes.

From a terminal, `mw record attach <page> <file>` attaches a file and prints
its id. Write the line above into the text with `mw record set` or a reply.
A film is the same: `mw record attach @-topics-12 promo-v3.webm` prints its
id, and `![Promo, third version](attachment:<id>)` plays it. A file attached
may be at most 32 MB.

### Films and sounds

- A WebM, MP4 or Ogg film plays in the browser's own player, as wide as the
  column. With `"side"` it stands at the side; in a table cell it is never
  too small to press Play. Its caption is under it.
- An MP3, WAV, Ogg, M4A or FLAC sound plays in a player a line long.
- Nothing plays until pressed; until then only its length is read.
- The factory hands a film over a part at a time, so a long one starts at
  once and plays from anywhere.
- A QuickTime film (`.mov`) is not one a browser says it plays: it is a link
  to save it.

### Diagrams

Write a diagram between ```` ```mermaid ```` and ```` ``` ````, in a post, a
reply or an agent's answer.

- It shrinks to fit the column only while its words still read (about 11px).
  Smaller than that, it scrolls sideways in its box, a shade at the edge.
- Its box fits what it draws, with no empty band and nothing cut off. A gantt
  is drawn as wide wherever it is read.
- It takes the page's light or dark and colours. A pie's slices and a mind
  map's branches are eight hues, told apart in light and dark.
- Pressed, or by **Open**, it opens whole over the page (Escape puts it
  away). **Full screen** gives it the whole screen (Exit full screen or
  Escape puts it back), and **Code** shows its source.
- One that cannot be read shows its code, with a faint line saying what is
  wrong.
- Nothing in it runs, and nothing is fetched to draw it.
- The ELK layout (`layout: elk`) is not in this version: such a diagram says
  so.

## Blocks of code and hidden tests

Where running blocks is on (System › Code blocks, or `mw code on`), a block
in a language the factory runs has **Run** under it, for whoever may change
the page. What it printed is kept under it. How it is held is in [Who sees
what](#code-that-runs) and in [Packages](extensions.md), *Running a page's
blocks of code*.

A block may have **hidden tests**: a challenge whose tests are kept from
whoever solves it. Its fence names them after its language:

````markdown
```python tests=rate
def rate(d):
    return 0
```
````

That reads as a block of Python wherever the page is read as Markdown. The
tests are not in the page: the factory keeps them beside it, by the page and
that name (letters, digits, `-` and `_`). In the client they are folded
under the block as **Tests (hidden)**, written and saved there.

- **Run** puts the tests after the block, in the same file, and runs the two
  as one program. The tests call what the block defines (in C, the tests are
  where `main` goes).
- **How many passed** is said over the output. Tests that print a TAP line
  each (`ok - rate(1) is 2`, `not ok - rate(2) is 4: got 0`, and `1..3`) are
  counted one by one, each failure with its words.
- Tests that print no such lines are one test. It passes where the program
  ends well, and fails with the last line of its errors (`AssertionError:
  rate(2) should be 4`).

Who may read the tests, and what a reader sees of a failure, is in [Who sees
what](#code-that-runs).

A blueprint keeps a block's hidden tests with `code.tests`, and runs a block
with a solution in place of its starter with `code.run`'s `code`
([Blueprints](blueprints.md), *Running a page's block, and its hidden
tests*). A program uses `PUT /api/code/tests` and `POST /api/code/run`.

## Links and sources

A page that rests on another page, or on something outside, says where it
came from. It links the pages it names, and gives its sources as footnotes
gathered at the end of its article.

### A link to another page

Type `[[` and the start of a title, in a post or a reply. Pages are offered
by title with their wiki, as `@` offers people. The one chosen is written
as a link to its id, with its title as the words:

```
Many frogs died of [Chytrid fungus](topic:@-topics-49).
See [what Ada said](topic:@-topics-49#817039).
```

- The second leads to a reply, by the number `mw page show` prints.
- An id is written as it is in letters, digits and `@_.:-`. Any other
  character, such as a space in a file named by hand, is written as its
  bytes, `%20` for a space, so that it cannot end the link early.
- The words are the writer's. The link leads by id, so a new title or a move
  changes nothing; pointed at, it shows the title as it is now.
- Pressed, it opens the page, or the page at the reply.

**Its card.** Pointed at for a moment, or reached by keyboard, a link shows
a card: the page's title, its wiki and the page above, its summary's first
lines (or its article's), and how many replies it has, with **Open**. A link
to a reply shows who said it and its first lines. Escape puts the card away;
on a touch screen a tap opens the page with no card.

A page is read once for its card while the client runs, and again only
after something is said of it.

### A link to somewhere outside

A link to `https://…` is drawn with its site's small icon. A paragraph that
is nothing but one such link is a **bookmark**, drawn as a card. The card
shows the site's icon and name, the article's date where its page gives one,
its headline, a line of summary and its picture. The writer's link title,
where given, stands over the page's own. A run of bookmarks is a feed,
two cards to a line where what holds it is wide enough.

A bookmark works the same inside a tab of a tabs block, a section, a column
or a card, as at the page's top. A column narrower than two cards shows its
feed one card to a line.

When and how that is fetched is in [What is fetched from the
web](#what-is-fetched-from-the-web).

Pressed, a link offers two ways at the pointer:

- **Open in a browser tab**.
- **Open beside**, in the drawer: the page itself in a frame, where the site
  lets itself be framed, or else its article as the factory read it, its
  picture over it.

The drawer's head is one line: », the site, then **Open in browser**. Where
the link is a row of one of the project's tables, **Properties** before it
opens that row's properties over the page. They start closed, then stay as
you left them.

| Keys | Do |
|---|---|
| Ctrl (Cmd on a Mac) with a press | open a browser tab at once |
| Alt+Enter | open the link with the keyboard (or the caret) beside |
| Alt+Shift+Enter | open it in a browser tab |

Appearance's *Links open in* chooses one way for every press instead of
asking.

### Linked from

**Linked from**, at the end of a page's article, lists the pages that link
to it, each with its wiki. It says nothing where none do.

Every page of a series carries the same series box. Pages whose only link is
that box are gathered into one folded line a series (*3 pages of the series
Meditation*). A page that links from its words or another box is listed as
any other.

It is read from what pages say now: their posts, summaries and boxes, never
what is written as code. A link written, changed or taken out shows at once.

### Sources

A source is a footnote: a marker after what it supports, and a line of its
own anywhere in the post (usually at its end):

```
Chytrid fungus killed whole species of frogs.[^1]

[^1]: Ada Lovelace, *Notes*, Taylor, 1843. https://example.org/notes (checked 2026-11-25)
```

- A marker is a small raised number, numbered by first use, whatever its
  label. Pointed at, it shows its source; pressed, it goes there.
- The article ends with **References**: the post's sources, numbered, each
  with a way back to where it is used. A reply lists its sources under it.
- An address in a source is a link, and is never fetched.

**Notes**, **See also** and **External links** are headings the writer adds
where a page needs them, as an encyclopedia's are. Nothing draws them by
itself.

An agent asked on a page is always asked to give its sources as footnotes in
this form, and to link the pages it names. No page turns that off.

## Boxes and notes

An article can have an encyclopedia page's other parts: a box of key facts
at its side, a box of the pages that go with it, and a note at its top. Each
is a block of code in a language of its own, so an agent can write it and
every revision keeps it.

In the post's `/` menu, **Info box**, **Series box** and **Note at the top**
put one in to fill in. `[[` inside one puts in a link to a page.

**An info box** is a title, a picture where it has one, and a fact a line:

````
```infobox
title: Frog
picture: attachment:ratt_1m88s7raa1k5p5we
caption: A common frog
Order: Anura
Species: 7,600+
Range: every continent but [Antarctica](topic:@-topics-7)
```
````

- `title:` is needed. `picture:` is a picture attached to the page, and
  `caption:` is said under it.
- Every other line is `Key: value`, the value after the first `: `. It may
  hold links to pages and plain links (never fetched).
- `title`, `picture` and `caption` are the box's own only in small letters:
  `Title: …` is a fact.

**A series box** is a title and a link to a page a line, under `## ` lines
where there are groups:

````
```series
title: Amphibians
## Frogs and toads
[Frogs](topic:@-topics-5)
[Toads](topic:@-topics-6)
## Tailed
[Newts](topic:@-topics-8)
```
````

The page it is drawn on is marked among them. It stands at the side;
`place: end` puts it at the end of the article instead, where a shared
series usually goes. Write the same box in each page of the series, and each
marks itself.

**A note at the top** is a line or two (three at most):

````
```note
This page is about frogs as animals. For frogs in stories, see [Frogs in culture](topic:@-topics-9).
```
````

It is drawn in italics, further in, over everything of the article. Only the
first note is drawn there; another is drawn where it is written.

**Where boxes stand.** On a wide article the boxes stand at the right of the
text, and Contents at the left. Narrower, Contents fold above the text first,
then the boxes go above it too, under the note. Anywhere else (a reply, a
question's post) a box is drawn where it is written.

- Whoever may change the page sees the boxes drawn in the editor too, and
  changes one with **Edit as text**.
- A block that cannot be read shows its code, with a faint line saying what
  is wrong.
- Links in boxes lead where they say and count in **Linked from**.

## Laying a page out

A page shown on a project's site can be laid out with blocks, typed with `/`
as every block is:

| Block | What it is |
|---|---|
| **Two columns**, **Three columns** | words side by side |
| **Section** | a band on a colour of the project's design library |
| **Cards** | a row of cards |
| **Button**, **Gallery**, **Form** | a button, pictures, a form |
| **Component** | one of the design library's, as the Design page draws it |

Each is a block of code in a language of its own, so the page stays text an
agent writes and a person can compare. It is a few `key: value` lines, then
what it holds, a column or card ending at a line `---`. A block that holds
blocks of code is fenced by four marks:

`````
````columns
## Still water
Ponds and lakes.
---
## Moving water
```button
text: See the guide
to: /guide
```
````
`````

**Typed in place.** A section's, column's and card's words are written where
they are, live with others, the block drawn as the page draws it. Its `key:
value` lines are hidden (the Design panel changes them). Only the typed words
change: every fence, key and `---` is saved as it was.

**Edit as text**, at a block's top right and in its grip's menu, shows its whole text to change what
typing cannot (a key, a column more or less). **Done** writes it and
**Cancel** puts it away. Some blocks are drawn and changed only with Edit as
text: one that cannot be read as its layout, a box, and blocks of keys alone (a button, a gallery, a component, a form).

**Moved by its grip.** Every block in a section, column or card has a grip,
as the page's blocks have.

- Carried, it goes into another section or column, or out onto the page. The
  target is outlined, with a line where it would land.
- A page's block carried into a section goes in the same way. A whole
  section is carried by the grip in the margin.
- Its menu's **Move up** and **Move down** (Ctrl and / from the keyboard)
  move it a place at a time, into a section or out at its top or foot.
- Each move is one change, undone by Ctrl and Z. A column whose last block
  went keeps an empty line to type in.

**Its style.** A section, columns and cards say how they are drawn in a few
keys at their top. Each is a token of the project's design library (or the
shipped library, for a page of no project), never a number of pixels:

| Key | Says |
|---|---|
| `background` | a colour |
| `spacing` | room above and below, and between columns or cards |
| `align` | `start`, `centre` or `end` |
| `width` | how wide what it holds is drawn: a width, or `full` |
| `columns` | how many to a row: 1 to 3, cards 1 to 6 |
| `text` | `text.small`, `text.body`, `text.large` or `text.display` |
| `scheme` | `scheme.light`, `scheme.dark` or `scheme.accent`: ground, words and what is drawn on it |

Each key may be said again for one of the library's widths
(`at.phone.columns: 1`). It holds below the next wider width (`at.tablet`
below a desktop's), the narrower over the wider:

`````
```section
background: color.surface-raised
spacing: space.8
align: centre
# Tuesday, 9 December
```

````columns
columns: 2
at.phone.columns: 1
## Doing
---
## Noted
````
`````

They are drawn the same in the factory and on the site.

A key that does not
read is drawn as if it were not there, and said in a sentence. That covers a
word where a token is wanted, a token the library lacks or of the wrong
kind, and a missing width. The sentence shows in the Design panel, under the
block in `mw page blocks`, and among a publish's notes.

**A block's id.** Any layout block may say an id: a line `id: hero` among its
keys (letters, digits, `-` and `_`, 40 at most). The Design panel, a
blueprint and an agent point at the block by it.

- Being the block's own text, the id stays as its words change, as it moves,
  as blocks go before it and as several people write at once.
- It is written only where something must point at the block; the panel
  gives the block it chooses a short one (`id: k3f9qa`).
- An agent that writes a block again keeps its `id:` line.
- Where two blocks say one id, as a copied block does, the first keeps it.
- In the factory and on the site a block is marked with its id
  (`data-block`).

```
mw page blocks @-topics-12
```

That lists a page's layout blocks in order, each with its id, kind and first
words, a block inside another under it (`GET /api/pages/{id}/blocks`).

What the menu offers, and what each puts in, is the project's
`design/blocks.json`, so a project can offer its own. A new design library
has the ones above. In the factory they are drawn as the site draws them; a
button leads somewhere only on the site.

### How the page is drawn on the site

The **Page** group of its Details (and the Design panel's This page) says,
after the Web page switch:

| Row | Field | Says |
|---|---|---|
| template | `page_template` | a component of the design library with a slot |
| width | `page_width` | a width of the library, or the whole width |
| cover | `page_hero` | a band over the words with the title over it, or none |
| colours | `page_backgrounds` | a colour for each part of the template (`header=color.accent; footer=color.text`) |
| look | `page_scheme`, `page_typeface`, `page_text` | `scheme.dark`, `font.family.serif`, `text.large` |

A site route that names its own template draws the page in that one. A
branch carries these fields as it carries the rest.

```
mw record set @-topics-12 page_template=article-page page_width=width.wide page_hero=title
mw record set @-topics-12 page_scheme=scheme.dark page_typeface=font.family.serif page_text=text.large
```

## Tabs

Parts of a page can be shown one at a time, as tabs: a day's note with its
Notes, News and Markets. It is a block in the language `tabs`. Each
second-level heading is a tab, holding what is under it to the next. Use four
marks round it where it holds blocks of code, three where it holds none:

`````
````tabs
## Notes
A quiet day.
## News
```text
Kept as typed.
```
## Markets
Shares rose a little.
````
`````

It is drawn as a row of tab names with one tab under it: the first, or the
one you chose last on that page, kept in this browser.

- Tab reaches the row; the arrows move along it, Home and End to its ends,
  and Enter or Space chooses.
- In the `/` menu, **Tabs** puts in a block of three, Notes, News and
  Markets, ready to write in the first.
- In the editor each tab is written in place, as the rest of the page is:
  choose it in the row and type, paste or use the `/` menu under it.
- Press a tab twice, or F2 on it, to rename it where it stands: Enter keeps
  the name, Escape leaves it. The **+** after the last tab adds one.
- A right press on a tab, or the menu key, offers Rename, Move left, Move
  right and Remove, which asks first where the tab holds words. Dragging a tab
  moves it too.
- The block whole as text is in the menu of its grip (⋮⋮): **Edit as text**.

What it holds is the page's own words:

- Its headings are the page's: in Contents (an entry in a hidden tab opens
  it), in search, and found by an agent or blueprint under `## News` as
  anywhere.
- Its links count in **Linked from**. A question to decide in a tab is the
  page's, known by its question in its tab.
- The open tab has the link mark of the page's headings; its link opens the
  page at that tab.
- Printed, on a site and in a library written out as pages, every tab shows
  one after another under its heading.

Words before the first `## ` heading, or no such heading at all, cannot be
read as tabs: the block shows as its code, with a line saying what is wrong.
Tabs inside a tab are not tabs either, and nothing in them counts as the
page's. Put them beside the block, or make each a heading under the tab.

## Replies

The box over the replies (*Say something on this page*, sent with **Post**)
begins a new chain. For an article it is in the drawer's Comments. **Reply**
under any reply answers that one, drawn under it.

- Replies nest eight deep; a reply to the eighth level stands beside it.
- A chain longer than five starts folded after its third reply, saying how
  many are under the fold.
- A reply posted is drawn at once, faint and saying *Sending…*, its button
  saying *Posting…*, until the daemon keeps it. One it refuses is taken back
  out, its words back in the box with the reason under it.

```sh
mw page reply "Why the build is slow" "Linking is most of it."
mw page show "Why the build is slow"
mw page reply "Why the build is slow" "Which linker?" --to 42
```

`mw page show` prints the page and each reply with the number it was said
at, indented by level; `--to` takes that number.

## Status: answered, closed, opened again

Not every page is a question. A wiki's page, or a thread that gathers what
is known, has **no status**: nothing shows beside it, its replies have no
**Mark as the answer**, and an agent asked in it is told none. A page is made
so unless a status is said.

Give a page a status where it is a question (`open`), or something never
answered and kept up to date (`standing`):

```sh
mw page make "Which linker" --status open
mw record set @-topics-1 status=open
mw record set @-topics-1 status=
```

`status=` with nothing takes the status away, as it empties any field. A
page with no status is answered by nothing until it has one.

- **Mark as the answer**, under a reply, answers the page. **Not the
  answer** takes it back and opens it again.
- **Close**, at the head of its page, closes it, listed under Closed.
  **Open again** brings it back.

```sh
mw page answer "Why the build is slow" 42
mw page answer "Why the build is slow" --none
mw record set @-topics-1 status=closed
mw record set @-topics-1 status=open
```

How branches are named, say, is `standing`. Where every page would be so,
leave them with none. A page's title, post, summary and status are changed
as any record's are (`mw record set <page> summary=...`), from any door.

## Moving and following

```sh
mw page move "Why the build is slow" --project shop
mw page follow "Why the build is slow"
mw page follow "Handbook" --with-pages --often daily
mw page follow "Why the build is slow" --not
```

**Moving.** Whose a page is (`--workspace` or `--project`, which takes every
page under it along), the page it is under, and who follows it are written
only by these commands and their routes. A page and the page above it are
always of one project or workspace.

- A page restored from the Trash goes back under its page where that is
  still of its own project. Otherwise it is a wiki of its own, which is said.
- A page of a project taken out of the factory goes to the usual workspace.
  One of a workspace taken away goes where that workspace's things went.

**Following.** A follower is told in their inbox when somebody:

- replies on it, or changes its title, body or summary;
- marks it answered, closes it, opens it again, marks it standing or takes
  its status away;
- moves it under another page, to the top, or to another workspace or
  project.

Putting it in another order among its neighbours tells nobody, and nobody is
told of what they did themselves.

A page has one line in each follower's inbox. Each change raises it again,
unread and counted, saying who changed it last and how. It opens the page, at
the reply where there was one: ten quick saves are one line counted ten
times.

- Following a page follows it alone, not the pages under it nor its wiki.
- `--with-pages`, or **This page and the pages under it** on Follow, also
  follows every page under it, now and later. Their line opens the page that
  changed.
- Somebody following a page and a page above it is told by the nearest's
  line.
- A follower named in a reply is told by their line of the page, not named
  besides.

How often you are told (at once, hourly, daily or never), and following
boards, tables, libraries, channels and projects, are in
[Following](following.md).

## The graph

**Graph**, at the head of the Pages panel (three dots and lines), or *Open
the graph of the workspace* from the commands (Ctrl, Shift and P), draws the
panel's workspace as a graph, as Obsidian draws a vault. Every page, every
library document, every card and every record is a dot, with a line for
each link between them.

- A page or document links to what its words link to (*Links and sources*).
  A document also links to another of its library by path (`[the
  kiln](guides/kiln.md)`).
- A card links to the card it is part of and the cards it fixes.
- A record links to each record a field of it names.

Each kind has a theme colour, shown in the filters. A dot grows the more it
is linked. The names of the most linked are drawn, and in a small graph
every name.

**Narrowing and moving.** At its head, the graph narrows to one project
(leaving out the workspace's own wikis), to some kinds, or to titles holding
some words. **2D** and **3D** draw it flat or in depth.

- Flat, it moves by a drag and zooms by the wheel (or two fingers).
- In 3D, a drag turns it, the wheel zooms, and a right-button drag moves it.
- Pointed at, a dot lights itself and its links, and dims the rest.
- A browser that cannot draw in 3D (no WebGL 2) says so, with a way back to
  the flat graph.

**A dot pressed** opens the drawer: what it is and where it lives, its first
lines, when and by whom it was last edited, **Open**, and what it links to
and from. Each of those goes to that thing in the graph; the mark beside each
opens its page.

**By keyboard**, the graph takes the keyboard like a page:

| Key | Does |
|---|---|
| arrows, or h, j, k, l | go to the linked thing nearest that way (or the nearest thing, where none is linked) |
| Enter, `o` | open its drawer, open its page |
| Escape | close the drawer, then choose nothing |
| `/` | go to the filter; Enter there goes back at the first thing found |
| `d`, `0`, `+`, `-` | switch 2D and 3D, fit, zoom |

Each is a command in System › Hotkeys, under *On a graph or a chart*, to be
bound again there. The same `+`, `-` and `0` zoom a chart whose plot has the
keyboard.

The graph is read once as shown, and again whenever something that changes
it is said (a page, card or record written, a document saved, a table
declared), never on a timer. A workspace of two thousand linked pages and a
thousand cards (about three thousand things and 4,500 links) takes the
daemon about 80 ms. Who sees what in it is in [Who sees
what](#who-sees-what).

## Questions answered on the page

A page that asks its readers something can have each question answered where
it is written. Under the question, a block in the language `decide` holds from
two choices to as many as the factory's `decide.most` says (a hundred where
nobody says), split by `|` or one a line:

````markdown
1. Should a change to a blueprint restart what runs on it?

```decide
Make the change | Restarting is fine
asks: @scout
```
````

Read as Markdown it is that text. On its page it is drawn as a row of
buttons under the question; more than four are drawn as a grid, two columns
up to eight and three past that.

- Pressing one chooses it: it is marked, with who chose it and when.
- **Comment** opens a small box; what is said is listed under the choices
  with who said it and when.
- In a grid, the keys 1 to 9 and 0 choose the first ten, and the arrows move
  among the choices as they are laid out.
- The answer can be changed. **History** lists every answer, the first first.
- In the `/` menu, **Choices to decide** puts one in, `Yes | No` to write
  over.
- A line `group: <heading>` puts the choices after it under that heading.
  Groups are drawn as sections, each folded past six choices with a link to
  show the rest.
- Past twelve choices (the factory's `decide.find_after`), a box above them
  finds a choice as its words are typed. Down goes to the first one found,
  and Enter chooses it.
- `mw decide --settings` lists the settings, and `mw decide --set most=150`
  changes one for whoever may change the factory's settings.

A block may also say, each on its own line:

- `name: <id>` (letters, digits, `-` and `_`). A block is known by its name,
  or else by its question (the words just above it) in small letters. Text
  around it changes neither, but changed question words make another
  question, unless the block is named.
- `asks:` names who is told of each answer besides the page's maker: `@name`
  for a person or agent, commas between.
- `who:` says who answers: `people` (with nothing said), `agents` or
  `anyone`. See [An agent on a question](#an-agent-on-a-question).

**What is answered is kept beside the page**, never in its words. An answer
changes nothing of the page, makes no revision, and races nobody writing it.

**Who is told.** Each answer is said (`topic.decided`). It tells the page's
maker, whoever the block `asks`, and whoever said something on it before, so
an asker hears an agent's reply. Each is told in their inbox where they may
read the page: one line a question, raised by each answer, saying who chose
what (`Ada chose Yes on “Ship it on Friday?” in Plans`). Whoever answered is
not told.

From a terminal, `mw page show <page>` prints each block with its id, the
choice made, who made it and what was said. `mw page decide <page> <block>
<choice> [--comment TEXT]` answers one, by the choice's words or number. A
comment alone works too: `mw page decide Plans restart --comment TEXT` is how
an asked agent replies.

## Who sees what

The rules for reading, writing and running things on pages, in one place.

### Reading and writing

- **A page of a wiki is the factory's own**, not one project's. Whoever may
  read records reads it, and whoever may write records writes it.
- **A workspace or project it is in keeps nobody out.** Write nothing in one
  that is not for everybody here.
- **A library's documents are read as their library is.** One kept private
  keeps them from whoever lacks its scope.
- **Making the first page** sets pages up and takes `admin`
  ([Starting one](#starting-one)).
- **A page's history** is read by whoever may read the page. **Restore this
  version** is offered to whoever may change it.
- **Branches** are read by whoever reads the page. Making and choosing one
  takes writing the page.
- **Status and the discussion switch** are changed by whoever may change the
  page. Somebody who may only read is told, and offered no switch.
- **Questions** are answered by whoever may say something on the page
  (`records:write`, and what its table takes). Whoever may read it reads the
  answers.

### Pictures, files and links

- **A picture or file attached is the page's**: whoever may read the page
  sees it, and nobody else. That includes an uploaded cover.
- **A cover from a library** is read as its library is: whoever may not read
  the library sees a plain band.
- **A link to a page** that was removed, or that the reader may not read, is
  drawn as *a page you cannot open*, without the words written for it. Its
  card says nothing of such a page, and quotes a link to one the same way.
- **The graph** holds only what the viewer may read. A table kept private is
  drawn for nobody who lacks what it is kept under, and nor is any line to or
  from its records.

### What is fetched from the web

The factory sends nothing anywhere unasked.

- **A picture at an address elsewhere** (`https://…`) is never fetched. It is
  drawn as a link with its caption.
- **A cover** is never fetched from anywhere.
- **A diagram** fetches nothing to draw, and nothing in it runs.
- **A source's address** is a link, never fetched.
- **A bookmark's card**, and a link's site icon, are fetched by the factory
  once, as the link is first written into a wiki page or library document. It
  makes no difference who writes it: a person, a blueprint through its file
  action, or an agent. They are kept, and never fetched as a page is viewed.
- **Nothing is fetched at all** while the factory's setting to fetch icons
  and bookmarks is off (System, Links, for whoever manages the factory).

### Code that runs

- **Run** shows only where running blocks is on (System › Code blocks, or
  `mw code on`), for whoever may change the page.
- **A block runs behind the wall with no network**, held to the runner's
  time, memory and output, as [Packages](extensions.md) says.
- **A block somebody else wrote** is asked of once before it runs. A block
  whose hidden tests somebody else kept is asked of once for each text of
  them, since its runner does not read them.
- **Hidden tests** are read and changed only by whoever may change the page.
  They go out by no other door: not with the page, its record, revisions or
  history, a search, a site, a library's file or repository, nor what is said
  of a change.
- **A reader sees a failure's message, never the tests' source.** A line of
  the output that shows a line of the tests (a traceback's, a compiler's) is
  said as `(a line of the hidden tests)`. That holds in what is kept of the
  run too, which every reader of the page may see.
- **Hidden is not out of reach.** The tests run in the same program as the
  block, so a block written to print its own file could print them. They are
  for practising, not for grading somebody.

### Agents on a page

- **An agent answers only when named** with `@` in a reply, and only an agent
  the factory starts. It follows no page.
- **It is given the page and the chain above, nothing of any channel**
  ([An agent on a page](#an-agent-on-a-page)).
- **Its answer is said for it**, on the leave of whoever asked. An agent that
  may not change records still answers, and gains nothing more by it.
- **It is offered only the commands it may run itself**: reading the page
  where it may read records, and replying elsewhere or making a page under it
  where it may also change them.
- **Two agents never go on with each other** on a page: what an agent says
  asks no other agent.
- **An agent never answers a question for people** (see [An agent on a
  question](#an-agent-on-a-question)).
- **A person is told** of being named in a reply where they may read records.
  Somebody who may no longer read pages is told nothing of them, and their
  lines are hidden while that lasts.

## An agent on a page

An agent is asked on a page by being named with `@` in a reply (`@scout
which linker is faster?`).

- It is given the page (its title, status, place, summary and post) and the
  chain of replies above the one that named it.
- It is asked to give sources as footnotes and to link the pages it names
  ([Sources](#sources)).
- Its answer is a reply under the one that asked, as the agent's own, and it
  is told that the factory says it for it.
- Where it could not answer, gave none, or its answer could not be said (too
  long for a reply, say), the factory says so under the asking reply.

Typing `@` in a reply box offers the people and agents who can be named. A
name in a reply is drawn underlined, and shows who it is when pointed at or
reached by keyboard.

A person who replies in a chain an agent answered in, naming nobody, is
talking to the agent that spoke last there, as in a channel's thread.

What an agent may and may not do here is in [Agents on a
page](#agents-on-a-page).

### An agent on a question

On a `decide` block an agent never answers for people: its choice on a block
for `people` is refused. An agent asked, or any that may speak on the page,
**replies under the question** instead, with a comment and no choice. Its
reply is listed with the comments, marked as an agent's, and in History as a
reply, never a choice. It answers nothing.

On a block for `agents` or
`anyone`, an agent may choose.

## Pages from an earlier version

- Every topic of a factory from before pages came through as a page with its
  discussion on.
- A topic from before wikis is a wiki of its own, with nothing under it.
- What was said on a document as a whole before documents were pages is kept
  and read with it.
- An old address still opens a page: by its title (`/page/Why the build is
  slow`, or `/page/Handbook/Deploying` under a wiki) or by its id.
- `#talk` and `#talk/r-42` open the same as `#comments` and
  `#comments/r-42`.

## From a program

The same as the commands, over HTTP, as whoever the request is signed in as:

| Route | Does |
|---|---|
| `GET /api/pages` | every page, with how many replies each has |
| `POST /api/pages` | make one: `title`, and `body`, `status` (`open` or `standing`), `workspace` or `project` |
| `GET /api/pages/<page>` | one whole, by id or title, with its replies |
| `POST /api/pages/<page>/replies` | reply: `body`, and `parent`, the number of the reply it answers |
| `POST /api/pages/<page>/answer` | `reply`, the number of the answering reply, or `null` to open it again; refused with no status |
| `POST /api/pages/<page>/place` | move it: `workspace` or `project` |
| `POST /api/pages/<page>/follow` | `follows`: `true` or `false`; `pages`, `often`, `at` as `POST /api/following` takes them |
| `GET /api/following`, `POST /api/following` | everything you follow; follow one thing (`kind`, `thing`, `follows`, `pages`, `often`, `at`) |
| `GET /api/inbox/<line>/changes` | the changes a line of something followed told of |
| `GET /api/pages/<page>/decided` | each `decide` block in order (fields below) |
| `POST /api/pages/<page>/decide` | answer a block: `block`, and `choice` (words or number), `comment`, or both |
| `GET /api/pages/<page>/revisions` | each revision, oldest first, with `by`, `who` (by name) and `through` (the blueprint) |
| `GET /api/pages/<page>/linked` | the pages that link to it (fields below) |
| `GET /api/workspaces/<workspace>/graph` | the workspace's graph (fields below) |
| `PATCH /api/records/<id>` | its title, body, summary or status, under `fields`, as any record's |

- **`POST /api/pages`** makes a page with no status where none is said.
- **`decided`** gives each block's `block` (its id), `question`, `choices`,
  `who`, `asks`, `wrong` (why it cannot be answered as written, or null),
  `answer` (`choice`, `by`, `who`, `at`, or null) and `history`, first first.
- **`decide`** with a `comment` alone is a reply, which answers nothing. A
  person or agent may give one on any block, an agent on one for people too.
- **`linked`** gives each page's `id`, `title`, `wiki` (`id` and `title`, or
  null for a wiki) and `series`: the series box's title where that is its
  only link, or null.
- **`graph`** gives `nodes` and `edges`, as the asker may read them. Each
  node has `id`, `kind` (`topic`, `document`, `card` or `record`), `title`,
  `project`, `table`, a document's `path`, `links_in` and `links_out`. Each
  edge has `from`, `to` and `via` (`link`, or the field that names it).
  `project` and `kind` narrow it, said again or with commas between.

What a blueprint hears of a page, beside the `record.*` events of its row:

- `topic.revised`, `topic.answered`, `topic.closed`, `topic.opened`;
- `topic.standing`, `topic.untracked` (its status taken away);
- `topic.placed`, `topic.moved` (moved within its wiki);
- `topic.visual`, `topic.followed` and `topic.decided` (a question answered).

`mw events --kinds topic.answered` says what one carries. `mw help page`
says all of this in short.
