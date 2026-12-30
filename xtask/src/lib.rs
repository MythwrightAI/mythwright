//! The parts of the tooling that are asked things as functions.
//!
//! The program (`main.rs`) is the rest, and its tests run it. A part is
//! here when what it works out is worth asking of it directly: `changes`
//! is given commits and histories a test would otherwise have to make with
//! git, one for each thing it wanted to say; `package` is asked what a
//! package is called and holds on systems this one is not, and `readme`
//! what the page in it says; `menu` what
//! puts the product in a desktop's menu; `sha256` and `zip` are the sum
//! beside a package and the one file of a package for Windows, each held
//! to what its format's own notes say; `tools` what each program the
//! tooling starts is called on a system; `clock` is given what a test
//! program printed and says how long each test took; `sharing` how a
//! program's tests are put in shares; `crowd` is given a test program
//! and runs one test of it many times at once, counting; `left` is given
//! what two looks at what is running found, and says what the tests
//! between them left behind; `played` is given what the suites that play wrote down of
//! how many places and plays each test made; `notices` makes the notices
//! of other people's libraries that go with a package, and reads them
//! back, and `shipped` says from the lock and the manifests which crates
//! the programs can be built from, so that a test holds the one to the
//! other with no tool.
//! `again` reads which tests a program says failed, for the second try a
//! nightly's check gives them.
//! `homes` finds a path into somebody's home folder or a scratch folder in
//! a file's bytes, held to canaries before the `homes` gate trusts it.
//! `generations` says which builds of the client an installed copy
//! keeps, by the rule its build keeps the classic client's `dist` by.
//! `rate` is what a run of the factory at a sustained rate came to, from
//! what was counted, and `json` reads what the daemon's command line
//! answers.
//! `reached` says which files of a crate's suite no test program compiles.
//! `ways` is the other ways
//! the suites are played, and what a test program is told for each.
//! `warmth` says whether a measured build began warm or cold, from what
//! cargo said of each thing it built. `costs` is what each crate costs, read
//! from cargo's timings report and metadata, the system and the history;
//! `searched` what a search costs, from the times the measuring set wrote.
//! `prose` finds the walls of prose in the public guides and says what the
//! `prose` gate makes of them, given the room each file has. `written`
//! reads the `WRITE_…=1 cargo test …` commands the guides for agents name
//! and says which no longer match the suites. `headless` says which routes
//! the client calls no command sends, reading the sources with `sent`, which
//! reads a request's path and method from the literals `lexed` finds.

pub mod again;
pub mod brought;
pub mod changes;
pub mod clock;
pub mod costs;
pub mod crowd;
pub mod generations;
pub mod headless;
pub mod homes;
pub mod json;
pub mod left;
pub mod lexed;
pub mod menu;
pub mod notices;
pub mod package;
pub mod played;
pub mod prose;
pub mod rate;
pub mod reached;
pub mod readme;
pub mod searched;
pub mod sent;
pub mod sha256;
pub mod shaped;
pub mod sharing;
pub mod shipped;
pub mod tools;
pub mod warmth;
pub mod ways;
pub mod written;
pub mod zip;
