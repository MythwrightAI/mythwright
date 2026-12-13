//! Another device, as the runner reaches it: a step sent there by its own
//! `device:`, and a step whose action starts a program that the factory
//! sends there by a rule of its own (`Remote::placed`), where it runs no
//! programs itself. What the rule is, and the devices, are the gateway's;
//! the runner only asks.

use kernel::{BoxFut, Fields};

use crate::action::{ActionCx, ActionResult};

/// Runs an action on another device. Installed by the gateway.
pub trait Remote: Send + Sync + 'static {
    fn run_action(
        &self,
        device: &str,
        action: &str,
        args: Fields,
        cx: ActionCx,
    ) -> BoxFut<'static, ActionResult>;

    /// Where a step whose action starts a program a linked device could run
    /// as well (`ActionSpec::sendable`), and whose step sends it nowhere, is
    /// done: here, as everywhere that runs its own programs.
    fn placed(&self) -> BoxFut<'static, Placed> {
        Box::pin(async { Placed::Here })
    }
}

/// Where a step that starts a program is done, by the factory's rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Placed {
    /// On this device, as its step says.
    Here,
    /// On the linked device of this name, as a step that names it is.
    On(String),
    /// Nowhere: this factory runs no programs itself and names no device
    /// for them. The sentence says where the step should go instead.
    Refused(String),
}
