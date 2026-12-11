//! What the search asks of an index, and what it hands one: the one seam
//! between what is searched and how words are kept. The interface and
//! what crosses it are the engine's ([`sifted::index`]), offered here
//! under the names they always had; what is the factory's is how an index
//! is made from the search's database, and the kinds offered by name.

use std::collections::BTreeMap;
use std::sync::Arc;

pub use sifted::index::*;

use crate::Asked;

/// What makes an index of a kind, from the database the search keeps.
pub type Making = Arc<dyn Fn(journal::Db) -> Asked<'static, Arc<dyn Index>> + Send + Sync>;

/// The kinds of index there are, by name.
#[derive(Clone, Default)]
pub struct Indexes {
    pub(crate) makers: BTreeMap<String, Making>,
}

impl Indexes {
    /// Every name offered.
    pub fn names(&self) -> Vec<String> {
        self.makers.keys().cloned().collect()
    }
}
