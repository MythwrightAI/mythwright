//! A project's design library as files: its tokens (`design/tokens.json`),
//! its components (`design/components/<name>.json`), its screens
//! (`design/screens/<name>.json`) and where they are laid out
//! (`design/canvas.json`), each read and checked here as plain values, and
//! refused in a sentence that names what is wrong. The tree of nodes a
//! component is drawn from ([`tree`]) is the one a screen is drawn from; an
//! instance of a component in either, with its variant, overrides and
//! slots, and what it comes to, is [`instance`]. Drawing any of it
//! as HTML and CSS is the client's (the classic client's `src/designrender.ts`); what is
//! here is what holds a file to its form as it is written
//! ([`checked`]), the library a project starts with ([`starter`]) and
//! the action that writes it ([`actions`], `design.init`). What a node does
//! as the design is played, and where a flow starts, is [`prototype`].
//!
//! A website made of the screens is [`site`] (its pages and routes), with
//! [`breakpoints`], [`forms`] and what it draws of a project's tables
//! ([`bound`]), drawn by [`render`] and written out by [`publish`]; a page
//! of it may be a topic or a wiki of the factory's, drawn in a template by
//! the client's renderer of a topic ([`topical`]).
//!
//! The rules are the client's too, sentence for sentence, held to one
//! table of cases (`crates/design/tests/cases/designcases.json`, and `designsitecases.json`
//! for the site) read by both suites.

pub mod actions;
pub mod answered;
pub mod asked;
pub mod blocks;
pub mod border;
pub mod bound;
pub mod breakpoints;
pub mod canvas;
pub mod component;
pub mod designer;
pub mod forms;
pub mod history;
pub mod instance;
pub mod laidout;
pub mod library;
pub mod merged;
pub mod pinned;
pub mod prototype;
pub mod publish;
pub mod render;
pub mod screen;
pub mod site;
pub mod starter;
pub mod tokens;
pub mod topical;
pub mod tree;
pub mod values;

/// The folder of a project the design library is in.
pub const FOLDER: &str = "design";
/// Its tokens.
pub const TOKENS: &str = "design/tokens.json";
/// The folder its components are in, a file each.
pub const COMPONENTS: &str = "design/components";
/// The folder its screens are in, a file each.
pub const SCREENS: &str = "design/screens";
/// Where its screens are laid out.
pub const CANVAS: &str = "design/canvas.json";

/// What a file of the design library is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum File {
    Tokens,
    /// A component, by its name.
    Component(String),
    /// A screen, by its name.
    Screen(String),
    Canvas,
    /// The site made of the screens (`design/site.json`).
    Site,
    /// What the `/` menu of a page's editor offers (`design/blocks.json`).
    Blocks,
}

/// What the file at `path` (from the top of its project) is of the design
/// library, where it is anything that is held to a form.
pub fn file_of(path: &str) -> Option<File> {
    let path = path.trim_start_matches("./");
    match path {
        TOKENS => return Some(File::Tokens),
        CANVAS => return Some(File::Canvas),
        site::FILE => return Some(File::Site),
        blocks::FILE => return Some(File::Blocks),
        _ => {}
    }
    let named = |folder: &str| {
        let name = path.strip_prefix(folder)?.strip_prefix('/')?.strip_suffix(".json")?;
        (!name.contains('/')).then(|| name.to_string())
    };
    named(COMPONENTS).map(File::Component).or_else(|| named(SCREENS).map(File::Screen))
}

/// Where the screen `name` is kept.
pub fn screen_path(name: &str) -> String {
    format!("{SCREENS}/{name}.json")
}

/// Where the component `name` is kept.
pub fn component_path(name: &str) -> String {
    format!("{COMPONENTS}/{name}.json")
}

/// What a file of the design library is checked against: the text of the
/// tokens file, the names of the project's screens, and its components
/// (each its name and what its file holds), where known.
#[derive(Clone, Copy, Default)]
pub struct Known<'a> {
    pub tokens: Option<&'a str>,
    pub screens: Option<&'a [String]>,
    pub components: Option<&'a [(String, String)]>,
}

/// Whether `text` may be written at `path`: a file of the design library
/// that reads and checks, or anything else. A component and a screen are
/// checked against the tokens, where they read, and what their interactions
/// name against the screens and components there are; the canvas against
/// the screens there are, where they are known.
pub fn checked(path: &str, text: &str, known: Known) -> Result<(), String> {
    let tokens = || known.tokens.and_then(|text| tokens::read(text).ok());
    let named = |name: &str, what: &str| -> Result<(), String> {
        match component::is_name(name) {
            true => Ok(()),
            false => Err(format!(
                "`{path}` is no {what}'s file: a {what} is called by small letters, digits and `-`, \
                 beginning with a letter, and its file by its name."
            )),
        }
    };
    // The components, read, where they are known: what an instance may not come back to itself through, and
    // what a variant swapped to is one of.
    let others: Option<Vec<(String, serde_json::Value)>> = known.components.map(|all| {
        all.iter().filter_map(|(name, text)| Some((name.clone(), serde_json::from_str(text).ok()?))).collect()
    });
    let reach = prototype::Reach { screens: known.screens, components: others.as_deref() };
    match file_of(path) {
        None => Ok(()),
        Some(File::Tokens) => tokens::read(text).map(|_| ()),
        Some(File::Component(name)) => {
            named(&name, "component")?;
            component::read(&name, text, tokens().as_ref())?;
            let value: serde_json::Value = serde_json::from_str(text).unwrap_or_default();
            if let Some(others) = reach.components {
                instance::loops(&name, &value, others)?;
            }
            let root = value.get("root").cloned().unwrap_or_default();
            prototype::reaches(&name, &root, prototype::Of::Component(&value), reach)
        }
        Some(File::Screen(name)) => {
            named(&name, "screen")?;
            screen::read(&name, text, tokens().as_ref())?;
            let value: serde_json::Value = serde_json::from_str(text).unwrap_or_default();
            let root = value.get("root").cloned().unwrap_or_default();
            prototype::reaches(&name, &root, prototype::Of::Screen, reach)
        }
        Some(File::Canvas) => {
            let names: Option<Vec<String>> =
                known.components.map(|all| all.iter().map(|(name, _)| name.clone()).collect());
            canvas::read(text, known.screens, names.as_deref()).map(|_| ())
        }
        Some(File::Blocks) => blocks::read(text).map(|_| ()),
        Some(File::Site) => {
            let components = known.components.map(site::slotted);
            site::read(text, site::Against { screens: known.screens, components: components.as_deref() })
                .map(|_| ())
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
