//! A settings file as text and as rows: written in one order, read
//! strictly with each refusal naming its line, and what it changes of
//! the rows it is read against.

use serde_json::{Value, json};
use settings::file::{self, Change, KINDS, Rows};
use studio::{Collection, Record};

/// A table of `shop` whose fields are these, as a behaviour declares them.
fn table(name: &str, fields: Value) -> Collection {
    Collection {
        project: "shop".into(),
        name: name.into(),
        model: None,
        fields: serde_json::from_value(fields).unwrap(),
        views: Vec::new(),
        history: Vec::new(),
        store: studio::Store::Local,
        at: None,
        owner: None,
        of_type: None,
        type_version: None,
        takes: None,
        reads: None,
        steers: None,
        fields_kept: Default::default(),
        shown: Default::default(),
        created: 0,
        updated: 0,
        formers: Vec::new(),
    }
}

/// The fleet's `agents`, as much of it as the cases need.
fn agents() -> Collection {
    table(
        "agents",
        json!([
            { "name": "title", "kind": "text", "required": true },
            { "name": "role", "kind": "text" },
            {
                "name": "count", "kind": "number",
                "within": { "least": 0, "most": 1000, "beyond": "for more, add another row of the same role" },
            },
            { "name": "permission", "kind": "choice", "of": ["read", "edit", "full"] },
            { "name": "holds", "kind": "list" },
            { "name": "listens", "kind": "flag" },
            { "name": "told", "kind": "text" },
            { "name": "seen", "kind": "text", "quiet": true },
        ]),
    )
}

fn record(number: i64, data: Value) -> Record {
    Record {
        id: format!("shop-agents-{number}"),
        project: "shop".into(),
        collection: "agents".into(),
        number,
        data: data.as_object().unwrap().clone(),
        position: number as f64,
        created_by: "user:ada".into(),
        created: 0,
        updated: 0,
        edited: 0,
        edited_by: None,
        written_by: None,
        withheld: Default::default(),
    }
}

fn rows_of(tables: Vec<file::Table>) -> Rows {
    Rows { columns: None, colours: None, tables, channel: None, blocked_start: None, freed: None }
}

fn team() -> &'static file::Kind {
    file::kind("team").unwrap()
}

/// The rows the cases start from: an architect who listens, a worker of
/// two lines of words, and one nothing names.
fn rows() -> Vec<Record> {
    vec![
        record(1, json!({ "title": "architect", "listens": true, "count": 1.0, "told": "", "seen": "x" })),
        record(
            2,
            json!({ "title": "worker", "count": 2, "told": "Do it.\nSay \"done\"", "holds": ["board", "records"] }),
        ),
        record(3, json!({ "title": "", "role": "nobody" })),
    ]
}

#[test]
fn rows_are_written_in_one_order_with_what_says_nothing_and_what_the_factory_keeps_left_out() {
    let said = file::table_of(&agents(), &rows());
    let text = file::render(team(), "shop", 4, &rows_of(vec![said]));
    assert!(text.contains("kind = \"team\"\nname = \"shop\"\nversion = 4\n"), "{text}");
    let body = text.split_once("version = 4\n").unwrap().1;
    assert_eq!(
        body,
        "\n# `agents` has 1 row(s) that are not said here: with no title, or one another row has too. Give each a \
         title of its own to have it here.\n\
         \n[[agents]]\ntitle = \"architect\"\ncount = 1\nlistens = true\n\
         \n[[agents]]\ntitle = \"worker\"\ncount = 2\nholds = [\"board\", \"records\"]\ntold = \"\"\"\nDo it.\nSay \"done\\\"\"\"\"\n"
    );
    assert!(text.starts_with("# Who works"), "{text}");
}

