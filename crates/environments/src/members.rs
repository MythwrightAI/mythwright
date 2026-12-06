//! Who sees a project's environments: open by default, to whoever may read
//! the project; kept to members once somebody is named, at two levels.
//!
//! - **The page**, the project's environments as a whole: once it names
//!   anybody, only they see the environments at all (the page, the list,
//!   each one), and anybody else is refused with a sentence
//!   ([`page_kept_from`]). Kept beside the environments, by the project
//!   ([`NAMESPACE`]), written with its event as one write ([`say_page`]).
//! - **One environment** (`Environment::members`): once it names anybody,
//!   only they see its variables and secrets and run anything under it;
//!   for anybody else it is not there (refused as missing, left out of
//!   lists), as a kept channel is.
//!
//! Whoever may change environments' secrets (`environments:secrets`, which
//! the factory's owner holds by their role) manages them: they see every
//! one, and say who the members are. Membership only ever keeps something
//! from somebody: a member holds no more than their scopes, so saying who
//! is one is no grant, and asks no elevated access.
//!
//! People and agents are members, by their actors (`user:<account>`,
//! `agent:<name>`). An agent that is not one is handed nothing of the
//! environment and its turn does not start under it; what it applies there
//! is refused (`crate::held::Held::admits`, held where something comes to
//! run under it).

use journal::Journal;
use kernel::{Error, Principal, Result, Source};
use serde_json::{Value, json};

use crate::held::Held;

/// Where who each project's environments are kept to is kept.
pub const NAMESPACE: &str = runs::beside::PROJECT_ENVIRONMENTS_MEMBERS;

/// What managing a project's environments takes: what changing their secrets does.
pub const MANAGES: &str = crate::asked::SECRETS;

/// The most members a list names.
pub const MOST: usize = 200;

/// Words said of a project's environments as a whole, beside an
/// environment's name, which no environment may be called.
pub const RESERVED: &[&str] = &["members"];

/// What the page's members are kept under, of `project`.
pub fn page_key(project: &str) -> String {
    format!("{project}\n")
}

/// Whether `members` let `actor` in: anybody, where they name nobody.
pub fn admits(members: &[String], actor: &str) -> bool {
    members.is_empty() || members.iter().any(|one| one == actor)
}

/// Somebody looking, as membership asks of them.
#[derive(Clone, Debug)]
pub struct Looking {
    pub actor: String,
    /// Whether they manage the project's environments, and so see all.
    pub manages: bool,
    /// Whether they open the project (decision 0012): of one they do not, nothing is seen, whatever else they are.
    pub opened: bool,
}

impl Looking {
    pub fn of(who: &Principal, project: &str) -> Looking {
        Looking { actor: who.actor(), manages: who.can(MANAGES), opened: who.opens(project) }
    }

    /// Whether they see the page, kept to `page`.
    pub fn sees_page(&self, page: &[String]) -> bool {
        self.opened && (self.manages || admits(page, &self.actor))
    }

    /// Whether they see `environment` of a page kept to `page`.
    pub fn sees(&self, page: &[String], environment: &crate::project::Environment) -> bool {
        self.sees_page(page) && (self.manages || admits(&environment.members, &self.actor))
    }
}

/// What is said to somebody the page is kept from.
pub fn page_kept_from(project: &str) -> Error {
    Error::denied(format!(
        "the environments of `{project}` are kept to their members, and you are not one: whoever manages them \
         (who may change their secrets) adds you (`{} project environment {project} members add <you>`)",
        brand::CLI
    ))
}

/// A list of members as it is kept: each an actor (`user:<account>` or
/// `agent:<name>`), once, in the order said; refused otherwise.
pub fn checked(members: &[String]) -> Result<Vec<String>> {
    let mut said: Vec<String> = Vec::new();
    for one in members.iter().map(|one| one.trim()) {
        let shaped = ["user:", "agent:"].iter().any(|kind| {
            one.strip_prefix(kind).is_some_and(|id| !id.is_empty() && !id.contains(char::is_whitespace))
        });
        if !shaped {
            return Err(Error::invalid(format!(
                "`{one}` cannot be a member: a member is a person (`user:<account>`) or an agent (`agent:<name>`)"
            )));
        }
        if !said.iter().any(|was| was == one) {
            said.push(one.to_string());
        }
    }
    if said.len() > MOST {
        return Err(Error::invalid(format!("a list of members names {MOST} at most")));
    }
    Ok(said)
}

