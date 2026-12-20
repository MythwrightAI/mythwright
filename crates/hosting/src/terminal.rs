//! A person's login shell. The caller authorizes
//! the project and working folder. Hosting owns the terminal and its jobs.

#[cfg(not(unix))]
use crate::Hosting;

use std::path::Path;

/// Absolute paths supplied by the factory. The token file is private to
/// this terminal. The program is the factory binary (also its wrapper).
pub struct Open<'a> {
    pub identity: &'a people::Identity,
    pub cookie: &'a str,
    pub page: &'a str,
    pub project: Option<&'a str>,
    pub base: &'a Path,
    pub cwd: &'a Path,
    pub program: &'a Path,
    pub rows: u16,
    pub columns: u16,
}

#[cfg(not(unix))]
pub enum Terminal {}

#[cfg(not(unix))]
impl Hosting {
    pub async fn terminal(&self, _: Open<'_>) -> kernel::Result<Terminal> {
        Err(kernel::Error::unavailable("This system cannot open a pseudo-terminal."))
    }
}

#[cfg(unix)]
mod unix;
#[cfg(unix)]
pub use unix::Terminal;
#[cfg(unix)]
pub(crate) use unix::{FLAG, run};
