//! One test binary for the crate; add modules here.

mod costs;
mod counts;
mod everything;
mod feeds;
mod hidden;
mod hiddenrows;
mod kinded;
mod views;

use journal::Db;
use rusqlite::{Connection, params};
use serde_json::{Value, json};

/// A database made as a project's file keeps its tables.
pub async fn made() -> Db {
    let db = Db::memory().unwrap();
    studio::apart::make(&db).await.unwrap();
    db
}

/// A line of a record's history, as the keeper of histories writes one.
pub struct Said<'a> {
    pub record: &'a str,
    pub seq: i64,
    pub ts: i64,
    pub topic: &'a str,
    pub actor: &'a str,
    pub data: Value,
}

pub fn write(connection: &Connection, line: &Said) {
    let who = line.actor.split_once(':').map_or(line.actor, |(_, name)| name);
    connection
        .execute(
            "INSERT INTO record_history (record, seq, ts, topic, actor, who, said, data) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![line.record, line.seq, line.ts, line.topic, line.actor, who, format!("{who} did {}", line.topic), line.data.to_string()],
        )
        .unwrap();
}

/// What a move to `to` says.
pub fn moved(to: &str) -> Value {
    json!({ "from": "ready", "to": to })
}

/// What a change of `fields` says.
pub fn changed(fields: &[&str]) -> Value {
    json!({ "changed": fields })
}
