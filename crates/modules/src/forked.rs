//! What a person starts from to make a behaviour that ships their own.
//!
//! A behaviour that ships as JavaScript is its own starting point: its
//! text is handed out whole, to be copied, changed and loaded under the
//! same name for a project (`mw behaviour show <name> --source`). One that
//! ships in Rust has no JavaScript to copy, and none is kept beside it:
//! a copy held equal to the Rust by hand would be a second program to keep
//! in step, and one that drifted would be a fork that does not do what it
//! seems to. What is handed out for it is what it says of itself, exactly
//! (what it takes, hears, may do, holds and ends with, read from the
//! program that runs it, so it never drifts), as the start of a file whose
//! `next` is the person's to write from its interface and cases. A
//! behaviour written from it is started, heard and called exactly as the
//! one that ships is, so whatever starts it cannot tell.

use behaviour::Meta;
use serde_json::Value;

/// The text a behaviour of somebody's own is begun from where `meta` is
/// what a behaviour that ships in Rust says of itself: its meta whole, but
/// for its version (a text's own is its hash) and its cases (which are
/// the program's suite), and a `next` that says it is not written yet.
/// `cli` is what the command line is called.
pub fn start(meta: &Meta, cli: &str) -> String {
    let mut said = serde_json::to_value(meta).unwrap_or(Value::Null);
    if let Some(fields) = said.as_object_mut() {
        fields.remove("version");
        fields.remove("cases");
        // What says nothing is left out, so that what is left is what it says.
        fields.retain(|_, value| !empty(value));
        // A setting's default stays as it is, an empty one too: one with none must be said.
        for setting in fields.get_mut("takes").and_then(Value::as_array_mut).into_iter().flatten() {
            if let Some(setting) = setting.as_object_mut() {
                setting.retain(|key, value| key == "default" && !value.is_null() || !empty(value));
            }
        }
        for heard in fields.get_mut("hears").and_then(Value::as_array_mut).into_iter().flatten() {
            if let Some(heard) = heard.as_object_mut() {
                heard.retain(|_, value| !empty(value));
            }
        }
    }
    let meta_text = serde_json::to_string_pretty(&said).unwrap_or_default();
    let name = &meta.name;
    let version = &meta.version;
    format!(
        "// `{name}` ships written in Rust, at version {version}, so there is no JavaScript of it to copy.\n\
         // What is below is what it says of itself, exactly as the program that runs it says it: what it\n\
         // takes, what it hears, what it may decide and hold, and what it ends with. A blueprint written\n\
         // from it is started, heard and called as the one that ships is, so whatever starts it cannot\n\
         // tell them apart.\n\
         //\n\
         // `next` is yours to write. Keep each decision's key, and each agent's asking word, as the one\n\
         // that ships has them where work in hand must be found again after a stop; and end with what\n\
         // whatever calls it reads of what it said. To set your answers beside the one that ships, ask\n\
         // it with the same view: `{cli} blueprint try {name} --view view.json`, and see its cases with\n\
         // `{cli} blueprint cases {name}`. Its runs show what it decided, a step a decision (`{cli} run <id>`).\n\
         // Blueprints that ship as JavaScript are models to read: `std/told` stands and hears, as a stage\n\
         // does; `std/proposal-round` is started for a piece of work and asks an agent, as a round does\n\
         // (`{cli} blueprint show std/told --source`).\n\
         //\n\
         // Loaded for one project, it is what begins there under `{name}` from then on, and every other\n\
         // project goes on with the one that ships:\n\
         //   {cli} blueprint load {name} this.js --project <project>\n\
         // and `{cli} blueprint remove {name} --project <project>` gives the project the one that ships back.\n\
         \n\
         var meta = {meta_text};\n\
         \n\
         function next(view) {{\n  \
           throw new Error(\"this `{name}` of your own is not written yet\");\n\
         }}\n"
    )
}

fn empty(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::Bool(on) => !on,
        Value::Array(all) => all.is_empty(),
        Value::Object(all) => all.is_empty(),
        Value::String(text) => text.is_empty(),
        Value::Number(_) => false,
    }
}
