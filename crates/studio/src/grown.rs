//! A table given the fields what declares it now says and it lacks.
//!
//! A table keeps the fields it was declared with. A project made by an
//! earlier version keeps its fleet's tables as that version declared
//! them, and a field the behaviour has declared since is not there: a
//! row naming it is refused, though the behaviour that reads the row
//! now goes by it. Declaring the table again (`collection.ensure`) would
//! add it, and would also say again everything else the table is, over
//! what a person may have made of it. Growing it does only the first
//! part: each field it lacks by name is added, with what the declaration
//! says of it (its kind, what it offers, what writing it takes), and
//! nothing that is there is changed or taken away: not a row, not a
//! value, not a view, not a field a person added or retyped or called
//! something else. A field of a name the table has already, whoever made
//! it, is left as it is, but for one thing: a list of words its
//! declaration now says names records (a card's `after`, once words
//! and now the cards it waits on; and words of one, a card's `part_of`,
//! once a feature's id and now the card it is part of) is made to name
//! them where every word
//! its rows hold is the id of one, so that what was written goes on
//! meaning what it meant and is followed to what it names. Nothing a
//! row holds is changed for that. So too words now declared a date (a
//! merge train's Landed, filled by a pipeline whose contract came to say
//! so, card 1093) are made one where every row's words are a date, as
//! said again since; otherwise they stay words, and that is said.
//!
//! It is given the same way the words its history is said in that its
//! declaration now has and it lacks, each by the event (or the field of
//! one, `board.item.updated.after.added`) it is the words of: a rule the
//! table holds already, whoever wrote it, is left as it is, so that what
//! somebody made of a table's words stands. A rule given speaks for what
//! happens from then on; a line already written keeps its words.
//!
//! The fields, the rules, what is said of them (`collection.grown`) and a note that
//! is owed to whoever reads the project ([`OWED`]) are one write of the
//! journal that keeps the table: stopped anywhere, all three are kept or
//! none is, and a table that lacks nothing is no write and says nothing.

use journal::optional;
use kernel::{Principal, Result, Source};
use rusqlite::params;
use serde_json::{Value, json};

use crate::collections::{Collections, Field, Spec};
use crate::history::{Rule, rules};

/// What is owed to be said of a table that was grown, by project and
/// table (`<project>/<table>`), kept in the journal that keeps the
/// table with the write that grew it: whoever says it where the project
/// reports takes it away once said.
pub const OWED: &str = "collection.grown.owed";

/// The key [`OWED`] keeps a table under.
pub fn owed_key(project: &str, name: &str) -> String {
    format!("{project}/{name}")
}

/// What a table was given as the daemon started ([`Collections::grow`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Grown {
    /// The fields it had none of, by name.
    pub given: Vec<String>,
    /// The lists of words it kept that are now declared to name records,
    /// and were made to, by name.
    pub retyped: Vec<String>,
    /// The rules of its history it had none of, by the event each is of.
    pub worded: Vec<String>,
    /// Each such list left a list, because of what its rows hold or of
    /// what it is to name, by name, with why, for whoever reads the project.
    pub kept: Vec<(String, String)>,
}

impl Collections {
    /// Gives `project`'s table `name` each field of `declared` (the
    /// fields as `collection.ensure` takes them, and its history) that it
    /// has none of that name, and each rule of that history it has none
    /// of for that event: the names of those it was given, none where it
    /// lacked nothing or there is no such table. `declared` may be nothing,
    /// for a table given only the rules of its history it lacks, even
    /// where it keeps none yet. `by` is what declares the
    /// table, as it is said. Each field is read and checked as declaring
    /// it would check it; one the table cannot take refuses the whole.
    ///
    /// A field the table keeps as a list, as what declared it said, that
    /// is now declared to name records of a table (`records`: a card's
    /// `after` and `fixes`, the cards it waits on and fixes) is made to
    /// name them where every word its rows hold of it is written as the id
    /// of one of them: what each row holds is as it was, and is now
    /// followed to what it names. Where a row holds anything else, the
    /// field is left a list, and that is said ([`Grown::kept`]).
    pub async fn grow(
        &self,
        project: &str,
        name: &str,
        declared: (&Value, &Value),
        by: &str,
    ) -> Result<Grown> {
        self.grown(project, name, declared, by, true).await
    }

    /// The same, asked by whoever is told at once what it was given (a
    /// pipeline set again, `settings::fills`): nothing is owed to be said
    /// of it at the next start.
    pub async fn grow_told(&self, project: &str, name: &str, declared: &Value, by: &str) -> Result<Grown> {
        self.grown(project, name, (declared, &Value::Null), by, false).await
    }

