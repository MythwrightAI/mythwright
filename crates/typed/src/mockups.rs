//! How a mockup is known: a collection whose records are folders that
//! each hold a page (`studio::mockups`).

use ::pages::mockup::is_name;

use crate::Collection;

/// The folder of the mockup known by `id`, if `id` is one of this
/// collection's.
pub fn name_of(collection: &Collection, id: &str) -> Option<String> {
    let name = id.strip_prefix(&format!("{}-{}:", collection.project, collection.name))?;
    is_name(name).then(|| name.to_string())
}
