//! A column that keeps nothing and is pressed (`button`): from each row,
//! it opens something (the file a column of the row says, the row or
//! page a column names, a web address made from the row's cells, or the
//! row itself; in the drawer, in place of the page, or in a new tab) or
//! does one of the things an automation does (`crate::automations::Step`),
//! for that row, as whoever presses it and with what they may do.
//!
//! What a press does is kept on the field (`button`), as its table's
//! declaration says it or as somebody who may change the table's columns
//! said it; a button with nothing said opens its row in the drawer. It
//! gives nothing and guards nothing: opening reads what whoever presses
//! may read, and doing is asked of them as they press. So a button is
//! added to a table a blueprint keeps (`by_hand: false`) as to any other:
//! it changes no row by being there.
//!
//! A column may hold several buttons side by side in each of its cells
//! (card 882): what it says of a press is then a list, each with its own
//! words and what it does, kept and written as one button is where there
//! is one ([`Buttons`]). Each is drawn as its words, its icon, or its icon
//! and its words (`shows`); an icon alone still has its words, which are
//! what it is called to whoever points at it or hears it read out.
//!
//! What is kept is words, never words of a closed list read strictly, so
//! that a program from before a word was added reads a button that says
//! it, and only what is written is checked ([`read`]).

use kernel::{Error, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::automations::{self, Step};
use crate::chosen::heading;
use crate::fields::Field;

/// The kind of field a button is.
pub const KIND: &str = "button";
/// What the event of a change a press made says of it: the column pressed.
pub const PRESSED: &str = "pressed";
/// What a press opens: the file a column says, the row or page a column
/// names, a web address made from the row, or the row.
pub const OPENS: [&str; 4] = ["file", "record", "link", "row"];
/// Where it opens: the drawer, in place of the page, or a new tab.
pub const WHERE: [&str; 3] = ["drawer", "same", "new"];
/// How one is drawn: its words, its icon alone, or its icon and its words.
pub const SHOWS: [&str; 3] = ["words", "icon", "both"];
/// The most buttons one column holds.
pub const MOST: usize = 6;
/// What is said of one.
const KEYS: [&str; 9] = ["label", "open", "field", "link", "in", "do", "icon", "shows", "face"];
/// The longest web address one makes, before the row's cells are put in.
const LONGEST_LINK: usize = 2000;

/// What a press of a button does.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Button {
    /// The words on it; its column's heading where none.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub label: String,
    /// What it opens, one of [`OPENS`]; nothing where it does something.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub open: String,
    /// The column of the row that says what it opens, of `file` and `record`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub field: String,
    /// The web address it opens, of `link`, with the row's cells put in by
    /// their headings in braces.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub link: String,
    /// Where it opens, one of [`WHERE`].
    #[serde(default, rename = "in", skip_serializing_if = "String::is_empty")]
    pub within: String,
    /// What it does in place of opening anything.
    #[serde(default, rename = "do", skip_serializing_if = "Option::is_none")]
    pub does: Option<Step>,
    /// The icon it is drawn with, by its name ([`crate::icons::name`]); none
    /// where it is words alone.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub icon: String,
    /// How it is drawn, one of [`SHOWS`]: its words where nothing is said.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub shows: String,
    /// The other face it shows on a row whose column `field` says one of
    /// `is`: other words, and another icon (a Pause that reads Resume, with
    /// a play icon, on a row that is paused). What a press does is the same.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub face: Option<Face>,
}

/// The other face of a button, shown on a row whose column `field` says
/// one of `is` (any of them, where the column holds several things).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Face {
    pub field: String,
    pub is: Vec<String>,
    pub label: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub icon: String,
}

/// The buttons of one column, in the order they stand in its cells: one
/// at least. One is kept and written as a mapping, as a column of one
/// button always was; several as a list of them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Buttons(pub Vec<Button>);

impl Buttons {
    /// One button.
    pub fn one(button: Button) -> Buttons {
        Buttons(vec![button])
    }

