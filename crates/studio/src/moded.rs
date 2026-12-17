//! How a project runs its work, as its row says it (`typed::run_mode`, card
//! 1426): read wherever a guided process may be begun, and the default where
//! the project has no table of it.

use kernel::{Principal, Result};

use crate::Studio;

impl Studio {
    /// The mode `project` runs its work in: its row's, or the default.
    pub async fn run_mode(&self, project: &str) -> Result<&'static str> {
        if self.collections.find(project, typed::run_mode::TABLE).await?.is_none() {
            return Ok(typed::run_mode::DEFAULT);
        }
        let rows = self.records.list(project, typed::run_mode::TABLE, &Principal::system()).await?;
        let cells: Vec<_> = rows.iter().map(|row| &row.data).collect();
        Ok(typed::run_mode::of_rows(&cells))
    }
}
