//! An address resolved for whoever asks (design §1, *Resolving an address*): the type's scope asked before anything is
//! looked up, then the thing found and its own check asked, and every refusal after the lookup answered in the words of
//! nothing there, so that what is kept from somebody is never named to them. What it comes to is the thing's type, its
//! address, its group, its name and the client's path that opens its page (`open`): every type has a page today.

use kernel::place::FACTORY;
use kernel::topics::TOPICS;
use kernel::{Error, ErrorKind, Principal, Result};
use serde_json::{Value, json};

use crate::Handles;
use crate::addresses::Address;

/// What an address resolved to.
#[derive(Clone, Debug, PartialEq)]
pub struct Resolved {
    pub address: Address,
    /// The group that answers for it, where it is one's.
    pub group: Option<String>,
    /// What people call it.
    pub name: String,
    /// The client's path that opens its page.
    pub open: String,
}

impl Resolved {
    /// As the route answers it.
    pub fn said(&self) -> Value {
        json!({ "type": self.address.kind(), "address": self.address.to_string(), "group": self.group, "name": self.name, "open": self.open })
    }
}

/// The board's table, read with its own scope.
const BOARD: &str = "board";

/// The words after a group's path that are no table's, which a table so called is opened under `tables/` beside
/// (the classic client's `src/tab.ts`, `UNDER_A_PROJECT`).
const UNDER_A_GROUP: &[&str] = &[
    "board",
    "repo",
    "run",
    "git",
    "environments",
    "insights",
    "pipelines",
    "design",
    "blueprints",
    "tables",
    "analytics",
];

/// One part of a client's path, written so that whatever it holds is one part.
fn part(text: &str) -> String {
    let mut out = String::new();
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'@' | b':' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

/// The path of a group's table, library or mockups.
fn table_path(group: &str, name: &str) -> String {
    if UNDER_A_GROUP.contains(&name) {
        format!("/{}/tables/{}", part(group), part(name))
    } else {
        format!("/{}/{}", part(group), part(name))
    }
}

/// What the type's scope takes, asked before anything is looked up.
fn scope_of(address: &Address) -> &'static str {
    match address {
        Address::Page(_) => "records:read",
        Address::Table { name: table, .. } | Address::Record { table, .. } => {
            if table == BOARD {
                "board:read"
            } else {
                "records:read"
            }
        }
        Address::Channel(_) => "channels:read",
        Address::Repository(_) | Address::Library { .. } | Address::Project(_) | Address::Type(_) => {
            "projects:read"
        }
        Address::Agent(_) => "agents:read",
        Address::Process(_) => "blueprints:read",
    }
}

/// Resolves `address` for `by`: refused for want of the type's scope whether or not it is there, and otherwise found,
/// or answered as nothing there, in the same words whether it is not there or kept from them.
pub async fn resolve(handles: &Handles, address: &Address, by: &Principal) -> Result<Resolved> {
    by.require(scope_of(address))?;
    let nothing = || Error::not_found(format!("there is nothing at `{address}`"));
    match found(handles, address, by).await {
        Ok(Some(resolved)) => Ok(resolved),
        Ok(None) => Err(nothing()),
        // A check's own words name what it refused, and are never handed out; only what could not be asked at all is said.
        Err(err)
            if matches!(
                err.kind,
                ErrorKind::NotFound | ErrorKind::Denied | ErrorKind::Invalid | ErrorKind::Elevate
            ) =>
        {
            Err(nothing())
        }
        Err(err) => Err(err),
    }
}

/// The thing an address names, and its own check asked; nothing where it is not there, or where it is of a project
/// whoever asks does not open (decision 0012, D9).
async fn found(handles: &Handles, address: &Address, by: &Principal) -> Result<Option<Resolved>> {
    let resolved = named(handles, address, by).await?;
    Ok(resolved.filter(|resolved| resolved.group.as_deref().is_none_or(|group| by.opens(group))))
}

