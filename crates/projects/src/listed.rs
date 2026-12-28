//! The projects there are, read from their rows, each saying whose its
//! folder is; and what is said of an id no project has, which names the
//! project it was, where it was one's before its id was changed
//! ([`crate::aliases`]).

use super::*;

impl Projects {
    /// A project as it was read, saying whose its folder is.
    fn whose(made: &Path, mut project: Project) -> Project {
        project.folder = Self::folder_of(made, Path::new(&project.path));
        project.repository = kernel::git::is_repository(Path::new(&project.path));
        project
    }

    pub async fn list(&self) -> Result<Vec<Project>> {
        let read: Vec<Project> = self
            .journal
            .db()
            .call(|connection| {
                let mut statement =
                    connection.prepare(&format!("SELECT {PROJECT} FROM projects ORDER BY created"))?;
                let rows = statement.query_map([], read_project)?;
                rows.collect()
            })
            .await?;
        let (made, places) = (real(&self.root), self.places().await?);
        Ok(read.into_iter().map(|project| Self::drawn(Self::whose(&made, project), &places)).collect())
    }

    pub async fn get(&self, id: &str) -> Result<Project> {
        let lookup = id.to_string();
        let places = self.places().await?;
        self.journal
            .db()
            .call(move |connection| {
                optional(connection.query_row(
                    &format!("SELECT {PROJECT} FROM projects WHERE id = ?1"),
                    [&lookup],
                    read_project,
                ))
            })
            .await?
            .map(|project| Self::drawn(Self::whose(&real(&self.root), project), &places))
            .ok_or_else(|| self.missing(id))
    }

    /// What is said of `id`, which no project has: that there is none,
    /// and where it was a project's before that project's id was changed,
    /// which project that is now, so that whoever still says the old id
    /// is told the new one once the old has stopped answering.
    pub fn missing(&self, id: &str) -> Error {
        match self.was(id) {
            Some(was) => Error::not_found(format!(
                "there is no project `{id}`: it is `{}` now, since its id was changed, and `{id}` no longer \
                 answers for it (`{cli} project aliases` says how long an old id does). Say `{}`",
                was.project,
                was.project,
                cli = brand::CLI
            )),
            None => Error::not_found(format!("there is no project `{id}`")),
        }
    }
}