    /// The `which`th, counted from 1, where there is one.
    pub fn nth(&self, which: usize) -> Option<&Button> {
        which.checked_sub(1).and_then(|at| self.0.get(at))
    }
}

impl Serialize for Buttons {
    fn serialize<S: serde::Serializer>(&self, to: S) -> std::result::Result<S::Ok, S::Error> {
        match self.0.as_slice() {
            [one] => one.serialize(to),
            all => all.serialize(to),
        }
    }
}

impl<'de> Deserialize<'de> for Buttons {
    fn deserialize<D: serde::Deserializer<'de>>(from: D) -> std::result::Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Kept {
            Several(Vec<Button>),
            One(Box<Button>),
        }
        Ok(match Kept::deserialize(from)? {
            Kept::Several(all) if all.is_empty() => Buttons::one(Button::usual()),
            Kept::Several(all) => Buttons(all),
            Kept::One(one) => Buttons::one(*one),
        })
    }
}

impl Button {
    /// What one with nothing said does: its row, opened in the drawer.
    pub fn usual() -> Button {
        Button { open: "row".into(), within: "drawer".into(), ..Button::default() }
    }

    /// What pressing `field` does: as its first button says, else the usual.
    pub fn of(field: &Field) -> Button {
        Button::nth(field, 1).unwrap_or_else(Button::usual)
    }

    /// What pressing the `which`th button of `field` does, counted from 1:
    /// the first is the usual where nothing is said; none where it has
    /// fewer.
    pub fn nth(field: &Field, which: usize) -> Option<Button> {
        match &field.button {
            Some(all) => all.nth(which).cloned(),
            None => (which == 1).then(Button::usual),
        }
    }

    /// The words on it, for the column `field`.
    pub fn called(&self, field: &Field) -> String {
        if self.label.is_empty() { heading(field) } else { self.label.clone() }
    }
}

fn wrong(name: &str, what: String) -> Error {
    Error::invalid(format!("the button `{name}` {what}"))
}

/// What a press of the button `name` of a table whose fields are `fields`
/// does, as `said` writes it, checked; nothing said is the usual.
pub fn read(name: &str, said: &Value, fields: &[Field]) -> Result<Button> {
    let said: Map<String, Value> = match said {
        Value::Null => return Ok(Button::usual()),
        Value::Object(said) => said.clone(),
        _ => return Err(wrong(name, "says what a press does as a mapping: `{open: row}`, `{do: …}`".into())),
    };
    if let Some(other) = said.keys().find(|key| !KEYS.contains(&key.as_str())) {
        return Err(wrong(
            name,
            format!("says `{other}`, which a button does not: it says {}", KEYS.join(", ")),
        ));
    }
    let words = |key: &str| said.get(key).map(kernel::text::display).unwrap_or_default().trim().to_string();
    let label = match words("label") {
        empty if empty.is_empty() => empty,
        label => kernel::added::label(&label)?,
    };
    let does = match said.get("do").filter(|step| !step.is_null()) {
        None => None,
        Some(step) => Some(stepped(name, step, fields)?),
    };
    let open = match (words("open"), &does) {
        (open, Some(_)) if !open.is_empty() => {
            return Err(wrong(name, "says both what it opens and what it does: a press does one".into()));
        }
        (_, Some(_)) => String::new(),
        (open, None) if open.is_empty() => "row".to_string(),
        (open, None) if OPENS.contains(&open.as_str()) => open,
        (open, None) => {
            return Err(wrong(name, format!("opens `{open}`, which is none of: {}", OPENS.join(", "))));
        }
    };
    let field = match open.as_str() {
        "file" | "record" => column(name, &open, &words("field"), fields)?,
        _ => String::new(),
    };
    let link = match open.as_str() {
        "link" => linked(name, &words("link"))?,
        _ => String::new(),
    };
    let within = match (words("in"), open.as_str()) {
        (_, "") => String::new(),
        (within, "link") if within == "drawer" => {
            return Err(wrong(
                name,
                "opens a web page in the drawer, which shows only what is the factory's: say `new` or `same`"
                    .into(),
            ));
        }
        (within, "link") if within.is_empty() => "new".into(),
        (within, _) if within.is_empty() => "drawer".into(),
        (within, _) if WHERE.contains(&within.as_str()) => within,
        (within, _) => {
            return Err(wrong(name, format!("opens `in: {within}`, which is none of: {}", WHERE.join(", "))));
        }
    };
    let icon = match words("icon") {
        empty if empty.is_empty() => empty,
        icon => crate::icons::name(&icon)
            .map_err(|err| wrong(name, format!("says `icon`, and {}", err.message)))?,
    };
    let shows = match words("shows") {
        shows if shows.is_empty() || shows == "words" => String::new(),
        shows if !SHOWS.contains(&shows.as_str()) => {
            return Err(wrong(name, format!("shows `{shows}`, which is none of: {}", SHOWS.join(", "))));
        }
        _ if icon.is_empty() => {
            return Err(wrong(
                name,
                "is drawn with its icon, and says none: say `icon`, as in `icon: refresh-cw`".into(),
            ));
        }
        shows => shows,
    };
    let face = match said.get("face").filter(|face| !face.is_null()) {
        None => None,
        Some(face) => Some(faced(name, face, fields)?),
    };
    Ok(Button { label, open, field, link, within, does, icon, shows, face })
}

