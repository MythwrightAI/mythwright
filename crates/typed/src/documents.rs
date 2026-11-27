//! How a document of a library is known, and where its file is: a
//! library being a collection whose records are the Markdown files of a
//! folder (`studio::documents`).

use ::pages::document::ENDING;

use crate::Collection;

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