#[test]
fn a_file_read_back_says_exactly_the_rows_it_was_written_from() {
    let collection = agents();
    let said = file::table_of(&collection, &rows());
    let text = file::render(team(), "shop", 4, &rows_of(vec![said.clone()]));
    let read = file::read(team(), &text, std::slice::from_ref(&collection)).unwrap();
    assert_eq!(read.version, Some(4));
    let cells: Vec<_> = read.rows.tables[0].rows.iter().map(|row| row.cells.clone()).collect();
    let wrote: Vec<_> = said.rows.iter().map(|row| row.cells.clone()).collect();
    assert_eq!(cells, wrote);
    assert!(file::changes(&read.rows.tables[0], &collection, &rows()).is_empty(), "nothing to change");
    // And written again, it is the same bytes.
    let mut again = read.rows.tables[0].clone();
    again.unnamed = said.unnamed;
    assert_eq!(file::render(team(), "shop", 4, &rows_of(vec![again])), text);
}

#[test]
fn text_of_any_kind_is_read_back_as_it_was() {
    let collection = agents();
    for told in [
        "a \"quoted\" word",
        "ends in a quote\"",
        "\"\"\"",
        "two\nlines\\with a slash",
        "tab\there",
        "x\r\ny",
    ] {
        let rows = vec![record(1, json!({ "title": "one", "told": told }))];
        let text = file::render(team(), "shop", 1, &rows_of(vec![file::table_of(&collection, &rows)]));
        let read = file::read(team(), &text, std::slice::from_ref(&collection))
            .unwrap_or_else(|wrong| panic!("{wrong:?}\n{text}"));
        assert_eq!(read.rows.tables[0].rows[0].cells["told"], json!(told), "{text}");
    }
}

/// What reading `text` refuses, each sentence.
fn refused(text: &str) -> Vec<String> {
    file::read(team(), text, &[agents()]).unwrap_err()
}

#[test]
fn what_is_wrong_with_a_file_is_said_a_sentence_a_line_and_nothing_of_it_is_taken() {
    let kind =
        format!("line 1: this is a team file, under `{}/teams/`, and it says it is of \"board\"", brand::ID);
    let cases: &[(&str, &str)] = &[
        ("kind = \"board\"\n", &kind),
        ("version = \"three\"\n", "line 1: `version` is the whole number"),
        ("\n\n[[agentz]]\ntitle = \"x\"\n", "line 3: a team file has no `agentz` (did you mean `agents`?)"),
        ("[[agents]]\ntitle = \"x\"\nmodle = \"m\"\n", "line 3: `agents` has no column `modle`"),
        ("[[agents]]\ntitle = \"x\"\ncount = \"two\"\n", "line 3, in `agents`: `count` must be a number"),
        (
            "[[agents]]\ntitle = \"x\"\ncount = 1202\n",
            "line 3, in `agents`: `count` is from 0 to 1000, and 1202 was given: for more, add another row of the \
             same role",
        ),
        (
            "[[agents]]\ntitle = \"x\"\ncount = -1\n",
            "line 3, in `agents`: `count` is from 0 to 1000, and -1 was given",
        ),
        (
            "[[agents]]\ntitle = \"x\"\npermission = \"all\"\n",
            "line 3, in `agents`: `all` is not a `permission` of `agents`",
        ),
        ("[[agents]]\ntitle = \"x\"\nseen = \"y\"\n", "line 3: `seen` of `agents` is what the factory keeps"),
        ("[[agents]]\nrole = \"x\"\n", "line 1: a row of `agents` with no `title`"),
        (
            "[[agents]]\ntitle = \"x\"\n\n[[agents]]\ntitle = \"x\"\n",
            "line 4: a second row of `agents` whose title is `x` (the first is at line 1)",
        ),
        ("agents = 3\n", "line 1: `agents` is a list of rows"),
        ("[[agents]]\ntitle = \n", "line 2: this is not TOML as it is written"),
    ];
    for (text, said) in cases {
        let wrong = refused(text);
        assert!(wrong.iter().any(|one| one.starts_with(said)), "{text:?} said {wrong:?}");
    }
    // Every one is said, not only the first.
    let wrong = refused("[[agents]]\ntitle = \"x\"\ncount = \"two\"\nmodle = 1\n");
    assert_eq!(wrong.len(), 2, "{wrong:?}");
}

