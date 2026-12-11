//! The agents' slots and turns as plain values and as their rows: an agent's slot and what to make one be (`slot`),
//! a turn asked and as it is kept (`turns`), how a turn came out (`together`), where turns are kept and what is known
//! of them (`filed`), the turns in hand of a channel kept to its members (`kept`), what an agent has in hand
//! (`athand`), whose each row of the agents' tables is (`apart`), what a project's move carries of them (`moved`),
//! what a copy of the factory knows of them (`copy`), an external agent (`external`) and which kinds of line it is
//! delivered (`hears`), where an agent of no project works (`placed`), what taking one away came to (`removed`), a
//! package that came beside the installed one (`installed`), and the rows an agent is brought up by (`own`).
//!
//! They came out of `agents` when that crate was at its ceiling (card 1134), which offers each under the name it
//! always had (`agents::Slot`, `agents::apart`, …), so nothing that uses them changed. The `Agents` that keeps,
//! starts and hands out slots and turns stays there.

pub mod apart;
pub mod athand;
pub mod copy;
pub mod external;
pub mod filed;
pub mod hears;
pub mod installed;
pub mod kept;
pub mod moved;
pub mod own;
pub mod placed;
pub mod removed;
pub mod slot;
pub mod together;
pub mod turns;

pub use slot::{Config, Provider, SLOT, Slot, SlotSpec, every_mode, read_slot};
pub use turns::{TurnInfo, TurnRequest};

/// Where the daemon keeps what each package's program said it offers.
pub const MODELS_KEPT: &str = "agent.models";
/// Where it keeps the model each agent's program last said it was using.
pub const MODEL_REPORTED: &str = "agent.model";
