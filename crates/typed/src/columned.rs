//! A column as the command line says and changes it (`mw table column`,
//! `help table`): what its flags ask of it, as `PATCH …/fields/{field}`
//! takes it, one thing at a time, and the column as the daemon answers it,
//! said in a few lines. Plain values: it came out of the command line when
//! that crate was at its ceiling, and asks nothing but what it is handed.

use serde_json::{Map, Value, json};

/// What the flags of `table column` ask of the column (`values`, each flag's values in order, by its name), as
/// `PATCH …/fields/{field}` takes it: one thing at a time, or nothing where none is said.
pub fn asked(values: &dyn Fn(&str) -> Vec<String>) -> Result<Option<Value>, String> {
    let value = |name: &str| values(name).pop();
    let words = |said: &str| -> Vec<String> {
        said.split(',').map(str::trim).filter(|one| !one.is_empty()).map(str::to_string).collect()
    };
    let mut asked: Vec<Value> = Vec::new();
    if let Some(label) = value("label") {
        // Called nothing, it is called its name again.
        asked.push(json!({ "label": if label.trim().is_empty() { Value::Null } else { json!(label) } }));
    }
    if let Some(file) = value("file") {
        let file = match file.as_str() {
            "on" => json!(true),
            "off" => json!(false),
            "declared" => Value::Null,
            other => return Err(format!("`--file` is on, off or declared, and not `{other}`")),
        };
        asked.push(json!({ "file": file }));
    }
    if let Some(on) = value("show-on") {
        let on = match on.as_str() {
            "on" => true,
            "off" => false,
            other => return Err(format!("`--show-on` is on or off, and not `{other}`")),
        };
        asked.push(json!({ "shown_on": on }));
    }
    if let Some(chart) = value("show-chart") {
        let chart: Value = match chart.as_str() {
            "off" => Value::Null,
            said => serde_json::from_str(said).map_err(|err| {
                format!("`--show-chart` is the chart as JSON (`{{\"x\": \"at\", \"y\": [\"cpu\"]}}`) or off: {err}")
            })?,
        };
        asked.push(json!({ "shown_chart": chart }));
    }
    match (value("kind"), value("of")) {
        (Some(kind), of) => {
            asked.push(json!({ "kind": kind, "of": of.as_deref().map(words).unwrap_or_default() }))
        }
        (None, Some(of)) => asked.push(json!({ "of": words(&of) })),
        (None, None) => {}
    }
    if let Some(from) = value("rename") {
        let to = value("to")
            .ok_or("`--rename` says what is called something else, and `--to` what it is called now")?;
        asked.push(json!({ "rename": { "from": from, "to": to } }));
    }
    let colours = values("colour");
    if !colours.is_empty() {
        let mut each = Map::new();
        for one in colours {
            if one == "declared" {
                each.clear();
                asked.push(json!({ "colours": Value::Null }));
                continue;
            }
            let (option, hue) = one.split_once('=').ok_or_else(|| {
                format!("`--colour` is an option and its colour, as `done=green`, and not `{one}`")
            })?;
            each.insert(option.trim().to_string(), json!(hue.trim()));
        }
        if !each.is_empty() {
            asked.push(json!({ "colours": each }));
        }
    }
    if let Some(start) = value("blocked-start") {
        asked.push(json!({ "blocked_start": start }));
    }
    if let Some(button) = value("button") {
        let button: Value = serde_json::from_str(&button)
            .map_err(|err| format!("`--button` is what a press does, as JSON: {err}"))?;
        asked.push(json!({ "button": button }));
    }
    match asked.len() {
        0 => Ok(None),
        1 => Ok(asked.pop()),
        _ => Err("say one thing of the column at a time: `--label`, `--file`, `--show-on`, `--show-chart`, `--kind` (with `--of`), `--of`, `--rename` (with `--to`), `--colour`, `--blocked-start` or `--button`".to_string()),
    }
}

/// A column as it is said: its name, what it holds, and what somebody chose of it.
pub fn said(one: &Value) -> String {
    let text = |key: &str| one[key].as_str().unwrap_or_default().to_string();
    let of: Vec<&str> = one["of"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    let mut lines = vec![format!(
        "{}: {}{}",
        text("name"),
        text("kind"),
        if of.is_empty() { String::new() } else { format!(" of {}", of.join(", ")) }
    )];
    if let Some(label) = one["label_chosen"].as_str() {
        lines.push(format!("called: {label}"));
    }
    if let Some(file) = one["file_chosen"].as_bool() {
        lines.push(format!("opens a file: {}", if file { "yes" } else { "no" }));
    }
    if one["shown_on"] == json!(true) {
        lines.push(format!("shown on: {}", of.first().copied().unwrap_or_default()));
    }
    if let Some(chart) = one["shown_chart"].as_object() {
        let y: Vec<&str> = chart
            .get("y")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        lines.push(format!(
            "shown as a chart: {} of {} along {}",
            chart.get("kind").and_then(Value::as_str).unwrap_or("lines"),
            if y.is_empty() { "its first number".to_string() } else { y.join(", ") },
            chart.get("x").and_then(Value::as_str).unwrap_or("its first column")
        ));
    }
    if let Some(colours) = one["colours_chosen"].as_object().filter(|all| !all.is_empty()) {
        let each: Vec<String> = colours
            .iter()
            .map(|(option, hue)| format!("{option}={}", hue.as_str().unwrap_or_default()))
            .collect();
        lines.push(format!("colours: {}", each.join(", ")));
    }
    lines.join("\n")
}
