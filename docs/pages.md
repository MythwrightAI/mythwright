<!-- public -->

# Pages

A channel is a conversation: what was said an hour ago scrolls away under
what is said now. A **page** is what is kept: one piece of knowledge, made
once, with a title, a body that says what it is about and a summary of what
is known now kept at its top. Pages stand under pages, to any depth, as a
wiki's do. It can be found again by its title.

A page may also have a **discussion**, a forum's kind of talk: replies under
it, each under what it answers, an answer marked among them, where it stands
(open until it is answered or closed) and who follows it. A page with its
discussion on is what this factory called a topic before: *Which database for
the shop*, *Why the build is slow*. A page made for what somebody will look
for later and nobody needs to discuss (*How we name branches*) has none.

Use a channel to work something out together as it happens. Use a page for
what somebody will look for later, and switch its discussion on where it is a
question or a thread that gathers what is known.

## Where they are

**Pages** has a place of its own on the rail at the left, just after the
channels (Alt and 2 shows it). Its panel lists the pages of the workspace the
side panel is of, each with how it stands where its discussion is answered,
closed or standing; pointed at, a line says the project a wiki is of. A
closed page is drawn faint where it is, and a closed wiki is folded under
**Closed** at the panel's end, which says how many there are.
The box at the panel's head finds a page by its title, by the first line of
its summary, by how it stands and by its project.

A page is a workspace's or a project's, as a channel is: it is listed with
the workspace's things, or under its project. That is where it is listed and
nothing more (the next part says who may read it).

## Starting one

In the client, **+** at the head of the Pages panel offers **New page** and
**New discussion**: each makes an Untitled page in the workspace the panel
is of, its title written in its line, the first without a discussion and the
second with one. A page's menu in the panel offers the same under it.

From a terminal:

```sh
mw page make "How we name branches" --body "Short, and after the card."
mw page make "Why the build is slow" --body "It takes minutes on every change." --status open
mw page make "Which database for the shop" --project shop --discussion
mw page list
```

