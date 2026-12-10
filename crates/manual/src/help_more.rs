//! What the command line says of things that each have a file of their
//! own in the command line: what a card cost, groups of people and
//! agents, a project's feature flags, and a board's kinds and releases.

/// `help cost`.
pub fn cost() -> String {
    let cli = brand::CLI;
    format!(
        "{cli} board cost <card>

What one card cost, by round. A round is each time the card was worked
and the work looked over: the turns agents took on it in that while
(working it, planning it, and each seat at its review), what each turn's
program said it took (tokens sent to it and written by it, and what that
cost) and how long it was at work, and what was decided at the round's
end, in the words of the card's history: passed, sent back with what was
said, or left for a person.

Beside its rounds is what agents took answering what was said on the
card: named in a comment, or following its comments. Those turns are of
no round. Where there are any, what the rounds came to and what
answering came to are each said under the first line, and the turns are
listed after the rounds. The first line is always all of it.

Which round a turn is of is what is written of the asking it was taken
for (the event that gave the card its turn, or that asked for its
review), never when it was asked. Turns from before that say nothing of
it are put in rounds by the order they were written, which is said.

It is counted, and never scored: nothing here says that a round, an
agent or a card did well. A turn whose program said nothing of what it
took (one that has nothing to count by) says so, and is not counted as
one that took nothing. A turn asked in a channel kept to its members is
shown with its figures and not what it chose, to whoever does not read
that channel.

Nothing is kept for it: it is read from the card's turns and its history
each time it is asked, by whoever may read the board. The client shows
the same in the card's drawer. With --json, exactly what the daemon laid
out."
    )
}

/// `help path`.
pub fn path() -> String {
    let cli = brand::CLI;
    format!(
        "{cli} board path <card> [field=value]... [--log]

Where a card has been and where it is expected to go. First each stay of
it in a column, from its history, oldest first: how it came there (added,
moved on, sent back, given more rounds), who held it there (the agents
that worked it, looked it over or asked about it), how it left (passed,
sent back, left for a person, asked) with what that was said with, how
long it was there, and the round of what it cost (help cost) it was part
of. The last is where it is now, and under it what is being done there:
the agent whose turn has it in hand, for how long and the last step its
program said it was on (or the last thing it said on the card), the
agents it waits for and how many of their turns are ahead of it, or who
holds it (an agent the factory does not start, or a person) and the last
thing they said on it. With --log, everything the program of the turn in
hand printed as it worked, as pressing the stage in the client opens it
(GET /api/board/items/<card>/turns/<turn>/log); a turn's log is let go of
with the logs of runs, where the factory says how long those are kept.

Then what is expected from where it is, as the board's rules (help rules)
and the card's own settings say it, a step a line under the one it
follows, each with the condition of its edge: once it is worked, on pass
and on fail (with how many more times it may be sent back), while what its
worker asks waits on an answer, and, where no rule moves a card on, that
it waits for a person, who is expected to move it to the next column. A
review says how many look it over and how many are to pass it, the card's
own over its column's (`{cli} board review <card>`).

A field of its review policy or of where its worker's questions go,
given as `seats=3` or `asks_first=channel`, is tried over the card: what
is expected is said as it would be, and nothing is changed. An empty value
(`needed=`) is the column's. The client's Stages tab of a card draws the
same, and redraws what is expected as those fields are changed, before
they are saved. With --json, exactly what the daemon laid out
(GET /api/board/items/<card>/path)."
    )
}

/// `help analytics`.
pub fn analytics() -> String {
    let cli = brand::CLI;
    format!(
        "{cli} board activity <project> [--by WHO] [--kind K] [--since 7d] [--limit N] [--before AT]
{cli} board activity <project> --views [--since 7d]
{cli} board activity <project> --counts [--since 7d]
{cli} board activity <project> --times [--limit N] [--after C]

A board's Analytics, as its head's Analytics in the client shows it.

First, everything that happened to its cards, newest first: each line of
each card's history (made, moved, finished, given to somebody, labelled,
changed, commented on, merged, worked on, taken away), when, the card and
what was said of it, by whom, people and agents alike. What a blueprint's
step did is the agent's whose decision it was, else the factory's bot's.
--by holds it to one (a person's name, an agent's, an actor such as
`agent:builder`, or `me`), --kind to one kind of change (made, moved,
finished, assigned, labelled, changed, commented, merged, worked,
removed, attached, other), --since to what happened since then (`7d`,
`3h`, or a time in milliseconds). It is read --limit lines at a time
(50 unless said); the line after the last says how to read on (--before).

--views: who looked at the board and its cards, with how many views and
when last, and how many views and viewers each day (thirty days unless
--since says). A view is one a viewer, a page and a half hour, however
often they looked in it: reading the board or a card whole, in the
client or through the API, an agent's reading included. Whether views
are kept is the factory's to say, on unless its manager said otherwise
(PUT /api/system/views); each person may say theirs are not kept, and is
then shown among nobody's (System, or PUT /api/me/views).

--counts: who did what over the span: how many cards each made, moved,
finished (moved into the last column), changed and commented on, and how
many lines in all. Counted, never scored or ranked: the rows are in the
order of who did anything last.

--times: how long each card took, every card's, with nothing to turn on:
where it is, how long from being added to the last column (or so far),
how long in each column it was in, how often it was sent back, how many
rounds it was worked in and who worked it, each read from the card's
history as it is asked (GET /api/board/<project>/times). Read --limit
cards at a time (100 at most) in the order of their numbers; the line
after the last says how to read on (--after). The same is on each card,
in its Stages tab and in `{cli} board path <card> --json` (`times`).

Reading any of it takes what reading the board takes. Any other table's
is read the same way through the API
(GET /api/collections/<project>/<table>/activity and .../analytics).
With --json, exactly what the daemon answered."
    )
}

