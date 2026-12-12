//! A record as a file (`windowed::files`), of the fields `collection`
//! declares.

use crate::collections::{Collection, Record};

fn named(collection: &Collection) -> Vec<String> {
    collection.fields.iter().map(|field| field.name.clone()).collect()
}

pub fn write(collection: &Collection, record: &Record) -> String {
    ::windowed::files::write(&named(collection), record)
}

pub fn read(collection: &Collection, number: i64, text: &str) -> Record {
    ::windowed::files::read(&collection.project, &collection.name, &named(collection), number, text)
}
