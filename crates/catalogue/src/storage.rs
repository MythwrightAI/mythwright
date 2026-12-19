//! `storage`: what each project takes on disk, counted again, and the factory's settings of its counts (card 1629,
//! decision 0053). Said only in a terminal: none of these is marked for a channel, since what is read is each
//! reader's own, a count walks the machine's disk, and the settings are held to `admin`.

use serde_json::{Value, json};

use crate::{Command, Request, Verb};

pub const SHOWN: Command = Command {
    key: "storage",
    written: "storage [<project>]",
    does: "what each project takes on disk, in plain words, and when it was counted",
    channel: None,
};

pub const COUNT: Command = Command {
    key: "storage count",
    written: "storage count [<project>]",
    does: "count again now, answered by a count within the floor of the last",
    channel: None,
};

pub const COUNTING: Command = Command {
    key: "storage counting",
    written: "storage counting [--built N,N] [--fresh M] [--floor S]",
    does: "what is counted as build output, how fresh a count is, and the floor between two",
    channel: None,
};

/// What the last count found, of one project where one is named.
pub fn shown(project: Option<&str>) -> Request {
    let path = match project {
        Some(project) => format!("/api/storage?project={}", crate::segment(project)),
        None => "/api/storage".to_string(),
    };
    Request::asking(Verb::Get, path, None)
}

/// A count asked for, its answer narrowed to one project where one is named.
pub fn count(project: Option<&str>) -> Request {
    Request::asking(Verb::Post, "/api/storage/count".to_string(), Some(json!({ "project": project })))
}

/// Follow the walk until the same answer arrives.
pub fn following(project: Option<&str>) -> Request {
    let mut request = count(project);
    request.body = Some(json!({"project": project, "progress": true}));
    request
}

/// The settings of the counts, as they are, or changed by what is said of them.
pub fn counting(built: Option<Vec<String>>, fresh: Option<u64>, floor: Option<u64>) -> Request {
    match (&built, fresh, floor) {
        (None, None, None) => Request::asking(Verb::Get, "/api/storage/settings".to_string(), None),
        _ => {
            let body: Value = json!({ "built": built, "fresh_minutes": fresh, "floor_seconds": floor });
            Request::asking(Verb::Put, "/api/storage/settings".to_string(), Some(body))
        }
    }
}