A page made with nowhere said is the usual workspace's own; `--workspace
<id>` names another, and `--project <name>` puts it in a project. A page is
named afterwards by its title, whatever its capitals, or by its id
(`@-topics-3`, which `mw page list` prints: the code still calls pages
topics). A page is made without a discussion unless `--discussion` or a
status says so (a question is a discussion): *Status*, below, says when to
give one.

The first page of a factory is made by whoever manages it: making it sets
the pages up, by applying `std/topics`, which takes `admin`. After that
anybody who may write records makes them. Somebody else who tries first is
told who can.

## Its discussion

A page's discussion is switched on or off in its **Details** (the gear at
the end of its top row, or `mw page discussion <page> on|off`, or
`record set <page> discussion=false`). While it is off, the same switch is
in its **Comments** too, beside the sentence that says so, for whoever may
change the page: switched on there, Comments are the discussion at once,
with the box to reply to the page, and the switch stays where it was
until the tab is left. Somebody who may only read is told it is off, and
offered no switch. The two switches show the same, a change in one shown
in the other as it is made. Switched off, nothing is said,
answered or followed there: replies to the page as a whole, an answer and
following it are refused, each in a sentence that says how to switch it on;
what was said is kept, and comes back as it was once it is switched on
again. Comments on a few of a page's words (*Comments on chosen words*) are
the page's own, as a document's are, and are taken whether its discussion is
on or not. Every topic a factory had before pages could be without one
came through with its discussion on.

The forum's views are of the pages whose discussion is on: `mw page list
--discussions` lists them, `--status open` what is asked, `--status
answered` what was answered, and `--followed` what you follow
(`GET /api/pages?discussion=on&status=open&followed=true`). What you follow,
in the inbox's Following, is the pages whose discussion is on.

## Wikis: pages under a page

A page may hold pages under it, to any depth, and a page with no page above
it is a **wiki**. A topic a factory had before wikis is a wiki of its own,
with nothing under it. A page under another keeps everything a page has (its
post, summary, discussion and revisions), and is where its wiki is: a page under a project's wiki is the project's.

```sh
mw page make "Handbook"
mw page make "Deploying" --under "Handbook"
mw page make "Rolling back" --under "Deploying"
mw page move "Rolling back" --under "Handbook" --before "Deploying"
mw page move "Rolling back" --top
mw page show "Deploying"
```

`--under` names the page it goes under and `--top` makes it a wiki of its
own; `--before` names a page beside it that it goes before, and without
it it goes at the end. Every page under it goes with it. A page cannot go
under itself or a page under it, and a page moves among its own project's
pages (or its own workspace's): moving a page never makes it another
project's. A page, with every page under it, is given to another with
`mw page move <page> --project P` (or `--workspace W`), and comes out from
under the page it was under to stand at the end of the pages there. `mw page show` says where a page is and the pages under
it. The Pages panel draws the same tree: a page that holds pages folds,
and a page is dragged under another or moved with **Move to…**.

## A project's library: documents as pages

A project's library (its documents, the Markdown files of a folder, see
[A library](library.md)) is a wiki in the same tree. The Pages panel has
each project's libraries as a line of its own beside the wikis of pages, after
them: a line a project, by the project's name and with the project's mark,
folded until you open it. A project with one
library has its folders and documents directly under its line, which opens
the library; one with several has a line for each library under its own. A
library you may not read has no line, and neither has a project that has no
other. Wherever else a library is named (over a document's title, in the
pages offered for a link, in what links to a page, by `mw page list`) it is
called by its project and its name (**Shop Docs**), so that no two read the
same; a project's **Docs** line under Resources unfolds into the same pages.

- **Its folders and documents are the pages under it**, by name. A folder is
  the page of what is in it, unless a document beside it is called what it is:
  `howto.md` beside a folder `howto/` is one page, the documents in the folder
  under it, as the pictures pasted into a document are kept in the folder
  called what it is.
- **A document stays the file it is, and is drawn as every page is.**
  Pressing it opens it as a page, with the head, the editor, Contents, the
  margin's comments, visuals and drawer a page of a wiki has: it is written
  in place and saves itself a second after typing stops, by several people
  at once, and its file is written each time and nothing else of it. Its
  title is its file's heading. An agent reads, writes and diffs it as it
  always did, and a file another program writes is the page the next time
  it is read. Besides what every page has, a document has what a file has:
  **Source** at its head (its Markdown as the file says it, written in as a
  file is), **Preview** as published, its pictures, Share where its library
  marks documents public, its properties under its title where its library
  declares any, and its file in its drawer's Details.
- **What it has of a page** beside its words (its summary, icon, cover,
  whether it has a discussion, its status, who follows it, its visuals and
  how a site draws it) is kept beside its file in the factory's own data,
  never in the file: `mw page icon shop-docs:guides:install 📘` writes
  nothing into `guides/install.md`. A block of settings at the top of the
  file that says `icon: 📘` stands over that, as it does for any field.
- **Its discussion is off until it is switched on** (its Details, or `mw
  page discussion shop-docs:guides:install on`): until then nothing is said
  on it as a whole, by any door, and what is said on a few of its words is
  taken as always. Once on, it is followed, answered and given a status as
  any page is. What was said on a document as a whole before documents were
  pages is kept and read with it. A library and its folders have no
  discussion of their own: each of their documents has one, and `mw page
  discussion shop-docs on` says so.
- **Its history is its file's.** History in its drawer lists each commit of
  its project's git repository that changed its file, by who wrote it and
  its first line, with what the file says now where that is not committed
  yet; Compare and Restore work on them as on any page's revisions. A
  project that is no repository has only what the file says now.
- **New page** in a library's page's menu asks the title first and makes a
  document named by it in that page's folder (`guides/first-steps.md`, the
  next free name where that is taken), the title its heading;
  `mw page make "First steps" --under shop-docs:guides` does the same.
- **Moving a document moves its file.** Dragged in the Pages panel under
  another page of its library, or with Move to… in its menu or its Details
  (`mw page move shop-docs:guides:install --under shop-docs:howto`), its
  file goes into that page's folder, with the folder called what it is (its
  pictures and the pages under it), renamed on the disk so that git and
  every program see the move. Its id is its new place's, and what was the
  old id's goes with it: what was said on it, what it has of a page, and
  every link to it, by its id in any page or document and by where it is in
  a document of its project (and its own links to other files, from where it
  is now), written as any change of those pages is. A document goes under a
  page of its own library only, never to the top or into a wiki of pages,
  and among those beside it it stands by its name. A library and its folders
  are not carried: they are where their files are.

A library's pages are known by their documents' ids: `shop-docs` is Shop's
`docs` library, `shop-docs:guides` its folder `guides`, and
`shop-docs:guides:install` the document `guides/install.md`. `mw page list`
prints each with its file, and `mw page show shop-docs:guides:install` reads
it. Links are where they are written: a document linking to a page
(`[the rule](topic:@-topics-3)`) or to another document by where it is
(`guides/install.md`) is among what links to it, and nothing is rewritten.
A project's site names a document in a route as it names any page
(`"page": "shop-docs:guides:install"`), and the library as a wiki (`"wiki":
"shop-docs"`), its folders and documents the pages under it; the pictures
kept beside a document's file are put out with it. The library's own page (its list of documents, its views) and the pages
`std/site` writes it out as read the same documents: the list draws a
document's icon before its title, and the pages written out are as they were.

## A page's icon

A page may have an icon of its own: an emoji, or one of the client's own
drawings. It stands before the page's title wherever the page is named
(the Pages panel, its tab, a link to it, a search's results and the
inbox) and large above its title on its page. A page with none shows a
plain page.

On the page, point at its head and press **Add icon** above the title, or
press the icon it has: the picker offers emoji and the drawings, each on a
tab of its own, with a box to find one by name and **Remove**, which
brings back the plain page. From a terminal:

```sh
mw page icon "Handbook" 📘
mw page icon "Deploying" rocket
mw page icon "Deploying" none
```

A drawing is named as the picker names it, in small letters and dashes
(`book-open`), and is drawn in the colour of the text, as the plain page
is. On the picker's **Icons** tab it may be given one of the theme's
colours instead, which is written after a colon (`mw page icon Handbook
book-open:blue`, or `--colour blue`): grey, accent, amber, green, blue,
red, purple, rose or olive. An emoji keeps its own colours. The icon is the page's `icon` field, so `mw record set
<page> icon=📘` does the same, and each change is a line of its history.

In the Pages panel, a page that holds pages shows its icon, which turns
into the arrow that folds it while the line is pointed at; on a phone the
arrow is always there.

## A page's cover

A page may have a cover: a wide picture across the top of its page, above
its icon and title, which the icon overlaps. It is on the page only, never
in the Pages panel. Point at the page's head and press **Add cover**
beside Add icon: the picker has three tabs.

- **Gallery**: gradients and plain colours made of the theme's own, so
  each reads in the light and in the dark.
- **Upload**: a picture chosen from the computer, pasted or dropped. It is
  attached to the page, so whoever may read the page reads it, and nobody
  else.
- **Library**: the pictures of the page's project's libraries, each read as
  its library is: whoever may not read the library sees a plain band. A
  page of a workspace has no library.

Point at the cover for **Change cover**, **Remove** and, on a picture,
**Reposition**: drag the picture up or down, then **Save position**. From
a terminal:

```sh
mw page cover "Handbook" dusk
mw page cover "Handbook" colour:blue
mw page cover "Handbook" --file harbour.png --position 30
mw page cover "Handbook" --library docs/pictures/harbour.png
mw page cover "Handbook" --position 70
mw page cover "Handbook" none
```

The gradients are dusk, dawn, sea, forest, ember, orchid, slate and
meadow; the colours are those an icon may be drawn in. The cover is the
page's `cover` field (`attachment:<id>`, `library:<path>`,
`gradient:<name>` or `colour:<name>`) and the position its `cover_position`
field, from 0 (the picture's top) to 100 (its foot), the middle where it
says nothing. Anything else written there is refused, and nothing in it is
ever fetched from anywhere. Each change is a line of the page's history.

## Its page

A page opens as a page of its own, and its address is the words of its
title and its number (`/page/why-the-build-is-slow-3`), wherever it is in
its wiki. The number alone says which page it is: a link shared before the
page was renamed or moved still opens it, and the address bar then says its
address as it is now. An address of before, by its title
(`/page/Why the build is slow`, or `/page/Handbook/Deploying` for a page
under a wiki) or by its id, still opens it. At its head
are its title and, where it has a status, how it stands (open, answered,
closed or standing). At the right of its head, after Follow and the
others, the gear opens its **drawer**, which holds the rest of it, a tab
each:

- **Details**: its title and properties, how its page is drawn on a site
  (**Page**), whether it has a discussion; its status, which whoever may change it chooses there, or
  **Not tracked** for none (**Add status** where it has none); where it is
  (its project, or its workspace); the page it is under in its wiki, and
  **Move to…**, which moves it as the Pages panel does; who made it and
  when; who follows it.
- **Comments**, with how many replies it has (`Comments (3)`): the reply
  that answered it first while it stands answered, then a box that begins
  a new chain, then the replies as a tree; with its discussion off, the
  sentence that says so and, for whoever may change the page, the switch
  to turn it on. Only an article's drawer has Comments: a thread's replies
  are the page itself. A reply posted is drawn at once where it will
  land, faint and saying *Sending…* in place of its time, the box emptied
  and its button saying *Posting…*, until the daemon has kept it; one it
  refuses is taken back out, its words back in the box with what the daemon
  said under it.
- **History**, with how many revisions it has (`History (12)`): each
  revision of what it says.
- **Visual**, where it has any: the moving pictures agents made of it.

Its status, pressed by its title, opens the drawer at Details. The drawer
opens again at the tab it was last open at.

The page itself is one of two things, by how it stands and what it
holds:

- An **article**: a page that is no tracked question (it is standing, or
  has no status) whose post says something, and every such page of a wiki
  under another page, written or not. The page is the article alone: its
  summary, its post (the article), and the pages under it, listed at its
  end.
- A **thread**: a question tracked as open, answered or closed, whatever
  its post says, since a question is talked out; and any other page with
  its discussion on and no post. A page whose discussion is off is always
  an article. Under its head are its summary, the reply that answered it, a
  question's post, the pages under it and its replies.

Every part is there only where it says something. The **summary**, what
is known now in a few lines, is drawn only once somebody writes one:
**Add summary** at the head adds it, and emptying it (or **Remove
summary**) takes it away again. **Write an article**, at the head of a
thread that is no tracked question, makes it an article to write in; an article saved empty that is no page of a wiki is a
thread again. A question with no post offers **Add post** instead, which
writes it in the thread; a question taken off tracking (**Not tracked**,
or Standing) whose post says something is an article. Nothing else is
kept to say which a page is.

A page made under a page (**+ New page**, or the `+` of its line in the
Pages panel) opens as its article, its title chosen to be written and its
post under it. A wiki made with **New discussion** from the panel's head
is a thread until something is written in it: its first reply is its
first post, and Write an article makes it an article; one made with
**New page** is an article at once.

An address of a page opens its page, with no drawer; one that ends in
`#comments` opens its drawer at Comments, and `#comments/r-42` at the
reply said at 42, marked and brought into view (`#talk` and
`#talk/r-42`, as they were written before, open the same); `#history`
opens it at History, and `#history/3` at the third revision; `#details`
at Details; `#s/rolling-back` opens its article at the heading Rolling
back. An inbox line of a reply, a search hit on one and a link to one
open the page so, at that reply; on a thread, the reply is marked on the
page itself. Which tab the drawer is open at is kept while the page is
open elsewhere, and the address bar says it.