#[test]
fn a_table_the_project_has_not_got_is_refused_by_name() {
    let wrong = file::read(team(), "[[agents]]\ntitle = \"x\"\n", &[]).unwrap_err();
    assert!(wrong[0].starts_with("line 1: the project has no table `agents`"), "{wrong:?}");
}

#[test]
fn a_file_changes_the_cells_it_says_otherwise_adds_what_is_new_and_takes_away_what_it_leaves_out() {
    let collection = agents();
    let text = "[[agents]]\ntitle = \"worker\"\ncount = 3\nholds = [\"board\", \"records\"]\n\n\
                [[agents]]\ntitle = \"reviewer\"\ncount = 0\npermission = \"read\"\n";
    let read = file::read(team(), text, std::slice::from_ref(&collection)).unwrap();
    let changes = file::changes(&read.rows.tables[0], &collection, &rows());
    assert_eq!(
        changes,
        vec![
            // The worker's count is three, and its words are gone, since the
            // file says none.
            Change::Change {
                table: "agents".into(),
                line: 1,
                id: "shop-agents-2".into(),
                cells: json!({ "count": 3, "told": null }).as_object().unwrap().clone(),
            },
            Change::Add {
                table: "agents".into(),
                line: 6,
                cells: json!({ "title": "reviewer", "count": 0, "permission": "read" })
                    .as_object()
                    .unwrap()
                    .clone(),
            },
            // The architect is not said, and goes; the row with no title
            // is named by nothing, and stays.
            Change::Remove { table: "agents".into(), id: "shop-agents-1".into(), called: "architect".into() },
        ]
    );
}

#[test]
fn every_kind_has_a_file_of_its_own_in_the_products_folder() {
    for kind in KINDS {
        let path = file::path_of(kind, "shop");
        assert_eq!(path, format!("{}/{}/shop.toml", brand::ID, kind.folder));
        assert_eq!(file::at(&path).map(|(at, named)| (at.name, named)), Some((kind.name, "shop")));
        for table in kind.tables {
            assert_eq!(
                file::of_table(table).map(|of| of.name),
                Some(kind.name),
                "{table} is said by one kind"
            );
        }
    }
    assert!(file::at("docs/teams/shop.toml").is_none());
}

#[test]
fn a_word_near_enough_is_offered_and_one_too_far_is_not() {
    assert_eq!(file::nearest("modle", ["model", "count"]), Some("model"));
    assert_eq!(file::nearest("permision", ["permission", "role"]), Some("permission"));
    assert_eq!(file::nearest("zzz", ["model", "count"]), None);
}

#[test]
fn a_file_heard_changed_is_never_applied_with_what_lets_a_program_at_the_device_or_names_a_secret() {
    let allowed = settings::allowed();
    for never in ["shell", "secrets:use", "secrets", "environments:secrets", "environments", "admin", "*"] {
        assert!(!allowed.iter().any(|scope| scope == never), "{never} is not given: {allowed:?}");
    }
    for given in
        ["projects", "agents", "agents:write", "board", "records", "blueprints:run", "fleet", "search"]
    {
        assert!(allowed.iter().any(|scope| scope == given), "{given} is given: {allowed:?}");
    }
    let owner = kernel::Principal::system().within(&allowed);
    assert!(owner.can("agents:write") && !owner.can("shell") && !owner.can("secrets:use"));
}

#[test]
fn the_boards_file_says_its_columns_and_reads_them_back_and_a_team_file_has_none() {
    let board = file::kind("board").unwrap();
    let rows = Rows {
        columns: Some(vec!["ready".into(), "done".into()]),
        colours: None,
        tables: Vec::new(),
        channel: None,
        blocked_start: None,
        freed: None,
    };
    let text = file::render(board, "shop", 2, &rows);
    assert!(text.contains("version = 2\ncolumns = [\"ready\", \"done\"]\n"), "{text}");
    assert_eq!(file::read(board, &text, &[]).unwrap().rows.columns, rows.columns);
    let wrong = file::read(board, "columns = [\"ready\", 3]\n", &[]).unwrap_err();
    assert!(wrong[0].starts_with("line 1: `columns` is the board's columns"), "{wrong:?}");
    let wrong = file::read(team(), "columns = [\"ready\"]\n", &[]).unwrap_err();
    assert!(wrong[0].starts_with("line 1: a team file has no `columns`"), "{wrong:?}");
}

