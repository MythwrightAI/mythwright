//! What is asked of a project's environments over the API, as plain
//! values: what changing one takes, a variable that is a feature flag's
//! refused, what a body says an agent is handed, what a rule is said as,
//! and the sentences for an environment that is not there and for taking
//! one away. The routes (`deployed`'s `environs.rs`) ask the runner
//! and the project; these came out of them when that crate was at its
//! ceiling.

use kernel::{Error, Principal, Result};
use serde_json::Value;

/// What setting, taking away or marking an environment's secret takes.
pub const SECRETS: &str = "environments:secrets";

/// What changing an environment takes.
pub const CHANGING: &[&str] = &["projects:write", "shell", "secrets:use"];

/// Refuses whoever does not hold what changing an environment takes.
pub fn may_change(who: &Principal) -> Result<()> {
    CHANGING.iter().try_for_each(|scope| who.require(scope))
}

/// Refuses a variable that is a feature flag's (`FLAG_<NAME>`), which is
/// changed as a flag, where a turning on waits for whom the environment's
/// rule names (`deployed`'s `flags.rs`), and never by itself.
pub fn flags_own(var: &str) -> Result<()> {
    match kernel::flags::is_flags(var) {
        false => Ok(()),
        true => Err(Error::conflict(format!(
            "`{var}` is a feature flag's, and is changed as the flag: `{} flag set <project> <flag> <environment> \
             <value>`, or on the project's Environments page",
            brand::CLI
        ))),
    }
}

/// What taking an environment away does, in a sentence.
pub fn removing(name: &str, vars: usize, secrets: usize) -> String {
    let counted = |many: usize, one: &str, more: &str| match many {
        0 => None,
        1 => Some(format!("its one {one}")),
        many => Some(format!("its {many} {more}")),
    };
    let values = match secrets {
        0 => "",
        1 => ", with its value",
        _ => ", with their values",
    };
    let what = match (counted(vars, "variable", "variables"), counted(secrets, "secret", "secrets")) {
        (None, None) => "it has no variables and no secrets".to_string(),
        (Some(one), None) | (None, Some(one)) if vars + secrets == 1 => format!("{one} goes with it{values}"),
        (Some(those), None) | (None, Some(those)) => format!("{those} go with it{values}"),
        (Some(vars), Some(secrets)) => format!("{vars} and {secrets} go with it{values}"),
    };
    format!("The environment `{name}` is taken away for good: {what}. Nothing runs under it.")
}

/// What `agents` of a body says of a variable: whether an agent is handed
/// it, where that is said.
pub fn marked(body: &Value) -> Result<Option<bool>> {
    match body.get("agents") {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Bool(agents)) => Ok(Some(*agents)),
        Some(_) => Err(Error::invalid("`agents` is true or false")),
    }
}

/// What `agents` of a body says: not said, said as nothing (not handed),
/// or a variable.
pub fn handed_as(body: &Value) -> Result<Option<Option<String>>> {
    match body.get("agents") {
        None => Ok(None),
        Some(Value::Null) => Ok(Some(None)),
        Some(Value::String(variable)) => Ok(Some(Some(variable.clone()))),
        Some(_) => Err(Error::invalid(
            "`agents` is the variable an agent is handed the secret as, such as `STRIPE_KEY`, or null for none",
        )),
    }
}

/// What `builder` of a body says: not said, said as nothing (handed to
/// nothing), or the variable the environment's builder hands the secret as.
pub fn built_as(body: &Value) -> Result<Option<Option<String>>> {
    match body.get("builder") {
        None => Ok(None),
        Some(Value::Null) => Ok(Some(None)),
        Some(Value::String(variable)) => Ok(Some(Some(variable.clone()))),
        Some(_) => Err(Error::invalid(
            "`builder` is the variable the environment's builder hands the secret to what it runs as, such as \
             `OTEL_EXPORTER_OTLP_HEADERS`, or null for none",
        )),
    }
}

/// That `project` has no environment called `name`, and what lists those it has.
pub fn missing(project: &str, name: &str) -> Error {
    Error::not_found(format!(
        "`{project}` has no environment called `{name}`. `{} project environment {project}` lists those it has",
        brand::CLI
    ))
}

/// Who approves what goes under an environment, and which branches may be
/// run under it, each where it was said.
pub type Rules = (Option<Vec<String>>, Option<Vec<String>>);

/// What a body says an environment holds to: who approves what goes
/// under it (`approve`) and which branches may be run under it
/// (`branches`), each a list, either or both.
pub fn rules_said(body: &Value) -> Result<Rules> {
    let listed = |key: &str| match body.get(key) {
        None => Ok(None),
        Some(Value::Array(said)) => Ok(Some(
            said.iter().map(|one| one.as_str().unwrap_or_default().trim().to_string()).collect::<Vec<_>>(),
        )),
        Some(_) => Err(Error::invalid(format!("`{key}` is a list, empty for none"))),
    };
    let (said, branches) = (listed("approve")?, listed("branches")?);
    if said.is_none() && branches.is_none() {
        return Err(Error::invalid(
            "say `approve` (a list of people, empty for nobody), `branches` (a list of branches, empty for any), or both",
        ));
    }
    Ok((said, branches))
}
