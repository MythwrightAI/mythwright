//! `profile.set`: the variables of the profile, the copy of the factory a
//! behaviour runs in, as a behaviour sets them.
//!
//! What the variables are and what an expression reads of them is the
//! runner's (`runner::profile`), and how they are kept is
//! `environments::factory`: they are the scope every expression is worked
//! out in. This is the one way a
//! behaviour changes them, which is the owner's to use: what it changes
//! is what every behaviour in the factory reads.

use behaviour::{ActionSpec, ValueType};
use kernel::BoxFut;
use runner::{ActionResult, Registry};
use serde_json::{Value, json};

/// Adds `profile.set` to what a behaviour can do.
pub fn register(registry: &mut Registry) {
    let spec = ActionSpec::new(
        "profile.set",
        "Say what is true of this profile, the copy of the factory it runs in, for every blueprint here to read as \
         `profile.vars.<name>`. The whole set is replaced. Not for secrets: the values are shown and kept as they are.",
    )
    .required(
        "vars",
        ValueType::Object,
        "the variables, each a name and a plain value (text, a number, true or false); one left out is no longer set, and `{}` clears them all",
    )
    // What every behaviour in the factory reads, and so what each of them
    // does: the owner's to say, and nobody else's.
    .capability("admin")
    .output("set", "the names that were not set before")
    .output("changed", "the names that have another value than they had")
    .output("removed", "the names that are no longer set")
    .output("names", "every name that is set now")
    .idempotent();
    registry.add_fn(spec, |cx, args| -> BoxFut<'static, ActionResult> {
        Box::pin(async move {
            let vars = args.get("vars").and_then(Value::as_object).cloned().unwrap_or_default();
            let names: Vec<String> = vars.keys().cloned().collect();
            let changes = cx.engine().set_variables(vars, cx.source(), &cx.principal().name).await?;
            Ok(json!({
                "set": changes.set, "changed": changes.changed, "removed": changes.removed, "names": names,
            }))
        })
    });
}

/// Adds `profile.change` to what a behaviour can do: some of the
/// variables changed, the rest left as they are.
pub fn register_change(registry: &mut Registry) {
    let spec = ActionSpec::new(
        "profile.change",
        "Change some of what is true of this profile, the copy of the factory it runs in, and leave the rest as it \
         is: each of `set` given its value, each of `unset` no longer set. Read as `profile.vars.<name>`. Not for \
         secrets: the values are shown and kept as they are.",
    )
    .arg("set", ValueType::Object, "the variables to give a value, each a name and a plain value (text, a number, true or false)")
    .arg("unset", ValueType::List, "the names of variables that are no longer to be set")
    .capability("admin")
    .output("set", "the names that were not set before")
    .output("changed", "the names that have another value than they had")
    .output("removed", "the names that are no longer set")
    .output("names", "every name that is set now")
    .idempotent();
    registry.add_fn(spec, |cx, args| -> BoxFut<'static, ActionResult> {
        Box::pin(async move {
            let set = args.get("set").and_then(Value::as_object).cloned().unwrap_or_default();
            let unset: Vec<String> = args
                .get("unset")
                .and_then(Value::as_array)
                .map(|names| names.iter().filter_map(Value::as_str).map(str::to_string).collect())
                .unwrap_or_default();
            let engine = cx.engine();
            let changes = engine.change_variables(set, &unset, cx.source(), &cx.principal().name).await?;
            let names: Vec<String> = engine.variables().keys().cloned().collect();
            Ok(json!({
                "set": changes.set, "changed": changes.changed, "removed": changes.removed, "names": names,
            }))
        })
    });
}
