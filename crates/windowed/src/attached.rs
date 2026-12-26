//! The rows of what is attached to a record, as plain values and as they are written and read: what is said of one
//! (`ATTACHED`, `DETACHED`), how its id begins (`PREFIX`), the most one record carries (`MOST`), a row (`Attached`,
//! `read`, `put`), and what a copy of a database carries of them (`attached_ids`). What attaches, keeps the files and
//! takes them away is `studio::attaching`, which offers these under the names they had.

use rusqlite::params;
use serde::Serialize;

/// What is said when something is attached to a record.
pub const ATTACHED: &str = "record.attached";
/// What is said when something attached to a record is taken away.
pub const DETACHED: &str = "record.detached";
/// What the id of something attached to a record begins with: a channel's
/// begin otherwise, and whatever reads one by its id goes by this.
pub const PREFIX: &str = "ratt";
/// The most one record carries.
pub const MOST: usize = 100;

pub const COLUMNS: &str = "id, record, name, media, size, actor, who, created, log";

/// A text file indexed at upload. Sparse checkpoints give a line and its byte offset.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, serde::Deserialize)]
pub struct Log {
    pub says: String,
    pub lines: usize,
    pub marks: Vec<Mark>,
    pub checkpoints: Vec<(usize, u64)>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, serde::Deserialize)]
pub struct Mark {
    pub first: usize,
    pub last: usize,
    pub why: String,
}

/// Something attached to a record, as it is handed out.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, serde::Deserialize)]
pub struct Attached {
    pub id: String,
    pub record: String,
    /// The name it had where it came from.
    pub name: String,
    /// What kind of thing it is, as a media type: `image/png`.
    pub media: String,
    pub size: u64,
    /// Who added it, as the journal names them, and by name as they were then.
    pub by: String,
    pub who: String,
    pub at: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub log: Option<Log>,
}

pub fn read(row: &rusqlite::Row<'_>) -> rusqlite::Result<Attached> {
    Ok(Attached {
        id: row.get(0)?,
        record: row.get(1)?,
        name: row.get(2)?,
        media: row.get(3)?,
        size: row.get::<_, i64>(4)? as u64,
        by: row.get(5)?,
        who: row.get(6)?,
        at: row.get(7)?,
        log: row
            .get::<_, Option<String>>(8)?
            .map(|s| {
                serde_json::from_str(&s).map_err(|e| {
                    rusqlite::Error::FromSqlConversionFailure(8, rusqlite::types::Type::Text, Box::new(e))
                })
            })
            .transpose()?,
    })
}

/// Writes the row of something attached to a record of `project`, in a
/// write that says so: as it is added, and as it is given back
/// (`trash::attached`).
pub fn put(writing: &mut journal::Writing<'_>, project: &str, row: &Attached) -> rusqlite::Result<()> {
    let sql = format!(
        "INSERT INTO record_attachments (project, {COLUMNS}) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)"
    );
    let values = params![
        project,
        row.id,
        row.record,
        row.name,
        row.media,
        row.size as i64,
        row.by,
        row.who,
        row.at,
        row.log.as_ref().map(|log| serde_json::json!(log).to_string())
    ];
    writing.transaction().execute(&sql, values).map(|_| ())
}

/// Whether an id is of something attached to a record, and not to a message.
pub fn is_of_a_record(id: &str) -> bool {
    id.strip_prefix(PREFIX).is_some_and(|rest| rest.starts_with('_'))
}

/// What the files of what is attached to records in a database are,
/// for a copy: none where it keeps no records.
pub fn attached_ids(connection: &rusqlite::Connection) -> rusqlite::Result<Vec<String>> {
    let made: bool = connection.query_row(
        "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'record_attachments')",
        [],
        |row| row.get(0),
    )?;
    if !made {
        return Ok(Vec::new());
    }
    let mut statement = connection.prepare("SELECT id FROM record_attachments ORDER BY created")?;
    let rows = statement.query_map([], |row| row.get(0))?;
    rows.collect()
}