### Contents and sections

An article with three headings or more has **Contents**: its headings
listed in the order they stand, each under the heading before it that
stands less far in, numbered (`1`, `1.2`). On a wide page they are a
column at the article's left that stays in view however far it is
scrolled (and scrolls by itself where it is longer than the window), the
section being read marked; on a narrow one, a box at its top, folded
until it is pressed, which folds again once an entry takes you to its
heading. Each entry is a link to its heading, reached by the keyboard
like any link. **Hide** puts the Contents away in every article for you,
kept with your account like the rest of Aa: a small **Contents** in their
place shows them again, and so does Contents under Aa. An article with
fewer headings looks as it did, and so does a question's post on its
thread, whatever headings it has.

Every heading of an article has an address: the page's, then `#s/` and
the heading's words in small letters with hyphens between
(`#s/rolling-back`; a second heading called the same is `-2`, and words
in any script stay as they are). Pointed at, a heading shows a link mark
that copies its address. To whoever may change the page it also shows
**Edit**, which opens the article to be written with the cursor at the
start of that section: the whole article is still the editor, so a
change that runs over into the next section is one change. **Save**, or
**Cancel**, returns to reading the article at the section the cursor
was in. On a touch screen, where nothing is pointed at, both are always
shown, faintly. A question's post has no such addresses: Edit at the head
opens it whole.

The summary and the post (an article, or a question's post on its
thread) are read, by whoever may change them as by anybody else, until
**Edit** at the head is pressed, which opens both to be written in place;
the summary also has a small Edit of its own beside it. One that says
nothing yet (a new page, an article begun by Write an article, a post begun
by Add post, a summary just added) is open to be written at once. What is
typed is kept with **Save**, which returns it to reading, or with Ctrl and
S, which leaves it open; until then the page says it is not saved, and
keeps it while another tab is shown, or another tab of the client.
**Cancel** leaves it, asking first where something typed would go.

**Design** at the head of the page (where Aa was) opens its **Design
panel** on the right, in its drawer (a sheet at the foot of the screen on a
phone, the page above it to press a block on), and
pressed again closes it; so do Alt, Shift and B, and the command palette's
*Design this page*. Its first part, **For you**, is how the page reads for
you, Aa's six: its text a size
larger or smaller, its width the usual measure (Standard) or the page's
(Wide), the client light, dark or as your system asks, whether a
long article's Contents are shown or hidden, its **Typeface**: Sans,
the client's own letters, or Serif, a book's, for an article's text, its
headings and its title (a thread, its replies and the rest of the client
keep their letters), and where its column stands. Each is kept with your
account and is the same on a library's documents; System has them under
Appearance. A page peeked at in the drawer has Design in its head too,
where its Aa stood: a panel floating under it whose For you is the size of
its text there alone and whose This page is its own rows, with **Design it
whole**, which opens it in a tab with its whole Design panel.

**This page** is the page's own, for everyone who reads it, saved as each is
changed, as its words are (no Save for everyone): first the **Web page**
switch (On: drawn as a web page; Off: a plain document), then its template,
width, cover and colours, then its **Scheme**, **Typeface** and **Text**,
the same rows as the Page group of Details. Scheme, Typeface and Text are the
page's own look from its design library: one of its colour schemes (Light,
Dark, Accent: the whole page on that ground, its words and what is drawn on
it in the scheme's colours), one of its font families (Sans, Serif, Mono)
and one of its text sizes (Small, Body, Large, Display) for the article's
words; each **The site's** where it says none. They are drawn at once, here
for everyone who reads it and on its site the same, the site wearing them on
the page's article (a scheme, a typeface or a size the library has not is
drawn as none and said among the publish's notes). Whoever chose a text size
or Serif of their own under For you reads in theirs here; a site always draws
the page's. In a project with no design library yet, This page says so
first, that its templates, widths, colours, schemes, typefaces and text sizes
come from one and that until then its blocks are those that ship, and offers
**Make one**, which gives the project the library that ships (`mw design
init`), its choices offered as soon as it is made; whoever may not make one
(who may not write the page, or run blueprints) is told so in its place. On,
the page is drawn as a web page where it is read here: in its library's
typeface, its column as wide as its width says (the library's wide one
where it says none, unless you chose a width of your own), its sections
across it edge to edge one after another, its columns as cards. Its words
are not changed by it. A site draws a page so whatever it says. It is the
page's field `page_web`, `mw page web <page> on|off`.

**Preview** draws the page at a phone's (390) or a tablet's (768) width in
place, its blocks laid out as they are there, and at a desktop's as it is;
yours alone, and only while the panel is open. While it is open, a layout
block pressed on the page is **the block chosen**: outlined, and named in
the panel by its kind, its id and its first words; one that says no id is
given one, a line `id:` written into its own text (*A block's id*).

**The block chosen** shows a section's, columns' or cards' style (*Its
style*, under *Laying a page out*) as choices of the library's tokens,
called by their names (Background: Surface raised, Spacing: 8 · 64px,
Text: Display, Scheme: Dark), Align and Columns as words; **Every width**,
or one of the library's narrower widths (Tablet, Phone), where each says
what holds there from a wider one (As wider). Each change is written into
the block's own text where the page is written, live for everyone and
undone as any change of the page is. A key that does not read is shown
with its sentence under it, and one it has no row for (a section's
`columns`, a width the library has not) under *Not drawn*, with **Take it
out**. A library made before the text sizes and schemes shipped is offered
**Add those that ship**, which puts them in its tokens.

**Blocks** puts on the page what its `/` menu offers and each component of
its design library: after the block chosen, or where the caret is.

### Branches

A **branch** is a concept of a page kept as a page beside it, with a
name: Calm, Bold. The Design panel's **Branches** lists the page and its
branches, the one open marked *Open here*. **Make** names a new one and
makes it from the page, or from one of its branches (*From Calm*): a copy
of the page's text and its settings (template, width, cover, colours and
the Web page switch). Its title, icon and place are its page's.

