//! What a new project starts with.
//!
//! Kept small on purpose. A scaffold is a place to begin, and everything in
//! it is an ordinary file the person or their agent will rewrite.

/// What a project's own fleet text from before was called.
pub const FLEET: &str = "fleet";

/// Where a new project's first documents are, from its top.
const DOCUMENTS: &str = "docs/";

/// Files for a new, empty project, as `(path, content)`. Its first
/// documents are among them only where `documents`: they are what a
/// library is given to begin with, and a project that is to have none is
/// not told of a folder it has not got.
pub fn project(name: &str, documents: bool) -> Vec<(String, String)> {
    let product = brand::DISPLAY;
    let kept = match documents {
        true => "- `docs/` holds what is known and decided. Start with `docs/overview.md`.\n",
        false => "",
    };
    let mut files = vec![
        (
            "README.md".to_string(),
            format!(
                "# {name}\n\n\
                 What this project is, in a paragraph. Replace this.\n\n\
                 ## Where things are\n\n\
                 {kept}\
                 - What {product} keeps of its own for it, such as the words a role is prompted with,\n  \
                   is kept by {product} and not in this folder.\n"
            ),
        ),
        (
            "docs/overview.md".to_string(),
            format!(
                "# {name}: overview\n\n\
                 ## Goal\n\nWhat this project is for, and how you will know it is working.\n\n\
                 ## Who it is for\n\n\
                 ## Constraints\n\nBudget, hardware, deadlines, things that must not change.\n\n\
                 ## Open questions\n\n- \n"
            ),
        ),
        (
            "docs/architecture.md".to_string(),
            format!(
                "# {name}: architecture\n\n\
                 | Component | What it does | Where it runs |\n\
                 |---|---|---|\n\
                 | | | |\n\n\
                 ## Decisions\n\nRecord each decision that would be expensive to reverse, with the reason.\n"
            ),
        ),
    ];
    files.retain(|(path, _)| documents || !path.starts_with(DOCUMENTS));
    files
}

/// The fleet text a program from before wrote when a project's fleet
/// was first set up (`fleet.bp`, beside this, with the project's name and
/// id put in). Nothing writes it now: it is kept so that one a factory
/// wrote is told from somebody's own text of that name
/// (`Projects::fleet_as_written`).
pub fn fleet(name: &str, project: &str) -> String {
    include_str!("fleet.bp").replace("__name__", name).replace("__project__", project)
}
