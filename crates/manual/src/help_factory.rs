//! What the command line says of the factory's own settings, each set once and seldom again (`factory`), of
//! one's own clock (`clock`), and of what the program is (`about`).

/// Help for this topic, or `None` if it is not it.
pub fn topic(name: &str) -> Option<String> {
    let cli = brand::CLI;
    Some(match name {
        "factory" | "experiments" | "experiment" | "elevation" => format!(
            "{cli} factory
{cli} factory experiments | factory experiment <name> on|off
{cli} factory across <words...> | factory across --quiet | factory across --unquiet
{cli} factory elevation [<minutes>]
{cli} factory views [on|off] [--mine]
{cli} factory requests [<days>]
{cli} factory icons [on|off] | factory frames [on|off]
{cli} factory trash | factory vars

`{cli} factory` says each of the factory's own settings as it stands, as
Settings in the client does; one you may not read is said to be so. Each
is read alone by its name, and changed by saying what it is to be. Who may
change each is the route's to say, as in the client: most take managing
the factory.
  experiments   what of this program is unfinished and may be turned on
                before it is whole, and which are on
  across        what every page says across its top; `--quiet` stops it,
                `--unquiet` has it say it again
  elevation     how many minutes elevated access lasts (`{cli} help elevate`)
  views         whether the factory keeps who looks at what; with `--mine`,
                whether what you look at is kept and shown
  requests      how many days Agent requests are kept
  icons         whether site icons are fetched for links and bookmarks
  frames        whether what pages measure of their frames is kept as rows
                of Client frames
  trash         how long the Trash keeps things; `{cli} trash --keep` changes it
  vars          the variables of this factory's profile; `{cli} profile set`
                and `unset` change them"
        ),
        "clock" => format!(
            "{cli} clock [<zone>] [--hours 12h|24h]

The zone your times are written in, by its name in the zones' own list
(`America/Denver`), and whether a time is written on a clock of twelve
hours or of twenty-four. It is yours, kept with your account, and follows
you to every window you sign in to; what you do not say stays as it was.
`{cli} study` and the client read it."
        ),
        "about" => format!(
            "{cli} about | about guide <name> | about releases [--whole]

What the program is, as its About page says it, with the guides there are
and, to whoever may read them, the packages installed; one guide, as
words; and each release by its title and day, or with `--whole` what each
brought."
        ),
        _ => return None,
    })
}
