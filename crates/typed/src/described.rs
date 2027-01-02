//! What a column and each option of a choice say of themselves beside
//! their word (card 999): a column's description, which Notion shows on
//! hovering a property's name, and of a choice each option's description
//! and a longer label, so that a lane's `c` can say it is processors
//! 16–23 where the word is read (a cell's tooltip, a filter's or a group's
//! menu, a chart's legend, a form). The value a row keeps stays the word:
//! filters, pipelines and rows are unchanged by any of it.
//!
//! As an option's colours are ([`crate::hues`]), each is said where the
//! table is declared (`description`, `descriptions: { c: ... }`, `labels:
//! { c: ... }`) and chosen by somebody who may change the table's columns,
//! which stands over the declaration and is kept when the table is
//! declared again (the `_chosen` ones, carried by
//! [`crate::chosen::given_back`]). A chosen one that is empty says none
//! where the declaration says one; one let go (`null`) is as declared
//! again. A table kept before any of it reads with none, as it did.

use std::collections::BTreeMap;

use kernel::{Error, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::fields::Field;

/// The most letters a description has.
pub const LONGEST: usize = 500;
/// The most letters an option's label has.
pub const LONGEST_LABEL: usize = 80;

/// What a field says of itself and of its options beside their words,
/// as declared and as chosen, kept with the field (flat among its keys).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Described {
    /// What the column is for, as its declaration says (`description`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// What somebody said the column is for, which stands over the
    /// declaration's; empty, it says none. No declaration writes it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description_chosen: Option<String>,
    /// Of a choice, what each option means, by the option, as declared.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub descriptions: BTreeMap<String, String>,
    /// Those somebody chose, which stand over the declared ones.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub descriptions_chosen: BTreeMap<String, String>,
    /// Of a choice, a longer name of each option than its word, as declared.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub labels: BTreeMap<String, String>,
    /// Those somebody chose, which stand over the declared ones.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub labels_chosen: BTreeMap<String, String>,
    /// What the column is headed by, as declared (`label`, card 1092): a
    /// name in words where its own is a word a person does not say (a
    /// pipeline's `on`, headed Runs). What somebody called it
    /// (`label_chosen` of the field) stands over it; a record, a view and
    /// a behaviour go on calling it by its name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Where it is shown in a row's form, as declared (`shown_if: { on:
    /// [every] }`, card 1092): only where each field named holds one of
    /// the words given, so a row asks only what the way it is set up
    /// needs. Nothing is held to it: a row may hold a value of a field not
    /// shown, and every column is a column of the table still.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub shown_if: BTreeMap<String, Vec<String>>,
    /// What whoever fills it is offered beside the words it suggests, as
    /// declared (`offers: blueprints`, card 1092): one of [`OFFERS`], read
    /// where the row is written. Nothing is held to it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offers: Option<String>,
}

/// What a field may say it offers (`offers`): the blueprints of the
/// table's project, by their names. The words a blueprint's setting says
/// it by too.
pub use behaviour::OFFERS;

/// Words as they are kept: trimmed, refused past `most` letters.
fn words(said: &str, most: usize, what: &str) -> Result<String> {
    let said = said.trim();
    if said.chars().count() > most {
        return Err(Error::invalid(format!(
            "{what} is {} letters, and is {most} at most: say it shorter",
            said.chars().count()
        )));
    }
    Ok(said.to_string())
}

/// What a field's declaration says of it and its options (`description`,
/// `descriptions`, `labels`), each option one it offers (`of`, slugs).
pub fn declared(field: &str, kind: &str, of: &[String], about: &Map<String, Value>) -> Result<Described> {
    let description = match about.get("description") {
        None | Some(Value::Null) => None,
        Some(Value::String(said)) => {
            Some(words(said, LONGEST, &format!("the description of the field `{field}`"))?)
                .filter(|said| !said.is_empty())
        }
        Some(_) => {
            return Err(Error::invalid(format!(
                "the field `{field}` says `description`, which is a sentence of what it is for, as in \
                 `description: \"Which processors the run was held to\"`"
            )));
        }
    };
    let label = match about.get("label") {
        None | Some(Value::Null) => None,
        Some(Value::String(said)) => {
            Some(words(said, LONGEST_LABEL, &format!("the label of the field `{field}`"))?)
                .filter(|said| !said.is_empty())
        }
        Some(_) => {
            return Err(Error::invalid(format!(
                "the field `{field}` says `label`, which is what its column is headed by, as in `label: Runs`"
            )));
        }
    };
    let offers = match about.get("offers") {
        None | Some(Value::Null) => None,
        Some(Value::String(said)) if OFFERS.contains(&said.as_str()) => Some(said.clone()),
        Some(_) => {
            return Err(Error::invalid(format!(
                "the field `{field}` says `offers`, which is what whoever fills it is offered: one of {}",
                OFFERS.join(", ")
            )));
        }
    };
    Ok(Described {
        description,
        descriptions: options(field, kind, of, "descriptions", about.get("descriptions"), LONGEST)?,
        labels: options(field, kind, of, "labels", about.get("labels"), LONGEST_LABEL)?,
        label,
        shown_if: shown_if(field, about.get("shown_if"))?,
        offers,
        ..Described::default()
    })
}

