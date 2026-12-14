//! What the loading screen says under the mark while the client starts
//! (card 1310; the owner, on the window onto WSL: "load screen hangs for a
//! bit, can we include some sort of messaging like 'preparing the laser
//! machine....'"): one line at a time, changing every [`EVERY_MS`], the
//! first picked page by page.
//!
//! The lines are the factory's own, `start/booting.txt` of its application
//! project, a line each, shipped as [`SHIPPED`] (`shaped::booted` reads the
//! file, `served::client::worn` puts them in the page). The desktop window
//! says the ones that ship while it waits to know its daemon, before it can
//! read any factory's file.
//!
//! They go in the page as text and change by the page's own style alone:
//! each line is a `<span>` with nothing in it but its words, escaped, and
//! the sheet beside them ([`sheet`]) shows each in turn by an animation of
//! its opacity, delayed by its place. Nothing of it runs, so it is there
//! from the page's first frame, before anything of the client has loaded,
//! and holds to any policy that lets the page's own style in.

/// The lines as they ship.
pub const SHIPPED: &str = include_str!("booting.txt");
/// How many letters a line may have: a line longer than this is left out.
pub const LONGEST: usize = 80;
/// How many lines the screen says at most; the rest are left out.
pub const MOST: usize = 100;
/// How long each line is shown, in milliseconds.
pub const EVERY_MS: u64 = 2200;
/// How long a line takes to come and to go, in milliseconds, within its time.
const FADE_MS: u64 = 300;

/// The lines of a file read: those said, and a sentence for each left out.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Read {
    pub lines: Vec<String>,
    pub left: Vec<String>,
}

/// The lines a file says: a line each, its spaces made one; a blank line
/// and one that begins with `#` passed over; one longer than [`LONGEST`]
/// left out, and every one past [`MOST`], each said in `left`.
pub fn read(text: &str) -> Read {
    let mut read = Read::default();
    for (at, line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let line: String = line
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .chars()
            .filter(|c| !c.is_control())
            .collect();
        if line.chars().count() > LONGEST {
            read.left.push(format!("line {} is longer than {LONGEST} letters, so it is left out", at + 1));
            continue;
        }
        if read.lines.len() == MOST {
            read.left.push(format!(
                "the lines from line {} on are left out: the screen says {MOST} at most",
                at + 1
            ));
            break;
        }
        read.lines.push(line);
    }
    read
}

/// The lines that ship, read.
pub fn shipped() -> Vec<String> {
    read(SHIPPED).lines
}

/// Text as it goes in a page: nothing in it read as anything but text.
pub fn escaped(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

/// Which of `count` lines a page says first: any, by the system's random
/// source (the first where there is none to ask).
pub fn first(count: usize) -> usize {
    if count < 2 {
        return 0;
    }
    let mut bytes = [0u8; 4];
    if getrandom::fill(&mut bytes).is_err() {
        return 0;
    }
    u32::from_le_bytes(bytes) as usize % count
}

/// The lines as they go in the loading screen, beginning at the one at
/// `first`: each a `<span>` that says its place in turn (`--n`), which the
/// sheet delays it by. Nothing where there are none. Hidden from a screen
/// reader, which is told the screen is loading and no more.
pub fn said(lines: &[String], first: usize) -> String {
    if lines.is_empty() {
        return String::new();
    }
    let first = first % lines.len();
    let mut out = String::from("<p id=\"booting-lines\" aria-hidden=\"true\">");
    for (n, line) in lines[first..].iter().chain(&lines[..first]).enumerate() {
        out.push_str(&format!("<span style=\"--n:{n}\">{}</span>", escaped(line)));
    }
    out.push_str("</p>");
    out
}

/// The style that places `count` lines under the mark and shows each in
/// turn, as it goes in a `<style>`: each faded in and out within its
/// [`EVERY_MS`], the whole round as long as they all take. One line is
/// shown and stays. Its colour and letters are the theme's where the page
/// has them (`--faint`, `--sans`), and a factory's own sheet, after it,
/// may place it elsewhere (`#booting-lines`).
pub fn sheet(count: usize) -> String {
    let mut out = String::from(
        "#booting-lines{position:absolute;left:0;right:0;top:calc(50% + 34px);margin:0;padding:0 24px;\
         display:grid;justify-items:center;text-align:center;font:calc(12.5px * var(--size, 1)) \
         var(--sans, system-ui, sans-serif);letter-spacing:.01em;color:var(--faint, #8b8b8b);\
         pointer-events:none}\
         #booting-lines>span{grid-area:1/1;opacity:0}",
    );
    if count == 1 {
        out.push_str("#booting-lines>span{opacity:1}");
        return out;
    }
    let round = EVERY_MS * count as u64;
    let share = |ms: u64| ms as f64 * 100.0 / round as f64;
    out.push_str(&format!(
        "#booting-lines>span{{animation:booting-line {round}ms linear infinite;\
         animation-delay:calc(var(--n) * {EVERY_MS}ms)}}\
         @keyframes booting-line{{0%{{opacity:0}}{:.3}%{{opacity:1}}{:.3}%{{opacity:1}}{:.3}%,100%{{opacity:0}}}}",
        share(FADE_MS),
        share(EVERY_MS - FADE_MS),
        share(EVERY_MS),
    ));
    out
}
