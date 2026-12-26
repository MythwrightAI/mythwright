//! How a document of a library is known, where its file is, and what a
//! record of it is as its file says it: a library being a collection whose
//! records are the Markdown files of a folder (`studio::documents`, which
//! reads and writes the files).
//!
//! **A document is a page** (card 734): beside what its library declares,
//! every library's documents have what a page has ([`PAGE`]: its summary,
//! icon, cover and whether it has a discussion), given as a model's fields
//! are to a collection declared before it had them, so that nothing is
//! applied again. They are kept beside the file in the factory's own data
//! (`studio::alongside`) whatever the library keeps its own fields in, and
//! never written into the file: a document stays the Markdown an agent
//! wrote. A file's own block of settings that says one stands over that,
//! as it does for any field.

use std::path::{Component, Path};

use ::pages::document::{ENDING, MARK, MARKED, Parts, line_of, marking, named, nothing, parts, stem};
use kernel::{Error, Result};
use serde_json::{Map, Value, json};
use windowed::Record;

use crate::Collection;
use crate::fields::Field;
use crate::models::{Has, Model};

/// What a document has of a page beyond its library's fields, each set
/// aside from the library's views: given to every library
/// ([`Model::complete`]) as it is read. Everything a page of a wiki has
/// but its place in the tree, which is its file's (card 735): how its
/// discussion stands and who follows it, the visuals made of it, and how
/// a site draws it.
pub const PAGE: Model = Model {
    name: "document",
    fields: &[
        Has { name: "summary", kind: "document", required: false, own: false },
        Has { name: kernel::topics::ICON, kind: "text", required: false, own: false },
        Has { name: kernel::topics::COVER, kind: "text", required: false, own: false },
        Has { name: kernel::topics::COVER_POSITION, kind: "number", required: false, own: false },
        Has { name: kernel::topics::DISCUSSION, kind: "flag", required: false, own: false },
        Has { name: "status", kind: "text", required: false, own: false },
        Has { name: "answer", kind: "text", required: false, own: false },
        Has { name: "followers", kind: "list", required: false, own: true },
        Has { name: kernel::topics::visual::VISUALS, kind: "list", required: false, own: true },
        Has { name: kernel::topics::page::TEMPLATE, kind: "text", required: false, own: false },
        Has { name: kernel::topics::page::WIDTH, kind: "text", required: false, own: false },
        Has { name: kernel::topics::page::HERO, kind: "text", required: false, own: false },
        Has { name: kernel::topics::page::BACKGROUNDS, kind: "text", required: false, own: false },
        // Whether it is drawn as a web page in the factory: its Web page switch (card 1221).
        Has { name: kernel::topics::page::WEB, kind: "flag", required: false, own: false },
        // Its colour scheme, typeface and text size, tokens of its design library (card 1221, This page).
        Has { name: kernel::topics::page::SCHEME, kind: "text", required: false, own: false },
        Has { name: kernel::topics::page::TYPEFACE, kind: "text", required: false, own: false },
        Has { name: kernel::topics::page::TEXT, kind: "text", required: false, own: false },
    ],
    home: None,
    doors: "the page's own commands (Follow on its page, `page follow`, and Simulate on its words, `page visualise`)",
    aside: &[
        "summary",
        kernel::topics::ICON,
        kernel::topics::COVER,
        kernel::topics::COVER_POSITION,
        kernel::topics::DISCUSSION,
        "status",
        "answer",
        "followers",
        kernel::topics::visual::VISUALS,
        kernel::topics::page::TEMPLATE,
        kernel::topics::page::WIDTH,
        kernel::topics::page::HERO,
        kernel::topics::page::BACKGROUNDS,
        kernel::topics::page::WEB,
        kernel::topics::page::SCHEME,
        kernel::topics::page::TYPEFACE,
        kernel::topics::page::TEXT,
    ],
    fits: Some(page_fits),
    holds: None,
};

/// What a document's page fields may be: a status one of a page's four, or none; the rest as a page's.
fn page_fits(data: &Map<String, Value>, name: &str) -> std::result::Result<(), String> {
    if name == "status" {
        match data.get(name) {
            None | Some(Value::Null) => {}
            Some(Value::String(said))
                if said.is_empty() || kernel::topics::STATUSES.contains(&said.as_str()) => {}
            Some(other) => {
                return Err(format!(
                    "A page's `status` is one of {}, or nothing, and not `{other}`.",
                    kernel::topics::STATUSES.join(", ")
                ));
            }
        }
    }
    kernel::topics::fits(data, name)
}