/// Where a field is shown, as its declaration says (`shown_if`): each
/// field named, with the words it is shown for (one word or a list).
fn shown_if(field: &str, said: Option<&Value>) -> Result<BTreeMap<String, Vec<String>>> {
    let wrong = || {
        Error::invalid(format!(
            "the field `{field}` says `shown_if`, which says which field it is shown by and for which of its words, \
             as in `shown_if: {{ on: [every] }}`"
        ))
    };
    let each = match said {
        None | Some(Value::Null) => return Ok(BTreeMap::new()),
        Some(Value::Object(each)) if !each.is_empty() => each,
        Some(_) => return Err(wrong()),
    };
    let mut kept = BTreeMap::new();
    for (by, words) in each {
        if by == field || kernel::text::slug(by) != *by {
            return Err(wrong());
        }
        let words: Vec<String> = match words {
            Value::String(one) => vec![one.trim().to_string()],
            Value::Array(many) => many
                .iter()
                .map(|one| one.as_str().map(|one| one.trim().to_string()))
                .collect::<Option<_>>()
                .ok_or_else(wrong)?,
            _ => return Err(wrong()),
        };
        if words.is_empty() || words.iter().any(String::is_empty) {
            return Err(wrong());
        }
        kept.insert(by.clone(), words);
    }
    Ok(kept)
}

/// What a choice's declaration says of each option under `key`.
fn options(
    field: &str,
    kind: &str,
    of: &[String],
    key: &str,
    said: Option<&Value>,
    most: usize,
) -> Result<BTreeMap<String, String>> {
    let wrong = |why: String| Error::invalid(format!("the field `{field}` says `{key}`, {why}"));
    let each = match said {
        None | Some(Value::Null) => return Ok(BTreeMap::new()),
        Some(Value::Object(each)) if kind == "choice" => each,
        Some(_) if kind != "choice" => {
            return Err(wrong(format!("which is said of each option of a choice, and it is a `{kind}`")));
        }
        Some(_) => {
            return Err(wrong(format!("which says words of each option, as in `{key}: {{ c: \"...\" }}`")));
        }
    };
    let mut kept = BTreeMap::new();
    for (option, words_said) in each {
        let option = kernel::text::slug(option);
        if !of.contains(&option) {
            return Err(wrong(format!(
                "of `{option}`, which is not one of what it offers: {}",
                of.join(", ")
            )));
        }
        let Value::String(written) = words_said else {
            return Err(wrong(format!("and says of `{option}` something that is not words")));
        };
        let written = words(written, most, &format!("what `{field}` says of `{option}`"))?;
        if !written.is_empty() {
            kept.insert(option, written);
        }
    }
    Ok(kept)
}

/// What the column is for: as somebody chose, else as declared; nothing
/// where neither says anything.
pub fn description(field: &Field) -> Option<&str> {
    let about = &field.described;
    about.description_chosen.as_deref().or(about.description.as_deref()).filter(|said| !said.is_empty())
}

/// What an option of a choice means, where anything says.
pub fn of_option<'a>(field: &'a Field, option: &str) -> Option<&'a str> {
    let about = &field.described;
    let said = about.descriptions_chosen.get(option).or_else(|| about.descriptions.get(option));
    said.map(String::as_str).filter(|said| !said.is_empty())
}

/// The longer name of an option of a choice, where anything says one.
pub fn label_of<'a>(field: &'a Field, option: &str) -> Option<&'a str> {
    let about = &field.described;
    let said = about.labels_chosen.get(option).or_else(|| about.labels.get(option));
    said.map(String::as_str).filter(|said| !said.is_empty())
}

/// What somebody chooses of a column, as a page sends it: its
/// `description`, and of a choice its options' `descriptions` and
/// `labels`, each words, empty for none, or `null` for as declared.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Chosen {
    pub description: Option<Option<String>>,
    pub descriptions: BTreeMap<String, Option<String>>,
    pub labels: BTreeMap<String, Option<String>>,
}

