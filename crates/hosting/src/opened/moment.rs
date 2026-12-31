//! The moment right after a look, for a test to do something in.
//!
//! A program at work in a folder can put a link in the place of something there
//! between a look of the daemon's and what it does by that look. Left to luck
//! that moment is met once in some hundred tries. So each look that is made by
//! a name in a folder held open ([`super::Folder`]), or by the path of something
//! a wall is planned by, says that it was made ([`looked`]). A test has something
//! done right then ([`after_each_look`]), on the thread that looked, which goes on
//! once that is done.
//!
//! Nothing that is run says [`after_each_look`], and it hangs on no setting, no
//! variable and no file, so there is no way to it from outside the program. With
//! nobody told, a look costs the reading of one number more.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, RwLock};

/// What is done after a look, told at what.
type Does = Arc<dyn Fn(&Path) + Send + Sync>;

/// Who is told, each by a number, and of looks at what is under which folder.
static TOLD: RwLock<Vec<(usize, PathBuf, Does)>> = RwLock::new(Vec::new());
/// How many those are: all that is read where there is nobody.
static MANY: AtomicUsize = AtomicUsize::new(0);

/// Something is done after each look, for as long as this is held.
pub struct Held(usize);

/// Has `does` done right after each look at anything under the folder `under`,
/// or at that itself, until what this answers is let go of. For a test.
pub fn after_each_look(under: &Path, does: impl Fn(&Path) + Send + Sync + 'static) -> Held {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let own = NEXT.fetch_add(1, Ordering::SeqCst);
    let does: Does = Arc::new(does);
    // A look is said as whoever made it came there: by that path, or with every link followed.
    let whole = kernel::whole::whole(under).unwrap_or_else(|_| under.to_path_buf());
    let mut told = TOLD.write().expect("moments lock");
    if whole != under {
        told.push((own, whole, does.clone()));
    }
    told.push((own, under.to_path_buf(), does));
    MANY.store(told.len(), Ordering::SeqCst);
    Held(own)
}

impl Drop for Held {
    fn drop(&mut self) {
        let mut told = TOLD.write().expect("moments lock");
        told.retain(|(one, _, _)| *one != self.0);
        MANY.store(told.len(), Ordering::SeqCst);
    }
}

/// Says that `at` was looked at just now.
pub(crate) fn looked(at: impl FnOnce() -> PathBuf) {
    if MANY.load(Ordering::SeqCst) == 0 {
        return;
    }
    let at = at();
    let told = TOLD.read().expect("moments lock");
    let does: Vec<Does> =
        told.iter().filter(|(_, under, _)| at.starts_with(under)).map(|(_, _, does)| does.clone()).collect();
    // Not under the lock: another test may be told of its own looks meanwhile.
    drop(told);
    does.iter().for_each(|does| does(&at));
}
