//! What a factory is given, or offered, of its workspace as it starts.
//!
//! - A new factory (whose owner the start made) is given it.
//! - One a start left being given is given the rest.
//! - One from before, with an owner and neither given nor offered it, is
//!   offered it once: a line in its owner's inbox, and in Settings, until
//!   somebody says yes or no. Nothing is given unasked, and no is kept.
//! - One that has it has its parts brought to what this program ships
//!   ([`crate::upgraded`]).

use kernel::{Error, Principal, Result};
use serde_json::{Value, json};

use crate::{Shaped, Standing, given, settled, upgraded};

/// What a start does of the workspace, `made` the account of an owner the
/// start made, where it made one.
pub async fn take_up(shaped: &Shaped, made: Option<&str>) {
    if !shaped.gives() {
        return;
    }
    let state = shaped.state();
    match state.workspace {
        Standing::Given => {
            upgraded::take_up(shaped).await;
        }
        Standing::Giving => {
            if let Some((account, holds)) = shaped.owner().await {
                let _ = given::give(shaped, &holds, &account, None).await;
            }
        }
        Standing::None => match made {
            Some(account) => {
                if let Ok(account) = shaped.studio().identity.account(account).await {
                    let holds = shaped.studio().identity.principal_of(&account);
                    let _ = given::give(shaped, &holds, &account.id, None).await;
                }
            }
            None => offer(shaped).await,
        },
        Standing::Offered | Standing::Declined => {}
    }
}

/// Offers a factory from before its workspace, once, where it has an owner.
async fn offer(shaped: &Shaped) {
    let Some((account, _)) = shaped.owner().await else { return };
    let to = format!("user:{account}");
    let kept = account.clone();
    let offered = shaped
        .keep(
            move |state| (state.workspace, state.by) = (Standing::Offered, Some(kept)),
            Some(("part.offered", json!({ "to": to }))),
        )
        .await;
    if offered.is_err() {
        return;
    }
    let product = brand::DISPLAY;
    // Which projects it would make, and one of the factory's it could take as the internal one instead (card 633).
    let makes = given::would_make(shaped).await;
    let names: Vec<&str> =
        [&makes["application"], &makes["internal"]].into_iter().filter_map(Value::as_str).collect();
    let mut making = match names.as_slice() {
        [] => String::new(),
        names => format!(" It makes the projects {}.", names.join(" and ")),
    };
    if let Some(like) = makes["internal_like"].get(0).and_then(Value::as_str) {
        making.push_str(&format!(" `{like}` can be its internal project in place of a new one."));
    }
    let telling = talk::telling::Telling {
        to: vec![to],
        says: format!(
            "Set up the {product} workspace? It holds the parts this factory runs (its blueprints, the words its \
             agents are told, its packages, its themes and its settings) as files you can change, kept across \
             upgrades, and a project for your own notes.{making} Say yes or no in Settings, or `{} part set-up` \
             (or `decline`).",
            brand::CLI
        ),
        why: "offered".to_string(),
        about: String::new(),
        place: "settings".to_string(),
        said_by: "once the workspace offered".to_string(),
        parts: Vec::new(),
        agent: String::new(),
        notice: None,
        kind: "workspace.offered".into(),
    };
    let _ = shaped.studio().channels.tell(&Principal::system(), telling).await;
}

/// Says yes or no to the workspace offered, as `by`: what came of it.
/// Yes may take a project of the factory's, by its id, as the internal
/// project in place of making one (`internal`).
pub async fn answer(shaped: &Shaped, yes: bool, internal: Option<&str>, by: &Principal) -> Result<Value> {
    by.require(settled::MANAGE)?;
    let state = shaped.state();
    if state.workspace == Standing::Given {
        return Err(Error::conflict(format!("this factory has its {} workspace already", brand::DISPLAY)));
    }
    if let Some(internal) = internal {
        if !yes {
            return Err(Error::invalid(
                "a project is taken as the internal one only where the workspace is set up",
            ));
        }
        let studio = shaped.studio();
        if studio.projects.dir_of(internal).is_none() {
            return Err(Error::not_found(format!(
                "there is no project `{internal}` to take as the internal one; `{} project list` lists them",
                brand::CLI
            )));
        }
        if state.application.as_deref() == Some(internal) {
            return Err(Error::invalid(format!(
                "`{internal}` is the application project, and cannot be the internal one too"
            )));
        }
    }
    if yes {
        let account = by.id.clone();
        let account =
            shaped.studio().identity.account(&account).await.map(|account| account.id).unwrap_or(account);
        return given::give(shaped, by, &account, internal).await;
    }
    let said = json!({ "by": by.actor() });
    shaped.keep(|state| state.workspace = Standing::Declined, Some(("part.declined", said.clone()))).await?;
    Ok(said)
}
