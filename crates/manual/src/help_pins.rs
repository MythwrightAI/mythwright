//! What the command line says of the tabs pinned to a channel's Tools
//! panel: for oneself, and for everybody in the channel.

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
everybody. `pins` lists both."
        ),
        _ => return None,
    })
}