/// `help docs`: the program writing out what it says of itself.
pub fn docs() -> String {
    let (cli, version) = (brand::CLI, crate::VERSION);
    format!(
        "{cli} docs export <folder>
{cli} help --json
{cli} version [--json]

The program writes out everything it says of itself, as pages of Markdown
that a library reads and a site is written from:

  {cli} docs export site/reference

writes, in that folder: every command and every topic of this help; every
action and every event, each with its sentence; what each release was; and
the guides that say they are public at their head, which the program carries in it. `index.md`, at the top, lists
and links every one of them. Each page says `public: true` and this
program's version ({version}) at its head.

No daemon is asked: the actions and events are those this program has,
worked out where it runs. Run it from an installed copy and it writes
what that copy does.

The folder is replaced as a whole, and only where an export wrote what is
in it: what one wrote is listed in it (`.exported`), and a folder holding
anything else is left as it is and the export refused. Written again with
nothing changed, nothing is written.

A blueprint decides the same with the action `docs.export`, into a folder of
the project it is started for (`to`), as whoever started it, who holds
`projects:write`: put it in a library's folder (`std/docs`) and `std/site`
writes it out as web pages with the rest.

  {cli} help --json      every command, the ways each is written, the flags
                         it takes, the flags every command takes, and every
                         topic of this help, as values
  {cli} version          this program, and where it reads what it ships from;
                         with --json, the version as a value"
    )
}

/// What `help group` says.
pub fn group() -> String {
    let cli = brand::CLI;
    format!(
        "{cli} group list
{cli} group make <name> [--scope S]...
{cli} group add <group> <who>... | group remove <group> <who>...
{cli} group hold <group> <scope>... [--not]
{cli} group rename <group> <name> | group forget <group>

A group is people and agents together, with what its members may ask of
the factory beside what each holds itself: `{cli} group make deploys
--scope environments:secrets`, then `{cli} group add deploys grace
helper`, a person by their handle or email and an agent by its name. Each
holds what the group holds from their next request, an agent with the
credential it had. `group hold` gives the group more scopes, or with
`--not` takes them away; `group list` says who is in each, and to whoever
manages the factory what each holds.

Groups are made and changed by whoever manages the factory, and nobody
gives by one what they do not hold: a scope added to a group is held by
whoever adds it, and somebody is put in a group only by whoever holds all
it holds. An agent never changes a group it is in, nor puts itself in one
or takes itself out. A group holds no group.

A group is chosen at the door too: `{cli} agent add <name> --group
reviewers` puts a new agent in it, and `{cli} invite --group reviewers`
a person, as they accept the invitation; an agent template may name
groups (`groups = [\"reviewers\"]`). Each is asked as putting somebody in
the group is. In the client, an agent's details and a person's say which
group gives each scope they hold, and what leaving each would take.

Somebody who holds less by a group (taken out of it, a scope taken from
it, the group forgotten) holds less at once, and so do the keys they
made, which hold no more than they do. A key is not given more by a
group its maker is put in: it holds what it was made with. An agent taken
away leaves every group it was in."
    )
}

/// `help topic`: a forum's topics beside the channels.
pub fn pages() -> String {
    let cli = brand::CLI;
    format!(
        "{cli} page list [--discussions] [--status open|answered|closed|standing] [--followed]
{cli} page make <title...> [--body TEXT] [--discussion] [--status open|standing] [--workspace W | --project P | --under <page>]
{cli} page show <page>
{cli} page discussion <page> on | off
{cli} page reply <page> <words...> [--to <reply>]
{cli} page answer <page> <reply> | --none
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

Its replies are nested eight deep (`--to`, the number `show` prints before
one); a reply to one at the eighth stands beside it. `answer` marks the
reply that answered the page, which is then answered; `--none` opens it
again. A page with no status is answered by nothing until it is given one.

An agent named with `@` in a reply, or in a comment on a few of a page's
words, a library's document's as any page's, is asked there and answers
under what asked it. One that may not read the page, or that whoever names
it may not ask, is not asked, and the page says so under what named it;
`GET /api/pages/<page>/agents` says beforehand which would not be, and why.

A page links another as `[words](topic:<id>)`, or one of its replies as
`topic:<id>#<reply>`; a new title or a move leaves it leading there, and
the page linked to says it is linked from this one. A source is a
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

The first page is made by whoever manages the factory: it sets the
pages up, applying `std/topics`, which takes `admin`."
    )
}