/// The thing an address names, and its own check asked.
async fn named(handles: &Handles, address: &Address, by: &Principal) -> Result<Option<Resolved>> {
    let studio = &handles.studio;
    let made = |group: Option<&str>, name: String, open: String| Resolved {
        address: address.clone(),
        group: group.map(str::to_string),
        name,
        open,
    };
    Ok(Some(match address {
        Address::Page(id) => {
            let table = studio.collections.get(FACTORY, TOPICS).await?;
            table.may_read(by)?;
            let Some(record) = studio.collections.record_in(&table, id).await? else { return Ok(None) };
            // A page by its place (decision 0012, D5).
            if !by.opens.row_opened(FACTORY, TOPICS, &record.data) {
                return Ok(None);
            }
            let title = record.data.get("title").and_then(Value::as_str).unwrap_or(&record.id).to_string();
            let group = record.data.get("project").and_then(Value::as_str).filter(|one| !one.is_empty());
            // By its title's words and its number, as the client's bar says it (`kernel::topics::address`).
            let words =
                kernel::topics::address::words(&record.id, &title).unwrap_or_else(|| record.id.clone());
            made(group, title, format!("/page/{}", part(&words)))
        }
        Address::Table { group, name } => {
            let table = studio.collections.get(group, name).await?;
            table.may_read(by)?;
            made(Some(group), name.clone(), table_path(group, name))
        }
        Address::Record { group, table: name, id } => {
            let table = studio.collections.get(group, name).await?;
            table.may_read(by)?;
            let Some(record) = studio.collections.record_in(&table, id).await? else { return Ok(None) };
            // A page, or an ask of an agent, by its place, as above.
            if !by.opens.row_opened(group, name, &record.data) {
                return Ok(None);
            }
            let called = record.data.get("title").and_then(Value::as_str).unwrap_or(&record.id).to_string();
            // A card is shown on its board, any other row in its form over its table.
            made(Some(group), called, format!("{}#{}", table_path(group, name), part(&record.id)))
        }
        Address::Channel(id) => {
            let reader = studio.channels.may_read(id, by).await?;
            let channel = studio.channels.get(&reader, id).await?;
            let name =
                channel.title.clone().filter(|one| !one.is_empty()).unwrap_or_else(|| channel.name.clone());
            made(channel.project.as_deref(), name, format!("/channels/{}", part(&channel.id)))
        }
        Address::Repository(group) => {
            let project = studio.projects.get(group).await?;
            studio.projects.may_read_path(group, "", by).await?;
            made(Some(group), project.name, format!("/{}/git", part(group)))
        }
        Address::Library { group, name } => {
            let table = studio.collections.get(group, name).await?;
            if table.store != studio::collections::Store::Documents {
                return Ok(None);
            }
            let folder = table.at.clone().filter(|at| at != ".").unwrap_or_else(|| name.clone());
            studio.projects.may_read_path(group, &folder, by).await?;
            made(Some(group), name.clone(), table_path(group, name))
        }
        Address::Agent(name) => {
            let slot = handles.agents.slot(name).await?;
            made(slot.project.as_deref(), slot.name, "/agents".to_string())
        }
        Address::Process(id) => {
            let instance = handles.engine.process(id).await?;
            let name =
                if instance.key.is_empty() { instance.behaviour.clone() } else { instance.key.clone() };
            made(instance.project.as_deref(), name, format!("/instance/{}", part(&instance.id)))
        }
        Address::Project(id) => {
            let project = studio.projects.get(id).await?;
            made(Some(id), project.name, format!("/{}", part(id)))
        }
        // A type is the factory's, of no group: its page is said at its own address.
        Address::Type(name) => {
            let Some(one) = handles.kept_type(name).await? else { return Ok(None) };
            made(None, one.name, format!("/resource/type:{}", part(name)))
        }
    }))
}
