//! A pipeline that keeps a table to the rows of its last days (card 887, the owner's word of 2026-12-03: "the delete
//! after 30 days is essentially another pipeline process"): a contract that says `[retain]` in place of where rows come
//! from and what each field is made of. Its table, how many days, what a row is aged by (a date field of the table, or
//! when each row was made), when a round keeps it (`every 6h`, `at 03:00 Europe/Zagreb`) and whether the rows past it
//! go to the Trash or are let go for good: each a setting of the contract, changed as any contract is.
//!
//! What a round does with them is `settings::retained`; what runs it, `std/retain`.

use serde::{Deserialize, Serialize};

use super::{Contract, Source, Sync, named_well};

/// What becomes of the rows past a retention pipeline's days: to the Trash, or let go for good.
pub const DELETES: [&str; 2] = ["trash", "forever"];

/// What a retention pipeline keeps, and how.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Retain {
    /// The table it keeps, by its name.
    pub table: String,
    /// How many days of rows it keeps.
    pub days: u32,
    /// The date field of the table a row is aged by; empty where a row is aged by when it was made.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub field: String,
    /// When a round keeps the table: `every 6h`, or `at 03:00 Europe/Zagreb`.
    pub when: String,
    /// `trash`, or `forever`.
    pub deletes: String,
}

impl Retain {
    /// The most days a table may be kept to: ten years, as a `[keep]`.
    pub const MOST_DAYS: u32 = super::Keep::MOST_DAYS;

    /// Before when a row was made for it to be past the days at `now`, in ms.
    pub fn made_before(&self, now: i64) -> i64 {
        now - i64::from(self.days) * kernel::trash::DAY_MS
    }

    /// The day a row's date is before for it to be past the days at `now` (`2026-11-12`): the day so many days ago,
    /// as a date field keeps its day, in its first ten letters.
    pub fn dated_before(&self, now: i64) -> String {
        kernel::flags::day_of(self.made_before(now))
    }

    /// Whether the rows past it are let go for good, with no entry in the Trash.
    pub fn forever(&self) -> bool {
        self.deletes == "forever"
    }
}

/// `[retain]` as it is written; what is wrong with how, a sentence each.
pub(super) fn read(value: &toml::Value, wrong: &mut Vec<String>) -> Retain {
    let mut retain = Retain {
        table: String::new(),
        days: 0,
        field: String::new(),
        when: String::new(),
        deletes: "trash".into(),
    };
    let toml::Value::Table(parts) = value else {
        wrong.push("`retain` is a table of its own, written `[retain]` with its parts under it".into());
        return retain;
    };
    let words = |name: &str, value: &toml::Value, wrong: &mut Vec<String>| match value {
        toml::Value::String(text) => text.trim().to_string(),
        _ => {
            wrong.push(format!("`[retain] {name}` is words, written in quotes"));
            String::new()
        }
    };
    let mut said_days = false;
    for (key, value) in parts {
        match key.as_str() {
            "table" => retain.table = words("table", value, wrong),
            "field" => retain.field = words("field", value, wrong),
            "when" => retain.when = words("when", value, wrong),
            "deletes" => retain.deletes = words("deletes", value, wrong),
            "days" => {
                said_days = true;
                match value {
                    toml::Value::Integer(days) => retain.days = u32::try_from(*days).unwrap_or(u32::MAX),
                    _ => wrong.push("`[retain] days` is a whole number of days".into()),
                }
            }
            other => wrong.push(format!(
                "`[retain] {other}` is no part of a retention, which says table, days, field, when and deletes"
            )),
        }
    }
    if !said_days {
        wrong.push("`[retain]` says `days`: how many days of rows the table keeps, `days = 30`".into());
        // Said once: not again as a number out of its range.
        retain.days = 1;
    }
    retain
}

/// What is wrong with a contract that keeps a table, a sentence each: it says its name and `[retain]`, and nothing a
/// pipeline that fills says.
pub(super) fn check(contract: &Contract, retain: &Retain) -> Vec<String> {
    let mut wrong = Vec::new();
    if contract.name.is_empty() {
        wrong.push("`name` is what the pipeline is called: `name = \"Build samples, last 30 days\"`".into());
    } else if contract.name.chars().count() > 80 {
        wrong.push("`name` is 80 characters at most".into());
    }
    if kernel::text::slug(&retain.table).is_empty() {
        wrong.push("`[retain] table` is the table it keeps, by its name: `table = \"build-samples\"`".into());
    }
    if !(1..=Retain::MOST_DAYS).contains(&retain.days) {
        wrong.push(format!(
            "`[retain] days` is how many days of rows the table keeps, from 1 to {}: `days = 30`",
            Retain::MOST_DAYS
        ));
    }
    if !retain.field.is_empty() && !named_well(&retain.field) {
        wrong.push(format!(
            "`[retain] field` is `{}`, which is no name of a field: lowercase letters, digits and `_`, a letter first \
             (or leave it out, and each row is aged by when it was made)",
            retain.field
        ));
    }
    if let Err(why) = crate::when::of_retain(&retain.when) {
        wrong.push(why);
    }
    if !DELETES.contains(&retain.deletes.as_str()) {
        wrong.push(format!(
            "`[retain] deletes` is `trash` (the rows past its days go to the Trash) or `forever` (they are let go for \
             good), and it is `{}`",
            retain.deletes
        ));
    }
    let said: Vec<&str> = [
        ("[source]", contract.source != Source::default()),
        ("[sync]", contract.sync != Sync::default()),
        ("[[fields]]", !contract.fields.is_empty()),
        ("[shape]", contract.shape.is_some()),
        ("[keep]", contract.keep.is_some()),
        ("[[views]]", !contract.views.is_empty()),
    ]
    .into_iter()
    .filter_map(|(part, said)| said.then_some(part))
    .collect();
    if !said.is_empty() {
        wrong.push(format!(
            "a pipeline that keeps a table to its last days says `name` and `[retain]` alone, and this one says {}: \
             take {} out, or write a pipeline that fills a table",
            said.join(", "),
            if said.len() == 1 { "it" } else { "them" }
        ));
    }
    wrong
}

/// `[retain]` written, in one order.
pub(super) fn render(retain: &Retain, out: &mut String) {
    let quoted = |text: &str| serde_json::Value::String(text.to_string()).to_string();
    out.push_str(&format!("\n[retain]\ntable = {}\ndays = {}\n", quoted(&retain.table), retain.days));
    if !retain.field.is_empty() {
        out.push_str(&format!("field = {}\n", quoted(&retain.field)));
    }
    out.push_str(&format!("when = {}\ndeletes = {}\n", quoted(&retain.when), quoted(&retain.deletes)));
}
