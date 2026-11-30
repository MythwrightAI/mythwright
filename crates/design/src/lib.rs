//! A project's design library as files: its tokens (`design/tokens.json`)
//! and its components (`design/components/<name>.json`), each read and
//! checked here as plain values, and refused in a sentence that names
//! what is wrong. The tree of nodes a component is drawn from
//! ([`tree`]) is the one a screen will be drawn from. Drawing any of it
//! as HTML and CSS is the client's (`ui/src/designrender.ts`); what is
//! here is what holds a file to its form as it is written
//! ([`checked`]), the library a project starts with ([`starter`]) and
//! the action that writes it ([`actions`], `design.init`).
//!
//! The rules are the client's too, sentence for sentence, held to one
//! table of cases (`ui/src/designcases.json`) read by both suites.

pub mod actions;
pub mod component;
pub mod starter;
pub mod tokens;
pub mod tree;
pub mod values;

/// The folder of a project the design library is in.
pub const FOLDER: &str = "design";
/// Its tokens.
pub const TOKENS: &str = "design/tokens.json";
/// The folder its components are in, a file each.
pub const COMPONENTS: &str = "design/components";

/// What a file of the design library is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum File {
    Tokens,
    /// A component, by its name.
    Component(String),
}

/// What the file at `path` (from the top of its project) is of the design
/// library, where it is anything that is held to a form.
pub fn file_of(path: &str) -> Option<File> {
    let path = path.trim_start_matches("./");
    if path == TOKENS {
        return Some(File::Tokens);
    }
    let name = path.strip_prefix(COMPONENTS)?.strip_prefix('/')?.strip_suffix(".json")?;
    (!name.contains('/')).then(|| File::Component(name.to_string()))
}

/// Where the component `name` is kept.
pub fn component_path(name: &str) -> String {
    format!("{COMPONENTS}/{name}.json")
}

/// Whether `text` may be written at `path`: a file of the design library
/// that reads and checks, or anything else. A component is checked
/// against `tokens` (the text of the tokens file), where they read.
pub fn checked(path: &str, text: &str, tokens: Option<&str>) -> Result<(), String> {
    match file_of(path) {
        None => Ok(()),
        Some(File::Tokens) => tokens::read(text).map(|_| ()),
        Some(File::Component(name)) => {
            if !component::is_name(&name) {
                return Err(format!(
                    "`{path}` is no component's file: a component is called by small letters, digits and `-`, \
                     beginning with a letter, and its file by its name."
                ));
            }
            let tokens = tokens.and_then(|text| tokens::read(text).ok());
            component::read(&name, text, tokens.as_ref()).map(|_| ())
        }
    }
}
