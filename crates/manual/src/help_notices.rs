//! What the command line says of the bell: the notices of what happened,
//! and which of them one is told.

/// Help for this topic, or `None` if it is not it.
pub fn topic(name: &str) -> Option<String> {
    let cli = brand::CLI;
    Some(match name {
        "automations" | "automation" => format!(
            "{cli} record list <project> automations
{cli} record add <project> automations title=... table=<table> when=matches if='[...]' then='[...]' on=true
{cli} record set <automation> on=false
{cli} apply std/automations --project <project> --environment ''

An automation does something by itself when a row of a table is added
(`when=added`), is added or changed (`changed`), or comes to match
(`matches`, the usual: once for each row as it starts to meet the
conditions, not again while it goes on meeting them, and again if it stops
and comes to match anew). Rows there before it was made are not acted on.
`if` is the conditions, as a view's filter has them, written as JSON
(`[{{\"field\": \"seconds\", \"is\": \"gt\", \"value\": 1200}}]`); none
is every row. `then` is what is done, in order, as JSON: `tell` somebody in
their inbox or `ring` their bell (`\"to\": [\"user:<id>\"]`), `say` it in a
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
        "notices" | "notice" | "bell" => format!(
            "{cli} notices [--all] [--limit N] [--after <notice>]
{cli} notices read <notice> | notices read --all
{cli} notices kinds [--project P]
{cli} notices on|off|usual <kind> [--project P] [--everybody]
{cli} notices kind <kind> [--topic T] [--fits F] [--whom W] [--says S] [--opens O] [--label L] [--own|--not-own] [--on|--off]
{cli} notices kind <kind> --remove

Your bell (Notifications, in your inbox's panel in the client, shown by
Show notifications in the palette or Alt, Shift and N) is
news: one short line for each thing that happened that you may want to
know of, and asks nothing of you. Out of the box it rings for the
factory's own news (a new version of the program running, a part of the
factory's own that waits on your word or could not be used, a package that
could not be read), a deployment that failed, and a message that names
you. The work's news (a card added, a card come to Review or Done, a
deployment ready, a card a merge train landed, a page or anything else you
follow changed) rings only once you turn it on:
`{cli} notices on card.review`, or Choose what rings under Notifications.
Your inbox keeps what waits on you: an approval, a review asked of you, a
question put to you, what a blueprint told you that asks a choice
(`{cli} help inbox`).

`{cli} notices` lists your bell, the latest first, a window at a time
(`--limit`, 40 at first): each notice's id, whether you have read it, its
words and what it opens (`card:shop-4`). `--after <notice>` lists the
window after that one, and `--all` what you put away too (`{cli} inbox away
<notice>`). `notices read --all` reads them all; `notices read
<notice>` one. You are told nothing of what you did yourself, and nothing
of what you may not read: a notice of a card, a row or a page you may no
longer read is not listed and not counted.

What rings it is the kinds of notice, each said from an event of the
factory (`{cli} help events`). `{cli} notices kinds` lists them, whether
each is told to you (on or off), and what you chose. `notices off <kind>`
says you are told none of it, `notices on <kind>` that you are, and
`notices usual <kind>` takes your choice back; with `--project P` of that
project alone. Whoever manages a project (`projects:write`) says it for
everybody of it with `--everybody`: what you chose yourself still stands
for you.

On unless you say otherwise:

  factory.upgraded  a new version of the program is running   to everybody
  parts.waiting     a part you changed ships changed too      to whoever manages the factory
  parts.refused     a part of the factory's own was refused   to whoever manages the factory
  package.broken    a package could not be read               to whoever may see the agents
  deploy.failed     a deployment failed                       to its members, whoever ran it too
  named             somebody names you in a channel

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
`notices kind <kind>`, while the factory runs: from which event (`--topic`,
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