/// What `help bots` says.
pub fn bots() -> String {
    let cli = brand::CLI;
    format!(
        "{cli} bots

Lists every bot, as the Members page's Bots does. First the factory's own,
`conductor` unless it has been called something else (`{cli} channel speaker
<name>`), which says what its blueprints say and takes commands, with how
many channels you read it is in. Then each other bot of a channel you read:
what it is called, the channel (and its project), what it answers to
(`@uptime`), and, where you may read what is applied, whether what runs it
runs, which instance that is (`{cli} process <id>`, `{cli} stop <id>`) and
its blueprint (`std/bot`, or one of your own that joins a channel as a
name). One applied that has not come into its channel yet is said to be
coming in; one in a channel that nothing runs any more says so.
`--json` has each as the API hands it (`GET /api/bots`).

A council is listed here too, its blueprint `std/council`: a member of a
channel that several seats sit on, asked as `@<name> <what to look at>`,
which holds a session in the thread under that message, has each seat
answer there and says what they came to (a verdict, a score or a
summary). Its settings are what it was applied with:

  {cli} apply std/council --key council-shop-review --param channel=shop \\
    --param name=review --param 'seats=[\"agent:shop-a\", \"agent:shop-b\"]'

An agent's seat works in its project's folder, so a branch or commit of
the project's repository named in what was asked is there for it to read.
Only a person asks it, and each agent of its `askers` (none unless set:
`--param 'askers=[\"agent:shop-helper\"]'`, an agent with no seat on it).
`--json` says a council's `settings` to whoever may read what is applied."
    )
}

