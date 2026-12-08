//! Where a collection kept by a store service, or as documents or mockups, is (`place`). What asks a store service
//! for its records is `stored`'s, below this crate, offered here under the names it had.

use kernel::{Error, Result};

use crate::collections::{Collection, Store};
pub(crate) use stored::{StoreService, address};

/// The address a collection called `name` is to have: the one `written`
/// for it, or for one already kept by a store service and declared again
/// without one, the address it had. A collection kept anywhere else has
/// none, and is refused one.
pub(crate) fn place(
    name: &str,
    store: Store,
    written: Option<&str>,
    was: Option<&Collection>,
) -> Result<Option<String>> {
    match (store, written) {
        (Store::Service, Some(at)) => address(at).map(Some),
        (Store::Service, None) => was.and_then(|was| was.at.clone()).map(Some).ok_or_else(|| {
            Error::invalid(format!(
                "`{name}` is to be kept by a store service and needs `at`: the address the service answers at, which the blueprint that hosts it gives out as `url`"
            ))
        }),
        (Store::Documents | Store::Mockups, written) => crate::documents::place(name, written, was).map(Some),
        (kind, Some(at)) => Err(Error::invalid(format!(
            "`at: {at}` is the address of a store service, and `{name}` is kept in `{}`; say `store: service`, or leave `at` out",
            kind.as_str()
        ))),
        (_, None) => Ok(None),
    }
}
