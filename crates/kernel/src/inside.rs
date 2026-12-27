//! What is written inside the arguments that declare a table and read its
//! rows, said once: each word a field, a view or a form may say, with its
//! sentence.
//!
//! They are plain tables of rows, each where something is written, what
//! kind of thing it is and a sentence, as an action says what is written
//! inside one of its arguments (`ActionSpec::within`, which reads them;
//! the language's notes on that say how a row is written: `*` is a thing
//! by a name of its writer's choosing, `each` says what each such thing
//! is, and `word` one of the few words the key before it may be). Whoever
//! shows a behaviour explains and offers by them: an editor, the notes,
//! the command line, a schema. Nothing a behaviour writes is checked by
//! them; what reads the words is what takes or refuses them, and tests hold
//! each table to that reading, so that a word that is read and not said
//! here, or said here and not read, fails. A view somebody sends is: a name
//! it says that is not in `VIEWS`, nor said only by one that is sent, is
//! refused (`typed::sent`).
//!
//! They are here, and not beside the actions that say them, because that
//! crate is near its ceiling and these are sentences and nothing else.
//! Nothing here knows a table.

/// One row: where, what kind, and the sentence.
pub type Row = (&'static str, &'static str, &'static str);

/// What a table's `fields` hold: each field by its name.
pub const FIELDS: &[Row] = &[
    ("*", "each", "a field of the collection, by its name"),
    ("*.type", "string", "what it holds: `text` where it is not said"),
    ("*.type.text", "word", "words"),
    ("*.type.choice", "word", "one of the words `of` says can be chosen"),
    ("*.type.actor", "word", "somebody: a person or an agent, as in `agent:builder`"),
    ("*.type.list", "word", "several words"),
    ("*.type.number", "word", "a number"),
    ("*.type.flag", "word", "true or false"),
    ("*.type.date", "word", "a day, written `2026-11-30`, or with its time, `2026-11-30T18:17+01:00`"),
    ("*.type.record", "word", "a record of the collection `of` names, by its id"),
    ("*.type.records", "word", "several records of the one collection `of` names, by their ids"),
    ("*.type.document", "word", "a document: its Markdown, kept in the row, as a topic's body is"),
    (
        "*.type.button",
        "word",
        "nothing: a button pressed from each row, which opens something or does something as whoever presses it",
    ),
    ("*.required", "bool", "a record cannot be without it"),
    (
        "*.of",
        "any",
        "for a choice what can be chosen, in order; for a record or records the collection whose records it names, \
         or `@pages` for pages: a wiki's or a library's documents, any its writer may read",
    ),
    (
        "*.quiet",
        "bool",
        "its changes are not news: no line of a record's history is written for a change to it alone",
    ),
    ("*.hidden", "bool", "it is left out of a view of the collection until somebody shows it there"),
    (
        "*.said",
        "bool",
        "every event about a record of the collection carries what it holds, under `fields` of the event's data, so \
         that a handler is chosen by it with nothing run: a text longer than a kilobyte cut there, and anything \
         else that long left out. Not of a field that is quiet or says what giving it a value takes",
    ),
    (
        "*.indexed",
        "bool",
        "its column is kept in order by an index from the first row, so that a table of many rows is sorted and \
         held by it at once: any column of a large table is indexed when it is first sorted by, and this says it of \
         one before anybody asks. Not of a field that holds several things",
    ),
    (
        "*.suggests",
        "list",
        "for a text that takes any word, the usual ones, which are offered to whoever fills it",
    ),
    ("*.least", "number", "for a number, the least it may be: a write of less is refused, saying so"),
    ("*.most", "number", "for a number, the most it may be: a write of more is refused, saying so"),
    (
        "*.beyond",
        "string",
        "with `most`, what to do for more, in words said after the refusal of more: `add another row of the same \
         role`",
    ),
    (
        "*.zoned",
        "bool",
        "for words that are a time of day with the zone it is in after it (`02:00 Europe/Zagreb`): whoever writes one \
         with no zone is given their own",
    ),
    (
        "*.file",
        "bool",
        "for words that say where a file is: each cell has Open beside it, which opens the file in a tab of its own, \
         until somebody who looks at the table says otherwise",
    ),
    (
        "*.calls",
        "number",
        "where it is among the fields a record is called by, from 1, wherever the record is named: an attempt called \
         by its card and its contender, where its title is what something else knows it by",
    ),
    (
        "*.writer_of",
        "string",
        "another field of the table, whose writer it keeps: the factory writes into it who wrote that field each \
         time it is written, and nobody writes it themselves",
    ),
    (
        "*.icon",
        "string",
        "the name of the icon its column is drawn with, until somebody who looks at the table chooses another",
    ),
    (
        "*.colours",
        "object",
        "for a choice the colour each option is drawn in, by the option (`failed: red`): default, grey, brown, \
         orange, yellow, green, blue, purple, pink or red, until somebody who may change its columns chooses another",
    ),
    (
        "*.description",
        "string",
        "what the column is for, in a sentence: shown on hovering its head and under its name in a form, until \
         somebody who may change its columns says another",
    ),
    (
        "*.descriptions",
        "object",
        "for a choice what each option means, by the option (`c: \"processors 16-23\"`), shown wherever the option \
         is read (a cell, a filter, a group, a chart's legend, a form); the row keeps the option's word",
    ),
    (
        "*.labels",
        "object",
        "for a choice a longer name of each option than its word, by the option (`c: \"Lane C\"`), shown beside the \
         word where there is room; the row keeps the word",
    ),
    (
        "*.label",
        "string",
        "what its column is headed by, in words, where its name is a word a person does not say (`label: Runs` for \
         `on`); a record, a view and a blueprint go on calling it by its name",
    ),
    (
        "*.shown_if",
        "object",
        "where it is shown in a row's form: only where each field named holds one of the words given (`shown_if: \
         { on: [every] }`); a field that says something is shown still, and nothing is held to it",
    ),
    (
        "*.offers",
        "string",
        "what whoever fills it is offered beside the words it suggests: `blueprints`, those of the table's project",
    ),
    (
        "*.takes",
        "any",
        "what giving it a value takes beside what changing the record does: a scope, or a list of scopes every one \
         of which is asked, or for a choice or a flag the scopes of each value that takes any, or `each` for a list \
         of scopes that the record gives somebody, where adding the record or changing anything of it takes holding \
         each scope it then says",
    ),
    (
        "*.unsaid",
        "any",
        "with `takes: each`, the scopes such a list stands for where a record leaves it empty; of a choice, the one \
         word of `of` nothing chosen stands for, which is where nothing ranks and what a number written before the \
         field was a choice is counted from",
    ),
    (
        "*.stands",
        "bool",
        "with `takes`, what giving it its value took is asked again of whoever adds the record or changes any \
         cell of it, for as long as it says that value: for a cell that lets something with more authority do \
         more, beside cells that say what that does",
    ),
    (
        "*.eases",
        "object",
        "for a choice or a flag whose value has a person asked, which way it goes that has fewer asked, and what that \
         takes: `from`, the values that have one asked, left for any that is none of them; `to`, those that have \
         nobody asked, come to from any other; and `takes`, a scope or a list of them (`eases: { to: [false], takes: \
         gates:write }`). Having more people asked takes what changing the record does",
    ),
    (
        "*.button",
        "any",
        "of a button, what a press does: it opens (`open`) or it does (`do`), nothing said being the row opened in \
         the drawer; a list of them for several buttons side by side in each cell, each with its own words",
    ),
    (
        "*.takes.*",
        "each",
        "a value of the field as it is written, with the scope, or the list of scopes, giving the field that value \
         takes",
    ),
    ("*.button.label", "string", "the words on it: its column's heading where none"),
    (
        "*.button.open",
        "string",
        "what it opens: `file` (the file the column `field` says), `record` (the row or page the column `field` \
         names), `link` (the web address `link` makes) or `row` (the row itself)",
    ),
    ("*.button.field", "string", "for `file` and `record`, the column of the row that says what it opens"),
    (
        "*.button.link",
        "string",
        "for `link`, a web address beginning `https://` or `http://`, the row's columns put in it by their headings \
         in braces: `https://ci.example/runs/{Run}`",
    ),
    (
        "*.button.in",
        "string",
        "where it opens: `drawer` (the usual), `same` (in place of the page, in the same tab) or `new` (a new tab); a \
         web address opens in a tab, `new` where nothing is said",
    ),
    (
        "*.button.do",
        "object",
        "in place of `open`, one of the things an automation does (`{do: set, field: state, to: done}`, `tell`, \
         `ring`, `say`, `ask`), done for the row as whoever presses it and with what they may do",
    ),
    ("*.button.icon", "string", "the icon it is drawn with, by its name, as in `refresh-cw`"),
    (
        "*.button.shows",
        "string",
        "how it is drawn: `words` (the usual), `icon` (its icon alone, its words its tip and its name to whoever hears \
         it read out) or `both`",
    ),
    (
        "*.button.face",
        "object",
        "its other face, on a row whose column `field` says one of `is`: other words (`label`) and another icon \
         (`icon`), as a Pause that reads Resume on a row that is paused; a press does the same",
    ),
];

/// What a table's `views` hold: each way of looking at it by its name.
pub const VIEWS: &[Row] = &[
    ("*", "each", "a way of looking at the collection, by its name"),
    ("*.kind", "string", "how its records are laid out: `table` where it is not said"),
    ("*.kind.table", "word", "rows and columns"),
    ("*.kind.board", "word", "a column for each thing the choice `by` names can be"),
    ("*.kind.list", "word", "a line for each record"),
    ("*.kind.gallery", "word", "a tile for each record"),
    ("*.kind.study", "word", "a record at a time, asked by its title, answered by the text `by` names"),
    (
        "*.kind.calendar",
        "word",
        "each record on its day: the date field `by` names, or `created` or `updated`, and when it was made where none is said",
    ),
    (
        "*.kind.order",
        "word",
        "its records by what comes first: what can be begun now, what waits only on those, and so on",
    ),
    ("*.kind.chart", "word", "its records drawn as bars, lines or points, as `chart` says"),
    (
        "*.kind.graph",
        "word",
        "its records as nodes, and what their record fields name as the lines between them",
    ),
    (
        "*.kind.form",
        "word",
        "questions others answer, each send a record: made by somebody who may change the table, never declared",
    ),
    (
        "*.by",
        "string",
        "what it goes by: for a board the choice field its columns come from, for a calendar the date its records \
         are put on the days of, for an order the field in which a record says which others come before it, for \
         a study the text that answers",
    ),
    ("*.hides", "list", "the fields it leaves out"),
    (
        "*.done",
        "string",
        "for an order, the choice whose last value says a record is done: the collection's first choice where none is said",
    ),
    ("*.group", "string", "for a board, an order or a table, the field its records are gathered by"),
    (
        "*.only",
        "object",
        "what it is held to: a map from a field to the things a record has to hold one of there to be shown",
    ),
    (
        "*.filter",
        "list",
        "what it is filtered by: conditions a record is to meet, all of them, each a column (`field`), what it is to be (`is`, as `crates/windowed/shipped/filtering.json` offers for its kind) and what it is given (`value`), as in `filter: [{ field: due, is: on_or_before, value: today }]`; a group of them holds where any one does (`{ any: [...] }`) or all do (`{ all: [...] }`), three deep at most",
    ),
    (
        "*.sorts",
        "list",
        "what its records are sorted by, one column after another: each a column (`field`) and, greatest first, `down: true`",
    ),
    ("*.columns", "list", "its columns in the order they stand"),
    ("*.freezes", "string", "for a table, the column it is frozen up to"),
    ("*.figures", "object", "for a table, a map from a column to the figure at its foot"),
    ("*.widths", "object", "for a table, a map from a column to how wide it is"),
    (
        "*.unheaded",
        "list",
        "for a table, the columns whose heading is not shown, as a column of buttons may stand: each keeps its width, and its name is still said to whoever hears its cells read out",
    ),
    (
        "*.stamps",
        "list",
        "which of what every row has it shows (`created`, `created_by`, `edited`, `edited_by`): a table as columns, a board on its cards; one that says nothing is offered them, one that says none was",
    ),
    (
        "*.pages",
        "number",
        "how many of its rows a page shows, read a page at a time with the way to the next (1 to 200), or 0 for no pages, read as they are scrolled; nothing said, a table shows as many as each reader's own setting says (50 as it usually is) and a board's columns are read as they are scrolled",
    ),
    ("*.chart", "object", "what it draws laid out as a chart, kept however it is laid out"),
    (
        "*.colours",
        "list",
        "what colours its rows and cells, in order, the first a row meets colouring it: each a condition as a filter has (`field`, `is`, `value`), a `colour` (grey, amber, green, blue, red, purple, rose or olive) and, to colour one cell and not the row, the column of that cell (`cell`), as in `colours: [{ field: result, is: any, value: [failed], colour: red }]`",
    ),
    ("*.only.*", "each", "a field, with the things a record has to hold one of there: a list, or one alone"),
    ("*.figures.*", "each", "a column, with the figure at its foot"),
    ("*.figures.*.filled", "word", "how many rows say something there"),
    ("*.figures.*.empty", "word", "how many rows say nothing there"),
    ("*.figures.*.sum", "word", "what a number's rows add up to"),
    ("*.figures.*.mean", "word", "what a number's rows come to on average"),
    ("*.figures.*.least", "word", "the least a number's rows say"),
    ("*.figures.*.greatest", "word", "the greatest a number's rows say"),
    ("*.figures.*.ticked", "word", "how many rows a flag is ticked in"),
    (
        "*.figures.*.different",
        "word",
        "how many different things are said, of what is neither a number nor a flag",
    ),
    (
        "*.widths.*",
        "each",
        "a column, with how wide it is: whole pixels at the usual size of text, from 60 to 2000",
    ),
    ("*.chart.kind", "string", "`bars`, `lines`, `scatter` or `stacked`; a first guess where none is said"),
    (
        "*.chart.x",
        "string",
        "the column along the x axis: a date or `created` is drawn as time, its ticks hours, days, weeks or months as the span asks",
    ),
    (
        "*.chart.time",
        "string",
        "where `x` is a date, the text column that says the time of day on it (`6:05 PM`, `18:05:12`), the two read as one time",
    ),
    ("*.chart.y", "list", "the columns of numbers drawn up the y axis, at most eight"),
    (
        "*.chart.colour",
        "string",
        "the column whose values colour its points: a choice, a text, somebody or a flag, a line of the legend for each",
    ),
    ("*.chart.count", "bool", "its rows counted by the value of the x axis, a bar for each"),
    ("*.chart.log", "bool", "its y axis by powers of ten"),
    (
        "*.chart.y_from",
        "number",
        "where its y axis is held from, so that it opens zoomed; left out, where its rows reach",
    ),
    (
        "*.chart.y_to",
        "number",
        "where its y axis is held to, so that it opens zoomed; left out, where its rows reach",
    ),
    (
        "*.chart.x_from",
        "any",
        "where its x axis is held from: a number, or along a time a day (`2026-11-22`) with the time of day or not (`2026-11-22T09:30`)",
    ),
    (
        "*.chart.x_to",
        "any",
        "where its x axis is held to: a number, or along a time a day with the time of day or not",
    ),
];

/// What a cell is given where rows are read: by cell, a value or a form.
/// `fill` and `giving` take the same forms.
pub const GIVEN: &[Row] = &[
    ("*", "each", "a cell, with what it is given: a value, or a form that says how the value is come by"),
    ("*.like", "string", "another cell of the row: what that one says"),
    (
        "*.else",
        "any",
        "with `like`, what is given where that cell says nothing, or a number not above nothing: a value or a form",
    ),
    ("*.slug_of", "string", "another cell of the row: what that one says, as a name is written"),
    (
        "*.by",
        "string",
        "another cell of the row: the form written beside what that one says is taken, as in `{ by: does, review: 3, otherwise: 1 }`",
    ),
    ("*.otherwise", "any", "with `by`, the form taken where nothing is written beside what the cell says"),
    (
        "*.share",
        "any",
        "with `each`, how many times the one goes into the other, never fewer than one: what is shared out, a value or a form",
    ),
    ("*.each", "any", "with `share`, what each is given of it: a value or a form"),
    (
        "*.least",
        "list",
        "forms, the least of whose numbers is given: one that says nothing, or a number not above nothing, is passed over",
    ),
];

/// What `counting` holds where rows are read: figures over other rows.
pub const COUNTING: &[Row] = &[
    ("*", "each", "a figure over the rows of another list, by the name each row is given it under"),
    ("*.of", "list", "the rows it is worked out over"),
    (
        "*.by",
        "string",
        "the cell in which those rows say what the row says: it is worked out over those that say the same there",
    ),
    (
        "*.sum",
        "string",
        "the cell of those rows whose numbers are added up; how many of them there are, where it is not said",
    ),
    ("*.unless", "string", "a cell of those rows: one in which it is so is left out"),
    (
        "*.for",
        "string",
        "a cell: one of those rows that says something in it is counted only for a row that says the same there",
    ),
];

/// What `gathering` holds where rows are read: lists of what a cell says.
pub const GATHERING: &[Row] = &[
    ("*", "each", "a list of what one cell says, by the name it is given out under"),
    ("*.of", "string", "the cell"),
    (
        "*.saying",
        "object",
        "what a row is to say to be in it, by cell, as `saying` is written; every row, where it is not said",
    ),
];

/// What `saying` holds where rows are read: what a row is to say, by cell.
pub const SAYING: &[Row] = &[
    ("*", "each", "a cell, with what a row is to say in it: a value for exactly that, or a form"),
    ("*.not", "any", "anything but this value"),
    ("*.in", "list", "any one of these values"),
    ("*.starts", "string", "text that begins with this"),
    ("*.said", "bool", "`true` for something, `false` for nothing"),
];
