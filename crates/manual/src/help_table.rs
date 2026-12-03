//! What the command line says of a project's table as a whole: removed
//! into the Trash, and given back whole from there.

/// Help for this topic, or `None` if it is not it.
pub fn topic(name: &str) -> Option<String> {
    let cli = brand::CLI;
    match name {
        "table" | "tables" => Some(format!(
            "{cli} table remove <project> <table>

A table of a project, a library or mockups, removed into the Trash whole:
its rows, the history of each with what was said and attached on it, its
columns and its views. A library's documents, and the folders of mockups
or of a table kept as files, go into the Trash with it, out of the
project's folder; where they are the whole of the project's folder they
stay as they are. Nothing reads it while it is there, and no other table
is called its name. `{cli} trash` lists it, `{cli} trash restore <id>`
gives it back where it was, and it goes for good once it has been there as
long as the factory keeps what is deleted (`{cli} help trash`).

It takes what making a table takes (`projects:write`), and changing its
rows and its columns (`records:write` and `columns`). It is refused, with what to do first, where something
keeps it: the board, which the project's work is given out from; a table
the project's settings are kept in (`{cli} settings`); one whose rows the
program itself reads (pipelines' contracts, automations, saved requests);
one a pipeline that is on fills (pause it, or remove it); one whose
blueprint still runs (`{cli} stop` it); and one another of the project's
tables names in a column, steers or sits beside.

The client offers the same as Remove… on a table's menu in the side panel,
on a library's in the Pages panel and in a table's settings."
        )),
        _ => None,
    }
}
