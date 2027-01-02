//! Whether a suite may pass over what needs a real wall. Read by each suite that
//! holds the system's (`#[path]`), as it makes them.
//!
//! Where the system holds none, a test of one prints a line and goes on, and a
//! test that passes is read by nobody. So whoever runs the suites where walls are
//! held says so in a variable, and there a wall that is not held is a fault.

/// The variable's name after the product's own word, `<PREFIX>_WALLS_HELD`:
/// whatever it says, but nothing at all.
const HELD: &str = "WALLS_HELD";

/// Fails where it is said that walls are held here and one of the two kinds is
/// not: a program's, or the one the daemon's git writes behind.
pub fn as_said(walls: hosting::Walls) -> hosting::Walls {
    let name = brand::env_var(HELD);
    if std::env::var_os(&name).is_some_and(|said| !said.is_empty())
        && let Err(why) = hosting::written::can(&walls)
    {
        panic!("`{name}` says that walls are held here, and one is not: {why}");
    }
    walls
}