/// What `help follow` says.
pub fn following() -> String {
    let cli = brand::CLI;
    format!(
        "{cli} follow <kind>:<thing> [--with-pages] [--often once|hourly|daily|off] [--at HH:MM]
{cli} unfollow <kind>:<thing>
{cli} following

Following something tells you in your inbox when it changes: a page of a
wiki (`page:<page>`, by its title or id; `--with-pages` for every page under
it, one added later included), a project's board (`board:<project>`), one of
its tables or its library (`table:<project>/<table>`,
`library:<project>/<library>`), a channel (`channel:<channel>`) or a whole
project (`project:<project>`: its tables, its library, its channels' messages,
and its being renamed or moved). You follow only what you may read, and are
told only what you may read when you are told. Nothing you do yourself is
told you.

How often is yours to say, for each thing:

  --often once     at once (what nothing said means): one line for the thing,
                   raised by each change, saying what changed since you read
                   it (\"Shop board: 3 cards changed\"); a page's line says
                   who changed it last and how, as it always has
  --often hourly   one line an hour, once the hour is over, summing up what
                   changed in it; nothing changed, no line
  --often daily    the same once a day, at `--at` (09:00 where nothing is
                   said) in the zone your clock setting keeps, else UTC
  --often off      followed, and told nothing

Following what you follow already changes how, and keeps what is not said.
`{cli} following` lists everything you follow, each with how often;
`{cli} inbox` shows what each told, and a line of something followed lists
the changes it told of in the client. `{cli} page follow` follows a page
the same way."
    )
}

/// What `help flag` says.
pub fn flag() -> String {
    let cli = brand::CLI;
    format!(
        "{cli} flag list <project>
{cli} flag set <project> <flag> <environment> <value>
{cli} flag unset <project> <flag> <environment>
{cli} flag ways <project> <flag> --environment E --blueprint B --per P --param F

A feature flag is a row of a project's `flags` table: what it is called, what
it is for, whose it is, the day it is to be taken out, and what kind of value
it says (`switch`, on or off; `percentage`, a whole number from 0 to 100; or
`word`). A project is given the table by `std/flags`, one of what it can be
set up with (`--with flags`). Rows are added as any are (`{cli} record add
shop flags name=new-checkout kind=switch until=2027-01-31`).

What a flag says in each environment is that environment's variable
`FLAG_<NAME>` (`FLAG_NEW_CHECKOUT`), which an app the project deploys reads
as it reads any setting, and a program a blueprint runs under the environment as the
same variable: nothing is fetched and nothing is sent. Where the
environment says nothing it is off. It is changed as a flag and never as a
variable by itself, and each change is a line of the flag's row's history.

Changing one takes writing the project. Turning it on, or wider (a larger
percentage, another word), where the environment's rule names who approves
(`{cli} project environment shop prod approve grace`) waits for one of them,
unless you are one of them: they are told in their inbox, and it is written
once one approves (`{cli} approve <ask>`). A key that holds less is itself,
and asks. Turning one off, or narrower, never waits.

A flag past its day is told to whose it is, once.

`ways` starts a percentage flag as a comparison on real work: the
blueprint `--blueprint` names, started for each thing its setting `--per`
names, given two ways, `on` for the flag's part of the things in that
environment and `off` for the rest, each handed its word as its setting
`--param`. What comes
of each way is counted and never scored (`help compare`)."
    )
}

/// `help behaviour`: behaviours loaded while the daemon runs.
pub fn behaviours() -> String {
    let cli = brand::CLI;
    format!(
        "{cli} blueprint list [--project P]
{cli} blueprint load [<name>] <file> [--project P] [--kind script|module]
{cli} blueprint show <name> [--source] [--project P]
{cli} blueprint cases <name>
{cli} blueprint current <name> <version> [--project P]
{cli} blueprint take <name> --project P
{cli} blueprint remove <name> [--project P]
{cli} blueprint try <name> --view <file> [--version V] [--project P]

A blueprint is one function, `next(view)`, asked what is to be done next
and answering with decisions, a wait or an end; it keeps nothing of its own
and reaches nothing, so the same view always gives the same answer. One the
factory keeps is written as JavaScript defining `function next(view)` and
`var meta = {{ name: …, does: […], ends: […] }}` (a `.js` file), or as a
WebAssembly module of its own exporting `memory`, `alloc`, `meta` and `next`
(a `.wat` file). Nothing is installed or built: the text is loaded as it is.

  load      reads the file, compiles it, checks its meta, runs its cases
            (`meta.cases`: views and the answer each must give) and keeps it
            as a version, made current. Its version is what its meta says,
            or its text's hash; other text under a kept version is refused.
            With `--project`, it is that project's own: what begins there
            under its name from then on, and no other project's. Its name
            may be one that ships (`std/lane-round`): it is then used in
            place of that one there (and, with no project, everywhere).
            The words files its meta reads (`words`) are the `.md` files of
            `prompts/` beside it, kept with that version (and in its hash)
  list      what the factory keeps; with `--project`, what runs there under
            each name, the project's own or as it ships, and what still runs
            a version it began with
  show      its versions, which is current, and what that one says of itself:
            what it takes, what it is begun for, what it may do and end with.
            `--source` gives the text to begin one of your own from: the
            JavaScript of one that ships as JavaScript (take its `version`
            line out, or say another), or, for one that ships in Rust, what
            it says of itself as the start of a file whose `next` is yours to
            write, since there is no JavaScript of it to copy: one in Rust
            is replaced by writing one in JavaScript from its interface and
            cases, with one that ships as JavaScript (`std/told`,
            `std/proposal-round`) to read as a model
  cases     the cases a script is held to as it is loaded; one in Rust is
            held to the program's own suite, and `try` asks it with any view
  current   makes a kept version the one what begins from now on asks; a
            running instance keeps the version it began with
  take      applies again, by hand, everything of the name that stands in
            the project (a stage, a pool, the fleet) and runs another version
            than the name finds there now, so each takes it. Nothing else
            moves what stands onto or off a project's own: whatever started
            it, starting it again, keeps what it runs. An agent takes at
            once only what it applied itself: what somebody else applied is
            asked of them (`help asked`), and approved, takes the version
            asked for and still runs as them
  remove    takes the project's own (or the factory's) away: what begins
            there finds what ships again; what runs the version goes on with
            it, and what stands takes what ships once taken (`take`)
  try       asks it once with the view in the file and says its answer, or
            why the answer is refused; nothing is done of it. One that ships
            is asked as any other, so one of your own can be set beside it

What is in hand as one is loaded or taken away ends on the version it
began with, a card's round or review among it, a stop of the daemon in
the middle of it or not.

Every asking is a fresh instance of the engine, held to its fuel (400
million instructions for a script), 64 MB of memory and ten seconds, with no
file, no network, no clock (it says 0) and no chance (the same numbers each
time). One that throws, runs out, grows past its memory or its time fails
its asking with a sentence that says which, and nothing else is touched.
Listing and trying need `blueprints:read`; loading, making one current,
taking and taking away, `blueprints:run`, and loading also what the
blueprint may use, since it runs as whoever starts what it is used in.

`show` and `{cli} explain` say what a blueprint says of itself, one that
ships (`std/review`) as well as one the factory keeps; `{cli} process <id>`
says it of what runs, and `{cli} run <id>` each decision a run made with the
action it was decided as. To race one against another, name each as a way
of a comparison (`help compare`). The guide `blueprints` (`docs/blueprints.md`,
written out by `{cli} docs export`) says all of it with an example."
    )
}