/// Gives a library what its documents have of a page ([`PAGE`]), where it declares none of it, each a change no line
/// of a document's history is written for: what the page looks like and whether it has a discussion are no news of
/// what it says.
pub fn complete(fields: &mut Vec<Field>) {
    let declared = fields.len();
    PAGE.complete(fields);
    for given in &mut fields[declared..] {
        given.quiet = true;
    }
}

/// Whether `field` is one of what a document has of a page, as every library is given it ([`PAGE`]), and not
/// something of the library's own called the same.
pub fn of_the_page(field: &Field) -> bool {
    field.hidden && PAGE.has(&field.name)
}

/// Whether a document's discussion is on: only where it is said to be. A page of the wiki a library is has none
/// until it is switched on, as a page made is; and a document of a program from before had none to keep.
pub fn discussion_of(data: &Map<String, Value>) -> bool {
    data.get(kernel::topics::DISCUSSION) == Some(&Value::Bool(true))
}

/// Why nothing is said on a document as a whole: its discussion is off. Nothing for any other record.
pub fn quiet(collection: &Collection, record: &Record) -> Option<String> {
    let off = collection.store == crate::Store::Documents && !discussion_of(&record.data);
    let title = record.data.get("title").and_then(Value::as_str).unwrap_or(&record.id);
    off.then(|| kernel::topics::no_discussion(brand::CLI, title, &record.id))
}

/// The folder of the project a library's documents are in, from the top
/// of the project; nothing for the project's own folder.
pub fn folder(collection: &Collection) -> &str {
    match collection.at.as_deref() {
        Some(".") => "",
        Some(folder) => folder,
        None => &collection.name,
    }
}

/// Where in its library the document known by `id` is, if `id` is one of
/// this library's: `guides/install.md`.
pub fn path_of(collection: &Collection, id: &str) -> Option<String> {
    let named = id.strip_prefix(&format!("{}-{}:", collection.project, collection.name))?;
    let parts: Vec<&str> = named.split(':').collect();
    let sound =
        |part: &&str| !part.is_empty() && *part != "." && *part != ".." && !part.contains(['/', '\\']);
    parts.iter().all(sound).then(|| format!("{}{ENDING}", parts.join("/")))
}

/// The folder a library called `name` is to be the documents of: the one
/// `written` for it, else the one it had, else the one called what it is.
/// `.` is the project's own folder.
pub fn place(name: &str, written: Option<&str>, was: Option<&Collection>) -> Result<String> {
    let said = written.map(str::trim).filter(|said| !said.is_empty());
    let Some(folder) = said else {
        return Ok(was.and_then(|was| was.at.clone()).unwrap_or_else(|| name.to_string()));
    };
    let refuse = |why: &str| {
        Error::invalid(format!(
            "`at: {folder}` is not a folder of the project for `{name}` to be the documents of: {why}. Say one as it is from the top of the project, like `docs` or `notes/design`, or `.` for the project itself"
        ))
    };
    let mut parts = Vec::new();
    for part in Path::new(folder).components() {
        match part {
            Component::Normal(part) if part == ".git" => {
                return Err(refuse("the repository's own files are off limits"));
            }
            Component::Normal(part) => parts.push(part.to_string_lossy().into_owned()),
            Component::CurDir => {}
            Component::ParentDir => return Err(refuse("it may not go up with `..`")),
            Component::RootDir | Component::Prefix(_) => return Err(refuse("it must be inside the project")),
        }
    }
    Ok(if parts.is_empty() { ".".to_string() } else { parts.join("/") })
}

/// A document's file, from the top of its project.
pub fn file_of(collection: &Collection, path: &str) -> String {
    match folder(collection) {
        "" => path.to_string(),
        folder => format!("{folder}/{path}"),
    }
}

/// What a line of the block says, as `field` keeps it ([`::pages::document::held`]).
pub fn held(field: &Field, written: &str) -> Value {
    ::pages::document::held(&field.kind, written)
}

/// What a line of the block says, as `field` keeps it.
fn held_line(field: &Field, line: &str) -> Value {
    line.split_once(':').map_or(Value::Null, |(_, written)| held(field, written))
}