/// Reads what somebody chooses of `field` ([`Chosen`]), or why it is refused.
pub fn read(field: &Field, said: &Value) -> Result<Chosen> {
    let mut chosen = Chosen::default();
    let one = |value: &Value, most: usize, what: &str| match value {
        Value::Null => Ok(None),
        Value::String(written) => words(written, most, what).map(Some),
        _ => Err(Error::invalid(format!("{what} is words, empty for none, or null for as declared"))),
    };
    if let Some(value) = said.get("description") {
        chosen.description = Some(one(value, LONGEST, &format!("the description of `{}`", field.name))?);
    }
    for (key, most) in [("descriptions", LONGEST), ("labels", LONGEST_LABEL)] {
        let Some(value) = said.get(key) else { continue };
        let Value::Object(each) = value else {
            return Err(Error::invalid(format!(
                "`{key}` says words of each option, or null for as declared, as in `{{\"c\": \"processors 16–23\"}}`"
            )));
        };
        if field.kind != "choice" {
            return Err(Error::invalid(format!(
                "`{}` holds a `{}`, and only the options of a choice say `{key}`",
                field.name, field.kind
            )));
        }
        for (option, value) in each {
            if !field.of.contains(option) {
                return Err(Error::invalid(format!(
                    "`{option}` is not something `{}` offers: {}",
                    field.name,
                    field.of.join(", ")
                )));
            }
            let read = one(value, most, &format!("what `{}` says of `{option}`", field.name))?;
            let into = if key == "labels" { &mut chosen.labels } else { &mut chosen.descriptions };
            into.insert(option.clone(), read);
        }
    }
    if chosen == Chosen::default() {
        return Err(Error::invalid(
            "say `description`, `descriptions` or `labels`: what the column or each of its options is",
        ));
    }
    Ok(chosen)
}

/// Gives the field called `name` of `table` what somebody chose
/// ([`choose`]), or says the table's columns were changed meanwhile.
pub fn choose_in(table: &mut crate::Collection, name: &str, chosen: &Chosen) -> Result<()> {
    let Some(field) = table.fields.iter_mut().find(|one| one.name == name) else {
        return Err(crate::chosen::moved_on(table));
    };
    choose(field, chosen);
    Ok(())
}

/// Gives a field what somebody chose ([`read`]), over what it had: of
/// options it still offers, each words or with nothing as declared again.
pub fn choose(field: &mut Field, chosen: &Chosen) {
    let offers = field.of.clone();
    let about = &mut field.described;
    if let Some(description) = &chosen.description {
        about.description_chosen = description.clone();
    }
    let each =
        [(&chosen.descriptions, &mut about.descriptions_chosen), (&chosen.labels, &mut about.labels_chosen)];
    for (said, kept) in each {
        for (option, words) in said {
            match words {
                Some(words) if offers.contains(option) => {
                    kept.insert(option.clone(), words.clone());
                }
                _ => {
                    kept.remove(option);
                }
            }
        }
    }
}

/// What somebody chose of a declared field, given back from `was`, the
/// field as its table keeps it, as the table is declared again.
pub fn given_back(field: &mut Field, was: Option<&Field>) {
    let about = &mut field.described;
    about.description_chosen = was.and_then(|was| was.described.description_chosen.clone());
    about.descriptions_chosen = was.map(|was| was.described.descriptions_chosen.clone()).unwrap_or_default();
    about.labels_chosen = was.map(|was| was.described.labels_chosen.clone()).unwrap_or_default();
}

/// One option called something else: what is said of it is kept under its new word.
pub fn renamed(field: &mut Field, from: &str, to: &str) {
    let about = &mut field.described;
    for each in
        [&mut about.descriptions, &mut about.descriptions_chosen, &mut about.labels, &mut about.labels_chosen]
    {
        if let Some(said) = each.remove(from) {
            each.insert(to.to_string(), said);
        }
    }
}

/// What a declaration writes of the field as it looks (Save as type): what
/// is chosen over what is declared, of options it still offers.
pub fn written(field: &Field, said: &mut Map<String, Value>) {
    if let Some(description) = description(field) {
        said.insert("description".into(), Value::from(description));
    }
    let mut each = |key: &str, of: for<'a> fn(&'a Field, &str) -> Option<&'a str>| {
        let words: Map<String, Value> = field
            .of
            .iter()
            .filter_map(|option| Some((option.clone(), Value::from(of(field, option)?))))
            .collect();
        if field.kind == "choice" && !words.is_empty() {
            said.insert(key.into(), Value::Object(words));
        }
    };
    each("descriptions", of_option);
    each("labels", label_of);
    // What is declared only, and kept as it is (card 1092).
    let about = &field.described;
    if let Some(label) = &about.label {
        said.insert("label".into(), Value::from(label.as_str()));
    }
    if !about.shown_if.is_empty() {
        said.insert("shown_if".into(), serde_json::json!(about.shown_if));
    }
    if let Some(offers) = &about.offers {
        said.insert("offers".into(), Value::from(offers.as_str()));
    }
}
