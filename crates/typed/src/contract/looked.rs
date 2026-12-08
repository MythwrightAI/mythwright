//! The views a contract's table is declared with (`[[views]]`, card 951 O5): each a table laid out by its name,
//! sorted by one field, up or down, and gathered by one, where it says so; or laid out as a chart (`layout = "chart"`,
//! card 1097), with what it draws (`chart`, as a view's chart is said: `typed::charted`). Said in the contract, they
//! come with the table wherever its pipeline makes it, and where it is set again over a table its pipeline keeps
//! (`settings::fills`), so the telemetry parts say how Spans, Metrics and Logs are first looked at and the client says
//! nothing of them. A contract that says none has the one view every table has, `all`.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::Contract;
use crate::charted::Chart;

/// The most views a contract says.
pub const MOST_VIEWS: usize = 8;

/// How a contract's view may be laid out: those that need nothing more than the fields to go by.
pub const LAYOUTS: &[&str] = &["table", "list", "gallery", "chart"];

/// What a view of a contract may say, as a sentence ends with it.
const SAYS: &str = "name, layout, sort, down, group and chart";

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
    /// How it is laid out, one of [`LAYOUTS`]; a table where none is said.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub layout: String,
    /// Laid out as a chart, what it draws: its kind, its axes, what colours its points.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chart: Option<Chart>,
}

/// Reads `[[views]]`: what is wrong, a sentence each, into `wrong`.
pub(super) fn read(value: &toml::Value, wrong: &mut Vec<String>) -> Vec<Looked> {
    let toml::Value::Array(items) = value else {
        wrong.push(format!("`views` are written each `[[views]]`, with {SAYS} under it"));
        return Vec::new();
    };
    let mut views = Vec::new();
    for (at, item) in items.iter().enumerate() {
        let toml::Value::Table(cells) = item else {
            wrong.push(format!("view {} is written `[[views]]`, with {SAYS} under it", at + 1));
            continue;
        };
        let mut view = Looked::default();
        // What it is called, for what is said of its chart: a table's keys are read in their order, not as written.
        let called = cells
            .get("name")
            .and_then(toml::Value::as_str)
            .map_or_else(|| (at + 1).to_string(), str::to_string);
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
                "layout" => view.layout = words(wrong),
                "chart" => match Chart::read(&called, Some(&super::reading::json(value))) {
                    Ok(chart) => view.chart = chart,
                    Err(error) => wrong.push(error.message),
                },
                "down" => match value {
                    toml::Value::Boolean(down) => view.down = *down,
                    _ => wrong.push(format!("{named} is true or false")),
                },
                other => {
                    wrong.push(format!("view {}'s `{other}` is no part of a view, which says {SAYS}", at + 1))
                }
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
        if !view.layout.is_empty() && !LAYOUTS.contains(&view.layout.as_str()) {
            wrong.push(format!(
                "{named} is laid out as `{}`; a contract's view is laid out as one of {}",
                view.layout,
                LAYOUTS.join(", ")
            ));
        }
        match (&view.chart, view.layout.as_str()) {
            (None, "chart") => wrong.push(format!(
                "{named} is laid out as a chart and says nothing of what it draws: say `chart = {{ kind = \"lines\", x = \"date\", y = [\"seconds\"], colour = \"kind\" }}`"
            )),
            (Some(_), layout) if layout != "chart" => {
                wrong.push(format!("{named} says `chart` and is not laid out as one: say `layout = \"chart\"`"))
            }
            (Some(chart), _) => {
                // What it draws is the contract's fields, or when a row was made or last changed; what each is, is
                // asked as its table is declared (`View::shows`).
                let named_columns = chart.x.iter().chain(&chart.time).chain(chart.y.iter().flatten()).chain(&chart.colour);
                for column in named_columns {
                    if !fields.contains(&column.as_str()) && !matches!(column.as_str(), "created" | "edited") {
                        wrong.push(format!(
                            "{named}'s chart draws `{column}`, which is none of the contract's fields"
                        ));
                    }
                }
            }
            _ => {}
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
        let layout = if view.layout.is_empty() { "table" } else { view.layout.as_str() };
        let mut about = json!({ "kind": layout });
        if !view.sort.is_empty() {
            about["sorts"] = json!([{ "field": view.sort, "down": view.down }]);
        }
        if !view.group.is_empty() {
            about["group"] = json!(view.group);
        }
        if let Some(chart) = &view.chart {
            about["chart"] = json!(chart);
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
        if !view.layout.is_empty() {
            out.push_str(&format!("layout = {}\n", quoted(&view.layout)));
        }
        if let Some(chart) = &view.chart {
            out.push_str(&format!("chart = {}\n", super::inline(&json!(chart))));
        }
    }
}