/// The fields that are the file itself and not a line at its head.
const OF_THE_FILE: &[&str] = &["title", "body", "path"];

/// Whether `field` is the flag the mark at a file's head says
/// ([`MARK`]): where nothing in the file's block says it, it is the mark,
/// in a file whatever its library keeps beside it.
fn is_marked(field: &Field) -> bool {
    field.name == MARKED && field.kind == "flag"
}

/// Whether the library keeps `field` of a document in its file, which
/// says `parts`: its title, text and place, its mark, anything its block
/// says, and, for a library that keeps its fields in its files, all of
/// them but what it has of a page. The rest is kept beside the file (`alongside`).
fn in_file(collection: &Collection, field: &Field, parts: Option<&Parts>) -> bool {
    (collection.fields_kept.in_file() && !of_the_page(field))
        || OF_THE_FILE.contains(&field.name.as_str())
        || is_marked(field)
        || parts.is_some_and(|parts| parts.said(&field.name).is_some())
}

/// What of `record` is kept beside its file, which now says `text`: each
/// field its file does not keep, that says something.
pub fn beside_of(collection: &Collection, record: &Record, text: &str) -> Map<String, Value> {
    let parts = parts(text);
    let mut kept = Map::new();
    for field in collection.fields.iter().filter(|field| !in_file(collection, field, Some(&parts))) {
        match record.data.get(&field.name) {
            Some(value) if !nothing(value) => {
                kept.insert(field.name.clone(), value.clone());
            }
            _ => {}
        }
    }
    kept
}

/// What a document is known by, from where it is in its library.
pub fn id_of(collection: &Collection, path: &str) -> String {
    let named = path.strip_suffix(ENDING).unwrap_or(path).replace('/', ":");
    format!("{}-{}:{named}", collection.project, collection.name)
}

/// A document as its file says it is: `path` is where it is in its
/// library, `nth` where it comes among the others when they are listed.
pub fn read(collection: &Collection, path: &str, text: &str, at: (i64, i64), nth: usize) -> Record {
    read_with(collection, path, text, at, nth, None)
}

/// The same, with what is kept beside its file (`beside`), where its
/// library keeps its fields there: what its file's own block says of a
/// field stands over that.
pub fn read_with(
    collection: &Collection,
    path: &str,
    text: &str,
    at: (i64, i64),
    nth: usize,
    beside: Option<&Map<String, Value>>,
) -> Record {
    let parts = parts(text);
    let mut data = Map::new();
    for field in &collection.fields {
        let said = parts.said(&field.name);
        let value = match field.name.as_str() {
            "title" => json!(parts.heading.clone().unwrap_or_else(|| stem(path).to_string())),
            "body" => json!(parts.body),
            "path" => json!(path),
            _ if said.is_some() => said.map_or(Value::Null, |written| held(field, written)),
            _ if is_marked(field) && parts.marked() => json!(true),
            // What a library keeping its fields in its files kept beside them once is not read: only what it has of a page.
            name if !in_file(collection, field, None) => {
                beside.and_then(|beside| beside.get(name)).cloned().unwrap_or(Value::Null)
            }
            _ => Value::Null,
        };
        data.insert(field.name.clone(), value);
    }
    Record {
        id: id_of(collection, path),
        project: collection.project.clone(),
        collection: collection.name.clone(),
        number: nth as i64,
        data,
        position: nth as f64,
        // A file does not say who wrote it.
        created_by: "system".to_string(),
        created: at.0,
        updated: at.1,
        // Nor who last changed it: the file says when.
        edited: at.1,
        edited_by: None,
        written_by: None,
        withheld: Default::default(),
    }
}

