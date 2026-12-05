//! The ready-made insights a project switches on: a table each for its builds, its test runs and its deploys, each
//! filled by a pipeline from what `measure` says of the project (`hosting::measured`). Each pipeline's contract is a
//! part of the factory (`insights/<table>.toml` of the application project), read from there first as any part is,
//! so a person may change what a row is made of; the project's id is put where it says `{project}`.

/// The word the topic's project is written as in a contract that ships.
pub const PROJECT: &str = "{project}";

/// The folder of the application project the insights' contracts are in.
pub const FOLDER: &str = "insights";

/// Each insight: the word it is asked for by, the kind `measure` says, the table it fills, and its contract as it ships.
pub const SHIPPED: &[(&str, &str, &str, &str)] = &[
    ("builds", "build", "builds", include_str!("../insights/builds.toml")),
    ("tests", "test", "test-runs", include_str!("../insights/test-runs.toml")),
    ("deploys", "deploy", "deploys", include_str!("../insights/deploys.toml")),
];

/// Where the contract of the insight that fills `table` is, as a part.
pub fn path_of(table: &str) -> String {
    format!("{FOLDER}/{table}.toml")
}

/// Whether `path` is an insight's contract.
pub fn is_insight(path: &str) -> bool {
    path.strip_prefix(FOLDER)
        .and_then(|rest| rest.strip_prefix('/'))
        .and_then(|rest| rest.strip_suffix(".toml"))
        .is_some_and(|name| SHIPPED.iter().any(|(_, _, table, _)| *table == name))
}

/// The contract `text` for `project`: its id put where the text says `{project}`.
pub fn for_project(text: &str, project: &str) -> String {
    text.replace(PROJECT, project)
}

/// What is wrong with a contract written for an insight, read as it would be for a project.
pub fn wrong(text: &str) -> Option<String> {
    typed::contract::read(&for_project(text, "a-project")).err().map(|wrong| wrong.join("; "))
}
