//! A resource's address, read and said (design §1): its type, then every part that names it, so that nothing is ever
//! worked out of an id. A group's id and a table's name are slugs (letters, digits and `-`), so `/` parts them and never
//! stands in one; a record's id is everything after its table, whatever it holds (a document's holds `:`).

use std::fmt;

use kernel::{Error, Result};

/// The types of resource, as an address begins with them.
pub const TYPES: &[&str] =
    &["page", "table", "record", "channel", "repository", "library", "agent", "process", "project", "type"];

/// A resource named whole.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Address {
    /// A page of the factory's, by its topic's id.
    Page(String),
    /// A table of a group, by its name.
    Table { group: String, name: String },
    /// A record of a group's table, by its id within that table.
    Record { group: String, table: String, id: String },
    /// A channel, by its id.
    Channel(String),
    /// A group's repository: its home folder.
    Repository(String),
    /// A library of a group, by its name.
    Library { group: String, name: String },
    /// An agent, by its slot's name.
    Agent(String),
    /// A process: an instance of a blueprint, by its id.
    Process(String),
    /// A project, by its id.
    Project(String),
    /// A resource type the factory keeps, by its name (card 865, G4).
    Type(String),
}

/// Whether `part` is a slug: letters, digits and `-`, and something.
fn is_slug(part: &str) -> bool {
    !part.is_empty() && part.chars().all(|one| one.is_ascii_alphanumeric() || one == '-')
}

/// What an address is, said where one was not.
fn forms() -> String {
    "`page:<id>`, `table:<project>/<name>`, `record:<project>/<table>/<id>`, `channel:<id>`, `repository:<project>`, \
     `library:<project>/<name>`, `agent:<name>`, `process:<id>`, `project:<id>` or `type:<name>`"
        .to_string()
}

impl Address {
    /// Reads an address, or says in a sentence why `said` is none.
    pub fn parse(said: &str) -> Result<Address> {
        let wrong = |why: &str| {
            Error::invalid(format!("`{said}` is no address: {why}. An address is one of {}", forms()))
        };
        let Some((kind, rest)) = said.split_once(':') else {
            return Err(wrong("it says no type before a `:`"));
        };
        if !TYPES.contains(&kind) {
            return Err(wrong(&format!("`{kind}` is no type of resource")));
        }
        if rest.is_empty() {
            return Err(wrong(&format!("it names no {kind}")));
        }
        // A group's id and a table's name are slugs; whatever names the rest is checked to be one where it must be.
        let slug = |part: &str, what: &str| {
            if is_slug(part) {
                Ok(part.to_string())
            } else {
                Err(wrong(&format!("`{part}` is no {what}: a {what} is letters, digits and `-`")))
            }
        };
        let whole = |part: &str, what: &str| {
            if part.is_empty() || part.contains('/') {
                Err(wrong(&format!("it names no {what} whole")))
            } else {
                Ok(part.to_string())
            }
        };
        let two = |what: &str| -> Result<(String, String)> {
            let (group, name) = rest
                .split_once('/')
                .ok_or_else(|| wrong(&format!("a {kind} is `{kind}:<project>/<{what}>`")))?;
            Ok((slug(group, "group")?, slug(name, what)?))
        };
        Ok(match kind {
            "page" => Address::Page(whole(rest, "page")?),
            "table" => {
                let (group, name) = two("name")?;
                Address::Table { group, name }
            }
            "record" => {
                let mut parts = rest.splitn(3, '/');
                let (Some(group), Some(table), Some(id)) = (parts.next(), parts.next(), parts.next()) else {
                    return Err(wrong("a record is `record:<project>/<table>/<id>`"));
                };
                if id.is_empty() {
                    return Err(wrong("it names no record of its table"));
                }
                Address::Record {
                    group: slug(group, "group")?,
                    table: slug(table, "table")?,
                    id: id.to_string(),
                }
            }
            "channel" => Address::Channel(whole(rest, "channel")?),
            "repository" => Address::Repository(slug(rest, "group")?),
            "library" => {
                let (group, name) = two("name")?;
                Address::Library { group, name }
            }
            "agent" => Address::Agent(whole(rest, "agent")?),
            "process" => Address::Process(whole(rest, "process")?),
            "type" => Address::Type(slug(rest, "type")?),
            _ => Address::Project(slug(rest, "group")?),
        })
    }

    /// Its type, as the address begins with it.
    pub fn kind(&self) -> &'static str {
        match self {
            Address::Page(_) => "page",
            Address::Table { .. } => "table",
            Address::Record { .. } => "record",
            Address::Channel(_) => "channel",
            Address::Repository(_) => "repository",
            Address::Library { .. } => "library",
            Address::Agent(_) => "agent",
            Address::Process(_) => "process",
            Address::Project(_) => "project",
            Address::Type(_) => "type",
        }
    }
}

impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let kind = self.kind();
        match self {
            Address::Page(one)
            | Address::Channel(one)
            | Address::Agent(one)
            | Address::Process(one)
            | Address::Type(one) => {
                write!(f, "{kind}:{one}")
            }
            Address::Repository(group) | Address::Project(group) => write!(f, "{kind}:{group}"),
            Address::Table { group, name } | Address::Library { group, name } => {
                write!(f, "{kind}:{group}/{name}")
            }
            Address::Record { group, table, id } => write!(f, "{kind}:{group}/{table}/{id}"),
        }
    }
}
