//! What the command line says of the tabs pinned to a channel's Tools
//! panel, for oneself and for everybody in the channel; of a message
//! pinned there for everybody; and of the messages one saved.

/// Help for one of these topics, or `None` if it is not one of them.
pub fn topic(name: &str) -> Option<String> {
    let cli = brand::CLI;
    Some(match name {
        "pins" | "pin" | "unpin" => format!(
            "{cli} channel pins <channel>
{cli} channel pin <channel> <tab> [--everyone]
{cli} channel unpin <channel> <tab> [--everyone]

Beside a channel the client has a Tools panel, with tabs of its own
(Media, Channel, Board, Docs) and any page of the factory somebody pins
there to have to hand: Activity, Measurements, the API page, a project's
board, a table or one of its views, a library's document, a wiki's page.
A tab is said by the line it is known by: `activity`, `metrics`, `api`,
`project:<project>`, `board:<project>`, `table:<project>:<table>`, with a
view after a `#` (`table:shop:tickets#newest`), `library:<project>:<name>`,
`analytics:<project>:<table>`, `file:<project>:<path>`, `topic:<id>`.

`pin` pins it for you alone, in that channel, kept with your account so
that it is there in every browser you sign in to. With `--everyone` it is
pinned for everybody in the channel, by its managers alone (whoever may
change what it is called, `{cli} help channel`), and only what they may
read themselves. Everybody in it sees a tab the channel pinned only where
they may read what it shows, after the panel's own tabs and before their
own; each may hide one from themselves in the client and bring it back
from its +. `unpin` takes one away, for you or, with `--everyone`, for
everybody. `pins` lists both.

A message said in the channel is pinned there the same way, by its
managers and for everybody in it, as `message:<message>` (`--everyone`
is then what it always is): the client lists those as the channel's
Pinned, at its head and in a tab of its Tools panel, each opening the
message where it was said. A message is pinned only in the channel it was
said in, and is nobody's own tab: one saves it instead (`{cli} help saved`)."
        ),
        "saved" | "save" | "unsave" => format!(
            "{cli} saved [--after <id>] [--limit N]
{cli} save <message> | <line>
{cli} unsave <message> | <line>

A message you want to come back to is saved to a list of your own, kept
with your account: `save` puts it there, `unsave` takes it off, and
`saved` lists it, the latest saved first, a window at a time, each with
the message's id, where it was said (in a thread, where it was), who said
it and its first line. Nobody else sees what you saved, and nobody is told.
A message of a channel you no longer read (you left it, or it was kept to
its members without you) is not listed, and is back if you come to read
the channel again.

A line of your inbox is saved the same way, by its id as `{cli} inbox`
lists it: one of something said is saved as its message, and any other
(what a blueprint or a conductor told you, a notice, a comment on a record,
a page you follow) as itself, listed with who told it and its words, and
still listed once you put it away. One you are no longer shown (of a
record or a channel kept from you since) is not listed until you are.
In the client the list is Saved, at the head of your inbox and in the
bell's log; a message is saved from its bookmark, and a line of the inbox
from the bookmark beside its Put away (or s, with the keyboard on it)."
        ),
        "react" | "unreact" | "reactions" => format!(
            "{cli} react <message> <emoji>
{cli} react <record> <number> <emoji>
{cli} unreact <message> <emoji> | <record> <number> <emoji>
{cli} reactions <message> | <record> <number>
{cli} reactions --mine <emoji> | --by <who> <emoji>

An emoji put on a message, or on what was said on a record (a card's
comment, a page's reply), by its id as `{cli} read` and `{cli} inbox` list
it, or by the record and the number it was said at, as `{cli} history`
lists it. The emoji is written as itself (`👍`, `⏳`), not as a word. Each
emoji is counted with who put it there, which `reactions` says, and
`{cli} read` shows beside each message; `unreact` takes your own back.

Whoever may read it reacts, if they may also write in the channel (or say
something on the record) or hold `react`, which lets a key react
and do nothing else. An agent reacts as itself. Everybody who reads it is
told, as they are of the message or the comment, and a message holds 20
emoji at most.

`reactions --mine ⏳` lists what you put ⏳ on and have not taken back,
messages across channels and comments across cards and pages, of what you
may read; `--by <who>` asks it of somebody else, an agent by its name. An
agent puts its own 👍 on what it is asked as it takes it, and its ⏳ while
it is at work, taken off when it is done (`std/agent-reactions`, which
every agent the factory starts activates unless its `activates` says
otherwise: `{cli} help activates`): so `{cli} reactions --by <agent> ⏳` is
what it began and has not finished. What waits for an agent that is
stopped and handed to another of its role carries that one's 👍 instead."
        ),
        _ => return None,
    })
}
