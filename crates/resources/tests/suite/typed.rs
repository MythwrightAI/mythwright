//! Resource types (card 865, G4) as plain values: a table written back as `collection.ensure` takes it comes to the
//! same declaration; a type's file reads back as the type, and a wrong line is refused by its line; the names a type
//! may not take are held to every source that declares a table.

use resources::typefile;
use resources::types::{DECLARED_IN_RUST, RESERVED, SCRIPTED, SCRIPTS_GIVEN, Type};
use serde_json::{Value, json};
use studio::collections::Spec;

/// What a declaration comes to, as `collection.ensure` reads it, with nothing a person chose.
fn read(fields: &Value, views: &Value) -> Spec {
    Spec::read(fields, views, None).unwrap_or_else(|err| panic!("{}: {fields}", err.message))
}

#[test]
fn every_table_a_shipped_behaviour_declares_written_back_comes_to_the_same_declaration() {
    for table in behaviours::tables::declared() {
        let first = read(&table.fields, &Value::Null);
        let written = Value::Object(typed::written::fields(&first.fields));
        let again = read(&written, &Value::Null);
        assert_eq!(again.fields, first.fields, "{}: written as {written}", table.name);
    }
}

#[test]
fn a_declaration_of_every_kind_of_cell_written_back_comes_to_the_same_and_its_views_too() {
    let fields = json!({
        "title": { "type": "text", "required": true, "icon": "flask", "suggests": ["salt", "sugar"] },
        "stage": {
            "type": "choice", "of": ["planned", "done"], "unsaid": "planned", "takes": { "done": ["shell"] },
            "description": "Where the trial is", "descriptions": { "done": "nothing left to do" }, "labels": { "done": "Finished" },
        },
        "count": { "type": "number", "least": 0, "most": 10, "beyond": "ask" },
        "after": { "type": "records", "of": "trials", "reverse": "before", "depends": true },
        "before": { "type": "records", "of": "trials", "reverse": "after" },
        "where": { "type": "text", "file": true, "quiet": true },
        "at": { "type": "text", "zoned": true, "indexed": true },
        "open": { "type": "button", "button": { "label": "Open", "open": "row", "in": "drawer" } },
        "scopes": { "type": "list", "takes": "each" },
    });
    let views = json!({
        "all": { "kind": "table", "hides": ["where"] },
        "stages": { "kind": "board", "by": "stage", "sorts": [{ "field": "count", "down": true }] },
    });
    let first = read(&fields, &views);
    let written = Value::Object(typed::written::fields(&first.fields));
    let shown = Value::Object(typed::written::views(&first.views));
    let again = read(&written, &shown);
    assert_eq!(again.fields, first.fields, "{written}");
    assert_eq!(again.views, first.views, "{shown}");
}

fn experiment() -> Type {
    Type::read(&json!({
        "name": "experiment", "version": 2, "says": "A thing tried.", "icon": "flask",
        "blueprint": "keeper@1",
        "fields": { "title": { "type": "text", "required": true }, "stage": { "type": "choice", "of": ["a", "b"] } },
        "views": { "all": { "kind": "table" } },
        "actions": { "open": { "label": "Open" } },
    }))
    .unwrap()
}

#[test]
fn a_types_file_reads_back_as_the_type_and_a_wrong_line_is_refused_by_its_line() {
    let one = experiment();
    let text = typefile::render(&one);
    assert_eq!(typefile::read(&text), Ok(one), "{text}");
    let wrong = text.replace("of = [\"a\", \"b\"]", "of = []");
    let line = wrong.lines().position(|line| line == "[fields.stage]").unwrap() + 1;
    let why = typefile::read(&wrong).unwrap_err();
    assert!(why.starts_with(&format!("line {line}: the field `stage` is a choice")), "{why}");
    let unknown = text.replace("says = ", "sayz = ");
    let line = unknown.lines().position(|line| line.starts_with("sayz")).unwrap() + 1;
    assert!(typefile::read(&unknown).unwrap_err().starts_with(&format!("line {line}: ")));
    assert!(typefile::read("name = ").unwrap_err().starts_with("line 1: "));
    assert_eq!(typefile::name_of("types/experiment.toml"), Some("experiment"));
    assert_eq!(typefile::name_of("types/deeper/experiment.toml"), None);
}

#[test]
fn a_types_order_is_written_in_its_file_read_back_and_what_its_table_is_declared_in() {
    let mut one = experiment();
    one.order = vec!["stage".into(), "open".into(), "title".into()];
    let text = typefile::render(&one);
    assert!(text.contains("order = [\"stage\", \"open\", \"title\"]"), "{text}");
    let at = |heading: &str| text.find(heading).unwrap_or_else(|| panic!("{heading}: {text}"));
    assert!(at("[fields.stage]") < at("[fields.title]"), "{text}");
    assert_eq!(typefile::read(&text), Ok(one.clone()), "{text}");
    let fields = one.spec(one.declared_fields().unwrap()).unwrap().fields;
    let names: Vec<&str> = fields.iter().map(|field| field.name.as_str()).collect();
    assert_eq!(names, ["stage", "open", "title"]);
    // A type that says none has them by name, and its file is the bytes it was.
    let plain = experiment();
    assert!(!typefile::render(&plain).contains("order"));
    let fields = plain.spec(plain.declared_fields().unwrap()).unwrap().fields;
    let names: Vec<&str> = fields.iter().map(|field| field.name.as_str()).collect();
    assert_eq!(names, ["open", "stage", "title"]);
}