A branch is a page in every other way: it is written in place, live with
whoever else has it open, in a room of its own; it has its own History;
it goes to the Trash and comes back as a page does, and goes there with
its page, and comes back with it. It is in no page's tree, in no list of
pages, on no route of a site (a route that names one draws it as not
there) and in no search: it is reached from its page. A page that has
branches says so over its words (*2 branches: Calm, Bold*), and a branch
says whose it is.

**Open** opens a branch where the page was; **Beside** draws it beside the
page in the same view, each written by its own editor (one over the other
on a phone). From a branch, Beside draws the page or another branch beside
it, so two branches can be read side by side. **Put away** takes it away.

**Choose…** makes a branch's text and settings the page's, as one revision
of the page, which its History names (*chosen from the branch Calm*). The
others are kept, or sent to the Trash (*Send the others to the Trash*);
the one chosen is kept. Making and choosing a branch take writing the
page; whoever may read the page reads its branches.

```sh
mw page branch Shop make Calm
mw page branch Shop make Bold --from Calm
mw page branch Shop
mw page branch Shop choose Calm --trash-others
```

A branch's id is a page's (`@-topics-12`), which `page show`, `record set`
and an agent's turn take as any page's: an agent drafts a concept on a
branch of its own as it writes any page. The page it is of and its name
are its fields `branch_of` and `branch`, written by these doors alone.
A library's document has no branches yet.

## History

Each change of the title, the post or the summary is kept as a revision of
the page, whole, by whatever door it came through: the page, a table's
row, `mw record set`, a blueprint, an agent (`GET
/api/pages/<page>/revisions`, oldest first, each saying who made it by
name and the blueprint it came through, where one made it). **History**
lists them newest first: who made each, when (how long ago, and the moment
whole on hover), what it changed (title, summary, article; on a thread,
whose post is no article, title, summary, post), and that a blueprint made
it where one did. Whoever may read the page may read its
history.

A revision chosen shows the page as it read then. Two chosen by their
boxes and **Compare**, or **Compare with the one before** on a revision,
show what changed between them, part by part: the words added marked in
one colour and those removed in another, struck through, each said as
added or removed to whoever hears the page. Lines are matched first, and
the words of each run of lines that changed after.

**Restore this version**, on any revision but the latest, to whoever may
change the page, asks once more and sets the title, the post and the
summary back to what that revision said, through the same door any change
goes through: so the restore is a revision of its own, which History says
restored the earlier one, and nothing is lost by it.

## Tables

A table is written in the post, or in a reply, as its lines: a line of
its headings with pipes between them, a line of dashes under it, and a
line for each row.

```
| Practice | Minutes a day | Studies |
|:---------|:-------------:|--------:|
| [Breath](topic:@-topics-4) | 10 | 12[^1] |
| Body scan | 20–45 | 7 |
```

It is drawn as a paper's tables are: a rule over it, one under its
headings and one under its last row, thin rules between rows, none between
columns. A colon at the left of a column's dashes sets its words at the
left, at both ends in the middle, and at the right alone at the right,
as figures are, lined up. A cell holds what a line holds: marks, links,
links to pages and footnotes' markers; a pipe that is a cell's own is
written `\|`. A row with fewer cells than the headings has empty ones,
and the table ends at an empty line or a line with no pipe. One wider than
the column scrolls sideways in its own box, a shade at the edge that has
more, never the page. Tables are drawn wherever words are: a post, a
reply, a channel's message, an agent's answer.

While a post is written, a table (and a diagram, and a box) is drawn as
it is read. Its lines as they were written show only when asked for:
**Edit as text** at its top right, Enter with it chosen (a press on it,
or the arrows, choose it), or Ctrl, Shift and E beside it. They are
edited as text and saved as they were, and **Done** or Escape draws it
again: nothing else of the post is changed by opening it and saving it.
An editor of tables by their cells is not in this version.

## Pictures and diagrams

A picture goes in a page's post or a reply by pasting it, dropping it
on the text, or choosing it: with **Picture or page** in the post's `/`
menu, or the paperclip under a reply's box. It is attached to the page
and written into the text on a line of its own:

```
![How a sale goes](attachment:ratt_1m88s7raa1k5p5we "side")
```

What is in the brackets is its caption, said under it. Chosen in the
post, a picture has a small bar over it: **Side** has it stand at the
side of the column with the words going round it (on a wide screen; on
one as narrow as a phone it stands across), **Across** has it stand
across the column, and the box beside them is its caption. Written by
hand, `"side"` after the address does the same, and nothing there means
across.

- PNG, JPEG, GIF, WebP and SVG are drawn, at most as wide as the column;
  pressed, a picture opens whole in a tab of its own.
- **A video or a sound plays where it is written**, put in the same way
  (pasted, dropped or chosen, or written by hand as
  `![The first film](attachment:ratt_…)`): a WebM, MP4 or Ogg film in
  the browser's own player, as wide as the column (or at the side, with
  `"side"`, as a picture stands; in a table's cell never too small to
  press Play), its caption under it, and an MP3, WAV,
  Ogg, M4A or FLAC sound in a player a line long. Nothing plays until it
  is pressed; until then only what says how long it is is read. The
  factory hands a film over a part at a time as the player asks, so a long
  one starts at once and plays from anywhere in it. A QuickTime film
  (`.mov`) is not one a browser says it plays: it is a link to save it.
- Everything attached to a page is listed under **Attachments** in its
  Details (the gear at the right of its head): each with its name, how
  big, who added it and when, **Save** and **Remove**; pressed, it opens
  over the page, a film or a sound played there, the others a step away.
  A file dropped there, or chosen with **Choose a file**, is attached
  without being put in the text.
- **A `mermaid` block of code is drawn as a diagram**, in the post, a
  reply or an agent's answer alike: write the block between ```` ```mermaid ````
  and ```` ``` ````. It is made smaller to fit the column only while its
  words still read (at about 11px); one that would be smaller still is
  drawn where its words read and scrolls sideways in its box, a shade at
  the edge that has more. Its box is fitted to what it draws, with no empty
  band and nothing cut off; a gantt is drawn as wide wherever it is read.
  It is in the page's light or dark and the page's own colours: a pie's
  slices and a mind map's branches are eight hues told apart from each
  other and from the page, the same in light and dark. Pressed, or by
  **Open** under it, it opens whole over the page, as large as it was
  drawn (Escape puts it away), **Full screen** gives it the whole screen,
  as large as the screen holds it whole (Exit full screen or Escape puts
  it back), and **Code** shows what it was drawn from.
  One that cannot be read is shown as its code with a faint line saying
  what is wrong. Nothing in it runs and nothing is fetched to draw it. The
  ELK layout (`layout: elk`) is not in this version: such a diagram says so.
- **An SVG is drawn as a picture** too: draw a diagram in any program that
  writes SVG and put it in as one. Nothing in an SVG runs.
- An attached page (`.html`) put in the same way is drawn in place as a
  view, in the box and with the rules a channel's views have ([Views](views.md)).
  Under it, beside its caption, **Open larger** shows it in a dialog over
  the page and **Full screen** gives it the whole screen; it goes on as it
  was in each, and back in the text, since it is never loaded again.
- A picture is the page's, so whoever may read the page may see it and
  nobody else. Its address is the attachment's id, which no revision and
  no new title changes. One that was removed, or that is not the reader's
  to see, is drawn as a line saying so.
- A picture at an address somewhere else (`https://…`) is never fetched,
  since the factory sends nothing anywhere unasked: it is drawn as a link
  with its caption.