/// What a body says of who the members are: the whole list (`members`), or
/// those to add (`add`) and to take out (`remove`), each a list of words
/// ([`named`] reads each), against `now`.
pub fn said(body: &Value, now: &[String], named: impl Fn(&str) -> Result<String>) -> Result<Vec<String>> {
    let listed = |key: &str| -> Result<Option<Vec<String>>> {
        match body.get(key) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::Array(words)) => words
                .iter()
                .map(|word| named(word.as_str().unwrap_or_default().trim()))
                .collect::<Result<_>>()
                .map(Some),
            Some(_) => Err(Error::invalid(format!("`{key}` is a list of people and agents"))),
        }
    };
    let (whole, add, remove) = (listed("members")?, listed("add")?, listed("remove")?);
    if whole.is_none() && add.is_none() && remove.is_none() {
        return Err(Error::invalid(
            "say `members` (everybody it is kept to, an empty list for open), or `add` and `remove`",
        ));
    }
    let mut members = whole.unwrap_or_else(|| now.to_vec());
    members.extend(add.unwrap_or_default());
    let out = remove.unwrap_or_default();
    members.retain(|one| !out.contains(one));
    checked(&members)
}

/// Who somebody named by `word` is, as an actor: an actor as it is written
/// (`user:…`, `agent:…`), an agent by its name, or a person by their id,
/// name or email, of `people` (each `(id, name, email)`) and `agents`.
pub fn named(word: &str, people: &[(String, String, String)], agents: &[String]) -> Result<String> {
    let bare = word.trim_start_matches('@');
    if let Some(agent) =
        bare.strip_prefix("agent:").or_else(|| agents.iter().any(|one| one == bare).then_some(bare))
        && agents.iter().any(|one| one == agent)
    {
        return Ok(format!("agent:{agent}"));
    }
    let person = bare.strip_prefix("user:").unwrap_or(bare);
    let found = people.iter().find(|(id, name, email)| {
        id == person || name.eq_ignore_ascii_case(person) || email.eq_ignore_ascii_case(person)
    });
    match found {
        Some((id, ..)) => Ok(format!("user:{id}")),
        None => Err(Error::not_found(format!(
            "nobody here is `{word}`: a member is a person by their name, email or id, or an agent by its name"
        ))),
    }
}

/// Who `project`'s environments as a whole are kept to, as `journal` keeps it.
pub async fn page_of(journal: &Journal, project: &str) -> Result<Vec<String>> {
    let kept = journal.kv_get(NAMESPACE, &page_key(project)).await?;
    Ok(read(kept.as_ref()))
}

fn read(kept: Option<&Value>) -> Vec<String> {
    let members = kept.and_then(|kept| kept["members"].as_array());
    members
        .map(|members| members.iter().filter_map(Value::as_str).map(str::to_string).collect())
        .unwrap_or_default()
}

/// Says who `project`'s environments as a whole are kept to, by `change`
/// of who they are now, and says so as one write
/// (`project.environment.members`), then holds it. Nothing is written
/// where nothing changed. Gives who they are now.
pub async fn say_page(
    (journal, held): (&Journal, &Held),
    project: &str,
    change: impl FnOnce(&[String]) -> Result<Vec<String>>,
    by: &Principal,
    source: Source,
) -> Result<Vec<String>> {
    let _turn = held.changing().await;
    let was = page_of(journal, project).await?;
    let now = checked(&change(&was)?)?;
    if now == was {
        return Ok(now);
    }
    let at = page_key(project);
    let said = json!({ "project": project, "members": now, "by": by.actor(), "by_name": by.name });
    let kept = json!({ "members": now });
    let write = journal.write(move |writing| {
        match kept["members"].as_array().is_some_and(Vec::is_empty) {
            true => writing.forget(NAMESPACE, &at)?,
            false => writing.keep(NAMESPACE, &at, &kept)?,
        }
        writing.say("project.environment.members", source, said)
    });
    write.await?;
    held.put_page(project, &now);
    Ok(now)
}

/// Holds what a journal keeps of who each project's environments are kept to.
pub fn hold(held: &Held, kept: Vec<(String, Value)>) {
    for (at, kept) in kept {
        if let Some(project) = at.strip_suffix('\n') {
            held.put_page(project, &read(Some(&kept)));
        }
    }
}
