//! What the command line says of everything's history in one place: the
//! client's Activity, at History.

/// Help for one of these topics, or `None` if it is not one of them.
pub fn topic(name: &str) -> Option<String> {
    let cli = brand::CLI;
    Some(match name {
        "history" => format!(
            "{cli} history [--project P] [--workspace W] [--by WHO] [--kind K] [--words W] [--since 7d] [--limit N] [--before AT]

Everything's history in one place, as the client's Activity shows it at
History: every line of every record's history you may read, newest
first, of every resource group and of the factory's own pages. A line says
when, who did it, what they did in the history's own words, and where:
the resource group, the table and the record (a card, a row, a document, a
page). What a blueprint's step did is the agent's whose decision it was,
else the factory's bot's.

Only what you may read is there: a table kept private is left out for
whoever does not hold what it is kept under, and nothing said in a
channel is a line of history. Nothing is kept for it: each table's
history is read where it is, by its own index.

--project holds it to a resource group, or several by commas; --workspace to a
workspace's resource groups and the pages in it or in them. --by to whoever did
it (a person's name, an agent's, an actor such as `agent:builder`, or
`me`). --kind to one kind of thing: cards, rows, documents, pages,
settings (a board's columns, stages, kinds, pipelines' triggers),
agents (who is in a fleet) or environments (a resource group's feature flags,
with what each said in each environment). --words to lines whose words,
or whom they say did it, hold these; each table is looked through 400
lines at a time for them, so a window may be short and still go on.
--since to what happened since then (`7d`, `3h`, or a time in
milliseconds). It is read --limit lines at a time (50 unless said, 200
at most); the line after the last says how to read on (--before).
Read by GET /api/history."
        ),
        _ => return None,
    })
}