From a terminal, a file is attached with `mw record attach <topic> <file>`,
which prints its id, and the line above is written into the text with
`mw record set` or a reply. A film is the same:
`mw record attach @-topics-12 promo-v3.webm` prints its id, and the line
`![Promo, third version](attachment:<id>)` plays it there. The most a file
attached may be is 32 MB.

## Blocks of code and hidden tests

Where running blocks is on (System › Code blocks, or `mw code on`), a
block of code in a language the factory runs has **Run** under it, for
whoever may change the page: it runs behind the wall with no network, held
to the runner's time, memory and output, and what it printed is kept under
it ([Packages](extensions.md), *Running a page's blocks of code*).

A block may have **hidden tests**: a challenge, its tests kept from whoever
solves it. Its fence names them after its language:

````markdown
```python tests=rate
def rate(d):
    return 0
```
````

That reads as a block of Python anywhere the page is read as Markdown; the
tests themselves are not in the page. They are kept beside it by the
factory, by the page and that name (letters, digits, `-` and `_`), and only
whoever may change the page reads or changes them: in the client they are
folded under the block as **Tests (hidden)**, to be written and saved
there. Kept apart, they go out by no other door: not with the page or its
record, its revisions or its history, not in a search, on a site, in a
library's document's file or its repository, nor in what is said of a
change.

- **Run** joins them after the block, in the same file, and runs the two
  as one program, held to the runner's limits as any block is. What the
  tests call is what the block defines (in C, the tests are where `main`
  goes).
- **How many passed** is said over what it printed. Tests that print a
  line each as TAP does (`ok - rate(1) is 2`, `not ok - rate(2) is 4: got
  0`, and `1..3` where they say how many there are) are counted one by one;
  each that failed says its words. Tests that print none are one test,
  passed where the program ended well, and failed with the last line of
  its errors (`AssertionError: rate(2) should be 4`).
- **What a reader sees of a failure** is the assertion's message, never
  the test's source: a line of what the run printed that shows a line of
  the tests (a traceback's, a compiler's) is said as `(a line of the
  hidden tests)`, in what is kept of the run as well, which everybody who
  reads the page may see.
- Somebody runs the tests without reading them, so a block whose hidden
  tests somebody else kept is asked of once before it runs, for each text
  of them, as a block somebody else wrote is.
- The tests run in the same program as the block, so a block written to
  print its own file could print them: hidden keeps them out of sight and
  out of every door, not out of reach of the code run with them: they are
  for practising, not for grading somebody.

A blueprint keeps a block's hidden tests with `code.tests` and runs a
block with a solution in place of its starter with `code.run`'s `code`
([Blueprints](blueprints.md), *Running a page's block, and its hidden
tests*); a program does the same with `PUT /api/code/tests` and `POST
/api/code/run`.

## Links and sources

A page that rests on another page, or on something outside, says where it
came from: it links the pages it names, and gives its sources as
footnotes, gathered at the end of its article.

**A link to another page** is typed as `[[` and the start of its title,
in the post or in a reply's box: the pages are offered by title, each
with the wiki it is in, as `@` offers people, and the one chosen is
written as a link to its id, with its title as the words:

```
Many frogs died of [Chytrid fungus](topic:@-topics-49).
See [what Ada said](topic:@-topics-49#817039).
```

The second leads to one of its replies, by the number `mw page show`
prints. The words are the writer's, as any link's are; where the link
leads is the page's id, so a new title or a move to another wiki changes
nothing of where it leads (pointed at, a link says the page's title as it
is now). Pressed, it opens the page, or the page at the reply. A link to a
page that was removed, or that the reader may not read, is drawn as *a
page you cannot open*, and the words written for it are not shown.

Pointed at for a moment, or reached by the keyboard, a link shows a card
of where it leads, as reading sites do: the page's title, its wiki and the
page above it, the first lines of its summary (or of its article, where it
has none) as plain text, and how many replies it has, with **Open**; a
link to a reply shows who said it and its first lines. Escape puts the
card away, and on a touch screen a tap opens the page with no card. The
card says nothing of a page the reader may not read: a link to one shows
none, and a link to one in what the card quotes is said as a page they
cannot open. A page is read once for its card while the client runs, and
again only after something is said of it.

**A link to somewhere outside** (`https://…`) is drawn with its site's
small icon before it, and a paragraph that is nothing but one such link is
a **bookmark**, drawn as a card: the site's icon and name, with the day
the article was written at the right of that line where its page says one,
its headline, a line of summary (the link's title, where the writer gave
one, over the page's own) and its picture. A run of them is a feed. What
they show is fetched by the factory once, as the link is first written
into a page of a wiki or a library's document, whoever writes it (a person
in the client, a blueprint through its file action, an agent), and kept;
never as a page is viewed, and nothing at all while the factory's setting
to fetch icons and bookmarks is off (System, Links, for whoever manages
the factory). Pressed, a link offers two ways at the pointer: **Open in a
browser tab**, and **Open beside**, which shows the page in the drawer:
the page itself, in a frame, where the site lets itself be framed (as the
factory found when it fetched it), and otherwise its article as the
factory read it once, its picture over it. The drawer's head is one line:
the » and the site, then **Open in browser**, with **Properties** before
it where the link is a row of one of the project's tables, which opens
that row's properties over the page and closes them again (closed until
you first open them, then as you left them). Ctrl (Cmd on a Mac) with a press opens a browser tab at once,
as browsers do; Alt+Enter opens the link that has the keyboard (or that
the caret is in) beside, and Alt+Shift+Enter in a tab. Appearance's
*Links open in* chooses one way for every press instead of asking.

**Linked from**, at the end of a page's article, lists the pages that link
to it, each with the wiki it is in, each opening it; it says nothing where
none do. Every page of a series carries the same series box, so the pages
whose only link is such a box are gathered at its end into one folded
line for each series (*3 pages of the series Meditation*), which unfolds to
them; a page that links from its words or another box is listed as any
other. It is read from what the pages say now (their posts and
summaries and the boxes in them, never what is written as code), so a link written, changed or
taken out is there at once.

**A source** is a footnote: a marker after what it supports, and a line of
its own, anywhere in the post (at its end, usually), that says what it is:

```
Chytrid fungus killed whole species of frogs.[^1]

[^1]: Ada Lovelace, *Notes*, Taylor, 1843. https://example.org/notes (checked 2026-11-25)
```

A marker is drawn as a small raised number, numbered in the order the
markers are first used, whatever their labels; pointed at or reached by
the keyboard, it shows its source, and pressed it goes to it. The end of
the article gets **References**: the post's sources, numbered, each with
a way back to where it is used. An address in a source is a link, and is
never fetched. In a reply, its sources are listed under it.

**Notes**, **See also** and **External links** are headings the writer
adds to the post where a page needs them, as an encyclopedia's are: a
heading and a list under it. Nothing draws them by itself.

