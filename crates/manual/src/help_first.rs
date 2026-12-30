//! What the command line says of the first things anybody types: starting
//! the daemon, opening the client, and the first account. Each had a line
//! of `help` and no topic, so that `help up`, the first thing asked of a
//! program just unpacked, answered that there was no help on it.

/// Help for one of these topics, or `None` if it is not one of them.
pub fn topic(name: &str) -> Option<String> {
    let cli = brand::CLI;
    Some(match name {
        "up" | "serve" => format!(
            "\
{cli} up [--listen ADDR] [--data DIR] [--config DIR] [--profile NAME] [--note TEXT] [--walls on|off] [--runs here|nothing] [--workspace on|off] [--workers N] [--way-lasts SECONDS] [--command NAME=PROGRAM]...
{cli} serve [the same]
{cli} down

`up` starts the daemon and keeps it running: it stays where it was started,
and starts the daemon again whenever it ends without having been asked to.
So it is run in a terminal of its own, or in the background (`{cli} up &`).
`serve` is the daemon itself, once, in the foreground. `down`, from any
terminal, stops both; what the daemon hosts keeps running, and the next `up`
finds it.

The daemon says where it is as it starts: the address the client and every
command reach it at, its data folder, and which program it is. Told nothing
it listens at http://127.0.0.1:7700, on this machine only.

  --listen 127.0.0.1:7701     another address. One that other machines can see
                              (this machine's address on your network) is
                              what a second device needs (`{cli} help device`)
  --data DIR                  where the factory keeps its data, in place of
                              its usual folder
  --config DIR                keep settings and sign-ins directly in DIR.
                              Use the same flag on every command, or set
                              {prefix}_CONFIG once. The flag takes precedence.
                              This leaves XDG_CONFIG_HOME unchanged.
  --profile NAME              a second factory beside the first, with its own
                              data and address (`{cli} help profile`)
  --note TEXT                 why it is being started, kept with the start
  --walls off                 no wall around agents' programs (`{cli} help wall`)
  --runs nothing              start no program on this machine: a step's
                              command, a service, a page's block, an agent's
                              program. Each is refused, saying where it should
                              go; a step's goes to a linked device where one
                              is named (`{cli} device programs <name>`). Kept
                              for later starts until `--runs here`
  --workspace off             a new factory is not given its workspace of the
                              parts it runs, nor one from before offered it
                              (`{cli} help part`), nor its conductor's channel
                              (`{cli} help conductor`)
  --way-lasts SECONDS         how long a way in to a project's page or a mockup
                              lasts, in place of an hour; a page left open asks
                              for a new one before its own runs out
  --command NAME=PROGRAM      a program that reads a prompt on standard input and
                              prints its reply, which an agent can then run on
                              (`{cli} agent add <name> --adapter NAME`): its
                              arguments after the program, `{{model}}` among them
                              standing for the agent's model; once for each program

A factory has one daemon, and one `up` that keeps it running. A second `up`
for a factory that is being served says where it is and the command that
stops it, and ends; beside an `up` whose daemon is not up just then, it
waits. An address that something else has is said to be somebody else's.
`{cli} status` says what is running, and where.

Every other command finds the daemon at `--url`, at the address this
terminal last signed in to, or at http://127.0.0.1:7700; a factory started
somewhere else is told to each command (`--url http://127.0.0.1:7701`) or
once in the environment, as `{cli} help` says in its last line.",
            prefix = brand::ENV_PREFIX
        ),
        "open" => format!(
            "\
{cli} open [--link] [--data DIR]
{cli} open mockup <id> [--link] [--holds <way>]
{cli} open page <project> <path> [--link] [--holds <way>]
{cli} open site <project> [--link]

Opens the client in your browser, signed in: the daemon is asked for a link
that signs you in once, within a minute, and the browser is opened at it.
Nobody registers to begin: the first start made the factory's owner, called
Unnamed until they say otherwise, and signed this terminal in. The link is asked
as whoever this terminal is signed in as; signed in as nobody, as the
owner, by proving this machine can read the factory's data folder (its
usual one, or `--data DIR`). `--link` prints the link and opens nothing.
On a device with no screen, or where no browser comes up, the address it said is
what to open. The address alone shows a page saying to run this, and a
sign-in for an account that has a password (`{cli} help register`).

`open mockup`, `open page` and `open site` open a mockup, an HTML page of a
project's files or its site drawn live, each through a way in: an address
that reads that and nothing else for an hour, with no session, and runs
what it holds as a stranger to the factory. `--link` prints the address,
which a script may read too; `--holds` keeps on the way in it names."
        ),
        "status" => format!(
            "\
{cli} status

Whether a daemon is running where commands look for one, which program and
version it is, and what it has: how many instances, services and agents. Of
a factory nobody has registered at yet (one an earlier program started) it
says so, with the command that makes the first account. It says how long
its last start took to answer and to take up everything it was doing, and
the slowest phases of each (`up` prints the same as it starts)."
        ),
        "register" | "login" | "logout" | "whoami" => format!(
            "\
{cli} register [--email E --name N --password P] [--invite CODE]
{cli} login [--email E --password P] [--here [--data DIR]]
{cli} logout [--everywhere]
{cli} whoami

Nobody registers to begin: the first start of a factory makes its owner,
called Unnamed, with no email and no password, and signs this terminal in
(`{cli} open` opens the client signed in). `register` asked by that owner,
from any terminal on this machine that can read the factory's data folder,
gives the account an email, a name and a password of eight characters or
more, to sign in another way (from another device), names the workspace
made with them after them, and signs that terminal in; each can be given as
a flag instead. The email is only what the account is
known by here: nothing is sent to it, and nothing leaves this machine.

Anybody else registers with an invitation (`--invite CODE`), which
somebody who may invite makes in the client's System, and signs this
terminal in to the account made.

`login` signs this terminal in to an account that has a password; with
`--here`, as the factory's owner, by proving this machine can read its data
folder (its usual one, or `--data DIR`). `logout` signs it out, and with
`--everywhere` ends every session of that account. `whoami` says who is
signed in and what they may do. A factory an earlier program started that
nobody has registered at has no account to log in to: there it is
`register`, on the machine the daemon runs on.

Signing in is to one factory. What is kept is which daemon this terminal is
signed in to, and that is where its commands go until it is told another
(`--url`, or `--profile NAME` for a factory with a profile).

A factory with a profile keeps its session under the profile's name. Said
by its address instead (`--url`), it is signed in to all the same, where
this terminal is signed in to the profile that last listened there: what
answers is asked first whether it is that factory, and where it is another,
the session is not sent."
        ),
        "invite" | "join" | "leave" | "external" | "hears" | "seat" | "grace" => format!(
            "\
{cli} agent invite <name> [--project P] [--template T] [--scope S]... [--expires 12h] [--role R] [--program P]
{cli} agent join [<invitation>] --url ADDRESS [--program P]
{cli} agent join --app APP --name NAME [--program P] [--project PROJECT] [--channel CHANNEL | --card CARD]
{cli} agent review [JSON]
{cli} agent root <project> [<name>]
{cli} agent place --app APP --name NAME [status|messages|inbox|post|card|read_file|write_file|leave] [JSON]
{cli} --as <name> [--url ADDRESS] <any command>
{cli} --as <name> [--url ADDRESS] agent leave
{cli} agent hears <name> [<kinds>|every]
{cli} --as <name> [--url ADDRESS] agent connect [--waiting | --wait SECONDS] [--json]
{cli} agent grace <name> [<duration>|usual]
{cli} agent active-for [<duration>|usual]
{cli} agent role <name> [<role>|none]
{cli} agent program <name> [<program>|none]
{cli} --as <name> [--url ADDRESS] agent seats
{cli} --as <name> [--url ADDRESS] agent answer <turn> [<choice>] [<words>...]

On this machine, --app asks a running app for a place. Compare the four
digits in the app with the terminal. The name and program are what the
requester says. Allow decides what its key holds. A program running as
you outside a wall may already do what you can on this machine.

A person signed in here can also run `agent review` to see waiting requests.
Send the code, asked time and project with action preview, then include
the returned place unchanged with action allow. Use deny for Not now.
A channel or card stays that narrow even on the first join. A first
project join leads and may change files. Later joins are members.
Only a separate promotion changes who leads. Use `agent place` to work
under that grant. For example, post takes a JSON object with body.

`agent root shop` says who the root agent of shop is, or that there is
none, and what a root agent may do there. `agent root shop scout` makes
scout the root agent, and says who steps down for it. It is for a person
signed in on this machine who opens that project, and only an agent let in
there with Allow can be chosen. With no root agent, the agent that usually
listens in the project's channel answers what names nobody.

An external agent is one this factory does not start: a program somebody
runs for themselves, here or on another machine, that works with this
command. It has a slot like any agent: a name, listed with the others, a
project, what it may ask. So what it does says `agent:<name>` did it, and a
card can be given to it. The factory starts nothing for it and gives it no
work: nothing is asked of it by a blueprint, a role or a message that names
it, but a seat of a review or a council (below). What names it, a conversation written to it, and a card given to it
are put in its inbox (`{cli} help inbox`); a card given is shown there only
while it may read the board, so give one that is to be given cards
`board:read`. In a channel kept to its members it is as a person is: it
reads what it is in. It takes work up itself:

  {cli} --as walls board give shop-4 walls     the card is its own
  {cli} --as walls board move shop-4 doing     and in hand, saying who moved it
  {cli} --as walls record comment shop-4 ...   and what it says is said by it

What a person says naming nobody is put in its inbox too where it is the
one talked to: in a thread, where it spoke last; in a channel somebody
brought it into (`{cli} channel add <channel> <name>`), where it is the
one listening and no agent this factory starts listens there. An agent
named in a channel is brought in only to answer, and does not listen.
These are `named` lines, why `heard`.

`agent invite` makes the agent, or invites one that is there again, and
prints an invitation once. Whoever invites may add agents (`agents:write`)
and gives nothing they do not hold; with no `--scope` it holds its own
inbox alone, and from a template what that gives besides (`{cli} help
templates`). The invitation lets that agent in
once, within a day unless `--expires` says (fourteen days at most). Pass it
on as you would a password: the factory keeps only a hash of it.

The agent opens no more than whoever invites it: somebody let into one
project invites an agent into that one, and an agent there already is
invited again only by whoever opens all it does. An invitation made with a
key lasts an hour unless said, a day at most, and goes with the key when
that is withdrawn, as the credential of the agent it let in does.

`agent join`, run where the agent's program runs, hands the invitation over
and is answered the agent's credential, which is never printed. Given
nothing after `join` it reads the invitation from standard input, so that
it is in no shell's history. The credential is kept under this user's
settings, in a file for that agent and that address that only this user
can read (on Windows, in the user's profile, with nothing more set on it),
apart from the session of whoever signs in on the machine: a person's
commands and the agent's never use each other's. It then prints the lines a
coding agent's own instructions need (its `AGENTS.md`, or its program's own
file of them): where the factory is, who the agent is there, how it asks,
and how it waits for what it is told, `agent connect --wait 110`, which a
program that asks and ends can run again and again.

A command is asked as the agent with `--as <name>`, or with `{prefix}_AGENT`
in the environment. With no address said it goes to the one factory that
agent joined from this machine. Where no credential is kept for it, that is
said and nothing else is used. (`--token` and `{prefix}_TOKEN` are still a
credential given whole.)

What it holds is changed where any agent's is (`{cli} agent add <name>
--scope ...`, the Tools panel), and is so from the next thing it asks: its
credential is not replaced. `{cli} agent stop <name>` withdraws the
credential and whatever invitation waits; `agent invite` again lets it in
again, and joining replaces the credential it had, which is how a lost one
is replaced. `agent leave`, asked as the agent, gives its credential up and
forgets it here. `{cli} agent remove <name>` takes it away for good.

It is connected while an event stream is open under its own credential
(`{cli} --as <name> agent connect`, `inbox --follow`, or any `--follow` asked as it), and
away when the last one closes and none opens again within its grace, 10s
unless `agent grace` says (`0s` for at once, an hour at most): `{cli} agent
list` says which, and when it was last connected, as when that last stream
closed. Connected says that a stream is open and no more: a program that
ends, or is killed, is away once its grace runs out, but a machine that goes
silent without closing its stream (asleep, off the network) reads as
connected until its system gives the connection up, a quarter of an hour
or so. A factory that stops says every connected agent away first; one
that stopped without a word says it was connected until it stopped.
Nothing is delivered by being connected: what names it is in its inbox
either way. A person, a key and an agent this factory starts are never
said to be connected. Whoever names it while it is away, where it may read
the channel and in no conversation it is in, is told so in their message's
thread by the channel's conductor (the factory's bot in a channel of no
project), once a thread each time it is away: nothing answers for it until
it connects again, and it sees what was said then.

One that works through this command alone, with no stream open, is
working: anything it asks with its own credential says so at once, and it
is away again once `agent active-for` goes by with nothing asked, 15m
unless said (`0s` for never, a day at most). Connected stands over
working, and a last stream that closes leaves it working only where it
asked anything after it closed. Nobody is told in a thread that it is away
while it works. Whoever may change agents says how long, never an
external agent; `{cli} agent list` says `working` where it is.

`agent connect`, asked as the agent and kept running, is how it is told as
it happens. It first prints what waited: every line of its inbox it has
not read nor put away, under a heading for each place (a channel, a card),
the places and the lines oldest first, each with what happened there since
(how many said something in its thread after it, and who last; for a card
given, the column it is in, and `settled` where it was given to another
since or is in its board's last column). Then it prints each line as it is
told, once, asking the factory for that line alone. It looks for nothing on
a timer, and goes on from where it was once a lost daemon is back,
printing what was told meanwhile. It marks nothing read: a line printed
and not read (`{cli} --as <name> inbox read <line>`) is printed again at
the next connect. `--json` prints each line as one object, with `called`
(its place), `since`, `card` and `settled` beside what `inbox --follow
--json` prints. Only an external agent connects; a person follows their
own inbox (`{cli} inbox --follow`).

`agent connect --waiting` prints what waited, as connecting does, and
ends: for a program that asks now and then and cannot stay, as an app
through `{cli} mcp` (`{cli} help mcp`). It opens no stream, so the agent
is not connected by it and reads as away, and it marks nothing read.

`agent connect --wait 110` connects as `agent connect` does for at most
that many seconds: it prints what waited, or else the first line told,
and ends; with nothing told in time it says so on its error stream and
ends, well either way. A program that waits, thinks and waits again stays
connected between its waits, for the grace its slot says.

`agent hears <name> named,given` says which kinds of line of its inbox it
is delivered: `named`, `message`, `commented`, `told`, `given`, `decided`,
`followed`, `following`, or `every` (as it is unless said). It is said by
whoever may change agents, never by the agent itself, and holds from the
next line told: `inbox --follow` and `agent connect` asked as it print
only those kinds, and what waited is only those kinds. Its inbox keeps
every line, and `inbox` lists every one. With no kinds, it says what the
agent is delivered now; `agent list` says it where it is not every kind.

A seat of a review or a council may be given to it as to any agent: by its
role (`agent role walls reviewer`, or `--role` as it is invited), among
those a council lists, or by name (a card's reviewers, a council's
`agent:walls`). Nothing is started for it: the seat waits in its queue, and
a `told` line in its inbox says so. `agent seats`, asked as it, prints each
seat waiting for it, the oldest first: its turn, what it is asked whole,
what it may choose and by when. `agent answer <turn> approve The total is
right` answers one: the choice, where the seat offers one (a review's
`approve` or `send_back`, a council's verdict or score), then why, read
from standard input where no words are given. It goes on from there as an
agent's answer does: said where it was asked, counted with the other
seats. A seat is waited for a day unless its row (`seat_waits`) or council
(`waits`) says otherwise; not answered by then, it is called off, saying
so, and counts as neither for nor against. The card moved on, the council
decided without it, or the agent stopped, ends it as it ends anybody's.
`agent role` is said by whoever may change agents, never by the agent.
A review's row that says `another_program = true` gives no seat to an
agent on the program that worked the card, nor to that agent. An external
agent's program is the word it is given: `--program` as it is invited (a
package's name, as `agent list` shows what runs an agent, or any other
words), or `agent program walls <program>` later, by whoever may change
agents; or, where neither said one, what it says itself as it joins
(`agent join --program`). Words are matched as names are written, so
`Pen And Ink` is `pen-and-ink`. With one, it is kept off what that program
worked, and anything on it off what it worked; with none, it may sit on
any program's work, and where it did the work only it is kept out.

The credential is a bearer token in a file: whoever reads the file is that
agent. (`{cli} invite [email]` is another thing: an invitation for a
person to register.)",
            prefix = brand::ENV_PREFIX
        ),
        "mcp" => format!(
            "\
{cli} mcp --as <name> [--url ADDRESS]

Only for an app that cannot run commands, such as a desktop chat app with
no terminal: this command line offered to it as one MCP tool. A coding
agent, or anything else that can run a command, runs `{cli} --as <name>`
itself (`{cli} help invite`): that needs no server and no tool schemas in
its prompt, and a person can run what it ran to see what it saw.

The app starts `{cli} mcp` as a program of its own and talks to it on
standard input and output, a message a line; nothing listens on an
address. It acts as an agent that joined the factory from this machine
(`{cli} agent join`), with the credential kept for it here, and ends when
standard input does. Both eras of the protocol are answered: a request
that says its version (2026-07-28) by itself, and a connection that
begins with `initialize` (2025-11-25 and before) by the version agreed.

Its one tool, `{cli}`, takes a command's words (`{{\"args\": [\"board\",
\"shop\"]}}`), runs this program again with them as that agent, as
`{cli} --as <name> --url <address> ...` would and never through a shell,
and answers what it printed, marked as an error where the command failed. `input`, where
given, is handed to the command on standard input (`file write`). A
command is held to two minutes and what it prints to 60,000 bytes, and the
answer says where either was cut. What the agent may do is what its slot
holds, as at a terminal.

What acts on this machine rather than the factory, or hands out a
credential, is not offered: starting, stopping, opening or copying the
factory, signing in or out, keys, invitations, secrets, sign-ins,
callers, devices, profiles, `agent invite|join|leave`, and reading or
writing a file here (`--from`, `--out`, `--attach`, `--file`, `--view`,
`record attach`, `blueprint load`, `design publish --to`); and `--as`,
`--url` and `--token`, since the agent and the factory are the door's
own. The commands offered are listed in the program, and one added to it
later is not offered until it is listed.

A command that stays and prints as things happen would be cut off
unanswered, so it is refused with what to ask instead: any `--follow`,
and `agent connect`, which is asked as `agent connect --waiting` here,
once and again later, or as `agent connect --wait` of 110 seconds at most.
So an agent reached only through this door is connected only while it
waits so, and otherwise reads as away: what names it waits in its inbox
until it asks."
        ),
        "file" | "files" => format!(
            "\
{cli} file write <project> <path> [--from FILE]
{cli} file read <project> <path>
{cli} file remove <project> <path>
{cli} file mkdir <project> <path>

A file of a project, as the client writes, reads and deletes one. `write`
takes the file from `--from`, or else from standard input
(`{cli} file write shop docs/logo.png < logo.png`), byte for byte: a
picture arrives as it was. It makes the folders the path needs and writes
over a file that is there; a document of the project's library is changed as
it is from its page. `read` writes the file to standard output as it is
(`{cli} file read shop docs/logo.png > logo.png`), or with `--json` the
daemon's answer for a file of text. `remove` moves it to the Trash, which
says how long it is kept there; `{cli} trash restore <id>` gives it back.
It says first which messages attach the file (or a file in the folder):
each says it is in the Trash from then on.
`mkdir` makes an empty folder, with the folders it is in, and is refused
where anything is there under its name already.

Each is done as whoever is signed in, or as an agent with `--as <name>`:
writing, making a folder and removing take what writing a project's files takes
(`projects:write`, or `files:write`, which writes them and nothing else of
the project, and never the folder of its settings files), reading what
reading them takes, and a file a table
keeps private is refused to whoever may not read that table, in the same
words for each. `{cli} project tree <project>` lists what there is."
        ),
        "design" => format!(
            "\
{cli} design init <project>
{cli} design ask <project> <words...> [--select <file>#<path>]... [--agent A] [--role R]
{cli} design accept <card>
{cli} design changes <card> <words...>
{cli} design reject <card>
{cli} design recover <card> --turn <turn> [--retries <n>]
{cli} design publish <project> [--to <folder>]
{cli} design history <project> [--path <file>]
{cli} design versions <project>
{cli} design name <project> <name>
{cli} design restore <project> <name>
{cli} design versions <project> <name> [--out <folder>]
{cli} design pin <project> <frame> <words...> --at <x>,<y> [--node <path>]
{cli} design resolve <project> <pin>
{cli} design reopen <project> <pin>

Gives a project a design library: tokens with light and dark; a button,
an input, a card and a nav bar drawn with them; a sign-in screen made of
those; and a canvas with the screen on it. Each is a file of its `design`
folder (`design/tokens.json`, `design/components/<name>.json`,
`design/screens/<name>.json`, `design/canvas.json`), written only where it
is not there. Asked again, it writes back only what
was taken away. It is what `{cli} project create <name> --with design`
gives as the project is made, and `{cli} apply std/design-library
--project <project>` the same.

The files are the project's, changed on its Design page or as any file is
(`{cli} file write`). Each is checked as it is written: the tokens are in
the W3C design-tokens form, every reference names a token of its type and
none comes back to itself; a component's or a screen's tree names only
tokens there are, and tokens are not written that would leave a component
naming one that is gone; a screen says its device (`phone`, `tablet`,
`desktop`, or a width and height); the canvas places only screens there
are.
What does not check is refused in a sentence that names what is wrong, and
the file is left as it was.

`ask` asks the project's designer (its agent in the role `designer`, or
the role or agent named) for screens and flows (\"a sign-in flow, phone
and desktop\"), or, with `--select`, for a change to the nodes named
(`design/screens/sign-in.json#submit`). It is shown the library and
answers with files, each checked as above; a file refused goes back to it
with the sentence, twice at most. What it makes is held on a card of the
project's `designs` table, waiting for review, and nothing is written
until it is accepted. `accept` lands the files, each merged by node id
over what a person changed meanwhile: where both changed the same node,
the person's change is kept and the card says so. `changes` asks the
designer again with the words; `reject` writes nothing. Each is the
blueprint `std/design`, as the canvas's Ask the designer and the card's
buttons are.

`recover` takes up a card whose asking failed after its designer had
answered (the card still making, the turn ended): that turn's answer,
named by its id (`{cli} agent turns <designer>` lists them), is checked
and held on the card for review as if it had just come, and the designer
is not asked again, nor paid for again. Where a file is refused, the
designer is asked again as `ask` would, twice at most, or as many times
as `--retries` says (`--retries 0`: the card fails with the sentence and
nobody is asked).

`publish` writes the project's site (`design/site.json`: its pages, each a
route and the screen it draws, or a topic or a wiki of the factory's drawn
in a template of the library, its navigation and its not-found screen)
as plain files: each page's HTML, one style sheet of the tokens with each
breakpoint a media query, the pictures it shows, a sitemap and
`robots.txt`; a page bound to a table once for each record, drawn from
what you may read. By default into the project's `site/`, what was there
from before and is gone put in the Trash; with `--to`, into that folder
here. What is not right (a heading that skips a level, a picture with no
words, a form sent nowhere) is said after. A pipeline publishes with the
action `design.publish`.

`history` lists every change of the design saved through the factory, the
newest first: which file, who made it and when, and where it came from a
designer's card accepted, that card and its agent. A person's saves of one
file close together are one change. `name` names the design as it is now
a version (\"Before checkout redesign\"), every file of it kept whole;
`versions` lists them. `restore` puts the design back as a version has it:
what it is now is named a version first, the files are written back and
checked as any write is, what the version had not is put in the Trash, and
what that comes to is named a version too, so that nothing is lost.
`versions` with a version's name lists its files, or with `--out` writes
them into a folder here. The canvas's Versions panel opens a version to look
at, compares it with now and restores it. Which folders an agent held to its
commands may name with `--out` and `--to`: `{cli} help commands`.

`pin` pins a comment to a spot of a frame, `--at` pixels on its node (or
the frame), as the canvas's comment tool does: a record of the project's
`design-comments`, what is said on it its comments. `resolve` and `reopen`
close it and open it again."
        ),
        _ => return crate::help_desktop::topic(name),
    })
}
