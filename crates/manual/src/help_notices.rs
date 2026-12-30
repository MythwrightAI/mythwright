//! What the command line says of what one is told: the notices of what
//! happened, lines of the inbox, and which kinds of them one is told; and
//! of automations, which tell somebody too.

/// Help for this topic, or `None` if it is not it.
pub fn topic(name: &str) -> Option<String> {
    let cli = brand::CLI;
    Some(match name {
        "automations" | "automation" => format!(
            "{cli} automation list [<project> [<table>]]
{cli} automation add <project> <table> --then <json> [--if <json>] [--when matches|added|changed] [--title <words>] [--limit <n>|usual]
{cli} automation try <project> <table> --then <json> [--if <json>] [--when ...] [<record>]
{cli} automation set <automation> [--then <json>] [--if <json>] [--when ...] [--title <words>] [--limit <n>|usual]
{cli} automation on|off <automation>
{cli} record list <project> automations
{cli} apply std/automations --project <project> --environment ''

`automation list` says each of a table's automations, of a project's
tables, or of every project's you may read: whether it is on, when it acts
and its title, what is wrong with it where it does nothing, and what it
last acted on. `add` makes one, checked as the client checks it, and it is
on; `try` says, for the newest row or the one named, whether it matches
and what each thing it does would say, and does nothing; `set` changes what
one says, and `on` and `off` switch it.

An automation does something by itself when a row of a table is added
(`when=added`), is added or changed (`changed`), or comes to match
(`matches`, the usual: once for each row as it starts to meet the
conditions, not again while it goes on meeting them, and again if it stops
and comes to match anew). Rows there before it was made are not acted on.
`if` is the conditions, as a view's filter has them, written as JSON
(`[{{\"field\": \"seconds\", \"is\": \"gt\", \"value\": 1200}}]`); none
is every row. `then` is what is done, in order, as JSON: `tell` somebody in
their inbox or `ring` them, a notice in their inbox that opens the row
(`\"to\": [\"user:<id>\"]`), `say` it in a
channel, `set` a field of the row, `ask` an agent (a turn of it, which its
program is paid for). What is said may name the row's fields by their
headings, `{{Title}} took {{Seconds}}`. `limit` is how often it acts in an
hour at most (60 where it says none).

They are made most easily in the client: a table's Tools panel, Automations,
New automation, which also tries one on a row with nothing done. They are
rows of the project's `automations`, so every door to rows reads and
changes them; the first one made applies `std/automations`, which does
them. What one does is done by the factory's bot, within what everybody who
wrote it may do, asked as it is saved and again each time it acts: one
whose writer may no longer do it does nothing and says why. Nobody is told
of a row they may not read; a table kept private, or kept outside the
factory's database, has none. Each acting is done once wherever the daemon
stops. A chain of automations setting one another off stops at three, and
one never sets itself off. docs/automations.md says the rest."
        ),
        "told" | "notices" | "notice" => format!(
            "{cli} inbox kinds [--project P]
{cli} inbox on|off|usual <kind> [--project P] [--everybody]
{cli} inbox kind <kind> [--topic T] [--fits F] [--whom W] [--says S] [--opens O] [--label L] [--own|--not-own] [--on|--off]
{cli} inbox kind <kind> --remove

Your inbox is where you are told anything (`{cli} help inbox`): beside what
waits on you, news of what happened that you may want to know of, a notice,
one short line each that asks nothing of you and opens what it is of. It is
listed, read, put away and saved as any line (`{cli} inbox`, `inbox read`,
`inbox away`, `save`), and counted with them; in the client it is a line of
the Inbox. Out of the box you are told the factory's own news (a new version
of the program running, a part of the factory's own that waits on your word
or could not be used, a package that could not be read), a deployment that
failed, what the factory tells you by itself (a program ended for lack of
memory, runs deleted in the night), and a message that names you or replies
to you. The work's news (a
card added, a card come to Review or Done, a deployment ready, a card a
merge train landed, a page or anything else you follow changed) is told you
only once you turn it on: `{cli} inbox on card.review`, or What you are told
in System, which the Inbox's gear shows. You are told nothing of what you
did yourself, and nothing of what you may not read: a notice of a card, a
row or a page you may no longer read is not listed and not counted.

What you are told is the kinds of notice, each said from an event of the
factory (`{cli} help events`), or one of the inbox's own lines. `{cli} inbox
kinds` lists them, whether each is told you (on or off), and what you chose.
`inbox off <kind>` says you are told none of it, `inbox on <kind>` that you
are, and `inbox usual <kind>` takes your choice back; with `--project P` of
that project alone. Whoever manages a project (`projects:write`) says it for
everybody of it with `--everybody`: what you chose yourself still stands for
you.

On unless you say otherwise:

  factory.upgraded  a new version of the program is running   to everybody
  parts.waiting     a part you changed ships changed too      to whoever manages the factory
  parts.refused     a part of the factory's own was refused   to whoever manages the factory
  package.broken    a package could not be read               to whoever may see the agents
  deploy.failed     a deployment failed                       to its members, whoever ran it too
  named             somebody names you in a channel
  replied           somebody replies to what you said

What the factory tells by itself, on unless you say otherwise:

  memory.ended      a program was ended for lack of memory    to the factory's owner
  conductor.failed  the factory's conductor failed            to the owner, and whom it says
  process.failed    a process failed                          to whoever applied it
  runs.deleting     runs will be deleted from a day on        to the owner, once
  runs.deleted      runs were deleted in the night            to the owner
  runs.packed       runs were packed for the first time       to the owner, once
  workspace.offered the factory's own workspace is offered    to the owner, once
  blueprint.refused a project's own blueprint did not load    to whoever its files are loaded as
  agents.waiting    agents answering each other wait          to the person last talking there
  fleet.mended      a fleet that lost a part was set up again to whoever applied it, else the owner
  update.left       an update left a list to look at          to the owner, once a list

Each of those is told to somebody else in their place with `inbox kind
<kind> --whom agent:<name>` (or `user:<id>`, several with commas): the
agent that looks after the factory, where there is one. It takes somebody
who has an inbox, which an agent the factory starts has not; `--whom ''`
is whoever it was.

`parts.waiting` and `parts.refused` switch the line the owner is told of
each as well. Nothing else of such a kind changes but its
label and whether it is told, and it is of no project: a choice made for
one project does not reach it. What a blueprint or an automation tells is
no kind of notice: whoever applied or wrote it says whom it tells, and
stops it.

Off until you turn them on:

  card.added        a card is added to a board                to the project's members
  card.review       a card comes to Review                    to the project's members
  card.done         a card is done                            to the project's members
  deploy.ready      a deployment is ready                     to its members, whoever ran it too
  train.landed      a merge train lands a card                to the project's members
  followed          a page you follow changes                 (`{cli} help follow`)
  following         something else you follow changes

A new version running is said only of what this factory ran before:
nothing asks anywhere whether a newer one is out.

A project's members are whoever is in one of its channels.

Whoever manages the factory (`admin`) makes or changes a kind with
`inbox kind <kind>`, while the factory runs: from which event (`--topic`,
an event this factory describes), of which of those (`--fits to=review|done`,
each `field=value` of what the event carries), to whom (`--whom
members,followers,named,everybody`: the project's members, whoever follows
the project, whoever the event's words name, every person who may hear the
event), in what words (`--says`, what the
event carries as `{{field}}`, `{{who}}` for whoever did it and `{{project}}`
for the project's name; nothing, the event's own description), what it
opens (`--opens card:id`, `run:run|environment:environment`: card, record,
page, run, project, environment, channel, releases) and whether whoever did it is
told too (`--own`). Each is checked against what the event is described to
carry. One that ships is turned off (`--off`), never taken away."
        ),
        _ => return None,
    })
}
