//! Checks shared by writes of a fleet's team rows.

use kernel::Result;
use serde_json::{Map, Value};

fn team(collection: &crate::Collection) -> bool {
    collection.name == "agents" && collection.takes.as_deref() == Some("agents:write")
}

/// Check only the folders being written. The fleet still checks both lists
/// at arrangement, including any bad cells left by an older daemon.
pub fn fleet_folders(
    collection: &crate::Collection,
    data: &Map<String, Value>,
    was: Option<&Map<String, Value>>,
) -> Result<()> {
    if !team(collection) {
        return Ok(());
    }
    for (field, what) in [("reads", "may read"), ("changes", "may change")] {
        if was.is_some_and(|cells| !cells.contains_key(field)) {
            continue;
        }
        if let Some(Value::Array(items)) = data.get(field) {
            let paths: Vec<_> = items.iter().map(kernel::text::display).collect();
            kernel::walled::folders(&paths, what).map_err(|e| e.context(format!("`{field}`")))?;
        }
    }
    Ok(())
}

/// Complete a team row on creation or when the program or model changes.
pub fn fleet_program<'a>(
    collection: &crate::Collection,
    data: &'a Map<String, Value>,
    was: Option<&Map<String, Value>>,
) -> Option<(&'a str, bool)> {
    let (adapter, _) = fleet_mode(collection, data, None)?;
    if was.is_some_and(|cells| !cells.contains_key("adapter") && !cells.contains_key("model")) {
        return None;
    }
    let needs = data.get("model").and_then(Value::as_str).is_none_or(|s| matches!(s.trim(), "" | "default"))
        || was.is_some_and(|cells| cells.contains_key("adapter") && !cells.contains_key("model"));
    Some((adapter, needs))
}

/// The program and approval mode newly paired on a fleet row. An older
/// pair may predate the package now installed, so leave it alone when
/// the writer changes only other cells. `was` holds only changed cells.
pub fn fleet_mode<'a>(
    collection: &crate::Collection,
    data: &'a Map<String, Value>,
    was: Option<&Map<String, Value>>,
) -> Option<(&'a str, &'a str)> {
    if !team(collection)
        || was.is_some_and(|cells| !cells.contains_key("adapter") && !cells.contains_key("permission"))
    {
        return None;
    }
    let text = |name: &str| data.get(name).and_then(Value::as_str).filter(|s| !s.is_empty());
    Some((text("adapter").unwrap_or_default(), text("permission").unwrap_or("edit")))
}