An agent asked on a page is always asked to do the same: to give its
sources for what it states as a fact as footnotes in this form, and to
link the pages it names. No page turns that off, since that would need a
setting kept for it.

## Boxes and notes

An article can have the parts an encyclopedia's pages have besides their
text: a box of key facts at its side, a box of the pages that go
together with it, and a note at its top that points elsewhere. Each is a
block of code in a language of its own, written in the post like any
other, so it is text that an agent can write and that every revision
keeps. In the post's `/` menu, **Info box**, **Series box** and **Note at
the top** put one in to be filled in, and `[[` inside one puts in a link
to a page.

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

`title:` is needed; `picture:` is a picture attached to the topic, as
in a picture's line above, and `caption:` is said under it. Every other
line is `Key: value`: what comes after the first `: ` is the value, which
may hold links to pages and plain links (never fetched). `title`,
`picture` and `caption` are the box's own only as written here, in small
letters: `Title: …` is a fact.

**A series box** is a title and a link to a page a line, grouped under
`## ` lines where there are groups:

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
`place: end` puts it at the end of the article's text instead, where a
series shared by many pages usually goes. Write the same box in each page
of the series, and each marks itself.

**A note at the top** is a line or two (three at most):

````
```note
This page is about frogs as animals. For frogs in stories, see [Frogs in culture](topic:@-topics-9).
```
````

It is drawn in italics, further in than the text, over everything of the
article. Only the first note is drawn there; another is drawn where it is
written.

On a page's article the boxes stand at the right of its text while the
page has room for both side by side, and above its text, under the note,
where it has not (on a phone, or a page narrowed beside another). An
article with Contents too has them at its left, its text in the middle
and its boxes at its right where the page is wide; narrower, the
Contents fold above the text first, then the boxes go above it too,
under the note and over the folded Contents.
Anywhere else (a reply, a question's post) a box is drawn where it is
written. Whoever may change it sees the boxes drawn in the editor too,
and changes one with **Edit as text**. A block that cannot be
read is shown as its code with a faint line under it saying what is
wrong. The links in boxes are links like any other: they lead where they
say and count in **Linked from**. An article with none of these looks as
it did.

## Laying a page out

A page shown on a project's site can be laid out with blocks, typed with
`/` as every other block is: **Two columns**, **Three columns**,
**Section** (a band on a colour of the project's design library),
**Cards**, **Button**, **Gallery**, **Component** (one of the design
library's, as the Design page draws it) and **Form**. Each is a block of
code in a language of its own, so the page stays text an agent writes
and a person can compare: a few `key: value` lines, then what it holds,
a column or a card ending at a line `---`. A block that holds blocks of
code is fenced by four marks:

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

**Typed in place.** A section's, each column's and each card's words are
written where they are, as the rest of the page is: headings, lists, marks
and links typed as anywhere else, live with whoever else has the page open,
the block drawn as the page draws it. Its `key: value` lines are not shown
(the Design panel changes them), and nothing of the block but the words
typed changes: what is saved is the page's text with those words changed
and every fence, key and line `---` as it was. **Edit as text**, at the
block's top right, shows its text whole, keys first, to change what typing
cannot (a key, a column more or less): **Done** writes it, **Cancel** puts
it away. A block that cannot be read as its layout, a tabs block, a box
and the blocks of keys alone (a button, a gallery, a component, a form)
are drawn and changed with Edit as text, as before. An agent writes the
same text as ever.

**Moved by its grip.** Every block of a section, a column or a card has a
grip of its own beside it, as the page's blocks have: carried, it goes into
another section or column, or out onto the page, the section or column it
would go into outlined and a line where it would land; a block of the page
carried into a section goes in the same way, and a whole section is carried
by the grip in the margin. Its menu's **Move up** and **Move down** (Ctrl
and / opens it from the keyboard) take it a place at a time, into a section
from beside it and out of one at its top or foot. Each is one change of the
page, undone by Ctrl and Z; a column whose last block went keeps an empty
line to type in.

**Its style.** A section, columns and cards say how they are drawn in a
few keys at their top, each a token of the project's design library (or
of the library that ships, for a page of no project), never a number of
pixels: `background` (a colour), `spacing` (the room above and below what
it holds, and between columns or cards), `align` (`start`, `centre` or
`end`), `width` (how wide what it holds is drawn: a width, or `full`),
`columns` (how many to a row: 1 to 3, cards 1 to 6), `text` (a text size:
`text.small`, `text.body`, `text.large`, `text.display`) and `scheme` (a
colour scheme: `scheme.light`, `scheme.dark`, `scheme.accent`, each its
ground, its words and what is drawn on it, in light and dark). Each may be
said again at one of the library's widths, `at.phone.columns: 1`, which
holds below the next wider width (`at.tablet` below a desktop's), the
narrower over the wider:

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

They are drawn the same in the factory and on the site. A key that does
not read (a word where a token is wanted, a token the library has not,
one of the wrong kind, a width the library does not have) is drawn as if
it were not there and said in a sentence: in the Design panel beside it,
under its block in `mw page blocks`, and among a publish's notes.

**A block's id.** Any layout block may say an id: a line `id: hero`
among the `key: value` lines at its top (letters, digits, `-` and `_`,
40 at most). It is what the Design panel, a blueprint and an agent point
at that block by, and since it is the block's own text it stays the
block's as the words in it change, as it is moved, as blocks are put
before it, as it is opened as text and drawn again, and as several
people write the page at once. It is written only where something must
point at the block (the panel gives the block it chooses a short one,
`id: k3f9qa`); a block that says none is no less a block. An agent that
writes a block again keeps its `id:` line. Where two blocks say one id,
as a block copied whole does, the first keeps it. In the factory and on
the site a block is drawn marked with its id (`data-block`), and

```
mw page blocks @-topics-12
```

lists a page's layout blocks in the order they stand, each with its id,
its kind and its first words, a block inside another under it
(`GET /api/pages/{id}/blocks`).

What the menu offers, and what each puts in, is the project's
`design/blocks.json` (a new design library has the ones above), so a
project can offer its own. In the factory they are drawn as the site
draws them; a button leads somewhere only on the site.

**How the page is drawn on the site** is said in the **Page** group of
its drawer's Details (and its Design panel's This page), after its Web
page switch: the template (a component of the project's design library with a
slot), how wide its words are (a width of the library, or the whole
width), how its cover is shown (a band over the words, its title over
it, or none), and a colour of the library for each part of the template.
A route of the site that names a template of its own is drawn in that
one. They are the page's fields `page_template`, `page_width`,
`page_hero` and `page_backgrounds` (`header=color.accent; footer=color.text`),
and its look `page_scheme` (`scheme.dark`), `page_typeface`
(`font.family.serif`) and `page_text` (`text.large`), a branch carrying them
as it carries the rest:

```
mw record set @-topics-12 page_template=article-page page_width=width.wide page_hero=title
mw record set @-topics-12 page_scheme=scheme.dark page_typeface=font.family.serif page_text=text.large
```

## Tabs

Parts of a page can be shown one at a time, as tabs: a day's note with its
Notes, its News and its Markets, each a tab. It is a block like the others,
in the language `tabs`, in which each second-level heading is a tab and
holds what is under it to the next; four marks round it where it holds
blocks of code, three where it holds none:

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

It is drawn as a row of the tabs' names with one tab's words under it: the
first, or the one you chose last on that page, which is kept for you in
this browser. Tab reaches the row; the arrows move along it, Home and End to
its ends, and Enter or Space chooses. In the `/` menu, **Tabs** puts in a
block of three to be named; the block is drawn in the editor as it is read,
and changed with **Edit as text**.

What it holds is the page's own words. Its headings are the page's
headings: listed in its Contents (an entry for one in a tab not shown opens
that tab), read by search as the heading what it found stands under, and
found by an agent or a blueprint that writes, or asks, under `## News` as
anywhere else on the page. Its links count in **Linked from**. Printed, the
row goes and every tab is there one after another under its heading, and so
it is on a project's site and in a library written out as pages. Words
before the first `## ` heading, or no such heading at all, cannot be read
as tabs: the block is shown as its code with a line saying what is wrong.

A question to decide (*Questions answered on the page*, below) written in a
tab is the page's as any other: answered there, kept, and told of, known by
its question in its tab. The tab open has the link mark the page's other
headings have, beside the row; the link it copies opens the page at that
tab. Tabs inside a tab are not tabs: they are shown as their code with a
line saying so, and nothing in them is read as the page's (its headings,
links or questions). Put them beside the block, or make each a heading
under the tab.