#[test]
fn the_boards_file_says_the_colour_of_each_column_and_reads_it_back_refusing_a_word_that_is_none() {
    let board = file::kind("board").unwrap();
    let colours =
        vec![("ready".to_string(), "yellow".to_string()), ("done".to_string(), "green".to_string())];
    let rows = Rows {
        columns: Some(vec!["ready".into(), "done".into()]),
        colours: Some(colours),
        ..rows_of(Vec::new())
    };
    let text = file::render(board, "shop", 2, &rows);
    assert!(
        text.contains(
            "columns = [\"ready\", \"done\"]\ncolours = { ready = \"yellow\", done = \"green\" }\n"
        ),
        "{text}"
    );
    let read = file::read(board, &text, &[]).unwrap().rows;
    let mut read = read.colours.unwrap();
    read.sort();
    assert_eq!(
        read,
        [("done".to_string(), "green".to_string()), ("ready".to_string(), "yellow".to_string())]
    );
    // `gray` is grey; a word that is no colour, or no table of them, is refused naming its line and the column.
    let grey = file::read(board, "colours = { done = \"Gray\" }\n", &[]).unwrap().rows.colours;
    assert_eq!(grey, Some(vec![("done".to_string(), "grey".to_string())]));
    let wrong = file::read(board, "colours = { done = \"teal\" }\n", &[]).unwrap_err();
    assert!(
        wrong[0].starts_with("line 1: the column `done` cannot be drawn in `teal`: the colours are"),
        "{wrong:?}"
    );
    let wrong = file::read(board, "colours = \"green\"\n", &[]).unwrap_err();
    assert!(wrong[0].starts_with("line 1: `colours` is the colour each of the board's columns"), "{wrong:?}");
    let wrong = file::read(team(), "colours = { done = \"green\" }\n", &[]).unwrap_err();
    assert!(wrong[0].starts_with("line 1: a team file has no `colours`"), "{wrong:?}");
    // A board none of whose columns is drawn in a colour says none.
    assert!(!file::render(board, "shop", 2, &Rows { colours: Some(Vec::new()), ..rows }).contains("colours"));
}

#[test]
fn the_boards_file_says_what_moving_a_blocked_card_does_where_it_is_not_the_usual_and_refuses_another_word() {
    let board = file::kind("board").unwrap();
    let rows = Rows { blocked_start: Some("refuse".into()), ..rows_of(Vec::new()) };
    let text = file::render(board, "shop", 2, &rows);
    assert!(text.contains("blocked_start = \"refuse\"\n"), "{text}");
    assert_eq!(file::read(board, &text, &[]).unwrap().rows.blocked_start.as_deref(), Some("refuse"));
    // The usual is what saying nothing says, and is read as nothing.
    assert_eq!(file::read(board, "blocked_start = \"allow\"\n", &[]).unwrap().rows.blocked_start, None);
    assert!(!file::render(board, "shop", 2, &rows_of(Vec::new())).contains("blocked_start"));
    let wrong = file::read(board, "blocked_start = \"never\"\n", &[]).unwrap_err();
    assert!(wrong[0].starts_with("line 1: `blocked_start` is what moving a card"), "{wrong:?}");
    let wrong = file::read(team(), "blocked_start = \"warn\"\n", &[]).unwrap_err();
    assert!(wrong[0].starts_with("line 1: a team file has no `blocked_start`"), "{wrong:?}");
}

