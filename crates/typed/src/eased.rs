//! A cell whose value says that a person is asked (card 1550, decision
//! 0048): what having fewer people asked takes, apart from what changing the
//! cell does (`eases` of a field, as a declaration writes it:
//! `eases: { from: [spend, publish], to: [], takes: gates:write }`).
//!
//! A guard on a value ([`crate::takes`]) asks who gives it. This asks which
//! way the cell goes: away from a value that has a person asked (`from`), to
//! one that has them asked no more (`to`). The other way, asking more, is
//! whoever may change the row's. So an agent that may write a project's rows
//! may have a person asked where nobody was, and never the other way round,
//! unless a person gave it that.
//!
//! What says such a cell is taken away is the same question: a row that has a
//! person asked, removed, asks them no more. And a table declared again
//! without the guard would leave the cell to anybody, so that takes holding
//! what it took ([`still_eased`]).

use std::sync::OnceLock;

use kernel::{Error, Principal, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::fields::Field;
use crate::takes::Takes;
use crate::{Collection, models};

/// Which way a cell goes that has fewer people asked, and what going it takes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Eases {
    /// The values that have a person asked: from one of these to any that is none of them asks less.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub from: Vec<String>,
    /// The values that have nobody asked: coming to one of these, from anything else, asks less.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub to: Vec<String>,
    pub takes: Takes,
}

impl Eases {
    /// Whether going from `was` to `now`, each as it is written and nothing as an empty word, has fewer people asked.
    pub fn eased(&self, was: &str, now: &str) -> bool {
        let among = |values: &[String], one: &str| values.iter().any(|value| value == one);
        was != now && ((among(&self.from, was) && !among(&self.from, now)) || among(&self.to, now))
    }

    /// Reads it as a declaration writes it, of a choice or a flag: anything freer is written another way and is no
    /// guard.
    pub(crate) fn read(name: &str, kind: &str, of: &[String], said: Option<&Value>) -> Result<Option<Eases>> {
        let Some(said) = said.filter(|said| !said.is_null()) else { return Ok(None) };
        let wrong = |why: &str| {
            Error::invalid(format!(
                "the field `{name}` says `eases`, {why}, as in `eases: {{ to: [false], takes: gates:write }}`"
            ))
        };
        let said = said
            .as_object()
            .ok_or_else(|| wrong("which is the values it goes from or to, and what that takes"))?;
        let values: Vec<String> = match kind {
            "choice" => of.to_vec(),
            "flag" => vec!["true".into(), "false".into()],
            _ => return Err(wrong("which is said of a choice or a flag")),
        };
        let listed = |key: &str| -> Result<Vec<String>> {
            let each = match said.get(key) {
                None | Some(Value::Null) => return Ok(Vec::new()),
                Some(Value::Array(each)) => each,
                Some(_) => return Err(wrong("whose `from` and `to` are lists of its values")),
            };
            let each: Vec<String> = each.iter().map(kernel::text::display).collect();
            match each.iter().find(|one| !values.contains(one)) {
                Some(other) => Err(wrong(&format!("and `{other}` is not one of its values"))),
                None => Ok(each),
            }
        };
        let takes = Takes::read(name, None, said.get("takes"))?;
        let eases = Eases { from: listed("from")?, to: listed("to")?, takes };
        if eases.takes.is_empty() || (eases.from.is_empty() && eases.to.is_empty()) {
            return Err(wrong("which is the values it goes from or to, and what that takes"));
        }
        Ok(Some(eases))
    }
}

/// What `field` of `table` says of it. How a project's work is run says it whatever its table was declared with: a
/// table from before the guard has it too.
pub fn of<'a>(table: &Collection, field: &'a Field) -> Option<&'a Eases> {
    static MODE: OnceLock<Eases> = OnceLock::new();
    if table.model.as_deref() == Some(models::RUN_MODE.name) && field.name == "mode" {
        return Some(MODE.get_or_init(crate::run_mode::eases));
    }
    field.eases.as_ref()
}

/// What `by` is refused giving the cell `field` of `table` the value `now` where it held `was`.
pub fn refusal(
    table: &Collection,
    field: &Field,
    was: Option<&Value>,
    now: &Value,
    by: &Principal,
) -> Option<Error> {
    let eases = of(table, field)?;
    let (was, now) = (was.map(kernel::text::display).unwrap_or_default(), kernel::text::display(now));
    if !eases.eased(&was, &now) {
        return None;
    }
    let to = if now.is_empty() { "cleared".to_string() } else { format!("given `{now}`") };
    let held = if was.is_empty() { String::new() } else { format!(" where it was `{was}`") };
    eases
        .takes
        .refusal(by, &format!("having fewer people asked (`{}` of `{}` {to}{held})", field.name, table.name))
}

/// What `by` is refused taking away a row of `table` that holds `cells`: one that has a person asked.
pub fn removal(table: &Collection, cells: &Map<String, Value>, by: &Principal) -> Option<Error> {
    table.fields.iter().find_map(|field| {
        let eases = of(table, field)?;
        let was = cells.get(&field.name).map(kernel::text::display).unwrap_or_default();
        if !eases.from.contains(&was) {
            return None;
        }
        eases.takes.refusal(
            by,
            &format!(
                "having fewer people asked (a row of `{}` whose `{}` is `{was}` taken away)",
                table.name, field.name
            ),
        )
    })
}

/// Refuses a field declared again as `now` without what `was` had of having fewer people asked, by one who does not
/// hold what that took.
pub(crate) fn still_eased(name: &str, was: &Field, now: Option<&Field>, by: &Principal) -> Result<()> {
    let Some(eases) = &was.eases else { return Ok(()) };
    if now.and_then(|now| now.eases.as_ref()) == Some(eases) {
        return Ok(());
    }
    let doing = format!(
        "declaring `{name}` again so that having fewer people asked by its `{}` takes nothing, or something else,",
        was.name
    );
    eases.takes.refusal(by, &doing).map_or(Ok(()), Err)
}
