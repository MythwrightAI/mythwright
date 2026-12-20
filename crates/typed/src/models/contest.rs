//! The cells that choose who works and judges a contest.

use serde_json::{Map, Value};

pub struct Contest {
    pub contenders: Vec<String>,
    pub judges: String,
    pub shadow: String,
    pub compared: String,
}

impl Contest {
    /// An older test may no longer fit the fleet. Check it only when
    /// somebody changes the setup, never for a result or an unrelated edit.
    pub fn changed(
        collection: &crate::Collection,
        data: &Map<String, Value>,
        was: Option<&Map<String, Value>>,
    ) -> Option<Self> {
        if collection.name != "contests"
            || collection.takes.as_deref() != Some("agents:write")
            || was.is_some_and(|cells| {
                !["contenders", "judges", "shadow", "compared"].iter().any(|key| cells.contains_key(*key))
            })
        {
            return None;
        }
        let text = |key: &str| data.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
        Some(Self {
            contenders: data
                .get("contenders")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .filter(|word| !word.is_empty())
                .map(str::to_string)
                .collect(),
            judges: text("judges"),
            shadow: text("shadow"),
            compared: text("compared"),
        })
    }
}

/// A group as the fleet's arrangement reads it, before agents are started.
pub fn group(data: &Map<String, Value>) -> (&str, String, i64) {
    let title = data.get("title").and_then(Value::as_str).unwrap_or_default();
    let role = data
        .get("role")
        .and_then(Value::as_str)
        .filter(|role| !role.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| kernel::rows::slug(title));
    (title, role, data.get("count").and_then(Value::as_i64).unwrap_or(1))
}