## Replies

The box over the replies (*Say something on this page*, sent with
**Post**; in the drawer's Comments, for an article) begins a new chain; **Reply** under any reply answers that one, and is
drawn under it. Replies nest eight deep; one written to a reply at the
eighth level stands beside it. A chain longer than five starts folded
after its third reply, and says how many are under the fold.

```sh
mw page reply "Why the build is slow" "Linking is most of it."
mw page show "Why the build is slow"
mw page reply "Why the build is slow" "Which linker?" --to 42
```

`mw page show` prints the topic and each reply with the number it was
said at, further in for each level; `--to` takes that number.

## Status: answered, closed, opened again

Not every topic is a question. A wiki's page, or a thread that gathers what
is known, has no use for open or answered, and has **no status**: nothing
is shown beside it, its replies have no **Mark as the answer**, and an
agent asked in it is told none. That is how a topic is made where nothing
is said. Give it one where it is a question to be answered (`open`), or
something never answered and kept up to date (`standing`):

```sh
mw page make "Which linker" --status open
mw record set @-topics-1 status=open
mw record set @-topics-1 status=
```

`status=` with nothing takes the status away again, as it empties any
field. A topic with no status is answered by nothing until it has one.

A reply is marked as what answered the topic with **Mark as the answer**
under it, and the topic is then answered; **Not the answer** takes that
back and opens it again. **Close**, at the head of its page, closes it,
and it is listed under Closed; **Open again** brings it back.

```sh
mw page answer "Why the build is slow" 42
mw page answer "Why the build is slow" --none
mw record set @-topics-1 status=closed
mw record set @-topics-1 status=open
```

A topic that is never answered and is kept up to date (how branches are
named, say) is `standing`; where every page is so, it is better left with
none. Its title, post, summary and status are
changed as any record's are (`mw record set <topic> summary=...`), from
any door alike.

## Moving and following

```sh
mw page move "Why the build is slow" --project shop
mw page follow "Why the build is slow"
mw page follow "Handbook" --with-pages --often daily
mw page follow "Why the build is slow" --not
```

Whose a page is (`--workspace` or `--project`, which takes every page
under it along), the page a page is under, and who follows it, are
written by these commands (and the routes under them) and by nothing
else; a page and the page above it are always of one project or
workspace. A page given back from the Trash goes back under the page it
was under where that is still of its own project, and is otherwise a
wiki of its own, which is said. A topic of a project
that is taken out of the factory goes to the usual workspace, and one of
a workspace that is taken away goes where that workspace's things went.

Whoever follows a page is told in their inbox when it changes: when
somebody replies on it, changes its title, body or summary, marks it
answered, closes it, opens it again, marks it standing or takes its
status away, or moves it
under another page, to the top, or to another workspace or project. Putting it in another order among the pages beside it tells
nobody. Nobody is told of what they did themselves. A page has one line
in each follower's inbox, which each change raises again (unread, and
counted), saying who changed it last and what that did, and opening the
page, at the reply where that was a reply: ten quick saves are one line
counted ten times. Following a page follows that page alone, not the
pages under it nor the wiki above it, unless it is followed with its pages
(`--with-pages`, or **This page and the pages under it** on its Follow
button): then a change of any page under it, and a page made under it
later, raises its line, which opens the page that changed. Somebody who
follows a page and a page above it is told by the line of the nearest.
How often you are told (at once, hourly, daily or not at all), and
following boards, tables, libraries, channels and projects, are in
[Following](following.md). A follower who is named in a reply
is told by their line of the page, not named besides. Somebody who may
no longer read the topics is told nothing of them, and the lines they
have are not shown while that lasts.

## The graph

**Graph**, at the head of the Pages panel (the mark of three dots and
the lines between them), or *Open the graph of the workspace* from the
commands (Ctrl, Shift and P), opens a tab that draws the workspace the
panel is of as a graph, as Obsidian draws a vault: every page of its
wikis, every document of its projects' libraries, every card and every
record of its other tables, a dot each, and a line for each link between
them. A page or a document links to what it links to in its words
(*Links and sources*, above; a document also to another of its library
by where that is, `[the kiln](guides/kiln.md)`); a card to the card it is
part of and the cards it fixes; a record to each record a field of it
names. Each kind has a colour of the theme's, said in the filters, and a
dot is larger the more it is linked; the names of the most linked are
drawn, and in a small graph every name.

