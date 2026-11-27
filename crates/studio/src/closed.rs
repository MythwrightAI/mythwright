//! Which folder of its project a table keeps its records in as files,
//! for what a table keeps private (`reads`): whoever may read a project's
//! files could read them there, so the folder is kept with the table, by
//! the projects (`projects::Projects::keep`), which are told it as a table
//! is declared and read.

use crate::Projects;
use crate::collections::Collection;

/// Tells `projects` what reading the folder `table` keeps its records in
/// takes, as it is declared or read. The folder is the table's own to say
/// (`Collection::folder`).
pub(crate) fn say_kept(table: &Collection, projects: &Projects) {
    projects.keep(&table.project, &table.name, table.folder(), table.reads.as_deref());
}
