//! Plain helpers of the suite that touch no node: a behaviour's name with its version taken out, and what a test
//! played written down for whatever times the suite.

/// `said` with the versions of the suite's own behaviours taken out
/// (`keeper@44fe46a7cdd4d96b` read as `keeper`): what a test wrote as a
/// text is applied as a behaviour of its own, and named with its version.
pub fn bare(said: &str) -> String {
    let mut out = String::new();
    let mut rest = said;
    while let Some(at) = rest.find('@') {
        let after = &rest[at + 1..];
        let hex = after.chars().take_while(char::is_ascii_hexdigit).count();
        out.push_str(&rest[..at]);
        if hex == 16 {
            rest = &after[16..];
        } else {
            out.push('@');
            rest = after;
        }
    }
    out.push_str(rest);
    out
}

/// Writes down how many places the test this is asked from passed and
/// how many plays it made of them, where whatever runs the suite to time
/// it asked to be told (`PLAYED_TO`, a file: the gates and `cargo xtask
/// build-times`, which keep it beside what each test took). Told nothing,
/// as a program run by anybody else is, it writes nothing. The test is
/// known by its thread, which is called what it is.
pub fn played(places: usize, plays: usize) {
    let Ok(to) = std::env::var("PLAYED_TO") else { return };
    let test = std::thread::current().name().unwrap_or_default().to_string();
    let line = format!("{}\t{places}\t{plays}\t{test}\n", env!("CARGO_PKG_NAME"));
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(to) {
        let _ = std::io::Write::write_all(&mut file, line.as_bytes());
    }
}
