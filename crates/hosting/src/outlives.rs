//! What becomes of a program in hand as the daemon stops: one whose
//! wrapper outlives the daemon goes on, and the next start takes it up
//! where it is; any other is begun again or left, as whoever asked for
//! it said. Said of an agent's turn as a daemon drains to stop
//! (`agents::drained`), and a function of plain values.

/// What becomes of a turn in hand where the daemon stops now, as a
/// sentence: taken up where its program goes on without the daemon (its
/// slot `outlives` it, and the program is started by its wrapper), and
/// otherwise as whoever asked for it said (`turns::run`). One whose
/// program is on pipes (`piped`: it was handed something in no variable,
/// which only the daemon can keep out of what it says) ends with the
/// daemon whatever its slot says, and that is said.
pub fn becomes(outlives: bool, piped: bool, again: bool, restarts: u32, most: u32) -> String {
    let then = match again && restarts < most {
        true => "it is begun again by the next start",
        false => "it is left for a person: the next start does not begin it again",
    };
    match (outlives, piped) {
        (true, false) => "its program goes on, and the next start takes it up where it is".to_string(),
        (true, true) => format!(
            "its program ends with the daemon though its agent outlives it, since it was handed something only \
             the daemon can keep out of what it says; {then}"
        ),
        (false, _) => then.to_string(),
    }
}
