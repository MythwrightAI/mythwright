//! What the factory's bot says to words near one of its commands and not
//! it: the command it would take, and, where the words put right are one
//! it reads, those words, for whoever said them to say again. It does
//! nothing of what it names: it has no model and does not guess, so what
//! is near is only said (`Unread::Near`), never done.
//!
//! Near is narrow, so that ordinary words to an agent are not taken for
//! a command: a command's own words written in capitals or with a stop
//! after them, its first word a letter or two wrong, words after the
//! command that it does not take, or a command said whole after a few
//! words of asking ("can you approve ask_1?").

use kernel::near::{distance, edits};

use crate::commanded::{Command, Reading, Unread, reading, takes};

/// What ends a sentence or a clause, and is no part of a command's word.
const STOPS: &[char] = &[',', '.', '!', '?', ':', ';'];

/// Every word a command is written with as it is: `board`, `move`, `approve`.
fn fixed() -> Vec<String> {
    let mut all: Vec<String> = takes()
        .iter()
        .flat_map(|(written, _)| {
            crate::taken::key(written).split(' ').map(str::to_string).collect::<Vec<_>>()
        })
        .collect();
    all.sort();
    all.dedup();
    all
}

/// What a line takes is for: `does` of its line in `takes`.
fn does(written: &str) -> &'static str {
    takes().into_iter().find(|(one, _)| *one == written).map_or("", |(_, does)| does)
}

/// Words as they would be typed again: one with a space in it quoted.
fn typed(words: &[String]) -> String {
    let each = words.iter().map(|word| match word.contains(char::is_whitespace) {
        true => format!("\"{word}\""),
        false => word.clone(),
    });
    each.collect::<Vec<_>>().join(" ")
}

/// Whether `words`, read by its line, is a command here: read, and taken
/// as one, not only begun as one.
fn reads(words: &[String], project: Option<&str>) -> Option<&'static str> {
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    match reading(&words, project) {
        Reading::Read(written, said) => Command::of(written, said, project).ok().map(|_| written),
        _ => None,
    }
}

/// Words that begin as a command is written (`written`) and are wrong for
/// it, as `why` says: that, and where fewer of the same words would be
/// that command, those. Fewer that are another command are not offered:
/// `board move` said with no card is not the board, in a project's channel.
pub(crate) fn shorter(words: &[&str], project: Option<&str>, written: &str, why: String) -> Unread {
    // In a project's channel, words that are the command for another project are that, and nothing shorter: fewer
    // of them would read the other's name as something of this one's.
    if let Some(within) = project
        && let Reading::Read(_, said) = reading(words, None)
        && !said.word("project").is_empty()
        && said.word("project") != within
    {
        return Unread::Elsewhere(crate::commanded::elsewhere(
            within,
            &format!("`{}` is another project", said.word("project")),
        ));
    }
    let owned: Vec<String> = words.iter().map(|word| word.to_string()).collect();
    for end in (1..owned.len()).rev() {
        if reads(&owned[..end], project) == Some(written) {
            return Unread::Near(format!("{why} Did you mean `{}`?", typed(&owned[..end])));
        }
    }
    Unread::Wrong(why)
}

/// Words no command begins with: the command they are near, where they
/// are near one, and otherwise that they are none.
pub(crate) fn near(words: &[&str], project: Option<&str>) -> Unread {
    let fixed = fixed();
    let firsts: Vec<String> =
        takes().iter().filter_map(|(written, _)| written.split(' ').next()).map(str::to_string).collect();
    for start in 0..words.len() {
        // A command's own words, put right where it begins: their capitals, and a stop after them. What
        // follows them is somebody's own words, kept as they were said.
        let mut leading = true;
        let mut tried: Vec<String> = words[start..]
            .iter()
            .map(|word| {
                let plain = word.trim_matches(STOPS).to_lowercase();
                leading = leading && fixed.contains(&plain);
                if leading { plain } else { word.to_string() }
            })
            .collect();
        if let Some(last) = tried.last_mut() {
            *last = last.trim_end_matches(STOPS).to_string();
        }
        if !fixed.contains(&tried[0]) {
            // Only the first word said may be a letter or two wrong: one later is somebody's own words.
            if start > 0 {
                continue;
            }
            // None below five letters: a short word wrong is as often another word.
            let most = edits(tried[0].chars().count(), 5, 7);
            let nearest = firsts
                .iter()
                .map(|first| (distance(&tried[0].to_lowercase(), first, most), first))
                .filter(|(away, _)| *away <= most)
                .min_by_key(|(away, _)| *away);
            let Some((_, first)) = nearest else { continue };
            tried[0] = first.clone();
        }
        if let Some(written) = reads(&tried, project) {
            return Unread::Near(format!(
                "I did not take that as a command, and I do not guess: did you mean `{}`? That is `{written}`: {}.",
                typed(&tried),
                does(written)
            ));
        }
        // Begun as one at the start, it is named with what is wrong; later, it is somebody's words.
        if start > 0 {
            continue;
        }
        let tried: Vec<&str> = tried.iter().map(String::as_str).collect();
        if let Reading::Wrong(written, why) = reading(&tried, project) {
            return Unread::Near(format!(
                "I did not take that as a command: the nearest I take is `{written}`, {}, and of that: {why}",
                does(written)
            ));
        }
    }
    Unread::Unknown("I did not take that as a command.".into())
}
