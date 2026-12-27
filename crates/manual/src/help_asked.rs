//! What the command line says of asking for a change one may not make, the
//! names a factory answers to, and git: moved out of `help_who` to keep it
//! under its size.

/// Help for one of these topics, or `None` if it is not one of them.
pub fn topic(name: &str) -> Option<String> {
    let cli = brand::CLI;
    Some(match name {
        "requests" | "agent-requests" => format!(
            "{cli} record list @ agent-requests
{cli} api GET /api/agents/requests/kept
{cli} api PUT /api/agents/requests/kept --body '{{\"days\": 30}}'

Every factory keeps its Agent requests, a table of its own beside the agents
(Members, Agent requests): a row each time an agent was asked, wherever
from (a channel's message, a reply, a card, a page or a document, a
council's seat, a blueprint's step), and each time a name of one was said
and asked nobody, with why (it is stopped, may not read where it was named,
and so on). Each says the agent, who asked, where from and where (to open),
the first line of what was asked, when it was asked, picked up and ended,
how it stands (not asked, waiting, working, answered, failed, called off or
handed to another agent), how long it waited and worked, and where it was
answered. The factory writes them as it hears what happened, and nobody
else; they are read, filtered, gathered and kept in views as any table is,
by whoever may read the agents, each only by whoever may read both where it
was asked and its agent. What was said in a channel kept to its members, or
on a table kept private, is not among them.

Rows are kept 90 days unless the factory says otherwise (1 to 3,650, by
whoever may change the agents); older ones go to the Trash as new ones are
written."
        ),
        "ask" | "asked" | "approve" | "decline" => format!(
            "{cli} ask <record> <field=value>... [--to WHO] [--why WORDS] [--channel C [--thread M]]
{cli} asked [<ask>]
{cli} approve <ask>
{cli} decline <ask> [--why WORDS]

A change of a record you may not make yourself is asked for, and somebody
who could make it decides. `ask` makes the change there and then where you
may; where you lack only scopes (a cell that takes `shell`, a table that
takes `admin`) it is kept unmade and told, as a line of their inbox, to the
person `--to` names (an id, a name or an email) where they could make it,
and otherwise to everybody who could and may read the record. Anything else
is refused as the change would be, and so is the row an agent is brought up
by: that is a person's to change. You have twenty waiting at most.

An agent that asks while it is answering in a channel is told there, in the
thread it was asked in, what came of it, and needs no `channels:write` for
it; where it is no longer in that channel, its inbox is told. So it is of an
ask that went stale or that it took back, unless it holds `channels:write`.
`--channel` and `--thread` say another place to tell you, which takes
`channels:write`.

`{cli} asked` lists what you asked for and what waits on you to decide,
each cell from what it held to what it is to hold, with what it takes and
whether you hold it. `approve` makes the change in the one write that says
it was approved: it is made as whoever asked, with every check asked of
you as things stand, and its history says who approved it. `decline` makes
nothing, with why where you say. An ask whose record was changed since is
stale, and one seven days old has expired: either makes nothing, and is
asked again. Pressed twice, either is as it was decided.

Whoever approves must open the project the ask is of (a page's own project
or workspace, for a page), whatever they hold. To anybody else there is no
such ask: they are not told of it, and naming it answers so.

A run may wait for a person to let it go on (a step of `approval.ask`):
that is an ask too, listed by `asked` among the rest, and `approve` lets
the run go on and `decline` fails its step with why. It is decided by a
person who holds `blueprints:run` and did not start the run, or, where it
names an environment that says who approves, by one of them, whoever
started it among them only where they are named (`help environments`). It
waits as long as its step is given, and seven days where it says nothing.

An agent's take (`blueprint take`, `apply --process <id> --take`) of what
somebody else applied is an ask too, one for each whom it runs as: never
made on the agent's say, it is told to whoever applied it (or, for what the
factory, a conductor or another agent applied, to whoever holds all that
holds). `approve` moves each onto the version asked for, applied again as
whoever applied it, holding what they hold now, never as the agent or as
you; `decline` moves nothing, and the agent is told why. One whose blueprint
finds another version since is stale."
        ),
        "names" | "name" => format!(
            "{cli} names | names add <name> | names remove <name>

The daemon answers a request only when it was asked at an address, at
`localhost`, or under a name it has been told is its own. A page somewhere
else can give a name of its own an address of this machine; asked under such
a name, the daemon does not answer.

Whatever is put in front of the daemon (a tunnel, a proxy, this machine's
name on a network of your own) asks it under a name too. Say that name once,
as the factory's owner: `{cli} names add box.example.net`. A blueprint that
puts the daemon behind another address says it as it does (`system.answer_as`).

Say only names that are yours. `{cli} names remove <name>` takes one back."
        ),
        "git" => format!(
            "{cli} project git <project> [--branch <branch>] [--parts]
{cli} git show <project> <commit>

A project whose folder is a git repository of its own, as its Git page shows
it: the branch the folder is on and how it stands against the one it follows,
what is changed and what of that is staged, the last fifty commits of what the
folder is on, or of `--branch` (whole, as it is listed: `refs/heads/dev`,
`refs/remotes/origin/dev`), its branches and its remotes, each address said
without a name and password written into it. Git is asked only to read, and
takes no lock that reading can do without. It takes reading the project.

A package may say it shows parts of a repository it serves (the pull
requests, issues and checks of the service the repository is hosted on, for
one), each read by its own program as whoever runs the daemon, signed in
there. `--parts` reads each of those now, which reaches the service; reading
one takes what using the package's actions takes (`extensions:<package>`).
What a package shows is the package's (`docs/extensions.md`, *What a package
shows of a repository*).

`{cli} git show` is one commit, named by its id or the first seven letters
of it or more: who wrote and committed it and when, its parents, the
branches that hold it, its message, and each file it changed against its
first parent with the change itself. Where a remote's branch holds it and
the remote's address is one a browser can open (`https://`, or SSH written
`git@host:path`), the page the host shows it on is said with it, and
nothing is asked of the host. A commit id written in somebody's words is a
link to the same on the project's Git page."
        ),
        _ => return None,
    })
}