    async fn grown(
        &self,
        project: &str,
        name: &str,
        (declared, worded): (&Value, &Value),
        by: &str,
        owed: bool,
    ) -> Result<Grown> {
        let Some(table) = self.find(project, name).await? else { return Ok(Grown::default()) };
        // Nothing declared of its fields asks only for the rules of its history.
        let mut fields = match declared.is_null() {
            true => Vec::new(),
            false => Spec::read(declared, &Value::Null, None)?.fields,
        };
        let worded = rules(worded)?;
        if let Some(model) = crate::models::of(name, table.model.as_deref())? {
            fields = model.hold(name, fields)?;
        }
        // What the row says, and not what it is read as: a model's field
        // the row does not say is there when it is read, with nothing of
        // what its declaration says of it beside its kind.
        let (at, called) = (project.to_string(), name.to_string());
        let written = self.rows(project).db().call(move |connection| said(connection, &at, &called)).await?;
        let Some((written, _, said_so)) = written else { return Ok(Grown::default()) };
        // A table that keeps no history is given none, unless only the
        // rules of its history were asked for, by what knows it is to keep one.
        let unworded: Vec<Rule> = match said_so.is_empty() && !declared.is_null() {
            true => Vec::new(),
            false => lacking_rules(&worded, &said_so),
        };
        let listed = |field: &Field| {
            written.iter().any(|kept| kept.name == field.name && once_words(kept, &field.kind) && !kept.added)
        };
        let mut retyped = Vec::new();
        let mut kept = Vec::new();
        for field in fields.iter().filter(|field| listed(field)) {
            if field.kind == "date" {
                match self.misfit(&table, field).await? {
                    0 => retyped.push(field.clone()),
                    left => kept.push((
                        field.name.clone(),
                        format!(
                            "{left} record(s) hold words that are not a date (as 2026-11-30, or 2026-11-30T18:17+01:00 \
                             with its time): it stays words until they are said again as dates"
                        ),
                    )),
                }
                continue;
            }
            let Some(of) = field.points_at() else { continue };
            if let Err(why) = self.pointing(project, name, std::slice::from_ref(field)).await {
                kept.push((field.name.clone(), why.to_string()));
                continue;
            }
            let unnamed = self.unnamed(&table, &field.name, of).await?;
            match unnamed.as_slice() {
                [] => retyped.push(field.clone()),
                [(record, value), ..] => kept.push((
                    field.name.clone(),
                    format!(
                        "{} record(s) hold what is not the id of a record of `{of}`, as `{record}` holds `{value}`",
                        unnamed.len()
                    ),
                )),
            }
        }
        // A relation it keeps that is now declared to be named back by
        // another field (a card's `after`, by `blocking`) is paired with it.
        let unpaired = |field: &&Field| {
            field.reverse.is_some()
                && written.iter().any(|kept| {
                    kept.name == field.name
                        && kept.kind == field.kind
                        && kept.reverse.is_none()
                        && !kept.added
                })
        };
        let pairing: Vec<Field> = fields.iter().filter(unpaired).cloned().collect();
        // A choice that says no colour, now declared to say some (`typed::hues::uncoloured`).
        let colouring = typed::hues::uncoloured_of(&fields, &written);
        let lacking: Vec<Field> = fields
            .into_iter()
            .filter(|field| !field.added && !written.iter().any(|kept| kept.name == field.name))
            .collect();
        let same = lacking.is_empty() && retyped.is_empty() && unworded.is_empty();
        if same && pairing.is_empty() && colouring.is_empty() {
            return Ok(Grown { kept, ..Grown::default() });
        }
        self.pointing(project, name, &lacking).await?;
        // What a row may hold under a new field's name is of a field that
        // went, and is asked of nobody; a field newly needed is refused
        // over rows that have none, as declaring it would be.
        self.refit(&table, &lacking).await?;
        let indexed = lacking.iter().any(|field| field.indexed);
        let now = self.factory().now_ms();
        let (project_at, name_at, by) = (project.to_string(), name.to_string(), by.to_string());
        let written = self.rows(project).write(move |writing| {
            let transaction = writing.transaction();
            let Some((mut fields, reads, mut history)) = said(transaction, &project_at, &name_at)? else {
                return Ok(Grown::default());
            };
            // As the row is in this write: a rule somebody wrote since it
            // was read above is theirs.
            let worded_now: Vec<Rule> = lacking_rules(&unworded, &history);
            let worded: Vec<String> = worded_now.iter().map(|rule| rule.topic.clone()).collect();
            history.extend(worded_now);
            // As the row is in this write: a column somebody added since
            // it was read above is theirs, and stands, and so does one they
            // made something else meanwhile.
            let given: Vec<Field> = lacking
                .into_iter()
                .filter(|field| !fields.iter().any(|kept| kept.name == field.name))
                .collect();
            let mut retyped_now = Vec::new();
            for declared in retyped {
                let found = fields.iter_mut().find(|kept| kept.name == declared.name);
                if let Some(field) = found.filter(|kept| once_words(kept, &declared.kind) && !kept.added) {
                    field.kind = declared.kind;
                    field.of = declared.of;
                    // What names a record is news of it when it changes,
                    // as its declaration says: words a behaviour kept for
                    // itself were not.
                    field.quiet = declared.quiet;
                    retyped_now.push(declared.name);
                }
            }
            let names: Vec<String> = given.iter().map(|field| field.name.clone()).collect();
            // After what is declared and before what people added, where
            // declaring it again would put them.
            let at = fields.iter().position(|field| field.added).unwrap_or(fields.len());
            fields.splice(at..at, given);
            // Paired only where the two then stand together as a pair: a
            // column somebody made of the reverse's name is left theirs.
            let mut paired = fields.clone();
            let mut newly = Vec::new();
            for declared in &pairing {
                let found = paired.iter_mut().find(|kept| kept.name == declared.name && kept.reverse.is_none());
                if let Some(kept) = found {
                    (kept.reverse, kept.depends) = (declared.reverse.clone(), declared.depends);
                    newly.push((declared.name.clone(), declared.reverse.clone().unwrap_or_default()));
                }
            }
            if !newly.is_empty() && typed::depends::check(&name_at, &paired).is_ok() {
                fields = paired;
            } else {
                newly.clear();
            }
            let coloured = typed::hues::given(&mut fields, &colouring);
            let noted = !(names.is_empty() && retyped_now.is_empty() && worded.is_empty() && newly.is_empty());
            if !noted && coloured.is_empty() {
                return Ok(Grown::default());
            }
            transaction.execute(
                "UPDATE collections SET fields = ?3, updated = ?4, history = ?5 WHERE project = ?1 AND name = ?2",
                params![
                    project_at,
                    name_at,
                    serde_json::to_string(&fields).unwrap_or_default(),
                    now,
                    serde_json::to_string(&history).unwrap_or_default()
                ],
            )?;
            // What each row names in one of a pair it is named back by in the other.
            crate::depended::paired(transaction, (&project_at, &name_at), &newly)?;
            let paired: Vec<&String> = newly.iter().map(|(field, _)| field).collect();
            let said = json!({
                "project": project_at, "name": name_at, "fields": names, "retyped": retyped_now,
                "worded": worded, "paired": paired, "coloured": coloured, "by": by,
            });
            // Of a table kept private it is heard by whoever may read the table.
            let source = Source::default().taking(reads.as_deref());
            writing.say("collection.grown", source, said.clone())?;
            // The colours a choice is drawn in are no news for whoever reads the project.
            if noted && owed {
                writing.keep(OWED, &owed_key(&project_at, &name_at), &said)?;
            }
            Ok(Grown { given: names, retyped: retyped_now, worded, kept: Vec::new() })
        });
        let (mut grown, _) = written.await?;
        if !grown.given.is_empty() || !grown.retyped.is_empty() {
            self.indexes.forget(project, name, None);
            if indexed && let Some(table) = self.find(project, name).await? {
                self.index_declared(&table, &Principal::system()).await?;
            }
        }
        grown.kept = kept;
        Ok(grown)
    }
}