#[test]
fn the_boards_file_says_a_card_freed_goes_to_ready_where_it_is_not_the_usual_and_refuses_another_word() {
    let board = file::kind("board").unwrap();
    let rows = Rows { freed: Some("ready".into()), ..rows_of(Vec::new()) };
    let text = file::render(board, "shop", 2, &rows);
    assert!(text.contains("freed = \"ready\"\n"), "{text}");
    assert_eq!(file::read(board, &text, &[]).unwrap().rows.freed.as_deref(), Some("ready"));
    // The usual is what saying nothing says, and is read as nothing.
    assert_eq!(file::read(board, "freed = \"stays\"\n", &[]).unwrap().rows.freed, None);
    assert!(!file::render(board, "shop", 2, &rows_of(Vec::new())).contains("freed"));
    let wrong = file::read(board, "freed = \"done\"\n", &[]).unwrap_err();
    assert!(wrong[0].starts_with("line 1: `freed` is what becomes of a card"), "{wrong:?}");
    let wrong = file::read(team(), "freed = \"ready\"\n", &[]).unwrap_err();
    assert!(wrong[0].starts_with("line 1: a team file has no `freed`"), "{wrong:?}");
}

#[test]
fn a_teams_file_says_the_channel_its_fleet_reports_in_where_it_is_not_its_own_and_a_board_file_has_none() {
    let rows = Rows { channel: Some("self-education".into()), ..rows_of(Vec::new()) };
    let text = file::render(team(), "shop", 4, &rows);
    assert!(text.contains("version = 4\nchannel = \"self-education\"\n"), "{text}");
    assert_eq!(file::read(team(), &text, &[]).unwrap().rows.channel.as_deref(), Some("self-education"));
    // Said with its `#`, or as nothing, it is the same; left out, the project's own.
    assert_eq!(
        file::read(team(), "channel = \"#general\"\n", &[]).unwrap().rows.channel.as_deref(),
        Some("general")
    );
    assert_eq!(file::read(team(), "channel = \" \"\n", &[]).unwrap().rows.channel, None);
    assert_eq!(file::read(team(), "version = 1\n", &[]).unwrap().rows.channel, None);
    assert!(!file::render(team(), "shop", 4, &rows_of(Vec::new())).contains("channel"));
    let wrong = file::read(team(), "channel = 3\n", &[]).unwrap_err();
    assert!(
        wrong[0].starts_with("line 1: `channel` is the channel the project's fleet reports in"),
        "{wrong:?}"
    );
    let wrong = file::read(file::kind("board").unwrap(), "channel = \"general\"\n", &[]).unwrap_err();
    assert!(wrong[0].starts_with("line 1: a board file has no `channel`"), "{wrong:?}");
    let moved = settings::versions::between(&rows_of(Vec::new()), &rows);
    assert_eq!(moved, ["made the fleet report in #self-education"]);
    assert_eq!(
        settings::versions::between(&rows, &rows_of(Vec::new())),
        ["made the fleet report in the project's own channel"]
    );
}

#[test]
fn what_changed_between_two_versions_is_said_a_row_at_a_time() {
    let collection = agents();
    let before = rows_of(vec![file::table_of(&collection, &rows())]);
    let mut changed = rows();
    changed[1].data.insert("count".into(), json!(5));
    changed.remove(0);
    changed.push(record(4, json!({ "title": "reviewer", "count": 1 })));
    let after = rows_of(vec![file::table_of(&collection, &changed)]);
    assert_eq!(
        settings::versions::between(&before, &after),
        [
            "added `reviewer` to `agents`",
            "changed `count` of `worker` in `agents`",
            "took `architect` out of `agents`"
        ]
    );
    let kept = settings::versions::with(
        Vec::new(),
        settings::versions::Version {
            version: 3,
            by: "user:ada".into(),
            at: 0,
            said: vec!["changed `count` of `worker` in `agents`".into()],
        },
    );
    assert_eq!(
        settings::versions::since(&kept, 2),
        "version 3 changed `count` of `worker` in `agents` (user:ada)"
    );
    assert_eq!(settings::versions::since(&kept, 3), "");
}

#[test]
fn applying_the_same_team_confirms_each_named_row_without_changing_cells() {
    let mut collection = agents();
    collection.takes = Some("agents:write".into());
    let said = file::table_of(&collection, &rows());
    let changes = file::changes(&said, &collection, &rows());
    assert_eq!(changes.len(), 2);
    assert!(changes.iter().all(|change| matches!(change, Change::Change { cells, .. } if cells.is_empty())));
}
