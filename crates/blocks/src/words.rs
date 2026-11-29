//! `text.put`: a text put together from parts, as a behaviour asks it.
//!
//! What the parts come to is a function of the parts and of the files
//! they name ([`crate::parts`]). What is asked of the runner is finding
//! each file among the words that ship, those a behaviour of somebody's
//! own was loaded with, or the project's own (`conductor::words`), before
//! the parts are put together.

use crate::parts::{ACTION, FOLDER, Files, links, own_as, own_key, owned, put};
use behaviour::{ActionSpec, ValueType};
use conductor::{ActionError, ActionResult, Registry};
use kernel::BoxFut;
use serde_json::{Value, json};

/// Adds `text.put`, which is [`put`] for a behaviour.
pub fn register(registry: &mut Registry) {
    let spec = ActionSpec::new(ACTION, "Put a text together from parts, each said only where it is to be.")
        .deciding()
        .required(
            "parts",
            ValueType::List,
            "what is said, in order: words; or `{ say: ... }` (words, or parts of its own) or `{ from: <file>, \
             with: { ... } }` (a file of `prompts/` beside the blueprint, and what fills its blanks) or `{ own: \
             <file> }` (a file of the `prompts/` of the project's own words in the factory's place for it), with \
             `if: ...` beside it where it is only sometimes said, and `else: ...` for what is said where it is \
             not",
        )
        .arg("otherwise", ValueType::String, "what it comes to where the parts say nothing but space")
        .output("text", "the parts that were said, put together")
        .output("said", "whether any of them said anything")
        .idempotent();
    registry.add_fn(spec, |cx, args| -> BoxFut<'static, ActionResult> {
        Box::pin(async move {
            let parts = args.get("parts").unwrap_or(&Value::Null);
            // Each file that is said is one of the words that ship beside
            // what decided this, found by its name there, and never by a
            // path put together here.
            let mut files = Files::new();
            for from in links(parts).map_err(ActionError::new)? {
                let name = conductor::words::linked_as(cx.behaviour(), &from);
                // A way of a comparison may have given what started this
                // other words for the file (`conductor::comparing`).
                if let Some(instead) = cx.engine().read_instead(cx.instance(), &name).await {
                    files.insert(from, instead);
                    continue;
                }
                // Or one handed with a behaviour of somebody's own as it
                // was loaded, held to its version.
                let found =
                    cx.engine().shipped_words(&name).or_else(|| cx.engine().words_beside(cx.behaviour(), &from));
                let Some(found) = found else {
                    return Err(ActionError::new(format!(
                        "`{from}` is named and is not there: it is a file of `{FOLDER}/` beside `{}`, and was \
                         looked for as `{name}` among the words that ship and those it was loaded with",
                        cx.behaviour(),
                    )));
                };
                files.insert(from, found);
            }
            // A file of the project's own (`own:`): what a row names,
            // written for the project in the factory's place for its own.
            for own in owned(parts).map_err(ActionError::new)? {
                let name = own_as(&own);
                // A way of a comparison may read other words in place of these too.
                if let Some(instead) = cx.engine().read_instead(cx.instance(), &name).await {
                    files.insert(own_key(&own), instead);
                    continue;
                }
                let found = cx.project().and_then(|project| cx.engine().own_words(project, &name));
                let Some(text) = found else {
                    let whose = cx.project().map_or("no project".to_string(), |project| format!("`{project}`"));
                    return Err(ActionError::new(format!(
                        "`{own}` is named as a file of the project's own `{FOLDER}/`, and {whose} has none: it is \
                         written as `@blueprints/{name}` among the project's files"
                    )));
                };
                files.insert(own_key(&own), text);
            }
            let otherwise = args.get("otherwise").and_then(Value::as_str);
            let put = put(parts, otherwise, &files).map_err(ActionError::new)?;
            Ok(json!({ "text": put.text, "said": put.said }))
        })
    });
}
