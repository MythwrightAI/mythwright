//! What the command line says of grants: a person's leave to an agent to
//! say something for them in one channel (decision 0029).

/// Help for this topic, or `None` if it is not it.
pub fn topic(name: &str) -> Option<String> {
    let cli = brand::CLI;
    Some(match name {
        "grant" | "grants" => format!(
            "{cli} grant give <agent> --channel C --to <member> [--days N | --forever] [--uses N] [--ends-when R:F=V] [--why WORDS]
{cli} grant list [--agent NAME]
{cli} grant show <id>
{cli} grant withdraw <id>

A grant is your leave to an agent to post words in one channel, addressed
to one member of it (a council, a person or an agent there), for you. What
it posts under it is its own act, shown with you first: \"Ada · through
helper\". It reads nothing it could not read itself, says only where
it is a member, and addresses nobody but that member.

`give` gives one, signed in yourself: never with a key, never by an agent,
and never through the bot. You may write in the channel, the agent is in
it, and `--to` names a member of it. It is said in the channel by its
speaker. It lasts seven days unless you say (`--days N`, any number), or
until it is withdrawn (`--forever`); `--uses N` ends it after that many
messages, and `--ends-when shop-12:status=done` once that card (or a
record you may read) holds that value in that field: as it is reached, and
it stays ended if the card goes back. How long one lasts where nothing is said is the factory's to
say, by whoever manages it (`PUT /api/grants/usual`, `{{\"days\": null}}`
for never).

The agent posts under it with `{cli} post <channel> <words...> --grant
<id>`, naming the member once and nobody else, in words alone: a message
naming anyone else, a bot or a council, or carrying anything attached, is
refused, and so is one whose grant has ended, or whose giver may no longer
write there (asked at each message). One message at a time is posted under
a grant. Each is counted as it is let through, before it is written, and
listed under the grant with the message it made; one refused is listed and
not counted.

`list` lists those you gave and those given to you, and every one for
whoever manages the factory; `show` one, with each message posted under
it. `withdraw` ends one, as its giver or whoever manages the factory:
the next message under it is refused. A grant also ends at its date,
after its uses, or when its giver, its agent or its channel goes, worked
out where it is next read, and stays ended. Each grant given, withdrawn,
ended and used is said to its giver, its agent and whoever manages the
factory, and to nobody else."
        ),
        _ => return None,
    })
}
