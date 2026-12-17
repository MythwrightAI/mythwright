//! The colour each option of a choice is drawn in, as Notion's option
//! colours: one of a few named colours of the theme's (`HUES`), said of
//! an option where its table is declared (`colours: { failed: red }`)
//! and chosen by somebody who may change the table's columns, which
//! stands over what the declaration says and is kept when the table is
//! declared again (`colours_chosen`, carried as a chosen icon is). An
//! option nothing gives a colour is drawn in the one its word comes to,
//! as every option was before, so a field kept before colours reads as it
//! did. A chart coloured by the choice draws each option's points in its
//! colour (the classic client's `src/hues.ts`).
//!
//! Of a table whose rows are not written by hand the colours are still
//! chosen: they are how its rows are seen, and give nothing.

use std::collections::BTreeMap;

use kernel::{Error, Result};
use serde_json::Value;

use crate::fields::Field;

/// The colours an option may be drawn in, in the order they are offered,
/// by name. `default` is the plain one, which says nothing.
pub const HUES: &[&str] =
    &["default", "grey", "brown", "orange", "yellow", "green", "blue", "purple", "pink", "red"];

/// A colour as it is kept, or why what was written is not one.
pub fn hue(written: &str) -> Result<String> {
    let said = written.trim().to_lowercase();
    // Said as the other spelling, it is the same colour.
    let said = if said == "gray" { "grey".to_string() } else { said };
    if HUES.contains(&said.as_str()) {
        return Ok(said);
    }
    let shown: String = written.chars().take(24).collect();
    Err(Error::invalid(format!(
        "`{shown}` is no colour an option is drawn in; there are: {}",
        HUES.join(", ")
    )))
}

/// The colours a field says of its options where its table is declared
/// (`colours: { passed: green, failed: red }`): of a choice, each an
/// option it offers (`of`, as written there, a slug) and a colour.
pub fn declared(
    field: &str,
    kind: &str,
    of: &[String],
    said: Option<&Value>,
) -> Result<BTreeMap<String, String>> {
    let wrong = |why: String| Error::invalid(format!("the field `{field}` says `colours`, {why}"));
    let each = match said {
        None | Some(Value::Null) => return Ok(BTreeMap::new()),
        Some(Value::Object(each)) if kind == "choice" => each,
        Some(_) if kind != "choice" => {
            return Err(wrong(format!(
                "which is the colour each option of a choice is drawn in, and it is a `{kind}`"
            )));
        }
        Some(_) => {
            return Err(wrong(
                "which says a colour for each option, as in `colours: { failed: red }`".into(),
            ));
        }
    };
    let mut colours = BTreeMap::new();
    for (option, colour) in each {
        let option = kernel::text::slug(option);
        if !of.contains(&option) {
            return Err(wrong(format!(
                "of `{option}`, which is not one of what it offers: {}",
                of.join(", ")
            )));
        }
        let colour =
            hue(&kernel::text::display(colour)).map_err(|err| wrong(format!("and {}", err.message)))?;
        colours.insert(option, colour);
    }
    Ok(colours)
}

/// The colour an option of a field is drawn in: what somebody chose,
/// else what its declaration says; nothing, where neither says one.
pub fn of<'a>(field: &'a Field, option: &str) -> Option<&'a str> {
    field.colours_chosen.get(option).or_else(|| field.colours.get(option)).map(String::as_str)
}

/// Reads the colours somebody chooses for a field's options, as a page
/// sends them (`{ "failed": "red", "passed": null }`): each an option
/// and a colour, or nothing to draw it again as declared.
pub fn read(field: &Field, said: &Value) -> Result<BTreeMap<String, Option<String>>> {
    let Value::Object(each) = said else {
        return Err(Error::invalid(
            "`colours` says a colour for each option, or null to draw it as declared, as in `{\"failed\": \"red\"}`",
        ));
    };
    if field.kind != "choice" {
        return Err(Error::invalid(format!(
            "`{}` holds a `{}`, and only the options of a choice are drawn in colours",
            field.name, field.kind
        )));
    }
    let mut read = BTreeMap::new();
    for (option, colour) in each {
        if !field.of.contains(option) {
            return Err(Error::invalid(format!(
                "`{option}` is not something `{}` offers: {}",
                field.name,
                field.of.join(", ")
            )));
        }
        let colour = match colour {
            Value::Null => None,
            said => Some(hue(&kernel::text::display(said))?),
        };
        read.insert(option.clone(), colour);
    }
    Ok(read)
}

/// Gives a field the colours somebody chose ([`read`]), over what it
/// had: one chosen that is what the declaration says is kept as chosen
/// all the same, so that a declaration said again with another does not
/// take it away. Only of options it still offers.
pub fn choose(field: &mut Field, chosen: &BTreeMap<String, Option<String>>) {
    for (option, colour) in chosen {
        match colour {
            Some(colour) if field.of.contains(option) => {
                field.colours_chosen.insert(option.clone(), colour.clone());
            }
            _ => {
                field.colours_chosen.remove(option);
            }
        }
    }
}

