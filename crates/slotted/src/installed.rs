//! What taking the package that came with an installation came to (`Taken`), where a package that came differs from
//! the installed one (`differing`), and what says a package's manifest in place of the one that came (`Over`).

use std::sync::Arc;

use extensions::Extension;
use kernel::came::Differs;

/// What taking the package that came with this installation came to.
pub struct Taken {
    /// The package as it is installed now.
    pub extension: Arc<Extension>,
    /// Where the one that came differed from the copy it replaced, and
    /// nothing where the copy was already the one that came.
    pub differs: Option<Differs>,
}

/// Where the package that `came` differs from the `installed` one, and
/// nothing where they say the same: its manifest by what each says, not
/// by how it is written (a remark changed beside a line is no other
/// package), and the files beside it as they are.
pub fn differing(installed: &Extension, came: &Extension) -> Option<Differs> {
    match differing_manifests(&installed.source, &came.source) {
        None if installed.files == came.files => None,
        None => Some(Differs::default()),
        differs => differs,
    }
}

pub fn differing_manifests(installed: &str, came: &str) -> Option<Differs> {
    if installed == came {
        return None;
    }
    let says = |source: &str| extensions::reading::syntax::parse(source).ok().map(|parsed| parsed.to_json());
    let (was, now) = (says(installed), says(came));
    if was == now {
        return None;
    }
    // One that does not read says nothing to compare: it differs, whole.
    let differs = match (was, now) {
        (Some(was), Some(now)) => kernel::came::differs(&was, &now),
        _ => Differs::default(),
    };
    Some(differs)
}

/// What says a package's manifest in place of the one of its folder that
/// came with this installation, by the folder's name.
pub type Over = Arc<dyn Fn(&str) -> Option<String> + Send + Sync>;
