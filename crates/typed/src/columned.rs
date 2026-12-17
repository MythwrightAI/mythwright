//! A column as the command line says and changes it (`mw table column`,
//! `help table`): what its flags ask of it, as `PATCH …/fields/{field}`
//! takes it, one thing at a time, and the column as the daemon answers it,
//! said in a few lines. Plain values: it came out of the command line when
//! that crate was at its ceiling, and asks nothing but what it is handed.

use serde_json::{Map, Value, json};

/// What the flags of `table column` ask of the column (`values`, each flag's values in order, by its name; `has`,
/// whether a switch is given), as `PATCH …/fields/{field}` takes it: one thing at a time, or nothing where none is said.
pub fn asked(
    values: &dyn Fn(&str) -> Vec<String>,
    has: &dyn Fn(&str) -> bool,
) -> Result<Option<Value>, String> {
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
    if let Some(described) = described(values)? {
        asked.push(described);
    }
    if let Some(start) = value("blocked-start") {
        asked.push(json!({ "blocked_start": start }));
    }
    if let Some(freed) = value("freed") {
        asked.push(json!({ "freed": freed }));
    }
    if let Some(button) = value("button") {
        let button: Value = serde_json::from_str(&button)
            .map_err(|err| format!("`--button` is what a press does, as JSON: {err}"))?;
        asked.push(json!({ "button": button }));
    }
    // Where it stands among the table's columns, for everybody (card 1138).
    if let Some(after) = value("after") {
        asked.push(json!({ "after": after }));
    }
    for end in ["first", "last"].into_iter().filter(|end| has(end)) {
        asked.push(json!({ end: true }));
    }
    match asked.len() {
        0 => Ok(None),
        1 => Ok(asked.pop()),
        _ => Err("say one thing of the column at a time: `--label`, `--file`, `--show-on`, `--show-chart`, `--kind` (with `--of`), `--of`, `--rename` (with `--to`), `--colour`, `--description` (with `--describe` and `--option-label`), `--blocked-start`, `--freed`, `--button`, or where it stands: `--after <column>`, `--first` or `--last`".to_string()),
    }
}

/// What `--description`, `--describe <option>=<words>` and `--option-label
/// <option>=<words>` ask of a column (`typed::described`), together: each
/// words, empty for none, or `declared` for as its table declares it.
fn described(values: &dyn Fn(&str) -> Vec<String>) -> Result<Option<Value>, String> {
    let said = |words: &str| if words.trim() == "declared" { Value::Null } else { json!(words.trim()) };
    let mut asked = Map::new();
    if let Some(description) = values("description").pop() {
        asked.insert("description".into(), said(&description));
    }
    for (flag, key) in [("describe", "descriptions"), ("option-label", "labels")] {
        let mut each = Map::new();
        for one in values(flag) {
            let (option, words) = one.split_once('=').ok_or_else(|| {
                format!("`--{flag}` is an option and its words, as `c=processors 16-23`, and not `{one}`")
            })?;
            each.insert(option.trim().to_string(), said(words));
        }
        if !each.is_empty() {
            asked.insert(key.into(), Value::Object(each));
        }
    }
    Ok((!asked.is_empty()).then_some(Value::Object(asked)))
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
    if let Some(icon) = one["icon_chosen"].as_str() {
        lines.push(format!("icon: {icon}"));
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
    let shown = |key: &str| one[key].as_str().filter(|said| !said.is_empty()).map(str::to_string);
    if let Some(description) = shown("description_chosen").or_else(|| shown("description")) {
        lines.push(format!("description: {description}"));
    }
    for option in &of {
        let said = |key: &str| one[format!("{key}_chosen")][option].as_str().or(one[key][option].as_str());
        let (label, means) = (said("labels").filter(|said| !said.is_empty()), said("descriptions"));
        if label.is_some() || means.is_some_and(|said| !said.is_empty()) {
            let label = label.map(|label| format!(" ({label})")).unwrap_or_default();
            lines.push(format!("{option}{label}: {}", means.unwrap_or_default()));
        }
    }
    if let Some(colours) = one["colours_chosen"].as_object().filter(|all| !all.is_empty()) {
        let each: Vec<String> = colours
            .iter()
            .map(|(option, hue)| format!("{option}={}", hue.as_str().unwrap_or_default()))
            .collect();
        lines.push(format!("colours: {}", each.join(", ")));
    }
    if let Some(freed) = one["freed"]["to"].as_str() {
        lines.push(format!("a card freed: {freed} (as {})", one["freed"]["by"].as_str().unwrap_or("nobody")));
    }
    lines.join("\n")
}