#[test]
fn a_type_named_like_anything_the_factory_declares_is_refused_and_one_of_each_source_is_reserved() {
    for name in ["page", "repo", "agents", "releases", "tells", "board", "command-wall", "design-comments"] {
        assert!(RESERVED.iter().any(|one| one == name), "{name}");
        let mut one = experiment();
        one.name = name.to_string();
        let refused = one.checked().unwrap_err();
        assert!(
            refused.message.starts_with(&format!("`{name}` is a name the factory itself uses")),
            "{name}"
        );
    }
    let mut pinned = experiment();
    pinned.blueprint = Some("keeper".into());
    assert!(pinned.checked().unwrap_err().message.contains("pinned as `name@version`"));
}

/// The workspace's top folder.
fn top() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Every Rust file under `folder`.
fn rust_under(folder: &std::path::Path, found: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_under(&path, found);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            found.push(path);
        }
    }
}

/// The calls of `Collections::ensure` that pass on a name somebody gave, each with why it may: what a behaviour asks
/// for by `collection.ensure`, a table a person's file or contract names, and the door that uses a type. Each is
/// held by the owner rule (`studio::typedrule`), and none names a table of the program's own.
const GIVEN: &[(&str, &str)] = &[
    ("crates/acting/src/actions.rs", "`collection.ensure`, for the behaviour that asks"),
    ("crates/sources/src/actions.rs", "smart connect's table, by the contract a person approved"),
    ("crates/sources/src/sync.rs", "a table kept in sync with a file, by the contract a person approved"),
    ("crates/studio/src/records.rs", "a row added declaring its table, where there is none of that name"),
    ("crates/resources/src/used.rs", "the door that uses a type: the type's name"),
];

#[test]
fn every_table_rust_declares_by_a_name_of_its_own_is_one_no_type_takes() {
    let mut files = Vec::new();
    rust_under(&top().join("crates"), &mut files);
    let names: Vec<&str> = vec!["TABLE", "PINS", "BOARD", "KINDS", "RELEASES"];
    for file in files {
        let path = file.strip_prefix(top()).unwrap_or(&file).to_string_lossy().replace("/../..", "");
        let relative = path.trim_start_matches("./").to_string();
        if relative.contains("/tests/") {
            continue;
        }
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        for (at, _) in text.match_indices("collections.ensure(") {
            let call: String = text[at..].chars().take(200).collect();
            let named = call.split(',').nth(1).unwrap_or_default().trim().to_string();
            let given = GIVEN.iter().any(|(one, _)| relative.ends_with(one));
            let constant = names.iter().any(|one| named == *one || named.ends_with(&format!("::{one}")));
            assert!(
                given || constant,
                "{relative} declares a table named `{named}`: name it by a constant on `DECLARED_IN_RUST`, or say \
                 why it passes on a name it was given in `GIVEN`"
            );
        }
    }
    for name in
        ["command-wall", "page-visuals", "design-comments", "board", "kinds", "releases", "agent-requests"]
    {
        assert!(DECLARED_IN_RUST.contains(&name), "{name}");
    }
}

#[test]
fn every_shipped_script_that_declares_a_table_is_listed_with_the_names_it_declares() {
    for (name, source) in behaviours::SCRIPTS {
        let declares = source.contains("\"collection.ensure\"");
        let listed = SCRIPTED.iter().find(|(script, _)| script == name);
        let given = SCRIPTS_GIVEN.contains(name);
        assert_eq!(declares, listed.is_some() || given, "{name}: list it in `SCRIPTED` or `SCRIPTS_GIVEN`");
        for table in listed.map(|(_, tables)| *tables).unwrap_or_default() {
            assert!(source.contains(&format!("\"{table}\"")), "{name} declares no `{table}`");
        }
    }
}

#[test]
fn a_types_permissions_are_written_in_one_order_read_back_as_the_same_bytes_and_none_said_writes_none() {
    // A type without them is the bytes it always was: nothing of them is said.
    let plain = typefile::render(&experiment());
    let says = |key: &str| plain.lines().any(|line| line.starts_with(&format!("{key} = ")));
    assert!(!says("takes") && !says("reads") && !says("steers"), "{plain}");
    let mut kept = experiment();
    kept.takes = Some("board:write".into());
    kept.reads = Some("admin".into());
    kept.steers = Some("levels".into());
    let text = typefile::render(&kept);
    let said: Vec<&str> =
        text.lines().filter(|line| !line.starts_with('#') && !line.starts_with('[')).take(8).collect();
    let at = |key: &str| said.iter().position(|line| line.starts_with(&format!("{key} = "))).unwrap_or(99);
    assert!(
        at("blueprint") < at("takes") && at("takes") < at("reads") && at("reads") < at("steers"),
        "{text}"
    );
    assert_eq!(typefile::read(&text), Ok(kept.clone()), "{text}");
    assert_eq!(typefile::render(&typefile::read(&text).unwrap()), text, "read back, the same bytes");
}

#[test]
fn a_type_file_that_says_what_its_table_steers_with_no_blueprint_is_refused_by_its_line() {
    let mut one = experiment();
    one.steers = Some("levels".into());
    let text = typefile::render(&one).replace("blueprint = \"keeper@1\"\n", "");
    let line = text.lines().position(|line| line.starts_with("steers")).unwrap() + 1;
    let why = typefile::read(&text).unwrap_err();
    assert!(
        why.starts_with(&format!("line {line}: `steers` says `levels` in the type `experiment`")),
        "{why}"
    );
    assert!(why.contains("has no blueprint"), "{why}");
}
