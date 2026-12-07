//! What a removal of a comment's words carries to erase them wherever
//! they were copied (kept in its owed row, done by `served::removed`): the
//! words, the fields of each event that held them, and the runs found
//! holding them. It is written in the write that takes the words from the
//! comment's line, joined with what an earlier removal of the same comment
//! kept, and grows as runs are found; so a run is cleared by it, never by
//! the events, which housekeeping may have taken.

use std::collections::BTreeMap;

use serde_json::{Value, json};

/// Where an owed removal keeps it.
pub const ERASE: &str = "erase";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Erase {
    /// Every text the removal takes away, each once.
    pub words: Vec<String>,
    /// For each number whose copies hold the words, the names of the
    /// fields of its data that held them: a copy gives its own words from
    /// them, whatever the event says now or whether it is there.
    pub fields: BTreeMap<u64, Vec<String>>,
    /// Every run found holding the words: a copy of what one said, which
    /// carries it as `"run":"<id>"`, is found by that once its event is
    /// gone.
    pub from: Vec<String>,
    /// Owed by a program from before removals carried their words: they
    /// are learned also, as that program did, from what each event says
    /// now beside a run's copy of it.
    pub before: bool,
}

impl Erase {
    /// What a removal of the comment said at `seq` takes from its line:
    /// `was`, what the line said, and its words.
    pub fn of(seq: u64, was: &[String]) -> Erase {
        let mut erase = Erase::default();
        erase.field(seq, "body");
        for text in was {
            erase.word(text);
        }
        erase
    }

    /// What the removal owed as `owed` carries. One a program from before
    /// owed carries none: it is read as owing the comment's `body`
    /// wherever its event was copied, and as learning the rest as that
    /// program did ([`Erase::before`]).
    pub fn read(owed: &Value) -> Erase {
        let Some(kept) = owed.get(ERASE) else {
            let mut erase = Erase { before: true, ..Erase::default() };
            if let Some(seq) = owed["seq"].as_u64() {
                erase.field(seq, "body");
            }
            return erase;
        };
        let texts = |value: &Value| -> Vec<String> {
            value.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect()
        };
        let mut erase = Erase {
            from: texts(&kept["from"]),
            before: kept["before"].as_bool().unwrap_or_default(),
            ..Erase::default()
        };
        for word in texts(&kept["words"]) {
            erase.word(&word);
        }
        for (seq, names) in kept["fields"].as_object().into_iter().flatten() {
            let Ok(seq) = seq.parse::<u64>() else { continue };
            for name in texts(names) {
                erase.field(seq, &name);
            }
        }
        erase
    }

    pub fn value(&self) -> Value {
        let fields: serde_json::Map<String, Value> =
            self.fields.iter().map(|(seq, names)| (seq.to_string(), json!(names))).collect();
        let mut value = json!({ "words": self.words, "fields": fields, "from": self.from });
        if self.before {
            value["before"] = json!(true);
        }
        value
    }

    /// Adds a text to take away: whether it was not there.
    pub fn word(&mut self, text: &str) -> bool {
        let fresh = !text.trim().is_empty() && !self.words.iter().any(|one| one == text);
        if fresh {
            self.words.push(text.to_string());
        }
        fresh
    }

    /// Adds a field of what was said at `seq` that held the words.
    pub fn field(&mut self, seq: u64, name: &str) -> bool {
        let names = self.fields.entry(seq).or_default();
        let fresh = !names.iter().any(|one| one == name);
        if fresh {
            names.push(name.to_string());
        }
        fresh
    }

    /// Adds a run found holding the words.
    pub fn run(&mut self, id: &str) -> bool {
        let fresh = !self.from.iter().any(|one| one == id);
        if fresh {
            self.from.push(id.to_string());
        }
        fresh
    }

    /// Joins what `other` carries to this: the words and the runs, and the
    /// fields of each number. Whether anything was added.
    pub fn join(&mut self, other: &Erase) -> bool {
        let mut grew = false;
        for word in &other.words {
            grew |= self.word(word);
        }
        for (seq, names) in &other.fields {
            for name in names {
                grew |= self.field(*seq, name);
            }
        }
        for run in &other.from {
            grew |= self.run(run);
        }
        grew |= other.before && !self.before;
        self.before |= other.before;
        grew
    }
}
