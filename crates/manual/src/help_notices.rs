//! What the command line says of the bell: the notices of what happened,
//! and which of them one is told.

/// Help for this topic, or `None` if it is not it.
pub fn topic(name: &str) -> Option<String> {
    let cli = brand::CLI;
    Some(match name {
        "notices" | "notice" | "bell" => format!(
            "{cli} notices [--all] [--limit N] [--after <notice>]
{cli} notices read <notice> | notices read --all
{cli} notices kinds [--project P]
{cli} notices on|off|usual <kind> [--project P] [--everybody]
{cli} notices kind <kind> [--topic T] [--fits F] [--whom W] [--says S] [--opens O] [--label L] [--own|--not-own] [--on|--off]
{cli} notices kind <kind> --remove

Your bell (at the top right of the client) is news: one short line for
each thing that happened that you may want to know of, and asks nothing of
you. A card added to a board of a project you work in, a card come to
Review or Done, a deployment ready or failed, a card a merge train landed,
a page you follow changed, a message that names you. Your inbox keeps what
waits on you: an approval, a review asked of you, a question put to you,
what a blueprint told you that asks a choice (`{cli} help inbox`).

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

  card.added      a card is added to a board          to the project's members
  card.review     a card comes to Review              to the project's members
  card.done       a card is done                      to the project's members
  deploy.ready    a deployment is ready               to its members, whoever ran it too
  deploy.failed   a deployment failed                 to its members, whoever ran it too
  train.landed    a merge train lands a card          to the project's members
  named           somebody names you in a channel
  followed        a page you follow changes           (`{cli} help follow`)
  following       something else you follow changes

A project's members are whoever is in one of its channels.

Whoever manages the factory (`admin`) makes or changes a kind with
`notices kind <kind>`, while the factory runs: from which event (`--topic`,
an event this factory describes), of which of those (`--fits to=review|done`,
each `field=value` of what the event carries), to whom (`--whom
members,followers,named`: the project's members, whoever follows the
project, whoever the event's words name), in what words (`--says`, what the
event carries as `{{field}}`, `{{who}}` for whoever did it and `{{project}}`
for the project's name; nothing, the event's own description), what it
opens (`--opens card:id`, `run:run|environment:environment`: card, record,
page, run, project, environment, channel) and whether whoever did it is
told too (`--own`). Each is checked against what the event is described to
carry. One that ships is turned off (`--off`), never taken away."
        ),
        _ => return None,
    })
}
