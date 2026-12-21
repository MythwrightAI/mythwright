//! A page's tabs block (card 1275), as the daemon reads a page's Markdown:
//! a block written as a block of code in the language `tabs`, four marks
//! round it where it holds blocks of code, whose each second-level heading
//! is a tab the client draws in a row (the classic client's `src/tabsblock.ts`):
//!
//! `````text
//! ````tabs
//! ## Notes
//! A quiet day.
//! ## News
//! ````
//! `````
//!
//! What it holds is the page's own words, and not code: its headings are
//! the page's headings (what a section is found by: `kernel::topics::visual`),
//! its links are the page's links ([`super::linked`]),
//! and a page written out has every tab one after another under its
//! heading ([`opened`]). Each reader of a page's lines asks here which of
//! them are code, so that all of them read a tabs block alike.

/// The language of a tabs block, as it is written after its marks (in any capitals).
pub const TABS: &str = "tabs";

/// What a line of a page's Markdown is, read in order from its top.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seen<'a> {
    /// The page's words: outside any block of code, or inside a tabs block.
    Words,
    /// A line inside a block of code.
    Code,
    /// The marks that open a block of code, with what follows ``` on their line (nothing for `~~~`).
    Opens(Option<&'a str>),
    /// The marks that close a block of code.
    Closes,
    /// The marks that open a tabs block.
    TabsOpen,
    /// The marks that close a tabs block.
    TabsClose,
}

/// Each line of `text` with what it is. A line of marks (``` or `~~~`)
/// opens or closes a block of code where it stands no further in than
/// `deepest` spaces (any white space before it, where that is `usize::MAX`),
/// as each reader has always had it; a block of code is
/// closed by the next such line. A line of three backticks or more that
/// says `tabs` after them, outside any block, opens a tabs block, and a line
/// of as many backticks or more and nothing else, outside any block of code
/// in it, closes it.
pub fn seen(text: &str, deepest: usize) -> Vec<(&str, Seen<'_>)> {
    let mut code = false;
    let mut tabs: Option<usize> = None;
    text.lines()
        .map(|line| {
            let lead = line.trim_start_matches(' ');
            let lead = if deepest == usize::MAX { lead.trim_start() } else { lead };
            let fence =
                line.len() - lead.len() <= deepest && (lead.starts_with("```") || lead.starts_with("~~~"));
            if !fence {
                return (line, if code { Seen::Code } else { Seen::Words });
            }
            if code {
                code = false;
                return (line, Seen::Closes);
            }
            let marks = lead.chars().take_while(|c| *c == '`').count();
            let after = lead[marks..].trim_end();
            match tabs {
                Some(opened) if marks >= opened && after.is_empty() => {
                    tabs = None;
                    return (line, Seen::TabsClose);
                }
                None if marks >= 3 && after.eq_ignore_ascii_case(TABS) => {
                    tabs = Some(marks);
                    return (line, Seen::TabsOpen);
                }
                _ => {}
            }
            code = true;
            (line, Seen::Opens(lead.strip_prefix("```")))
        })
        .collect()
}

/// A page's Markdown with each tabs block's marks taken out, an empty line
/// in place of each, so that what it holds is read as the page's own blocks:
/// every tab one after another under its heading, as a page written out or
/// printed shows them. A text with no tabs block is given back as it was.
pub fn opened(text: &str) -> std::borrow::Cow<'_, str> {
    let lines = seen(text, 3);
    if !lines.iter().any(|(_, seen)| *seen == Seen::TabsOpen) {
        return std::borrow::Cow::Borrowed(text);
    }
    let mut out: Vec<&str> = lines
        .iter()
        .map(|(line, seen)| if matches!(seen, Seen::TabsOpen | Seen::TabsClose) { "" } else { line })
        .collect();
    if text.ends_with('\n') {
        out.push("");
    }
    std::borrow::Cow::Owned(out.join("\n"))
}