/// The other face a button says, checked: a column of the row that holds
/// words, the things it says that show it, and its own words.
fn faced(name: &str, said: &Value, fields: &[Field]) -> Result<Face> {
    let shape = || {
        wrong(
            name,
            "says `face` as a mapping of the column it goes by, what that says to show it and its words: \
             `{field: state, is: [paused], label: Resume, icon: play}`"
                .into(),
        )
    };
    let Value::Object(face) = said else { return Err(shape()) };
    if let Some(other) = face.keys().find(|key| !["field", "is", "label", "icon"].contains(&key.as_str())) {
        return Err(wrong(
            name,
            format!("says `{other}` of its face, which a face does not: it says field, is, label, icon"),
        ));
    }
    let words = |key: &str| face.get(key).map(kernel::text::display).unwrap_or_default().trim().to_string();
    let said_field = words("field");
    let field = match fields
        .iter()
        .find(|one| one.name == said_field || heading(one).eq_ignore_ascii_case(&said_field))
    {
        Some(one) if one.kind != KIND => one.name.clone(),
        _ => {
            let offered: Vec<&str> =
                fields.iter().filter(|one| one.kind != KIND).map(|one| one.name.as_str()).collect();
            return Err(wrong(
                name,
                format!(
                    "shows its face by `{said_field}`, which is no column of the row; there are: {}",
                    offered.join(", ")
                ),
            ));
        }
    };
    let is: Vec<String> = match face.get("is") {
        Some(Value::Array(all)) => all
            .iter()
            .map(|one| kernel::text::display(one).trim().to_string())
            .filter(|one| !one.is_empty())
            .collect(),
        Some(Value::String(one)) if !one.trim().is_empty() => vec![one.trim().to_string()],
        _ => Vec::new(),
    };
    if is.is_empty() {
        return Err(shape());
    }
    let label = match words("label") {
        empty if empty.is_empty() => return Err(shape()),
        label => kernel::added::label(&label)?,
    };
    let icon = match words("icon") {
        empty if empty.is_empty() => empty,
        icon => crate::icons::name(&icon)
            .map_err(|err| wrong(name, format!("says `icon` of its face, and {}", err.message)))?,
    };
    Ok(Face { field, is, label, icon })
}

/// What the presses of the column `name` do, as `said` writes them: one
/// button as a mapping (nothing said being the usual), or several as a
/// list of them, each checked as one is and each with its own words.
pub fn read_all(name: &str, said: &Value, fields: &[Field]) -> Result<Buttons> {
    let Value::Array(all) = said else {
        return read(name, said, fields).map(Buttons::one);
    };
    if all.is_empty() || all.len() > MOST {
        return Err(wrong(
            name,
            format!("says a list of from 1 to {MOST} buttons, and it says {}", all.len()),
        ));
    }
    let mut read_each = Vec::with_capacity(all.len());
    for (at, one) in all.iter().enumerate() {
        let button = read(name, one, fields)?;
        // Several side by side are told apart by their words, which an icon alone has as its name.
        if all.len() > 1 && button.label.is_empty() {
            return Err(wrong(
                name,
                format!(
                    "has several buttons, and its button {} says no words (`label`): each says its own",
                    at + 1
                ),
            ));
        }
        read_each.push(button);
    }
    Ok(Buttons(read_each))
}

