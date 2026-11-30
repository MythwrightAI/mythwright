//! A percentage flag of a project (`kernel::flags`) started as a
//! comparison on real work: what it asks for, as a function of the flag
//! and what is said of it alone. It came out of `kernel::flags` with the
//! shapes of a comparison (`shaped`).

use serde_json::{Value, json};

use crate::shaped::{Compare, Counted, Way};

/// A percentage flag started as a comparison on real work: `behaviour`,
/// started for each thing its param `per` names, two ways, `on` for the
/// flag's part of the things and `off` for the rest, each handed its word
/// as the behaviour's param `param`, and counted as `counts` says. What
/// comes of each way is counted and never scored.
pub struct Compared<'a> {
    pub flag: &'a str,
    pub environment: &'a str,
    /// What the flag says there: a whole number from 0 to 100.
    pub percentage: &'a Value,
    pub project: &'a str,
    pub behaviour: &'a str,
    pub per: &'a str,
    pub param: &'a str,
    pub counts: Vec<Counted>,
}

/// What [`Compared`] asks for as a comparison, or why it cannot be one:
/// the flag is no percentage here, or is all or nothing (one way would be
/// given every thing), or what the behaviour is handed is not said.
pub fn compared(asked: Compared<'_>) -> Result<Compare, String> {
    let Some(part) = asked.percentage.as_u64().filter(|part| *part <= 100) else {
        return Err(format!(
            "`{}` says no percentage in {}, and only a percentage is started as a comparison",
            asked.flag, asked.environment
        ));
    };
    if part == 0 || part == 100 {
        return Err(format!(
            "`{}` is {part}% in {}: every thing would go one way, and there would be nothing to put beside it. \
             Give it a part between 1% and 99% first",
            asked.flag, asked.environment
        ));
    }
    for (what, said) in [("blueprint", asked.behaviour), ("per", asked.per), ("param", asked.param)] {
        if said.trim().is_empty() {
            return Err(format!(
                "a flag started as a comparison says `{what}`: the blueprint started for each thing (`blueprint`), \
                 its param that says which thing (`per`) and its param handed `on` or `off` (`param`)"
            ));
        }
    }
    let way = |name: &str, share: u64| {
        let mut with = kernel::Fields::new();
        with.insert(asked.param.to_string(), json!(name));
        serde_json::from_value::<Way>(json!({ "name": name, "share": share, "with": with }))
            .map_err(|wrong| wrong.to_string())
    };
    Ok(Compare {
        name: format!("flag-{}-{}", kernel::flags::key(asked.flag), asked.environment),
        project: Some(asked.project.to_string()),
        of: asked.behaviour.to_string(),
        per: Some(asked.per.to_string()),
        also: Vec::new(),
        also_per: None,
        ways: vec![way("on", part)?, way("off", 100 - part)?],
        counts: asked.counts,
        asked: false,
        rule: None,
    })
}
