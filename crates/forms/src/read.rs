//! Reading a form (card 926, F5): what a sender is shown of it, and nothing else of its table. Answered to whoever
//! the form would let send, by the code a send lets them in by (`let_in`), and every miss is the one sentence a send
//! tells (`not_here`). Whoever may change the table is also told why the form cannot be sent, where it cannot: what
//! its check says (`broken`), or that whoever let its senders in may no longer change the table (`lapsed`). A
//! sender is told neither.

use kernel::{Principal, Result};
use serde_json::{Value, json};
use studio::Studio;

use crate::{granted, let_in, limited, not_here};

/// The form `id` of `project`'s `table` as `who` may read it: its project, table and id; its title, lead and thanks;
/// each question with its field's kind (its help, where the form says none, what the column is for), and for a
/// choice what can be chosen and what each option says of itself; its limit, and the sends `who` has left
/// where it is each person's.
pub async fn read(
    studio: &Studio,
    (project, table, id): (&str, &str, &str),
    who: &Principal,
) -> Result<Value> {
    let (table, form, changes) = let_in(studio, (project, table, id), who).await?;
    let broken = form.check(&table).err().map(|why| why.message);
    if broken.is_some() && !changes {
        return Err(not_here(id));
    }
    let questions: Vec<Value> = form
        .questions
        .iter()
        .filter_map(|question| {
            let field = table.fields.iter().find(|field| field.name == question.field)?;
            // Where the form says no help of its own, what the column is for (card 999).
            let help = match question.help.trim() {
                "" => typed::described::description(field).unwrap_or_default(),
                _ => question.help.as_str(),
            };
            let mut said = json!({
                "field": question.field, "ask": question.ask, "help": help,
                "required": question.required, "kind": field.kind,
            });
            // A choice's options alone: `of` names another table only for a field of rows, which no form asks.
            if field.kind == "choice" {
                said["of"] = json!(field.of);
                // And what each says of itself beside its word, where anything does.
                let each = |of: for<'a> fn(&'a typed::Field, &str) -> Option<&'a str>| -> serde_json::Map<String, Value> {
                    field.of.iter().filter_map(|option| Some((option.clone(), json!(of(field, option)?)))).collect()
                };
                for (key, words) in [("labels", each(typed::described::label_of)), ("descriptions", each(typed::described::of_option))] {
                    if !words.is_empty() {
                        said[key] = Value::Object(words);
                    }
                }
            }
            Some(said)
        })
        .collect();
    let mut answer = json!({
        "project": table.project, "table": table.name, "form": id,
        "title": form.title, "lead": form.lead, "thanks": form.thanks,
        "questions": questions, "limit": form.limit,
    });
    if let Some(limit) = &form.limit {
        let journal = studio.collections.journal_of(&table.project);
        let of = (table.project.clone(), table.name.clone(), id.to_string());
        if let Some(left) = limited::left(&journal, of, (who.actor(), limit), journal.now_ms()).await? {
            answer["left"] = json!(left);
        }
    }
    if changes {
        if let Some(why) = broken {
            answer["broken"] = json!(why);
        }
        if !form.senders.is_empty() && !granted(studio, &table, &form).await {
            answer["lapsed"] = json!(true);
        }
    }
    Ok(answer)
}

/// The form `id` of `project`, found by its id among the project's tables (a form's id is its project's alone, C2),
/// and read as [`read`] reads it: what a page's form block asks, which names the form and never its table.
pub async fn read_in(studio: &Studio, (project, id): (&str, &str), who: &Principal) -> Result<Value> {
    let tables = studio.collections.list(Some(project)).await.map_err(|_| not_here(id))?;
    let Some(table) = tables.iter().find(|table| typed::forms::shared(table, id).is_some()) else {
        return Err(not_here(id));
    };
    read(studio, (project, &table.name, id), who).await
}
