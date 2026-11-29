//! The examples that came with the program, which there are and what each
//! brings.
//!
//! An example is a behaviour or two written as JavaScript, to be read,
//! loaded and tried. The repository keeps them under `examples/`, where a
//! test runs each; but a program somebody unpacked has no repository
//! beside it, so the ones worth trying on a first day are built into the
//! program, and loaded into the factory when asked for
//! (`POST /api/examples/{name}`), as whoever asked, as `behaviour load`
//! loads one: each kept as a version and made current.
//!
//! From there each is the factory's own: read with `behaviour show`,
//! changed by loading another text under its name, and named where a
//! setting names a behaviour. Nothing here knows what an example is for.

use kernel::{Error, Result};
use serde_json::{Value, json};

/// An example that came with the program.
pub struct Offered {
    /// What it is called: the folder it is in the repository's `examples`.
    pub name: &'static str,
    /// What it is, in a sentence.
    pub says: &'static str,
    /// The behaviours it brings, by the names their metas give them, in
    /// the order they are loaded.
    pub behaviours: &'static [&'static str],
    /// Its files, each by where it is within the example, and its text,
    /// in the order of `behaviours`.
    pub files: &'static [(&'static str, &'static str)],
}

/// The examples built into the program. One more is a folder of
/// `examples/` and an entry here with every file of it: a test holds each
/// entry to the files its folder has, and to the names they load as.
pub const OFFERED: &[Offered] = &[Offered {
    name: "research",
    says: "Questions put to an agent of a project, each answer kept as a document; with two ways of asking, \
           which a comparison can give each question one of.",
    behaviours: &["research-answer", "research"],
    files: &[
        ("answer.js", include_str!("../../../examples/research/answer.js")),
        ("research.js", include_str!("../../../examples/research/research.js")),
    ],
}];

impl Offered {
    /// As it is listed: its name, what it is, its files and its behaviours.
    pub fn listed(&self) -> Value {
        let files: Vec<&str> = self.files.iter().map(|(file, _)| *file).collect();
        json!({ "name": self.name, "says": self.says, "files": files, "blueprints": self.behaviours })
    }
}

/// The example of that name, or which there are.
pub fn offered(name: &str) -> Result<&'static Offered> {
    OFFERED.iter().find(|one| one.name == name).ok_or_else(|| {
        let names: Vec<&str> = OFFERED.iter().map(|one| one.name).collect();
        Error::not_found(format!(
            "no example called `{name}` came with this program; there is {}. `{} example list` says what each is",
            names.join(", "),
            brand::CLI
        ))
    })
}