At its head the graph can be narrowed to one project (which leaves out
the workspace's own wikis), to some kinds, and to the things whose titles
hold some words; **2D** and **3D** draw it flat or in depth. Flat, it is
moved by a drag and zoomed by the wheel (or two fingers); in 3D it is
turned by a drag, zoomed by the wheel and moved by a drag with the right
button. Pointed at, a dot lights itself and what it is linked to and dims
the rest. A browser that cannot draw in 3D (no WebGL 2, or it turned off)
says so in a sentence, with a way back to the flat graph.

Pressed, a dot opens the drawer with what is known of it: what it is and
where it lives (its workspace, project and table or file), the first
lines of what it says, when it was last edited and by whom, **Open** (its
page, its card on its board, its row over its table, its document), and
what it links to and what links to it. Each of those goes to that thing
in the graph, its drawer with it; the mark beside each opens its page.

By the keyboard alone, the graph takes the keyboard like a page: the
arrows (and h, j, k, l) go from the thing chosen to the one linked to it
nearest that way (to the nearest thing that way where none linked to it
is), Enter opens its drawer, `o` its page, Escape closes the drawer and
then chooses nothing, `/` goes to the filter (Enter there goes back to the
graph at the first thing found), `d` switches 2D and 3D, `0` fits it to
its room and `+` and `-` zoom. Each is a command, in System › Hotkeys
under *On a graph or a chart*, to be bound again there; the same `+`,
`-` and `0` zoom a chart where the keyboard is on its plot.

The graph holds only what whoever looks may read: a table kept private
is drawn for nobody who does not hold what it is kept under, and nor is
any line to or from one of its records. It is read once as it is shown,
and again whenever something that changes it is said (a page, a card or
a record written, a document saved, a table declared), never on a timer.
Reading a workspace of two thousand pages of a few kilobytes each,
linked to one another, and a thousand cards (three thousand things and
some four and a half thousand links) takes the daemon about 80 ms.

## Questions answered on the page

A page that asks something of its readers can have each question answered
where it is written. Under the question, a block of code in the language
`decide` holds its choices, two to four, split by `|`:

````markdown
1. Should a change to a blueprint restart what runs on it?

```decide
Make the change | Restarting is fine
asks: @scout
```
````

Anywhere the page is read as Markdown it is that text; on its page it is
drawn as its choices, one row of buttons, under the question. Pressing one
chooses it: it is marked, with who chose it and when beside it in small
words. **Comment** opens a small box under it, and what is said there is
listed under the choices with who said it and when. The answer can be
changed; **History** lists every answer given, the first first. In the
`/` menu, **Choices to decide** puts one in, `Yes | No` to be written over.

Besides its choices a block may say, each on a line of its own:

- `name: <id>` names it, in letters, digits, `-` and `_`. A block is known
  by its name, or, where it has none, by its question (the words just
  above it) written small: text written above or below it changes neither,
  and a question whose words are changed is another question, unless the
  block names itself.
- `asks:` names whoever is told of each answer, beside whoever made the
  page: `@name` for a person or an agent, with commas between.
- `who:` says who answers it: `people` (where it says nothing), `agents`,
  or `anyone`. An agent never answers a question for people: its choice
  there is refused. An agent asked (or any that may say something on the
  page) **replies under the question** instead, with a comment and no
  choice: it is listed with the comments, marked as an agent's, and in
  History as a reply, never as a choice, and it answers nothing.

**What is answered is kept beside the page**, never in its words: an answer
is no change of the page, makes no revision, and races nobody writing it.
Whoever may say something on the page (`records:write`, and what its table
takes) answers; whoever may read it reads the answers. Each answer is said
(`topic.decided`) and tells whoever made the page, whoever the block
`asks` and whoever said something on it before (so a person who asked
under it hears an agent's reply, as of a comment on the page's words),
in their inbox, where they may read the page: one line a question,
raised by each answer, saying who chose what (`Ada chose Yes on “Ship it
on Friday?” in Plans`) and opening the page. Whoever answered is not told.

From a terminal, `mw page show <page>` prints each block with its id, the
choice made and who made it, and what was said on it; `mw page decide
<page> <block> <choice> [--comment TEXT]` answers one, the choice by its
words or its number (a comment alone, too: `mw page decide Plans restart
--comment TEXT` is how an asked agent replies).

## Who sees what

A page of a wiki is the factory's own, not one project's. It is read by
whoever may read records and written by whoever may write them, and a
workspace or a project it is in keeps nobody out. Write nothing in one
that is not for everybody here. A library's documents are read as their
library is: one kept private keeps them from whoever lacks its scope.

## An agent on a page

An agent the factory starts is asked on a page by being named with `@`
in a reply (`@scout which linker is faster?`). It is given the page (its
title, how it stands where it has a status, where it is, the summary and
the post) and the chain of replies above the one that named it, and
nothing of any channel. It is asked to give sources as footnotes and to
link the pages it names (*Links and sources*, above).
Its answer is said as a reply under the one that asked it, as the agent's
own: the factory says it there for the agent, on the leave of whoever
asked, so an agent that may not change records itself still answers, and
is given nothing more by it. It is told that its answer is said for it,
and offered only the commands it may run itself: reading the page whole
where it may read records, and replying elsewhere in it or making a page
under it where it may also change them. Where the agent could not answer, gave no
answer, or its answer could not be said (too long for a reply, say), the
factory says so under the reply that asked it instead.

Typing `@` in a reply box offers the people and agents who can be named;
a person named in a reply is told in their inbox, where they may read
records. A name of somebody is drawn underlined in the reply, and shows
who it is when pointed at or reached by the keyboard.

A person who replies in a chain an agent answered in, and names nobody,
is talking to the agent that spoke last there, as in a channel's thread.
What an agent says asks no other agent: two agents never go on with each
other on a page. An agent follows no page, and an agent the factory
does not start is not asked on one.

## From a program

The same as the commands, over HTTP, as whoever the request is signed in
as:

| | |
|---|---|
| `GET /api/pages` | Every page, with how many replies each has. |
| `POST /api/pages` | Make one: `title`, and `body`, `status` (`open` or `standing`; none where not said), `workspace` or `project`. |
| `GET /api/pages/<page>` | One whole, by its id or its title, with its replies. |
| `POST /api/pages/<page>/replies` | Reply: `body`, and `parent`, the number of the reply it answers. |
| `POST /api/pages/<page>/answer` | `reply`, the number of the reply that answered it, or `null` to open it again; refused where it has no status. |
| `POST /api/pages/<page>/place` | Move it: `workspace` or `project`. |
| `POST /api/pages/<page>/follow` | `follows`: `true` or `false`; `pages`, `often`, `at` as `POST /api/following` takes them. |
| `GET /api/following`, `POST /api/following` | Everything you follow; follow one thing (`kind`, `thing`, `follows`, `pages`, `often`, `at`). |
| `GET /api/inbox/<line>/changes` | The changes a line of something followed told of. |
| `GET /api/pages/<page>/decided` | Each of its `decide` blocks in the order they stand: its `block` (its id), `question`, `choices`, `who`, `asks`, `wrong` (why it cannot be answered as written, or null), its `answer` (`choice`, `by`, `who`, `at`, or null) and its `history`, every answer the first first. |
| `POST /api/pages/<page>/decide` | Answer a block: `block`, and `choice` (its words or its number), `comment`, or both. A `comment` alone is a reply, which answers nothing: a person or an agent may give one on any block, an agent on one for people too. |
| `GET /api/pages/<page>/revisions` | Each revision of what it says, oldest first, with who made it (`by`, and `who` by name) and the blueprint it came through (`through`). |
| `GET /api/pages/<page>/linked` | The pages that link to it: each its `id`, `title`, `wiki` (its `id` and `title`, or null for a wiki) and `series`: the title of the series box through which alone it links, or null where it links from anywhere else. |
| `GET /api/workspaces/<workspace>/graph` | The workspace's graph: `nodes` (each its `id`, `kind`: `topic`, `document`, `card` or `record`, `title`, `project`, `table`, a document's `path`, `links_in`, `links_out`) and `edges` (`from`, `to`, `via`: `link`, or the field that names it), as whoever asks may read them; `project` and `kind` narrow it, each said again or with commas between. |
| `PATCH /api/records/<id>` | Its title, body, summary or status, under `fields`, as any record's. |

What a blueprint hears of a page is `topic.revised`, `topic.answered`,
`topic.closed`, `topic.opened`, `topic.standing`, `topic.untracked` (its
status taken away), `topic.placed`, `topic.moved` (moved within its
wiki), `topic.visual`, `topic.followed` and `topic.decided` (a question of it answered), beside the `record.*` events of its row
(`mw events --kinds topic.answered` says what one carries). `mw help
page` says all of this in short.
