//! What a test asks first of how the suite is played: whether every
//! project is kept in the factory's own journal, and whether a card and
//! what is said of it are one write. Out of `main.rs`, which is held to
//! the size of a file.

use crate::Rig;

/// Whether the suite is played with every project kept in the factory's
/// own journal (`PROJECT_JOURNALS=one`, `journal::apart`), as a factory
/// from before keeps them. A test of a project's own journal holds
/// nothing then, and is not played: it asks first, and says so.
pub fn one_journal() -> bool {
    let one = journal::apart() == Some(false);
    if one {
        println!("not played: it is of a project's own journal, and the suite is played with one journal");
    }
    one
}

/// Whether a card of `project`, and what is said of it, are kept by one
/// journal, and so are one write: so of what is kept in the factory's
/// own, and of a project whose own journal keeps its records. A project
/// whose journal keeps what is run for it and not its records has the
/// row in one file and what is said of it in another: the row is
/// written and then said. A test of the one write asks first, and says
/// so where it holds nothing.
pub fn one_write(rig: &Rig, project: &str) -> bool {
    let journal = &rig.node().app.journal;
    let (row, said) =
        (journal.records_of(Some(project)), journal.kept_at(Some(project), journal::keeps::RUNS));
    let one = row.db().is(said.db());
    if !one {
        println!(
            "not played: a card of `{project}` is kept in one journal and what is said of it in another, \
             so the two are not one write"
        );
    }
    one
}
