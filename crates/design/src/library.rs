//! A project's design library as it is on the disk, gathered once to hold
//! a file to its form against: the text of its tokens, the names of its
//! screens, and each component's name and text. The file route checks
//! what a person or a program writes against it ([`Library::check`]); a
//! designer's answer, several files at once, is checked against it with
//! the files laid over it ([`Library::check_all`]), so that a new screen
//! and the canvas that places it check together, by the same rules and in
//! the same sentences.

use projects::Projects;

use crate::site::FILE as SITE;
use crate::{CANVAS, File, Known, TOKENS, checked, file_of, tokens_leave};

/// What a file of the design library is checked against.
#[derive(Clone, Debug, Default)]
pub struct Library {
    /// The tokens file's text, where there is one.
    pub tokens: Option<String>,
    /// The names of the screens.
    pub screens: Vec<String>,
    /// Each component, its name and what its file holds.
    pub components: Vec<(String, String)>,
}

/// Whether a designer may answer with a file at `path`: the tokens, a
/// screen, a component, the canvas or the site, and nothing else.
pub fn made_of(path: &str) -> bool {
    matches!(
        file_of(path),
        Some(File::Tokens | File::Screen(_) | File::Component(_) | File::Canvas | File::Site)
    )
}

/// The order files are written in: the tokens first (everything names
/// them), then components (a screen names them), then screens (the canvas
/// places them), then the canvas and the site; by their paths within each.
pub fn order(path: &str) -> (u8, String) {
    let rank = match file_of(path) {
        Some(File::Tokens) => 0,
        Some(File::Component(_)) => 1,
        Some(File::Screen(_)) => 2,
        Some(File::Canvas) => 3,
        Some(File::Site) => 4,
        Some(File::Blocks) => 5,
        None => 6,
    };
    (rank, path.to_string())
}

impl Library {
    /// The library of `project` as it is now: what is not there, or does
    /// not read, is left out.
    pub async fn of(projects: &Projects, project: &str) -> Library {
        let mut library =
            Library { tokens: projects.read(project, crate::TOKENS).await.ok(), ..Library::default() };
        for entry in projects.tree(project).await.unwrap_or_default().iter().filter(|entry| !entry.dir) {
            match file_of(&entry.path) {
                Some(File::Screen(name)) => library.screens.push(name),
                Some(File::Component(name)) => {
                    if let Ok(text) = projects.read(project, &entry.path).await {
                        library.components.push((name, text));
                    }
                }
                _ => {}
            }
        }
        library
    }

    /// Whether `text` may be written at `path` over the library as it is:
    /// what the file route asks of every write. The tokens are held to
    /// every component that names them; a component or a screen to the
    /// tokens and to what its interactions name, a screen written for the
    /// first time being one it may go to; the canvas to the screens and
    /// components there are.
    pub fn check(&self, path: &str, text: &str) -> Result<(), String> {
        match file_of(path) {
            None => Ok(()),
            Some(File::Tokens) => tokens_leave(text, self.tokens.as_deref(), &self.components),
            Some(File::Blocks) => crate::blocks::read(text).map(|_| ()),
            Some(File::Canvas) | Some(File::Site) => {
                let known =
                    Known { tokens: None, screens: Some(&self.screens), components: Some(&self.components) };
                checked(path, text, known)
            }
            Some(File::Component(_)) | Some(File::Screen(_)) => {
                let mut screens = self.screens.clone();
                if let Some(File::Screen(name)) = file_of(path)
                    && !screens.contains(&name)
                {
                    screens.push(name);
                }
                let known = Known {
                    tokens: self.tokens.as_deref(),
                    screens: Some(&screens),
                    components: Some(&self.components),
                };
                checked(path, text, known)
            }
        }
    }

    /// The library with `text` at `path`, as it would be once it is written.
    pub fn with(&mut self, path: &str, text: &str) {
        match file_of(path) {
            Some(File::Tokens) => self.tokens = Some(text.to_string()),
            Some(File::Screen(name)) if !self.screens.contains(&name) => self.screens.push(name),
            Some(File::Component(name)) => match self.components.iter_mut().find(|(one, _)| *one == name) {
                Some(kept) => kept.1 = text.to_string(),
                None => self.components.push((name, text.to_string())),
            },
            _ => {}
        }
    }

    /// Whether every file of `files` (each its path and text) may be
    /// written together: each laid over the library first, and then each
    /// checked in the order they would be written ([`order`]), against
    /// all of them. The tokens are held to the components as they would
    /// be, each against the tokens there were before. The first that may
    /// not is refused with its path and the sentence the file route says;
    /// a path that is no file of the library ([`made_of`]) is refused
    /// before anything is read.
    pub fn check_all(&self, files: &[(String, String)]) -> Result<(), (String, String)> {
        let mut sorted: Vec<&(String, String)> = files.iter().collect();
        sorted.sort_by_key(|(path, _)| order(path));
        for (path, _) in &sorted {
            if !made_of(path) {
                return Err((
                    path.clone(),
                    format!(
                        "`{path}` is no file a design is made of: answer with the tokens (`{TOKENS}`), screens \
                         (`design/screens/<name>.json`), components (`design/components/<name>.json`), the canvas \
                         (`{CANVAS}`) and the site (`{SITE}`) only."
                    ),
                ));
            }
        }
        let mut all = self.clone();
        for (path, text) in &sorted {
            all.with(path, text);
        }
        let was = self.tokens.as_deref();
        for (path, text) in sorted {
            let checked = match file_of(path) {
                Some(File::Tokens) => tokens_leave(text, was, &all.components),
                _ => all.check(path, text),
            };
            checked.map_err(|why| (path.clone(), why))?;
        }
        Ok(())
    }
}