/// The column `said` that a button opening `open` goes by: words that say
/// where a file is, or what names rows or pages.
fn column(name: &str, open: &str, said: &str, fields: &[Field]) -> Result<String> {
    let fits = |field: &&Field| match open {
        "file" => field.kind == "text",
        _ => field.kind == "record" || field.kind == "records",
    };
    let what = if open == "file" { "words (a `text`) that say where a file is" } else { "a relation" };
    match fields.iter().find(|field| field.name == said || heading(field).eq_ignore_ascii_case(said)) {
        Some(field) if fits(&field) => Ok(field.name.clone()),
        Some(field) => Err(wrong(name, format!("opens what `{}` says, which is not {what}", field.name))),
        None => {
            let offered: Vec<String> = fields.iter().filter(fits).map(|field| field.name.clone()).collect();
            Err(wrong(
                name,
                format!(
                    "opens what a column says, and `field` names no such column ({what}); there are: {}",
                    offered.join(", ")
                ),
            ))
        }
    }
}

/// A web address a button opens, before the row's cells are put in it.
fn linked(name: &str, said: &str) -> Result<String> {
    let web = said.starts_with("https://") || said.starts_with("http://");
    if !web || said.len() > LONGEST_LINK || said.chars().any(char::is_whitespace) {
        return Err(wrong(
            name,
            format!(
                "opens a web address, `link`: one that begins `https://` or `http://`, with no spaces and {LONGEST_LINK} \
                 letters at most, the row's columns put in by their headings in braces"
            ),
        ));
    }
    Ok(said.to_string())
}

/// One thing a button does, as an automation's Then says it, checked as
/// one is, and of the columns there are.
fn stepped(name: &str, said: &Value, fields: &[Field]) -> Result<Step> {
    let one =
        automations::steps(&Value::Array(vec![said.clone()]).to_string()).map_err(|why| wrong(name, why))?;
    let step = one.into_iter().next().unwrap_or(Step::Set { field: String::new(), to: Value::Null });
    if let Step::Set { field, .. } = &step
        && !fields.iter().any(|one| &one.name == field && one.kind != KIND && !one.quiet)
    {
        return Err(wrong(name, format!("sets `{field}`, which is no column of the table it may set")));
    }
    Ok(step)
}

/// What the field `name` of the kind `kind` is said to do when pressed,
/// as it is added (`said`, else what the column it is a copy of, `like`,
/// does): of a button, what a press does; of any other, nothing, and it
/// says nothing of a press.
pub fn given(
    name: &str,
    kind: &str,
    said: Option<&Value>,
    like: Option<&Field>,
    fields: &[Field],
) -> Result<Option<Buttons>> {
    match (kind == KIND, said) {
        (false, Some(said)) if !said.is_null() => {
            Err(Error::invalid(format!("`{name}` is a `{kind}`, and only a button says what a press does")))
        }
        (false, _) => Ok(None),
        (true, Some(said)) => read_all(name, said, fields).map(Some),
        (true, None) => Ok(Some(
            like.and_then(|like| like.button.clone()).unwrap_or_else(|| Buttons::one(Button::usual())),
        )),
    }
}

/// The fields `read` as a table declares them, each button column with
/// what a press of each of its buttons does checked against the rest; why
/// not, where one is not.
pub fn declared(fields: &mut [Field], said: &[(String, Value)]) -> Result<()> {
    let all = fields.to_vec();
    for field in fields.iter_mut() {
        let one = said.iter().find(|(name, _)| *name == field.name).map(|(_, said)| said);
        field.button = given(&field.name, &field.kind, one, None, &all)?;
    }
    Ok(())
}
