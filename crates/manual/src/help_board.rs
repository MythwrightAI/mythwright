//! What the command line says of a board's cards as issue trackers have them (card 36): a line in the syntax of
//! their search that holds the board to what it says, and why a closed card was closed.

/// Help for one of these topics, or `None` if it is not one of them.
pub fn topic(name: &str) -> Option<String> {
    let cli = brand::CLI;
    Some(match name {
        "across" | "waits" => format!(
            "{cli} board across <card>
{cli} board elsewhere <project> [<words>...] [--limit N]
{cli} board column <project> <column> [--sort S] [--limit N] [--after P | --at N]
{cli} board file <card> <path>

A card among boards, and a board read a column at a time. `across` says
the cards of other boards a card waits on, and those of other boards that
wait on it, each its id, where it stands and its title; one you may not
read is said to be there and nothing more. `elsewhere` says the cards of
other boards a card of the project may wait on, whose id or title holds
the words, the last changed first, twenty at most, as a card's Waits on
offers them.

`column` reads one column a window at a time, in the order the board
shows it unless `--sort` says, fifty unless `--limit` says; the line after
the last says how to read on (`--after`), and `--at` reads a page from a
rank. `file` says a file as it stands at the tip of the card's branch, as
its review shows it; `{cli} board diff` says what the work changed."
        ),
        "query" => format!(
            "{cli} board <project> --query LINE

Lists the cards a line in the syntax of issue trackers' search holds the
board to, as a view's search in the client reads it on Enter, where it
becomes the view's filters: `is:open`, `is:closed`, `label:a,b`,
`assignee:@me` (whoever reads it) or a handle, `kind:bug` or `type:bug`
and `release:0.3.0` by name, `reason:not-planned`, `no:assignee`,
`has:due`, any column by its name (`priority:high`, `due:<2026-12-31`,
`points:>=3`), `-` before one for what does not hold it, and words, which
are searched for: `{cli} board shop --query 'is:open label:ui -label:ops'`.
What it cannot read is said after the cards and holds nothing back. The
same line is read by `GET /api/collections/<project>/<table>/rows?q=`."
        ),
        "closed" | "closed-as" => format!(
            "{cli} board move <card> <last column> --closed-as completed|not-planned|duplicate [--duplicate-of <card>]
{cli} board set <card> closed_as=not-planned

A card in its board's last column is closed. The move that closes it may
say why: `completed`, the usual, which nothing need say; `not-planned`;
or `duplicate`, with `--duplicate-of` the card of the same board it
duplicates (naming that card alone closes it as a duplicate). A card that
is closed may be said to be closed as something else with `board set`.
Moved out of the last column it is open again and says no reason, and one
that is open is given none. Its face and its form in the client say it,
and `{cli} board shop --query 'reason:not-planned'` finds them."
        ),
        _ => return None,
    })
}
