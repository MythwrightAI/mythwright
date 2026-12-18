//! What the command line says of the Trash: what goes there, how it is given back or deleted for good, how long
//! it is kept, and a card taken off its board into it (card 1341).

/// Help for this topic, or `None` if it is not it.
pub fn topic(name: &str) -> Option<String> {
    let cli = brand::CLI;
    Some(match name {
        "trash" | "restore" => format!(
            "{cli} trash | trash restore <id> [--beside] | trash forget <id> | trash --keep DAYS | always
{cli} board remove <card>

What is deleted goes to the Trash: a row of a table or a card, a file or a
folder of a project (a document, a mockup), a project forgotten, and a
channel removed with everything said and attached in it. It is left out of
everything that lists or reads what it was of, and is given back where it
was: a card in its column and its place there, or at the bottom of the
column where its place is taken; a file at its path, or with `--beside`
beside whatever is there now, as `name (restored).md`; a project in its
workspace, or the usual one where that is gone; a channel whole, a private
one to the same members, as `#name-2` where its name is taken. What was
said on a record or a document is kept with it, and is its again.

`{cli} board remove <card>` takes a card off its board into the Trash, as
Remove on a card in the client does, and says the cards not done that
waited on it: they wait on it no more (the fleet begins them, and a board
that frees cards to Ready moves those in Backlog that wait on nothing
else), and still name it in their Waits on, so that given back it is waited
on again. It is refused while an agent has the card in hand, saying who:
wait for its turn to end, or move the card out of its column first, which
calls its round off.

`{cli} trash` lists what whoever asks could read, the latest first, each
with who deleted it and when it goes for good. Giving it back, and
`{cli} trash forget <id>`, which deletes it for good, are for whoever could
have deleted it. `trash restore <id>` said to the factory's bot in a
workspace's own channel gives back a project of that workspace, as whoever
said it, if it took no channels or blueprints with it (`{cli} help
channel`); the list stays yours, here. What of a project did not come back
with it is kept with it and said in its events (`trash.left`).

`--keep 7` has what has been there seven days deleted for good, at once,
as the daemon starts and once an hour after that; thirty unless said.
`--keep 0` deletes at once, with nothing kept, as before there was a Trash,
and `--keep always` keeps it until somebody deletes it for good. Each is the
owner's to say, and a snapshot of the factory takes it, with the Trash."
        ),
        _ => return None,
    })
}
