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

/// Whether `tokens`, to be written over `was`, leave every component of
/// `components` (each its name and what it holds) as right as it was: a
/// component that checked against what was there and would not against
/// what is to be (a token it names taken away, or made another type) is
/// refused in a sentence naming the component and why. One that was wrong
/// already, or that does not read, is not the tokens' to hold up.
pub fn leaves(
    was: Option<&tokens::Tokens>,
    tokens: &tokens::Tokens,
    components: &[(String, serde_json::Value)],
) -> Result<(), String> {
    let mut sorted: Vec<&(String, serde_json::Value)> = components.iter().collect();
    sorted.sort_by(|a, b| a.0.cmp(&b.0));
    for (name, value) in sorted {
        let before = component::checked(name, value, was).is_ok();
        if let (true, Err(why)) = (before, component::checked(name, value, Some(tokens))) {
            return Err(format!(
                "These tokens would leave the component `{name}` wrong: {why} Change `{name}` first, or keep the token."
            ));
        }
    }
    Ok(())
}

/// [`leaves`] of texts as they are on the disk: the tokens to be written,
/// those there now (where they read), and each component file's name and
/// text. The tokens themselves are checked first.
pub fn tokens_leave(text: &str, was: Option<&str>, components: &[(String, String)]) -> Result<(), String> {
    let tokens = tokens::read(text)?;
    let was = was.and_then(|text| tokens::read(text).ok());
    let read: Vec<(String, serde_json::Value)> = components
        .iter()
        .filter_map(|(name, text)| Some((name.clone(), serde_json::from_str(text).ok()?)))
        .collect();
    leaves(was.as_ref(), &tokens, &read)
}
