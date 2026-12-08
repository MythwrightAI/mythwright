//! Where the words an agent is asked in are found, as plain values: the folder and kind of a file of words, what finds
//! them (`Words`), what a words file of a behaviour is called among what ships (`linked_as`), whether a name is of a
//! file of words (`is_words`), and what a factory applies a behaviour with unsaid (`Defaults`). Out of `runner`'s
//! `words`, which offers each under the name it had and installs where words are found.

/// The folder a behaviour's words are in, beside the name of its place.
pub const FOLDER: &str = "prompts";

/// What a file of words is written as.
pub const KIND: &str = ".md";

/// Where words are found.
pub trait Words: Send + Sync {
    /// The words that ship under `name` (`std/prompts/review-seat.md`).
    fn shipped(&self, name: &str) -> Option<String>;

    /// A file of `project`'s own words, by where it is in the factory's
    /// place for the project's own (`prompts/review.md`).
    fn own(&self, project: &str, name: &str) -> Option<String>;

    /// A words file `file` handed with the behaviour `named` (`name@version`)
    /// as it was loaded, held to that version: a behaviour of somebody's
    /// own reads its words as one that ships reads those beside it.
    fn beside(&self, _named: &str, _file: &str) -> Option<String> {
        None
    }
}

/// What the words file `from` of the behaviour called `named` is called
/// among what ships: a file of the `prompts/` beside those of its place
/// (`std/review@12` and `review-seat.md` are `std/prompts/review-seat.md`).
pub fn linked_as(named: &str, from: &str) -> String {
    match named.rsplit_once('/') {
        Some((place, _)) => format!("{place}/{FOLDER}/{from}"),
        None => format!("{FOLDER}/{from}"),
    }
}

/// Whether `name` is that of a file of words: one of a `prompts/`, as
/// Markdown.
pub fn is_words(name: &str) -> bool {
    name.ends_with(KIND) && name.split('/').any(|part| part == FOLDER)
}

/// What a factory says a behaviour is applied with where whoever applies
/// it says nothing of a setting: its own settings, beside what the
/// behaviour says of itself, which are not changed.
pub trait Defaults: Send + Sync {
    /// The settings the factory gives the behaviour called `name` unless
    /// told, by name; nothing where it gives none.
    fn of(&self, name: &str) -> Option<serde_json::Map<String, serde_json::Value>>;
}
