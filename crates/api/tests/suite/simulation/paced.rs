//! Which pace a play is judged by: the scenario's own while the harness
//! holds a program, and the harness's usual once it holds nothing.
//!
//! A scenario that holds a program once the daemon is back (`Holds`) says
//! a short pace, so that the tests of the harness's own rule take a second
//! and not a minute. That pace is for what the harness holds: how long it
//! waits before it lets the program go, and how long a program it never
//! lets go is waited for before the play is said not to have come to rest.
//! Once it has waited and let go of what it held, what is under way is the
//! daemon's own work, and it is judged as any play's is. Judged by the
//! short pace still, a step that was only slow on a busy machine (a git
//! worktree taken away, the program let go being scheduled) was called
//! unrested: 17 plays in 84, crowded twelve at once on two processors.

use super::Pace;

impl Pace {
    /// This pace, while the harness `holds` something or has not yet
    /// waited with it held; else the usual, with what it holds kept.
    pub(super) fn holding(self, holds: bool) -> Pace {
        match holds {
            true => self,
            false => Pace { holds: self.holds, ..Pace::default() },
        }
    }
}