/// The text of a document's file. `was` is what the file holds now, for
/// one that is there: the lines at its head that are nobody's field here
/// are kept, and a document that began with no heading is given none for
/// being called what its file is.
pub fn text_of(collection: &Collection, record: &Record, path: &str, was: Option<&str>) -> String {
    let before = was.map(parts);
    let mut head: Vec<String> = before.as_ref().map(|before| before.head.clone()).unwrap_or_default();
    let mut lead: Vec<String> = before.as_ref().map(|before| before.lead.clone()).unwrap_or_default();
    let had_block = !head.is_empty();
    for field in collection.fields.iter().filter(|field| !OF_THE_FILE.contains(&field.name.as_str())) {
        let value = record.data.get(&field.name).cloned().unwrap_or(Value::Null);
        let at = head.iter().position(|line| named(line) == Some(field.name.as_str()));
        // Said by the mark where the block says nothing of it, and a block of a library that keeps its
        // fields in its files says it where there is a block already.
        if is_marked(field) && at.is_none() && !(had_block && collection.fields_kept.in_file()) {
            let on = value == json!(true);
            lead.retain(|line| line.trim() != MARK);
            if on {
                lead.insert(0, MARK.to_string());
            }
            continue;
        }
        if is_marked(field) && value != json!(true) {
            lead.retain(|line| line.trim() != MARK);
        }
        // Kept beside the file, it is written into it only where the file's own block says it.
        if at.is_none() && !in_file(collection, field, before.as_ref()) {
            continue;
        }
        match (nothing(&value), at) {
            (true, Some(at)) => {
                head.remove(at);
            }
            (true, None) => {}
            // A line that says what the record does is left as it was written.
            (false, Some(at)) if held_line(field, &head[at]) == value => {}
            (false, Some(at)) => head[at] = line_of(&field.name, &value),
            (false, None) => head.push(line_of(&field.name, &value)),
        }
    }
    let said = |name: &str| record.data.get(name).and_then(Value::as_str).unwrap_or_default().trim();
    let title = if said("title").is_empty() { stem(path) } else { said("title") };
    let headed = match &before {
        Some(before) => before.heading.is_some() || title != stem(path),
        None => true,
    };
    let mut text = String::new();
    if !lead.is_empty() {
        text.push_str(&format!("{}\n\n", lead.join("\n")));
    }
    if !head.is_empty() {
        text.push_str(&format!("---\n{}\n---\n\n", head.join("\n")));
    }
    let between = before.as_ref().map(|before| before.between.clone()).unwrap_or_default();
    if !between.is_empty() && !head.is_empty() {
        text.push_str(&format!("{}\n\n", between.join("\n")));
    }
    if headed {
        text.push_str(&format!("# {title}\n"));
    }
    // Its words as they are written, but for the blank lines round them (`body_of`): a space typed at the end of its
    // last line is kept.
    let body =
        ::pages::document::body_of(record.data.get("body").and_then(Value::as_str).unwrap_or_default());
    if !body.is_empty() {
        if headed {
            text.push('\n');
        }
        text.push_str(body);
        text.push('\n');
    }
    text
}

/// What a document's file is to say once `record` is written over it,
/// where it says `was`: as it is where nothing it keeps is to say anything
/// else; with its mark put on or taken off and nothing else where that is
/// all; and written as the record says otherwise.
pub fn rewritten(collection: &Collection, record: &Record, path: &str, was: &str) -> String {
    let (before, now) = (parts(was), read(collection, path, was, (0, 0), 0));
    let same = |a: Option<&Value>, b: Option<&Value>| {
        let (a, b) = (a.unwrap_or(&Value::Null), b.unwrap_or(&Value::Null));
        a == b
            || (nothing(a) && nothing(b))
            || (a.is_null() && *b == json!(false))
            || (b.is_null() && *a == json!(false))
    };
    let changed: Vec<&Field> = collection
        .fields
        .iter()
        .filter(|field| in_file(collection, field, Some(&before)))
        .filter(|field| !same(record.data.get(&field.name), now.data.get(&field.name)))
        .collect();
    match changed.as_slice() {
        [] => was.to_string(),
        [field]
            if is_marked(field)
                && before.said(&field.name).is_none()
                && !(collection.fields_kept.in_file() && !before.head.is_empty()) =>
        {
            marking(was, record.data.get(&field.name) == Some(&json!(true)))
        }
        _ => text_of(collection, record, path, Some(was)),
    }
}

/// Which of a document's fields differ between two texts of its file.
pub fn changed(collection: &Collection, path: &str, was: &str, now: &str) -> Vec<String> {
    let (was, now) = (read(collection, path, was, (0, 0), 0), read(collection, path, now, (0, 0), 0));
    collection
        .fields
        .iter()
        .map(|field| field.name.clone())
        .filter(|name| was.data.get(name) != now.data.get(name))
        .collect()
}
