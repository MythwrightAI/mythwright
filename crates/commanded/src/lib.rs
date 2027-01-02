//! Half of the command line's families of commands, as `cli` calls them:
//! channels and what is said to somebody (`channels`, `inbox`, `followed`,
//! `follows`, `noticed`, `pinned`, `workspaces`), packages, sign-ins,
//! external agents and devices (`extensions`, `signins`, `external`,
//! `devices`), a project's environments and flags (`environs`,
//! `flagged`), blueprints, runs and comparisons (`behaved`, `ran`,
//! `compare`), pages, their branches and the design library (`topics`, `branched`, `designed`), what a
//! table is about and its Analytics (`rowed`, `analysed`), its automations (`automated`), a service's log and the
//! search index (`watched`), a project's telemetry (`telemetried`), a page's past, links and words and a workspace's graph (`revised`), a process and a
//! pipeline in detail (`stepped`), one's themes and
//! appearance (`themed`), a request of the API saved (`requestkept`), setups
//! and starts (`setupkept`), a card among boards (`crossed`), what is said in channels and by the factory's bot
//! (`spoken`), the factory's own settings set once and one's clock (`factoried`), what is seldom wanted (`seldom`), and elevating
//! (`elevated`); with the client every command asks the daemon
//! through (`client`, `joined`, `profiled`), what every command prints
//! and asks with (`shown`), and where one writes a file that whoever calls
//! it names (`written`).
//!
//! They came out of `cli` when that crate was at its ceiling (card 1134).
//! `cli` keeps the program, the daemon, the words of `act` and the rest of
//! the families, and offers each module here under the name it had
//! (`cli`'s `crate::client`, …), so nothing that calls them changed. A new
//! family of commands that needs nothing of the daemon's own code may go
//! here.

// How the command line reads its words (`manual::args`), under the name every family here says it by.
use manual::args;

pub mod analysed;
pub mod answered;
pub mod automated;
pub mod behaved;
pub mod branched;
pub mod channels;
pub mod client;
pub mod compare;
pub mod crossed;
pub mod designed;
pub mod devices;
pub mod elevated;
pub mod emojied;
pub mod environs;
pub mod extensions;
pub mod external;
pub mod factoried;
pub mod flagged;
pub mod followed;
pub mod follows;
pub mod granted;
pub mod held;
pub mod inbox;
pub mod invited;
pub mod joined;
pub mod memory;
pub mod noted;
pub mod noticed;
pub mod pinned;
pub mod profiled;
pub mod ran;
pub mod reacted;
pub mod requestkept;
pub mod revised;
pub mod rowed;
pub mod seldom;
pub mod setupkept;
pub mod shown;
pub mod signins;
pub mod spoken;
pub mod stepped;
pub mod storage;
pub mod telemetried;
pub mod themed;
pub mod topics;
pub mod watched;
pub mod workspaces;
pub mod written;
