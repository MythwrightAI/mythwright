//! What the command line says of channels: speaking, reading, threads, members and what a channel belongs to. Moved
//! out of `help_who`, which had reached the ceiling of a file.

/// Help for this topic, or `None` if it is not it.
pub fn topic(name: &str) -> Option<String> {
    let cli = brand::CLI;
    Some(match name {
        "channel" | "channels" | "speaker" | "post" | "read" | "thread" => format!(
            "{cli} channel list | channel create <name> [--project P | --workspace W] | channel remove <name> [--force]
{cli} channel create <name> --kept [--alone] [--topic T] [--member WHO]...
{cli} channel keep <channel> | channel open <channel> [--name NAME]
{cli} channel archive <channel> | channel unarchive <channel>
{cli} channel rename <channel> <name> | channel describe <channel> [words...]
{cli} channel manager <channel> <who> [--not]
{cli} channel docs <channel> [add|remove <document>]
{cli} channel pins <channel> | channel pin <channel> <tab> [--everyone] | channel unpin <channel> <tab> [--everyone]
{cli} channel end <channel> <message>
{cli} channel add <channel> <who> | channel leave <channel> [--agent NAME] | channel alone <channel> on|off
{cli} channel invite <channel> [<who> | --email E] [--expires D] | channel uninvite <invitation> [<channel>]
{cli} channel invitations <channel> [asked|added]
{cli} channel from <conversation> [--name NAME] [--project P | --workspace W]
{cli} channel belongs <name> --project P | --workspace W
{cli} channel limits <channel> [--turns N|usual] [--shown N|usual] | channel limits --usual [...]
{cli} channel speaker [name]
{cli} channel running <channel> | channel discussing <channel>
{cli} read <channel> [--limit N] | read <channel> --thread <message>
{cli} post <channel> <message...>|- [--thread <message> | --top] [--attach FILE]... [--copy] [--mark plan|discuss] [--grant <id>]
{cli} attachment remove <message> <id> | attachment keep <id> <project> <path>

`{cli} post` says something in a channel, with whatever is attached to it
(`--attach`, once for each file). `--thread <message>` says it under that
message, which is how a thread is begun and gone on with; `{cli} read`
says which messages have something under them. An agent's own post, made
while it is answering somebody in a thread of that channel, is said in
that thread without being told so, as its answer is: `--top` says it in
the channel itself. Anybody else, and an agent that is not answering
there, posts in the channel unless a thread is said.
A message given as `-` is read from standard input, which is how several
lines are said: a shell leaves `\n` inside quotes as those two characters,
and they are posted as they are. `{cli} post shop - <<'END'`, the lines,
then `END` on a line of its own.
An agent given a grant posts for whoever gave it with `--grant <id>`:
words alone, addressed to the one member the grant names, and shown as
theirs through the agent, as `{cli} read` prints it: `[Ada (through
helper)]` (`{cli} help grant`).

A file attached that is one of the channel's project's files, which you
may read, is posted as that file and not as a copy: the message names
it by its project and path, and whoever reads the message reads the file
as it is then, as far as they may read that project's files. Whoever does
not open the project is shown the file's name, that it is kept from them,
and no more; you are told so where somebody who can read the channel does
not. `--copy` posts a copy, as the file is now, for everybody who reads the
channel. A file of a project you do not open is always posted as a copy. A
file moved to the Trash since is said to be there, with Restore for whoever
may give it back.
`{cli} attachment remove <message> <id>` takes something off a message,
for whoever said it or manages the channel, which says what was taken off
and by whom; a file of a project stays, a copy goes to the Trash.
`{cli} attachment keep <id> <project> <path>` writes a copy attached to a
message among the project's files, at that path, and the message names
that file from then on.
`{cli} channel running` says what runs and posts in a channel, each process
with its blueprint, for whoever may read what is applied; `channel
discussing` says who takes part in its discussions, what begins one, and
each discussion open there.

`--mark` says what the message is, where the channel's agents talk things
over (`std/discuss`): `plan`, a plan or proposal of an agent's, which the
others discuss before anything is done; `discuss`, a person's asking the
agents it names (two or more) to talk it over in a thread. Nothing reads
either from what a message says. `channel end <channel> <message>` ends
the discussion whose thread hangs from that message, going or waiting for
you, for whoever may write in the channel: what its agent has in hand is
called off, and it is said to have been ended by you.

A channel belongs to a project or to a workspace (`{cli} help workspace`):
one or the other, never both and never neither. It is said as the channel
is made, and one made with neither said is the own of the usual workspace,
the one that was made first; `channel belongs` changes it afterwards. It
says where the channel is listed and whose the bot is there, and nothing of
who may read it. `channel belongs <name> --nothing` is refused: a channel
is put in another project or workspace, and never taken out of all. It is
refused, too, for a project's own channel while that project's fleet is
running and posts there: stop the fleet first. A project that is forgotten
leaves its channels to the workspace it was in.

A channel may be kept to its members (`--kept`; in the client, Private):
read by whoever is in it and by nobody else, by any way of reading there
is. To everybody else it is not there: not listed, not found, and asked
for by its id it is answered as a channel that was never made. It is
called what it was made as, which another may be called too, and is named
by its id (`{cli} channel list` says it; these commands also take what it
is called, where one channel you read is called so). `--member` puts
somebody in it from the first, once for each: a person by name or as
`user:<id>`, an agent as `agent:<name>` or by its name.
  `channel keep`   keeps an open channel, by somebody who is in it. Its
                   name is free from then, and what was said in it is its
                   members' to read. Refused while an agent in it could be
                   in no kept channel (`{cli} help wall`), or is being
                   asked something there: the sentence says which.
  `channel add`    adds a person or an agent, by somebody who is in it;
                   nobody adds themselves. They read what was said so far.
                   A person is told in their inbox; where the channel
                   asks first, they are invited instead (below). Where
                   they do not open its project or workspace yet, you
                   are told so, and they are once they do.
  `channel leave`  takes you out; `--agent NAME` takes an agent out, with
                   what it kept of the channel. The last person in a kept
                   channel does not leave it: add somebody, or have the
                   owner open it or remove it.
  `channel alone`  says its agents are asked nowhere else (`on`), for what
                   is most closely held: an agent in it is given no work
                   anywhere but there, and is in no other kept channel.
  `channel open`   opens it again, which is the factory's owner's to do
                   and nobody else's: anybody who may read channels then
                   reads everything said in it. It takes a name among
                   those channels share, `--name` where its own is taken.
  `channel from`   opens a conversation (`{cli} help inbox`) as a channel,
                   by somebody who is in it: kept to its members as it
                   was, with everything said so far, and listed among
                   their channels from then, called `--name` or what it
                   was about. It is not undone.
`{cli} read` and `{cli} post` take a kept channel, and a conversation, by
its id.
What is not held is in docs/status.md: whoever has this device reads its
files, what was said while a channel was open was said to everybody, and
a member can repeat what they read.

`{cli} channel archive <channel>` archives a channel, by whoever may write
in it (of a kept one, one of its members, or the owner): it is read and
searched by whoever read it, as before, and nobody says anything there, a
person, an agent, the bot and a blueprint's decision alike, each told that it
is archived. No agent is asked anything there, and nothing that waits in
it is counted as unread. It is refused while something that is running
says it posts there, or an agent is being asked something there: stop
that first, or wait for the agent. `channel unarchive` gives it back as
it was, with everything it held.

`{cli} channel rename <channel> <name>` calls a channel something else, by
whoever manages it: an open one by its name, which is made of the
words as any name is and is refused where another channel has it, and a
kept one, or a conversation, by what it is called, its id staying as it
was. What was said there, who is in it and where it is listed stay, and
what was written as its name in a message stays as it was written. It is
refused for an archived channel (give it back first), while something
that is running finds it by what it is called (a fleet in its project's
channel: stop that first, or it would make another of the old name), and
while an agent is being asked something in an open one.

A channel says how its invitations go, set by its managers: a person
added is added straight away, told in their inbox with a line that opens
the channel (`added`, as every channel is unless said), or asked first
(`asked`): an invitation is kept, and the line of their inbox asks them,
`{cli} inbox accept <line>` or `decline`; they are in the channel only once
they accept. `{cli} channel invitations <channel>` says which and lists the
invitations that wait; `{cli} channel invitations <channel> asked|added`
changes it. `{cli} channel invite <channel> <who>` adds or invites somebody
with an account, as `channel add` does; with no one named it makes an
invitation to register (`--email`, `--expires` as `{cli} invite` takes
them) that brings whoever registers with it into the channel, or asks
them to join, as the channel says then. An invitation waits a week, and
is withdrawn by whoever manages the channel, or by whoever made it while
they may still write there (`{cli} channel uninvite <invitation>`): it is
the channel's once made, so one whose maker has left a channel kept to its
members stands. Whoever made one is told in their inbox once it is
declined, or withdrawn by somebody else. Somebody waiting on one already
is answered that one. The invitations to register that name a channel
are listed with it, by email to whoever manages the factory;
`{cli} channel uninvite <invitation> <channel>` takes the channel from one,
and withdraws it where it names nothing else. An agent is brought in
straight away whatever the channel says: it has no inbox to accept from.

`{cli} channel describe <channel> [words...]` says what a channel is for,
on one line shown under its head; with no words it says nothing. It and
a rename are its managers' to do: whoever made it, whoever a manager
names one (`{cli} channel manager <channel> <who>`, and `--not` for no
longer one, the last manager staying), every person in a conversation,
and whoever manages the factory. A channel made before channels had
managers has none until whoever manages the factory names one.

`{cli} channel docs <channel>` lists the documents a channel keeps to
hand, the same for everybody in it: a library's record by its id
(`shop-docs:guides:install`), or a project's file as `<project>/<path>`
(`shop/README.md`). `add` and `remove` change the list, by whoever may
write in the channel, and somebody adds only what they may read. Each is
listed as whoever looks may read it: by what it is called, or as gone, or
as kept from them. An agent asked something in the channel is told those
it may read, by what each is called and where it is, and reads them for
itself. `{cli} help pins` says what pinning a tab to its Tools panel does.

`{cli} channel remove <name>` takes a channel away into the Trash: its
messages go with it, what was attached to them, and what the journal and
the search index kept of them. `{cli} trash restore <id>` gives it back
whole (`{cli} help trash`); where the factory keeps nothing that is
deleted (`trash --keep 0`) it is gone at once, for good. It is the owner's
to do. It is refused while something that is running says it posts there
(a fleet in its project's channel, a bot), and says which: stop that
first, or say `--force`, and what it says there next fails.

A channel's members are people, agents and bots (`channel add`, `channel
leave`; an agent is also brought in as it is added, `agent add --channel`).
What this factory's
blueprints say in one is said by one bot, `conductor` unless it has been
called something else: a fleet reporting, a stage, a card's round. Which
blueprint it was, and which run and step, is kept on each message:
`{cli} read <channel> --json` has it as `said_by`, and in the client it is
where the bot is read about, not in the channel. A blueprint whose `channel.post` says `as` speaks as the bot it names, and an
agent in its own name.

`{cli} channel speaker` says what the bot is called, and `{cli} channel
speaker <name>` calls it something else, which is the owner's to do. What
was said before keeps the name it was said under. The name is the bot's
own: a new agent cannot be given it. An agent that had it before is kept,
and the two are told apart by kind (an agent, a bot).

The bot takes commands and nothing else: it has no model. A message that
names it (`@conductor board`) is one of

  status | processes | process <id> | stop <id> | apply <name> ...
  board <project> | board columns | add | move | give | set | press | history | cost
  record list | show | add | set | comment | remove
  agent list | agent stop <name> [--idle] | agent move <name> <project>|--none
  read <channel> | post <channel> <message...> | channel rename <channel> <name>
  inbox [--all] [--messages|--notifications] | inbox read <line>|--all [--messages|--notifications] | inbox away <line>
  project environment <project> [<env> run <branch>]
  project brief | interview | team propose | team apply | workspace | build
  compare [list] | compare show | compare end | search <words...>
  emit <topic> [k=v]... | trash restore <id> | help

each as `{cli} help` writes it (`@conductor help` lists them whole), with or
without `{cli}` before it, and in a project's channel with the project left
out. Each is done as whoever said it, with what their key holds and never
more than the bot may ask: nobody is let do by asking the bot what `{cli}`
would refuse them. A command it cannot read is answered with what is wrong,
words near one with that one, anything else once with this list; a name in
code or a quotation (a line that begins with `>`) is shown, not said, and
not answered. To be understood in ordinary words, ask an agent by its name.

In a project's channel the bot is that project's. What is running and who
is up are that project's there; another project's board is not read, its
card not moved and its agent not stopped, and an event said there says
whose it is. In a channel that is no project's it is the factory's.

`trash restore <id>` is made where `{cli} trash restore` makes it, and is
said only in a workspace's own channel: it gives back a project of that
workspace, asking no more than `projects:read` and `projects:write`, and
says only the id and that it was a project. One that took channels of its
own or blueprints with it is refused there with nothing changed, and
`{cli} trash restore <id>` gives it back whole. Nothing else of the Trash
is done in a channel. `{cli} bots off <workspace> trash restore` switches it
off in that workspace's channels (`{cli} help bots`)."
        ),
        _ => return None,
    })
}