/// Whether `kept` holds words of the kind that a field naming records
/// as `now` was declared before it named them: a list of words of
/// several (`records`, a card's `after`), and words of one (`record`, a
/// card's `part_of`, once the feature it came of); or words that are now
/// declared a date.
fn once_words(kept: &Field, now: &str) -> bool {
    matches!((kept.kind.as_str(), now), ("list", "records") | ("text", "record") | ("text", "date"))
}

/// The rules of `declared` that `held` has none of for the same event.
pub fn lacking_rules(declared: &[Rule], held: &[Rule]) -> Vec<Rule> {
    let holds = |rule: &Rule| held.iter().any(|kept| kept.topic == rule.topic);
    declared.iter().filter(|rule| !holds(rule)).cloned().collect()
}

/// What a table's row says, as it was written: its fields, what reading
/// it takes, and the rules of its history; nothing where there is no
/// such table.
pub(crate) type Said = (Vec<Field>, Option<String>, Vec<Rule>);

/// What a table's row says ([`Said`]).
pub fn said(connection: &rusqlite::Connection, project: &str, name: &str) -> rusqlite::Result<Option<Said>> {
    let read = connection.query_row(
        "SELECT fields, reads, history FROM collections WHERE project = ?1 AND name = ?2",
        [project, name],
        |row| Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?, row.get::<_, String>(2)?)),
    );
    let parsed = |(fields, reads, history): (String, Option<String>, String)| {
        let history = serde_json::from_str(&history).unwrap_or_default();
        (serde_json::from_str(&fields).unwrap_or_default(), reads, history)
    };
    Ok(optional(read)?.map(parsed))
}