pub fn search() -> String {
    let cli = brand::CLI;
    format!(
        "{cli} search <words...> [--kind KIND] [--project P] [--in P] [--limit N]
{cli} search --settings
{cli} search --set NAME=VALUE [--set NAME=VALUE]...

Searches everything you may read, on this machine: files, documents of a
library, messages, cards, rows of every table, topics and what was said on
them, what a blueprint put in of its own, and projects, channels, people,
agents and runs by what they are called. Every word must be found; the last
may be the beginning of one. What you may not read is never shown, and you
are handed as many as there are that you may, up to the limit.

What is typed may say more than words:

  \"reserves stock\"     a phrase, as written
  -stock               nothing that says it
  kind:card            of a kind: file, document, message, card, row, topic,
                       project, channel, person, agent, run, or a blueprint's own
  project:shop         of a project
  by:ada               written by somebody: their name, handle or actor
  label:ui             carrying a label
  after:2026-11-01     changed since a day, or a time before now
  before:7d            (today, yesterday, 7d, 2w)
  status:doing         any other field it says (a card's status, a row's
  path:docs/*          choice, a file's path); `*` at the end for a beginning

A word that finds nothing is tried as the index's word nearest it (a letter
or two away), and the answer says what was searched instead: `Showing
results for ...`. `--in` names the project you are working in, whose
things count for more.

`--settings` lists the search's settings, each with what it is now, its
default and what it is for; `--set` changes one (that takes `admin`), and
`--set NAME=default` puts it back. They say which index is kept (`index`),
how words are split (`analysis`: `words` or `stems`, and `parts` for parts
of words and Chinese, Japanese and Korean), what a word in a title counts
against one in a body (`weight.title`, `weight.body`), what each kind
counts (`kind.card`, ...), what the project looked at counts
(`weight.here`), how much more what changed lately counts
(`recent.weight`, `recent.half_life`), whether words typed wrong are tried
as near ones (`typos`), and how far a search reads to fill a page for
somebody who may read little (`most_read`).

  {cli} search checkout kind:card label:ui
  {cli} search --set weight.title=8 --set kind.message=0.5"
    )
}

pub fn settings() -> String {
    let (cli, folder) = (brand::CLI, brand::ID);
    format!(
        "{cli} settings list <project>
{cli} settings show <project> <kind>
{cli} settings versions <project> <kind>
{cli} settings export <project> [<kind>] [--force]
{cli} settings apply <project> [<kind>] [--from FILE] [--force]
{cli} settings follow <project> [--off]

A project's settings are rows of its tables: who is in its fleet
(`agents`), what is done with a card in each column (`stages`), what more
is done with one (`segments`), what is pressed on one (`actions`), who is
told what (`tells`, `chain`), what runs its pipelines (`triggers`), what
its commands are shown (`command-wall`), how long its runs are kept
(`runs-kept`) and its flags (`flags`). Each
kind of them is also a TOML file of the project's folder, which says the
rows and nothing else:

  {folder}/teams/<project>.toml       agents; `channel`, where its fleet
                                      reports where not its own
  {folder}/boards/<project>.toml      the board's columns and their colours
                                      (help columns); stages, steps (the
                                      table `segments`), actions, tells, chain
  {folder}/pipelines/<project>.toml   triggers
  {folder}/pages/<project>.toml       page-visuals: Visuals picked as a page
                                      is written, `on` and `most` (0 to 10);
                                      asking for one at will is never limited
  {folder}/commands/<project>.toml    command-wall: What its commands are
                                      shown behind their wall: `toolchains`,
                                      `reads`, `changes`, `wall` (help wall)
  {folder}/runs/<project>.toml        runs-kept: How long its runs are kept:
                                      `whole_days` (or `always = true`), `at`
                                      with its zone, `within` minutes (help
                                      logs); given as it is first exported
  {folder}/hosting/<project>.toml     flags

A row is `[[agents]]` and a cell a line after it, known by its title (a
flag by its name). A cell that says nothing is left out, and so is what
the factory keeps of a row for itself. Nothing in it is worked out.

`export` writes the file from the rows, and from then on the file is kept
with them: a row changed anywhere (the client, `{cli} record set`, a
blueprint) has the file written again, at the next version. `apply` reads
the file in the project's folder (or `--from FILE`, `-` for standard
input), checks each row as a write of it would be checked, and writes
every row it changes, adds and takes away as one write, or nothing: what
is wrong is said with its line. A row it leaves out is taken away, into
the Trash. A file written from an earlier version than the rows are at
now is not applied over what changed since unless `--force` says so; nor
is a file written over by `export` where it says what the rows do not.
`versions` lists what changed at each of the last versions, and who
changed it; a file refused as written from an earlier one says the same.

`follow` has each file applied as it changes (an editor's save, a card's
work merged into the project's folder), as you, with nobody running
`apply`; never with what lets a program at this device, uses a secret or
manages the factory (`shell`, `secrets:use`, `environments:secrets`,
`admin`): a row that takes one of those is refused, said in the project's
channel, and applied by hand. Whoever turns it on vouches for what lands
in the folder within those bounds. Only a person does, as themselves.

What is changed is in effect when the command answers, for the next card:
a card already under way keeps what it began with (help record). Without
a kind, each file kept with the rows, or every one, is exported or
applied in turn. Applying takes what writing each row takes; exporting,
reading the records and writing the project's files."
    )
}

/// `help kinds`.
pub fn kinds() -> String {
    let cli = brand::CLI;
    format!(
        "{cli} board kinds <project> | kinds add <project> <name> [--description D] [--colour C] [--icon I] | kinds take|decline <project> <name>...
{cli} board parts <card>

What kind a card is, and what it is part of. A board keeps its own kinds
of card, rows of the table beside it called `kinds` (each a name, a line
saying what it is for, and a colour and an icon to draw it with), changed
as any rows are and said in the board's settings file; the client calls
them card types, listed in the board's Settings. A board made now starts
with Feature (\"A new capability or request\"), Task, Bug and Issue. A card's `kind` is one of them, or none, and nothing is done
differently for any kind: it is what the board's people make of it.

A kind that ships is given to a board once. One taken away or called
something else is never given again, and one a later version ships is not
added to a board made before it: it is offered, here and on the board's
settings, and taken with `take` (or `add` by its name). A kind given and
taken away is offered back the same way, and `decline` says not to offer
it again. A board made before kinds shipped is given none of them, and is
offered all four.

A card is part of another by its `part_of`, any card of the same board:
`{cli} board add <project> <title> --field part_of=<card> --field after=<card>`
adds one that is part of a card and waits on another, and
`{cli} board set <card> kind=Bug part_of=<card>` sets what it is and what it
is part of (a kind by its name or its id). `board parts` says what a card
is part of and its parts, with how many of them are in the board's last
column (\"1 of 2 done\")."
    )
}

/// `help releases`.
pub fn releases() -> String {
    let cli = brand::CLI;
    format!(
        "{cli} record add <project> releases title=<name> [target=<day>] [description=<words>]
{cli} board set <card> release=<name>
{cli} record set <release> state=released released=<day> [tag=<git tag>]

The releases a board's cards go out in, as issue trackers keep them.
They are rows of the table beside the board called `releases`, made and
changed by the board's people as any rows are (`{cli} record list
<project> releases`): each a name (\"0.3.0\"), a line on it, the day it is
meant for (`target`), and where it stands (`state`: planned, staging or
released; one that says none is planned). A board starts with none, and
nothing on it changes until somebody makes one.

A card goes out in at most one release, its `release`, of its own board's,
given by the release's name or its id; it is the card's own, whatever the
card it is part of goes out in. A view of the board is held to a release
or gathered by release as by any field (help views), and a card's face
says the release it goes out in. A release's own page in the client lists
its cards by the column each is in (\"8 of 11 done, 3 in review\").

Marking one released says the day it went out (`released`) and may name
the git tag it went out as (`tag`): the client's Mark released writes the
three in one change, and the release's history says who did it and when.
A board made before releases is given the table, with none in it."
    )
}

/// `help rules`: what the factory's bot does with the cards of a column,
/// and how each rule is changed.
pub fn rules() -> String {
    let cli = brand::CLI;
    format!(
        "{cli} board rules <project>

A board's columns are worked by the factory's bot, by rules: when a worker
is free, the bot moves the next card from Ready to Doing and gives it to a
worker; when a card comes to Review, it asks the reviewers to look it over.
`board rules` says each column's rules in sentences, with the bot's name,
and what a rule that moves cards into a column says there (Doing: the bot
brings cards here from Ready, so many at work, so many free). The client's
menu at the head of each column says the same.

A rule is a row of the project's `stages`, and is changed there, a cell at
a time ({cli} record list <project> stages, then {cli} record set <row>
<cell>=<value>):

  driven     who moves the column's cards on: `bot` (the usual); `person`,
             whoever moves a card by hand, after which the bot gives it to an
             agent and it is worked as one the bot took; or an agent, by its
             name, which moves them itself the same way
  paused     `true`: the bot takes no card from the column until it is
             `false` again; what is in hand goes on
  gives      who a card the bot takes is given to: `role` (the usual), the
             first free agent of the row's role, as its `picks` orders them;
             `labels`, as `gives_to` says by the card's labels or kind, else
             as `role`; `members`, an agent on the card's Members of no other
             role there, else as `role`; `least`, the one of the role given
             least so far; `person`, nobody: a card waits until a person
             gives it to an agent
  gives_to   with `gives = labels`, a list of lines, each what a card fits and
             whom: `ui=shop-worker-2`, `kind:bug=role:fixer`

The bot sets the card's assignee to the agent it gives it to, and its history
says so as the bot's (`assigned it to shop-worker-1 · by the rule for Ready`);
the agent is given its turn on the card, and one the factory does not start
is told in its inbox. A card already given to an agent goes to that agent; one
given to a person is theirs, and the bot leaves it where it is (the column
says how many are held for people). Given to another agent by hand while its
agent is at it, its turn is stopped, as moving it away stops it
(`moved_away`), and it is taken up by the new one."
    )
}

/// `help part`: the factory's own parts, as files of its application project.
/// `help keymap`: the keys somebody bound to the client's commands.
pub fn keymap() -> String {
    let cli = brand::CLI;
    format!(
        "{cli} keymap [list]
{cli} keymap set <keys> <command> [--context C]
{cli} keymap unbind <keys> [--context C]
{cli} keymap reset <keys> [--context C]
{cli} keymap vim [on|off]

Everything the client does is a command with an id (`format.bold`,
`search.everything`, `tab.next`), run from its keys or from the list of
commands (Ctrl+Shift+P or F1 in the client). The client binds keys to many
of them itself; the keys you bind yourself are kept with your account, so
they are yours in every browser you sign in to, and they come before the
client's. System › Hotkeys in the client lists every command with its keys,
and says where two commands are bound to the same keys.

Keys are a press, as `ctrl+shift+p`, or presses one after another, apart,
as `g g`: a key after any of `ctrl`, `alt`, `shift`, `meta` and `mod`
(Ctrl, or ⌘ on a Mac), joined by `+`, a key being a letter, a figure, a
sign, or one of escape, enter, tab, space, backspace, delete, insert, home,
end, pageup, pagedown, up, down, left, right, plus and f1 to f24.

A binding holds in a context: `anywhere` (the usual), `page`, `side` (the
side panel), `board`, `table`, `card` (a card that has the keyboard),
`editor` (a box being written in), `selection` (words chosen in one),
`canvas` (a design canvas), `tree` (a line of a tree in the side panel
that has the keyboard) or `drawer` (the drawer, where the keyboard is in
it). The narrower context is heard first, so keys bound in `editor` are
what they say while something is written, whatever they do elsewhere.

Everything is reached by keys: F6 and Shift+F6 go round the rail, the
side panel, the tabs, the page and the drawer, and Ctrl+W then h, j, k
or l to the one that way, as Vim's windows. In a tree, on a board and in
a table the arrows, and h, j, k and l, go line by line, card by card and
cell by cell; on a board `m` moves a card to a column by its letter, `a`
gives it to somebody, `x` chooses it among several and `/` searches.
A visual or a simulation of a page is played by keys where the keyboard
is on it (the `visual` context): Space plays and pauses it, `.` steps,
h and l scrub, 1, 2 and 3 set its speed, n and p go through its lesson,
r plays it again, f is full screen and Escape goes back to the page; with
Vim on, `] v` and `[ v` go from one to the next on the page.

Vim mode is built into the client and off until you turn it on (`vim on`,
or System › Hotkeys › Vim mode); it is kept with your account. With it on,
a page's editor and the message box have Vim's Normal, Insert, Visual and
Visual Line modes, and outside them j and k move the page, `g g` and G go
to its top and foot, and `:` lists the commands. Its contexts are heard
only while it is on: `vim` (outside a box written in), and `vim_normal`,
`vim_visual` and `vim_insert` in a box, in each mode. Visual mode chooses
the words, so a command on words chosen bound in `vim_visual` acts on what
Visual mode chose. `vim` alone says whether it is on.

`set` binds the keys to a command there. `unbind` has them do nothing
there, what the client binds to them too. `reset` takes your own line
away, so what the client binds holds again. `list` shows your own lines
alone: the client's are in the client. `{cli} keys` is something else: the
keys scripts sign in with (`help key`).

Reading yours takes `themes:read`, changing it `themes:write`."
    )
}

pub fn part() -> String {
    let (cli, product) = (brand::CLI, brand::DISPLAY);
    format!(
        "{cli} part
{cli} part show <path>
{cli} part take|keep|leave|hand <path>
{cli} part set-up [--internal <project>]|decline
{cli} part css [on|off]
{cli} part start
{cli} part booting

A new factory is given the {product} workspace: an application project whose
folder holds every part the factory runs as a file, and an internal project
of your own. The parts are the blueprints that ship written in JavaScript
(`blueprints/`), the words agents are asked in (`prompts/`), the manifests of
the packages that came with this installation (`packages/`), the client's
themes (`themes/`), what the blueprints that ship written in Rust are
applied with unless told (`settings/`), the start screen
(`start/screen.toml`), and the agent templates (`agents/`, `{cli} help
templates`). A file you change there is what the
factory runs from then on, with no restart: a blueprint is loaded as the
factory's own, words are read from it, a package's manifest is what came (and
`{cli} package update <name>` installs it), a theme is offered to everybody,
a setting is what a blueprint is applied with where nothing else is said,
and the start screen is what every window shows where no tab is open.
A file put back as it shipped is as it ships again.

Among the words are those {product} tells agents itself, each read as it is
told: an agent's brief (`prompts/brief.md`, and `prompts/brief/` for each
part of it: where it works, its wall and what it may do with git, its keys,
what its slot lets it do), how it ends a turn that may end more than one way
(`prompts/decision/`), where a message or a thread asks it
(`prompts/channel/`), a channel's discussions and documents
(`prompts/discussion/`, `prompts/docs/`), what it is shown of a card
(`prompts/card/`), how its work is finished (`prompts/finish.md`), what to do
where its branch no longer merges (`prompts/merge/`) and what a judge is
shown (`prompts/judge/`). Changed, they are told from the next turn; a
project may have its own `prompts/<file>` among its own files, read first.
Each fills its `${{blanks}}` with what is so; a blank it is not handed, or
one whose words are read back from what the agent answers left out (the
`${{step}}`, `${{done}}` and `${{not_done}}` of `finish.md`, the `${{decision}}`
and `${{options}}` of `prompts/decision/`), and the file is not used as it
is: you are told why, and the words as they ship are told instead.

What each file shipped as is kept beside the project. When {product} is
upgraded, a file you have not changed takes the new version quietly. One you
changed is never replaced without your word: where its new version changed
too, a card on the application project's board shows what the new version
changes against what you changed, and the two put together a line at a time.

  {cli} part                  every part, and how it stands: as it ships, your
                              own, waiting on a new version, left, or marked
  {cli} part show <path>      one part, and where it waits, what the card says
  {cli} part take <path>      the two put together written as the part; a place
                              both changed is marked in it, and the file is
                              read as it ships until the marks are put right
  {cli} part keep <path>      yours, as it is
  {cli} part leave <path>     yours, and no new version of it offered again
  {cli} part hand <path>      the two put together, marks and all, committed,
                              and the card put in ready for the project's fleet
                              (given the usual fleet where it has none)
  {cli} part set-up           a factory from before is offered the workspace
  {cli} part decline          once; this gives it, or turns it down for good.
                              `{cli} part` says which projects it would make
  {cli} part set-up --internal <project>
                              gives it with a project of yours as the internal
                              one, in place of making one: put in the
                              workspace, and nothing of it changed

The application project may also hold a stylesheet of the factory's own,
`styles/custom.css`, which every page of the client puts after its own
styles, for everybody using the factory; saved, every open page takes it up
at once. Nothing of it ships, so an upgrade never touches it. A picture or a
font it names by a path from where it is (`url(hud.png)`, `url(../art/x.svg)`)
is read from the application project; one it names elsewhere is refused by
the client, so nothing leaves the machine.

  {cli} part css              whether there is one, and whether it is on
  {cli} part css off          no page wears it: for a sheet that breaks the
                              client (`?nocss` in the client's address leaves
                              it out of that one window)
  {cli} part css on           every page wears it again

The start screen is what a window of the client shows once every tab is
closed, as an editor's empty window does: a header with the product's mark,
and sections, each `buttons` (each runs a command of the client by its id,
shown with its keys), `recent` (what was lately opened), `pinned` or `setup`
(the Setup Guide). The file itself says how each is written. Saved, every
open window shows it at once; one that cannot be read is passed over for the
screen as it ships, which then says why. The Start page opens again from
the command palette (Open the Start page).

  {cli} part start            whether the file is used, and its sections

The application project may also hold a loading screen of the factory's own:
`start/booting.svg`, shown in place of the product's mark while the client
starts, and beside it, if you like, `start/booting.css`, worn while it shows
(`#booting` is the screen, `#booting > svg` the picture). Both are put in the
page the daemon serves, so they are there from its first frame. A picture that
moves by its own animations (`<animate>`) is put in as an image of its own
(`#booting > img`), since a browser begins those in the page only once it has
loaded: the sheet places it but does not reach inside it. They draw and
move by themselves (SVG and CSS animations) and run nothing: a `<script>`, an
`on...` attribute, a `<foreignObject>`, a link out of the picture and anything
named elsewhere are left out. A picture or a font beside them, named by a path
from where they are (`url(glow.png)`), is put in the page with them. Nothing of
it ships, an upgrade never touches it, and it goes with the stylesheet: `{cli}
part css off` and `?nocss` show the usual mark. Whoever opens the client's page
sees it, signed in or not.

  {cli} part booting          whether each file is used, and what was left out

Saying what becomes of a part, giving the workspace and switching the
stylesheet take admin. A
factory started with `{cli} up --workspace off` is given and offered nothing.
A blueprint that may run a command or use a secret is not loaded from a file
heard saved: load it by hand (`{cli} blueprint load`)."
    )
}
