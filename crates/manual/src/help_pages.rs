//! What the command line says of the factory's pages (`help page`): each a page of a wiki, its discussion, its
//! library's documents as pages, its icon, cover and visuals, and its questions answered where they are written.

/// `help topic`: a forum's topics beside the channels.
pub fn pages() -> String {
    let cli = brand::CLI;
    format!(
        "{cli} page list [--discussions] [--status open|answered|closed|standing] [--followed] [--words on|off]
{cli} page make <title...> [--body TEXT] [--discussion] [--status open|standing] [--workspace W | --project P | --under <page>]
{cli} page show <page>
{cli} page write <page> [--body TEXT | --file PATH] [--title T]
{cli} page preview <file> [--name N] [--out FILE]
{cli} page revisions <page>
{cli} page linked <page>
{cli} page bookmark [<page>] <url>
{cli} page article <page> <url>
{cli} page discussion <page> on | off
{cli} page web <page> on | off
{cli} page branch <page> [list] | make <name...> [--from <branch>] | choose <branch> [--trash-others]
{cli} page reply <page> <words...> [--to <reply>]
{cli} page answer <page> <reply> | --none
{cli} page decide <page> <block> [<choice>] [--comment TEXT]
{cli} page blocks <page> [<id>]
{cli} page move <page> --under <page> | --top [--before <page>]
{cli} page move <page> --workspace W | --project P
{cli} page follow <page> [--with-pages] [--often once|hourly|daily|off] [--at HH:MM] [--not]
{cli} page icon <page> <emoji> | <name>[:<colour>] | none [--colour C]
{cli} page cover <page> <gallery> | --file <picture> | --library <path> | none [--position 0-100]
{cli} page visualise <page> [<words...>] [--heading H] [--simulation] [--changes W] [--agent A] [--environment E]
{cli} page visualise <page> --again <visual> [--changes W] [--environment E]
{cli} page visualise <page> --stop <visual>
{cli} page visualise <page> --pick [--agent A] [--environment E]
{cli} page visuals <project> [on|off] [--most N]
{cli} page unvisualise <page> <visual>

A page is made for one purpose and carries what makes it useful: a title,
a body written as a document and a summary of what is known now. It is a
workspace's or a project's, as a channel is, and is named by its title,
whatever its capitals, or by its id (`@-topics-3`).

`write` saves its words whole, from a file or as said, and its title, as
the client saves what is typed: from what it said as it was read, so that
what somebody wrote in it meanwhile is joined to them and said so.
`revisions` says what it said before, oldest first, each by whom and when;
`linked` says the pages whose words link to it.

`preview` shows a Markdown file as a page of a library would show it: the
HTML is printed, or written to a file here with `--out`. Where an agent held
to its commands may write one: `{cli} help commands`.

`bookmark` says what the page at an address said of itself, as the factory
kept it; given the page it is pasted into, it is chosen there as a bookmark
and fetched once. `article` reads, as plain words, the article of a page
another page links to, fetched the first time and kept. Each fetches only
where whoever manages the factory lets it fetch pages from the web.

A page may have a discussion: replies, each under the page or under the
reply it answers, an answer, where it stands (open, answered, closed or
standing) and who follows it. A page is made without one, and `make
--discussion` makes one with it (New discussion in the client, beside New
page); `discussion <page> on` or `off` switches it later, as its Details
do, and `{cli} record set <page> discussion=false` would. Switched off,
what was said is kept and comes back as it was switched on again, and
nothing more is said, answered or followed there until then; comments on
a few of its words are the page's own, and taken either way. `list
--discussions` lists the pages with a discussion, `--status open` what is
asked, `--status answered` what was answered and `--followed` what you
follow.

`page list` asks for `--words off` when printing lines and defaults to
`--words on` with `--json`. Use `page list --json --words off` to omit
bodies and summaries and keep only each visual's id, kind and status.
Library documents are always listed without their bodies.

A discussion has no status unless one is said: a thread that gathers what
is known needs none. `make --status open` makes a question,
`--status standing` one that is kept up to date and never answered, each
with its discussion on; `{cli} record set <page> status=open` gives one
later, and `status=` with nothing takes it away. `show` and `list` leave
its column blank.

A page may hold pages under it, to any depth: a page with nothing above
it is a wiki. `make --under` makes one under a page; `move --under` moves
one there and `--top` makes it a wiki of its own, before the page
`--before` names or at the end, with every page under it. A page and the
page above it are of one project (or one workspace): a page moves only
among its own project's pages, and moving it never makes it another
project's. `--workspace` or `--project` gives a page, with every page under
it, to another, and a page under another comes out from under it there.
`show` says where a page is and the pages under it.

A project's library is a wiki too, its folders and documents the pages
under it, each document still the Markdown file it is: `shop-docs` is
Shop's `docs`, `shop-docs:guides` its folder and `shop-docs:guides:install`
the file `guides/install.md`. `show` reads one, `make --under` one of them
writes a document named by its title in that folder, and what it has of a
page (icon, cover, summary, discussion, status, followers, visuals) is kept
beside its file, never in it. A document's discussion is off until it is
switched on; a library and its folders have none of their own. A
document's history is its file's git history. `move <document> --under <page>`
moves it under another page of its library, and its file with it: what was
said on it and the links to it go with it to its new id.

A library is listed after the wikis until it is placed among the pages:
`move shop-docs --under <page>` puts it under that page, before the page
`--before` names or at the end, and it is listed there and nowhere else.
It stays its project's library, moved or copied nowhere, and `move shop-docs
--top` puts it back with the libraries. It may be named by its project too:
`library:shop`, or `library:shop/guides` for one of several.

Its replies are nested eight deep (`--to`, the number `show` prints before
one); a reply to one at the eighth stands beside it. `answer` marks the
reply that answered the page, which is then answered; `--none` opens it
again. A page with no status is answered by nothing until it is given one.

An agent named with `@` in a reply, or in a comment on a few of a page's
words, a library's document's as any page's, is asked there and answers
under what asked it. One that may not read the page, or that whoever names
it may not ask, is not asked, and the page says so under what named it;
`GET /api/pages/<page>/agents` says beforehand which would not be, and why.

Words of an article a page links to, read beside the page, are commented on
as the page's words are, and kept on the page: their part is `article:` and
the key the article is kept by (`POST /api/articles` says it as `part`;
`{cli} record comment <page> --on <quote> --article <url> <words...>`). An
agent named there is given that article as the factory keeps it, the words
quoted and their comments, and nothing else of the page.

A page links another as `[words](topic:<id>)`, or one of its replies as
`topic:<id>#<reply>`; a new title or a move leaves it leading there, and
the page linked to says it is linked from this one. A library's document
is linked by its id the same way (`topic:shop-docs:guides:install`); a
character of an id that is not a letter, a digit or one of `@_.:-` is
written as its bytes (`%20` for a space). A project's library is linked by
its project's id, `[the handbook](library:shop)`, which leads to its one
library or its `docs`; `library:shop/guides` names one of several. A source is a
footnote: `[^1]` after what it supports, and `[^1]: …` on a line of its
own, listed at the end of the page as its References.

A page's icon stands before its title wherever it is named: an emoji
(`page icon Handbook 📘`), or the name of an icon of the client's set in
small letters and dashes (`page icon Handbook book-open`, as the client's
picker names them), or `none` for the plain page's. An icon of the set is
drawn in the colour of the text, or in one of the theme's said after a
colon or with `--colour` (`book-open:blue`): grey, accent, amber, green,
blue, red, purple, rose or olive. It is the page's `icon` field, which
`icon` sets as `record set <page> icon=📘` would.

A page's cover is a wide picture across the top of its page, above its
icon and title: a picture from a file (`page cover Handbook --file
map.png`), attached to the page and so read by whoever may read it; a
picture of its project's library, by its path from the top of the project
(`--library guides/map.png`), read by whoever may read the library; or one
of the gallery's, made of the theme's colours: a gradient (dusk, dawn, sea,
forest, ember, orchid, slate, meadow; `gradient:dusk` or `dusk`) or a
colour (`colour:blue` or `blue`). `none` takes it away. `--position` says
how far down a picture the band shows, from 0 at its top to 100 at its
foot, the middle where nothing is said. They are the page's `cover` and
`cover_position` fields (`record set <page> cover=gradient:dusk`);
nothing written there is ever fetched from anywhere.

A page of a project may have visuals: short moving pictures one of the
project's agents makes of some of its words, or simulations of a
section's ideas at work, each an HTML file of the project
(`visuals/<page>-<n>.html`). `visualise` asks for one of the words said
(and of the section `--heading` names), or of a section with `--simulation
--heading H`, with what to show said in `--changes`; the project's agent
in the role `tutor` makes it unless `--agent` names another, which costs
one turn. A page of no project has its visuals made by an agent of the
factory's (of no project, in the role `tutor`: the template Visual maker
gives one) unless `--agent` names another, and keeps each as an
attachment of the page, since it has no folder; a tutor holding what
whoever asks does not is passed over, and said so where none is left. An agent asked in a reply on the page may ask for one so, and is
let do it there; how it came out is said under that reply. `--again` asks
for one made before again, with the changes `--changes` says. `--stop` stops one
being made, and its agent's turn with it. `--pick` asks the agent named
(the tutor where none is) to name the passages of the page a moving
picture would help most, and makes a visual of each. In a project with
environments each is made under one of them, as whatever is applied there
is: the one `--environment` names, else the project's only one; where it
has several and none is named, it is refused, naming them. An agent that writes
or rewrites a page of a project is asked so as it writes it, after the
text, while `visuals <project>` says on (as it does unless it was turned
off), and names up to `--most` a page (3 unless said, 10 at most); each is
an agent's turn. That is the project's setting Visuals picked as a page is
written, the row of its table `page-visuals` and of its `pages` settings
file (`settings`); asking for a visual at will is never limited by it.
Where the project has several environments, none is chosen by itself: the
page says so once among its visuals, and they are asked for with `--pick
--environment E`. `show --json` says how
each stands (making, made or failed, and why). `unvisualise` takes one
away, its file into the Trash. In the client they are Simulate on the bar
over words chosen, and the drawer's Visual.

Its title, body, summary, status and discussion are changed as any
record's are: `{cli} record set <page> body=...`, from any door alike. Each change of
what it says is a revision of it, kept whole. Where it is and the page it
is under (`move`, `make --under`), and who follows it (`follow`), are
written by these commands and by nothing else.

Whoever follows a page has one line of it in their inbox, raised by each
change somebody else makes: a reply, a new title, body or summary, its
being answered, closed, opened again or marked standing, its discussion
switched on or off, and its being
moved under another page, to the top or (a wiki) elsewhere. It says who
changed it last and what that did, and opens the page at the reply where
that was a reply. Following a page follows no page under it, unless it is
followed `--with-pages`: then a change of any page under it, and a page
made under it later, raises the same line, opening the page that changed.
A follower named in a reply is told by that line alone. How often you are
told, and everything else that can be followed, is `{cli} help follow`.

A page asks a question where it is written with a `decide` block under
it: a fenced block whose language is `decide`, its choices on a line
split by `|`, or one a line (two to the factory's `decide.most`, a hundred
where nobody says: `{cli} help decide`), lines `group: <heading>` putting
the choices after them under that heading, and, if wanted, `name:
<id>`, `asks: @name` (told of each answer, beside the page's maker), `who:
people` (the usual), `agents` or `anyone`, and `many: yes` where one answer
is several choices:

    ```decide
    Make the change | Restarting is fine
    asks: @scout
    ```

The client draws it as buttons, more than four as a grid whose first ten
are chosen by the keys 1 to 9 and 0, groups as sections under their
headings, and past twelve choices with a box to find one by its words; `show` prints each with its id, the
choice made, by whom and when, and what was commented. `decide` answers
one: the block by its id, the choice by its words, its group's and its
words (`Colour/Red`) or its number, and
`--comment` what you say with it (or alone). A block is known by its
`name`, or else by its question (the words above it), so text written
above or below it moves nothing; an answer changed keeps the ones before.
Answers are kept beside the page, not in its words, and answering takes
what saying something on the page takes. An agent never answers a block
for people: its choice there is refused. It replies under the question
instead, with `--comment` and no choice, which is kept as the agent's
and answers nothing; whoever made the page, whoever the block asks and
whoever said something on it before are told, as of any answer.

A page is laid out with layout blocks (columns, a section, cards, a
button, a gallery, a component, a form), each a fenced block in its
language. Any of them may say an id, a line `id: hero` among the
`key: value` lines at its top: what the client's Design panel, a
blueprint and an agent name that block by, as words inside it change,
as it is moved, and as blocks are put before it. `blocks` lists a page's
layout blocks in the order they stand, each with its id (`-` where it
says none), its kind and its first words, a block inside another under
it; `blocks <page> <id>` shows the one block. To name a block, write the
line into it as any change of the page is written.

A section, columns and cards say how they are drawn in keys at their top,
each a token of the project's design library, never pixels: `background`
(a colour), `spacing`, `align` (start, centre or end), `width` (a width,
or full), `columns` (how many to a row), `text` (a text size, as
text.large) and `scheme` (a colour scheme, as scheme.dark); each again at
one of the library's widths, `at.phone.columns: 1`. `blocks` lists each
key a block says under it, with what is wrong with one that does not
read (it is drawn as if it were not there).

`web <page> on` draws a page as a web page where it is read in the
factory: in its template and its design library's tokens, its sections
across it, its columns as cards (its Web page switch, first in the
Design panel's This page and in its Details' Page group). `off` draws it
as a plain document again. It is the page's own, for everyone who reads
it, saved as it is switched, as `{cli} record set <page> page_web=true`
would; a site draws the page as a web page whatever it says.

`branch <page> make Calm` makes a branch of a page: a concept of it, a
page beside it called by its name, a copy of the page's text and settings
(its template, width, cover, colours and Web page switch), or of another
of its branches with `--from <branch>`. A branch is written together, has
its own history and goes to the Trash as any page does, and with its page;
it is in no page's tree, on no site's route and in no search. `branch
<page>` lists them, each by its id, which `show` and `record set` take as
any page's. `branch <page> choose Calm` makes Calm's text and settings
the page's, as one revision of the page that names Calm (its history says
so); the other branches are kept, or sent to the Trash with
`--trash-others`. Making and choosing one takes writing the page; an agent
drafts a concept on a branch of its own as it writes any page.

The first page is made by whoever manages the factory: it sets the
pages up, applying `std/topics`, which takes `admin`."
    )
}
