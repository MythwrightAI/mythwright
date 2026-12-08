//! The views a contract's table is declared with (`[[views]]`, card 951 O5): each a table laid out by its name,
//! sorted by one field, up or down, and gathered by one, where it says so. Said in the contract, they come with the
//! table wherever its pipeline makes it, so the telemetry parts say how Spans, Metrics and Logs are first looked at
//! and the client says nothing of them. A contract that says none has the one view every table has, `all`.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::Contract;

/// The most views a contract says.
pub const MOST_VIEWS: usize = 8;

/// One view of the table a contract fills.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Looked {
    pub name: String,
    /// The field its rows are sorted by; none where they are as they were added.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub sort: String,
    /// Whether the newest, the largest or the last comes first.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub down: bool,
    /// The field its rows are gathered by; none where they are not.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub group: String,
}

/// Reads `[[views]]`: what is wrong, a sentence each, into `wrong`.
pub(super) fn read(value: &toml::Value, wrong: &mut Vec<String>) -> Vec<Looked> {
    let toml::Value::Array(items) = value else {
        wrong.push("`views` are written each `[[views]]`, with name, sort, down and group under it".into());
        return Vec::new();
    };
    let mut views = Vec::new();
    for (at, item) in items.iter().enumerate() {
        let toml::Value::Table(cells) = item else {
            wrong.push(format!(
                "view {} is written `[[views]]`, with name, sort, down and group under it",
                at + 1
            ));
            continue;
        };
        let mut view = Looked::default();
        for (key, value) in cells {
            let named = format!("view {}'s `{key}`", at + 1);
            let words = |wrong: &mut Vec<String>| match value {
                toml::Value::String(text) => text.trim().to_string(),
                _ => {
                    wrong.push(format!("{named} is words, written in quotes"));
                    String::new()
                }
            };
            match key.as_str() {
                "name" => view.name = words(wrong),
                "sort" => view.sort = words(wrong),
                "group" => view.group = words(wrong),
                "down" => match value {
                    toml::Value::Boolean(down) => view.down = *down,
                    _ => wrong.push(format!("{named} is true or false")),
                },
                other => wrong.push(format!(
                    "view {}'s `{other}` is no part of a view, which says name, sort, down and group",
                    at + 1
                )),
            }
        }
        views.push(view);
    }
    views
}

/// What is wrong with a contract's views: a sentence each.
pub(super) fn check(contract: &Contract) -> Vec<String> {
    let mut wrong = Vec::new();
    if contract.views.len() > MOST_VIEWS {
        wrong.push(format!("a contract says {MOST_VIEWS} views at most"));
    }
    let fields: Vec<&str> = contract.fields.iter().map(|field| field.to.as_str()).collect();
    let mut seen: Vec<&str> = Vec::new();
    for (at, view) in contract.views.iter().enumerate() {
        let named = match view.name.as_str() {
            "" => format!("view {}", at + 1),
            name => format!("the view `{name}`"),
        };
        if view.name.is_empty() {
            wrong.push(format!("{named} says no `name`: what it is called"));
        } else if view.name.chars().count() > 40 {
            wrong.push(format!("{named} is called in 40 characters at most"));
        } else if seen.contains(&view.name.as_str()) {
            wrong.push(format!("{named} is said twice"));
        }
        seen.push(&view.name);
        for (what, field) in [("sort", &view.sort), ("group", &view.group)] {
            if !field.is_empty() && !fields.contains(&field.as_str()) {
                wrong
                    .push(format!("{named}'s `{what}` is `{field}`, which is none of the contract's fields"));
            }
        }
        if view.down && view.sort.is_empty() {
            wrong.push(format!("{named} says `down` and sorts by nothing: say `sort`"));
        }
    }
    wrong
}

/// The views as a table is declared with them (`collection.ensure`): by name, each a table; `all` where none is said.
pub fn declared(contract: &Contract) -> Value {
    if contract.views.is_empty() {
        return json!({ "all": { "kind": "table" } });
    }
    let mut views = serde_json::Map::new();
    for view in &contract.views {
        let mut about = json!({ "kind": "table" });
        if !view.sort.is_empty() {
            about["sorts"] = json!([{ "field": view.sort, "down": view.down }]);
        }
        if !view.group.is_empty() {
            about["group"] = json!(view.group);
        }
        views.insert(view.name.clone(), about);
    }
    Value::Object(views)
}

/// `[[views]]` as the contract is written back.
pub(super) fn render(contract: &Contract, out: &mut String) {
    let quoted = |text: &str| Value::String(text.to_string()).to_string();
    for view in &contract.views {
        out.push_str(&format!("\n[[views]]\nname = {}\n", quoted(&view.name)));
        if !view.sort.is_empty() {
            out.push_str(&format!("sort = {}\n", quoted(&view.sort)));
        }
        if view.down {
            out.push_str("down = true\n");
        }
        if !view.group.is_empty() {
            out.push_str(&format!("group = {}\n", quoted(&view.group)));
        }
    }
}
