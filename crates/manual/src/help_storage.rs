//! What the command line says of Storage (card 1629, decision 0053): what each project takes on disk in plain words,
//! when it was counted, who sees what, and the settings of the counts. Nothing is freed from here yet.

/// Help for this topic, or `None` if it is not it.
pub fn topic(name: &str) -> Option<String> {
    let cli = brand::CLI;
    Some(match name {
        "storage" | "disk" => format!(
            "{cli} storage [<project>] | storage count [<project>]
{cli} storage counting [--built NAME,NAME] [--fresh MINUTES] [--floor SECONDS]

Storage: `{cli} storage` says what each project you open takes on disk, in five
parts: your files (with the cards' own copies in lanes as a line of
their own), media, versions (its repository's history, and its records,
pages and what happened), what can be made again, and the Trash. Each
byte is counted once and in one part; Can likely be made again is
possible build output, a guess by its folders' names.

What is counted is walked when somebody asks, never on a timer. It
says when it was counted, and whether work has run in a project since.
`{cli} storage` counts first where the last count is older than the
factory says a count is fresh for; `{cli} storage count` counts now. A
count asked within the floor of the last is answered by the last, and
one asked while another walks by that one. A try that could not read
everything keeps nothing: the last count stays, and it says so. While
any folder a count must read cannot be read, no project has figures but
the last whole count's; whoever manages the factory is told which.

While a new count runs, you see the last figures with their age.
After a second, the command reports progress on standard error, naming
each project you can open as it counts. With `--json` you get only the
final answer.

What of a project is kept from some readers (a private table's, a folder
a table keeps private, a channel kept to its members) is said once, as
kept from some readers, to anybody who does not manage the factory. The factory's
own part and the machine's disks are said only to whoever does.

What can be made again is named by the folders a build makes (`target`,
`node_modules`, `dist`, `build`, `.venv`, `__pycache__` unless the
factory says otherwise): a name says what it usually is, nothing more.
Nothing is freed from here yet; the Trash is emptied by `{cli} trash`.

`{cli} storage counting` says the settings, and changes them for whoever
manages the factory: `--built` the names, `--fresh` how many minutes a
count is fresh for (60), `--floor` how many seconds after a count no
other begins (60)."
        ),
        _ => return None,
    })
}
