//! How a mockup is known: a collection whose records are folders that
//! each hold a page (`studio::mockups`).

use ::pages::document::{line_of, named, nothing};
use ::pages::mockup::{Found, is_name, titled};
use serde_json::{Map, Value, json};
use windowed::Record;

use crate::documents::held;

use crate::Collection;

/// The folder of the mockup known by `id`, if `id` is one of this
/// collection's.
pub fn name_of(collection: &Collection, id: &str) -> Option<String> {
    let name = id.strip_prefix(&format!("{}-{}:", collection.project, collection.name))?;
    is_name(name).then(|| name.to_string())
}

/// The field a mockup is known by: its folder, from the top of the mockups' place. It came here with what reads
/// and writes a mockup's settings when `studio` was at its ceiling.
pub const OF_THE_FOLDER: &str = "path";

/// A mockup as a record. `nth` is where it comes among the others.
pub fn read(collection: &Collection, found: &Found, nth: usize) -> Record {
    let lines: Vec<&str> = found.settings.as_deref().unwrap_or_default().lines().collect();
    let said = |name: &str| {
        lines
            .iter()
            .find(|line| named(line) == Some(name))
            .and_then(|line| line.split_once(':'))
            .map(|(_, said)| said)
    };
    let mut data = Map::new();
    for field in &collection.fields {
        let value = match (field.name.as_str(), said(&field.name)) {
            (OF_THE_FOLDER, _) => json!(found.name),
            ("title", written) => {
                let written = written.map(|written| held(field, written)).filter(|value| !nothing(value));
                written.unwrap_or_else(|| json!(titled(&found.page).unwrap_or_else(|| found.name.clone())))
            }
            // Another of these is named by its folder where a person
            // writes it, and by what it is known by everywhere else.
            (_, Some(written)) if field.points_at() == Some(collection.name.as_str()) => {
                match held(field, written) {
                    Value::String(other) if is_name(&other) => json!(id_of(collection, &other)),
                    _ => Value::Null,
                }
            }
            (_, Some(written)) => held(field, written),
            // A folder made by hand has said nothing of how far it has
            // got: it is at the first of the stages there are.
            (_, None) if field.kind == "choice" => field.of.first().map_or(Value::Null, |first| json!(first)),
            (_, None) => Value::Null,
        };
        data.insert(field.name.clone(), value);
    }
    Record {
        id: id_of(collection, &found.name),
        project: collection.project.clone(),
        collection: collection.name.clone(),
        number: nth as i64,
        data,
        position: nth as f64,
        // A folder does not say who made it.
        created_by: "system".to_string(),
        created: found.at.0,
        updated: found.at.1,
        edited: found.at.1,
        edited_by: None,
        written_by: None,
        withheld: Default::default(),
    }
}

/// The text of a mockup's settings. `was` is what the file holds now,
/// where there is one: lines that are nobody's field here are kept.
pub fn settings_of(collection: &Collection, record: &Record, was: Option<&str>) -> String {
    let mut lines: Vec<String> = was.unwrap_or_default().lines().map(str::to_string).collect();
    for field in collection.fields.iter().filter(|field| field.name != OF_THE_FOLDER) {
        let mut value = record.data.get(&field.name).cloned().unwrap_or(Value::Null);
        if field.points_at() == Some(collection.name.as_str())
            && let Some(other) = value.as_str().and_then(|id| name_of(collection, id))
        {
            value = json!(other);
        }
        let at = lines.iter().position(|line| named(line) == Some(field.name.as_str()));
        match (nothing(&value), at) {
            (true, Some(at)) => {
                lines.remove(at);
            }
            (true, None) => {}
            (false, Some(at)) => lines[at] = line_of(&field.name, &value),
            (false, None) => lines.push(line_of(&field.name, &value)),
        }
    }
    let mut text = lines.join("\n");
    if !text.is_empty() {
        text.push('\n');
    }
    text
}

/// What a mockup is known by, from the folder it is.
pub fn id_of(collection: &Collection, name: &str) -> String {
    format!("{}-{}:{name}", collection.project, collection.name)
}