/// Gives the choice of a table called `field` the colours somebody chose
/// ([`choose`]), or says the table's columns were changed meanwhile
/// where it is no longer a choice there.
pub fn choose_in(
    table: &mut crate::Collection,
    field: &str,
    chosen: &BTreeMap<String, Option<String>>,
) -> Result<()> {
    let Some(one) = table.fields.iter_mut().find(|one| one.name == field && one.kind == "choice") else {
        return Err(crate::chosen::moved_on(table));
    };
    choose(one, chosen);
    Ok(())
}

/// One option of a field called something else (`from`, `to`): its
/// chosen colour is kept under its new word.
pub fn renamed(field: &mut Field, from: &str, to: &str) {
    if let Some(colour) = field.colours_chosen.remove(from) {
        field.colours_chosen.insert(to.to_string(), colour);
    }
}

/// The colour each column of a board is drawn in, of those drawn in one,
/// left to right: what somebody chose, else what the board declares
/// (`status`, [`crate::boarded::COLUMN`]). A column somebody added and
/// gave none is in none, and is drawn in the one its word comes to.
pub fn of_columns(status: &Field) -> Vec<(String, String)> {
    status.of.iter().filter_map(|column| Some((column.clone(), of(status, column)?.to_string()))).collect()
}

/// The colours a board's columns are to be drawn in (`wanted`: a column
/// and a colour, or nothing to draw it as its board declares), as its
/// `status` is told them ([`read`]): refused, naming the column, where the
/// board has no such column or a word is no colour.
pub fn columns_chosen(
    status: &Field,
    wanted: &serde_json::Map<String, Value>,
) -> Result<serde_json::Map<String, Value>> {
    let mut chosen = serde_json::Map::new();
    for (column, said) in wanted {
        crate::boarded::check_status(&status.of, column)?;
        let colour = match said {
            Value::Null => Value::Null,
            Value::String(word) if word.trim().is_empty() => Value::Null,
            said => Value::String(column_hue(column, &kernel::text::display(said))?),
        };
        chosen.insert(column.clone(), colour);
    }
    Ok(chosen)
}

/// A colour said of a board's column, or why it is none, naming the column.
pub fn column_hue(column: &str, written: &str) -> Result<String> {
    hue(written).map_err(|_| {
        let shown: String = written.chars().take(24).collect();
        Error::invalid(format!(
            "the column `{column}` cannot be drawn in `{shown}`: the colours are {}",
            HUES.join(", ")
        ))
    })
}

/// Whether `declared` says colours of what a choice that `written` keeps,
/// declared and as a choice, offers, where it says none: a table made
/// before its declaration said them (a board's columns, card 988), which
/// is given them as the daemon starts ([`given`]).
pub fn uncoloured(declared: &Field, written: &[Field]) -> bool {
    written.iter().any(|kept| {
        kept.name == declared.name
            && kept.kind == "choice"
            && !kept.added
            && kept.colours.is_empty()
            && declared.colours.keys().any(|option| kept.of.contains(option))
    })
}

/// Those of `declared` that are [`uncoloured`] in `written`.
pub fn uncoloured_of(declared: &[Field], written: &[Field]) -> Vec<Field> {
    declared.iter().filter(|one| uncoloured(one, written)).cloned().collect()
}

/// Gives each field of `fields` that is [`uncoloured`] by one of
/// `declared` the colours that one says of what it offers, whatever
/// somebody chose standing over them: their names.
pub fn given(fields: &mut [Field], declared: &[Field]) -> Vec<String> {
    let mut given = Vec::new();
    for declared in declared {
        let Some(kept) = fields.iter_mut().find(|kept| uncoloured(declared, std::slice::from_ref(kept)))
        else {
            continue;
        };
        let offered = |(option, _): &(&String, &String)| kept.of.contains(option);
        let colours =
            declared.colours.iter().filter(offered).map(|(option, hue)| (option.clone(), hue.clone()));
        kept.colours = colours.collect();
        given.push(declared.name.clone());
    }
    given
}

/// What `--colour` says of a board's columns, each `<column>=<colour>`
/// (`done=declared`, or nothing after `=`, to draw it as declared), as
/// the board's door takes it.
pub fn columns_said(given: &[&str]) -> std::result::Result<serde_json::Map<String, Value>, String> {
    let mut said = serde_json::Map::new();
    for one in given {
        let Some((column, colour)) = one.split_once('=') else {
            return Err(format!(
                "`--colour {one}` says a column and its colour, as in `--colour done=green`, or `done=declared` to \
                 draw it as its board declares"
            ));
        };
        let colour = colour.trim();
        let declared = colour.is_empty() || colour == "declared";
        said.insert(column.trim().into(), if declared { Value::Null } else { Value::from(colour) });
    }
    Ok(said)
}
