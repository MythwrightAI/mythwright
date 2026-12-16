//! A table's fields and views written back as `collection.ensure` takes
//! them: what a person's type keeps (`resources::types`), made from a
//! table as it is (Save as type). Read again ([`crate::Spec::read`]) they
//! come to the same declaration; a table of cases in the suite holds each
//! table a shipped behaviour declares to that.
//!
//! What a person chose of a column (its icon, its colours, the order of
//! a choice's words, whether a text is a file) is written as declared:
//! the type is the table as it looks. What the factory keeps for itself
//! (a declaration under way, what is added beside, who chose what) is
//! not.

use serde_json::{Map, Value, json};

use crate::View;
use crate::fields::Field;

/// Each field, by its name, as a declaration writes it.
pub fn fields(fields: &[Field]) -> Map<String, Value> {
    fields.iter().map(|one| (one.name.clone(), Value::Object(field(one)))).collect()
}

/// One field as a declaration writes it.
pub fn field(one: &Field) -> Map<String, Value> {
    let mut said = Map::new();
    said.insert("type".into(), json!(one.kind));
    let of = if one.of_chosen.is_empty() { &one.of } else { &one.of_chosen };
    match one.kind.as_str() {
        "record" | "records" if !of.is_empty() => {
            said.insert("of".into(), json!(of[0]));
        }
        _ if !of.is_empty() => {
            said.insert("of".into(), json!(of));
        }
        _ => {}
    }
    let file = one.file_chosen.unwrap_or(one.file);
    let flags = [
        ("required", one.required),
        ("quiet", one.quiet),
        ("hidden", one.hidden),
        ("zoned", one.zoned),
        ("indexed", one.indexed),
        ("said", one.said),
        ("file", file),
        ("stands", one.stands),
        ("depends", one.depends),
    ];
    for (flag, on) in flags {
        if on {
            said.insert(flag.into(), json!(true));
        }
    }
    let mut put = |key: &str, value: Option<Value>| {
        if let Some(value) = value {
            said.insert(key.into(), value);
        }
    };
    put("reverse", one.reverse.as_ref().map(|reverse| json!(reverse)));
    put("writer_of", one.writer_of.as_ref().map(|of| json!(of)));
    put("suggests", (!one.suggests.is_empty()).then(|| json!(one.suggests)));
    put("icon", one.icon_chosen.as_ref().or(one.icon.as_ref()).map(|icon| json!(icon)));
    let mut colours = one.colours.clone();
    colours.extend(one.colours_chosen.clone());
    put("colours", (!colours.is_empty()).then(|| json!(colours)));
    put("calls", one.calls.map(|place| json!(place)));
    if let Some(within) = &one.within {
        put("least", within.least.map(|least| json!(least)));
        put("most", within.most.map(|most| json!(most)));
        put("beyond", within.beyond.as_ref().map(|beyond| json!(beyond)));
    }
    let takes = if one.takes_each {
        Some(json!(crate::fields::EACH))
    } else if let Some(named) = &one.takes_named {
        Some(named.written())
    } else if !one.takes_of.is_empty() {
        Some(json!(
            one.takes_of
                .iter()
                .map(|(value, takes)| (value.clone(), json!(takes.scopes())))
                .collect::<Map<_, _>>()
        ))
    } else {
        (!one.takes.is_empty()).then(|| json!(one.takes.scopes()))
    };
    put("takes", takes);
    put("eases", one.eases.as_ref().map(|eases| json!(eases)));
    let unsaid = match one.unsaid.as_slice() {
        [] => None,
        [word] if one.kind == "choice" => Some(json!(word)),
        words => Some(json!(words)),
    };
    put("unsaid", unsaid);
    put("button", one.button.as_ref().and_then(|button| serde_json::to_value(button).ok()));
    crate::described::written(one, &mut said);
    said
}

/// Each view everybody who reads the table sees, by its name, as a
/// declaration writes it: those a behaviour declared and those people
/// saved and shared alike, each a view the type declares. One its maker
/// alone sees is theirs, and not the type's.
pub fn views(views: &[View]) -> Map<String, Value> {
    views
        .iter()
        .filter(|view| view.visibility == crate::views::Visibility::Shared)
        .map(|view| {
            let mut said = match serde_json::to_value(view) {
                Ok(Value::Object(said)) => said,
                _ => Map::new(),
            };
            // Its name is its key; whose it is, and what one person did to it, are not the type's.
            for kept in ["name", "saved", "lanes", "sort", "visibility", "owner"] {
                said.remove(kept);
            }
            // Which form it is, who may send it and who let them are this factory's, never a type's (`forms`).
            if let Some(Value::Object(form)) = said.get_mut("form") {
                for daemons in ["id", "senders", "granted_by"] {
                    form.remove(daemons);
                }
            }
            said.retain(|_, value| !value.is_null());
            (view.name.clone(), Value::Object(said))
        })
        .collect()
}
