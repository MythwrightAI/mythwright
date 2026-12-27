//! What the command line says of the tabs pinned to a channel's Tools
//! panel, for oneself and for everybody in the channel; of a message
//! pinned there for everybody; of the messages one saved; of reactions
//! and the factory's own emoji; and of the private notes one keeps on members.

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
In the client the list is Saved, at the head of your inbox; a message is saved from its bookmark, and a line of the inbox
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
agent puts its own ⏳ on what it is asked while it is at work, taken off
when it is done, and nothing as it takes it unless it is told an emoji for
that (`std/agent-reactions`, which every agent the factory starts
activates unless its `activates` says otherwise; which emoji, for the
factory or one agent: `{cli} help activates`): so `{cli} reactions --by
<agent> ⏳` is what it began and has not finished. What waits for an agent
that is stopped and handed to another of its role carries that one's
emoji for taking it instead, where there is one."
        ),
        "decide" => format!(
            "{cli} decide <message>
{cli} decide <message> <block> <choice> [--comment WORDS]
{cli} decide <message> <block> --comment WORDS
{cli} board decide <card> [<block> [<choice>...] [--comment TEXT]]
{cli} decide --settings
{cli} decide --set NAME=VALUE...

A question asked in a channel's message is a `decide` block in its words,
written as on a page (`{cli} help page`): its choices split by `|` (two
to the factory's `decide.most`, a hundred where nobody says), lines
`group: <heading>` putting the choices after them under that heading, and
`asks:`, `who:` and `many: yes` where one answer is several choices. With
the message alone, by its id as `{cli} read` lists it, this lists its
questions, each with its choices, its answer and what was said under it.

With a block's id and a choice (its words, its group's and its words as
`Colour/Red`, or its number; several split by `|` where it takes many), it
answers it; `--comment` says words of your own,
with a choice or alone. Whoever may write in the channel answers, held to
`who:`: an agent never answers a block for people, only one that says
`who: anyone` or `who: agents`, and words with no choice answer nothing.

A card can ask the same questions in its details. Use `{cli} board decide
<card>` to list them, then give the block and choice or comment as above.
Answering requires permission to read and change the card. The author
gets an inbox line when someone else answers.

An answer changed keeps the ones before it. The message's author, whoever
the block asks and whoever answered it before are told in their inbox, as
a page's question is; whoever answered is not. The client draws its choices
on the message to press: under their headings, a group folded past six, and
with a box to find one past `decide.find_after` (twelve where nobody says).

`--settings` says the factory's settings of every question: `decide.most`,
`decide.find_after`, and `decide.group_after`, past how many choices under
no heading the conductor tells an agent that asked how headings would help
(ten; 0 for never). `--set most=150` changes one, for whoever holds
`admin`; `--set most=` puts it back to its default."
        ),
        "emoji" => format!(
            "{cli} emoji list
{cli} emoji add <name> <file>
{cli} emoji remove <name>

The factory's own emoji, beside the built-in ones: each a name and a
small picture (a PNG, a GIF that may move, a WebP or an SVG, 256 KB at
most), kept for everybody. `list` says each with who added it; `add` adds
one called <name> with the picture in <file>; `remove` removes one into
the Trash, from which `{cli} trash restore` gives it back.

A name is 2 to 32 lower-case letters, digits, `-` and `_`, and never a
built-in emoji's (`thumbs_up`). Written between colons (`:shipit:`) in a
message, a reply, a comment or a page, it is drawn as its picture at the
size of the words around it; `{cli} react <message> :shipit:` reacts with
it. Whoever may not see the factory's emoji, or reads it after one was
removed, reads the name as it was written.

Seeing them takes `emoji:read`, adding one `emoji:write`: a member holds
both, and an agent neither until it is given them (`{cli} give`, or an
agent's `--scope`); an agent writes one by its name either way. Removing
one is for whoever added it, or whoever holds `admin`. The client offers
them first in the emoji picker, under Custom, with Add emoji."
        ),
        "note" | "notes" => format!(
            "{cli} note <who>
{cli} note <who> <words...>
{cli} note <who> --clear

A private note on a member of the factory, a person or an agent, that
only you see: not the member, not whoever manages the factory, not
anybody else. <who> is a person's handle or email, an agent's name, or
`user:<id>` or `agent:<name>`. `note <who>` says the note you keep on
them; with words after it, they are kept as the note, in place of any
before; `--clear` clears it, which deletes it (it is not put in the
Trash). A note is 4,000 letters at most, and you keep one on a member.

Keeping and reading notes takes `notes:write` and `notes:read`: a member
holds both, and an agent neither until it is given them (`{cli} give`, or
an agent's `--scope`); an agent's notes are its own alone the same way.
Nothing said when a note changes carries its words, and only its writer
hears it. The client shows it as Private note on a member's details,
saved as you type."
        ),
        "theme" | "themes" | "appearance" => format!(
            "{cli} theme [list]
{cli} theme make <name...> --colours <json> [--light <json>] [--looks <json>]
{cli} theme change <theme> [--name N] [--colours <json>] [--light <json>] [--looks <json>]
{cli} theme remove <theme>
{cli} theme wear <theme> | usual
{cli} theme offer <theme> [--withdraw]
{cli} appearance
{cli} appearance set <setting>=<word>...
{cli} appearance usual

What you wear in the client, kept with your account and worn wherever
you sign in, as its Appearance has it. A theme is a name, its eight
colours by what each is for (`{{\"ground\": \"#1d1f21\", ...}}`, as a
theme the client exports says them), a light version's eight where it
has one, worn where the system asks for light, and its look: what it says
of the settings below. `theme list` says yours, those offered to
everybody, and which you wear; `change` keeps what it does not say;
`wear usual` goes back to the usual one. Offering one to everybody, and
taking it back, takes managing the factory (`admin`).

`appearance` says how what you read looks: `text` (its size), `width`,
`colour` (light, dark or automatic), `contents`, `typeface`, `folds`,
`page`, `rows`, `writing`, `links` and `attaching`. `set` changes those
said and keeps the rest; a word a setting does not take is refused with
the words it does. `usual` puts every one back as usual. Each takes
`themes:read` or `themes:write`, which a person holds; an agent or a
device keeps none.

For channel history, try `{cli} appearance set first=25 step=25 ratio=1.5 most=200`.
A channel opens with `first` messages. Earlier batches start at `step`
and grow by `ratio` while you stay near the top, up to `most`.
Counts are whole numbers from 1 to 500 and `most` must cover `step`.
The ratio can be any number from 1 to 10. The usual values are
25, 25, 2 and 200."
        ),
        _ => return None,
    })
}
