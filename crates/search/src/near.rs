//! A word typed wrong, tried as a word the index holds near it: which of
//! the index's words is tried. How far two words are, and how far one may
//! be from what is tried in its place, are `kernel::near`'s, which the
//! factory's bot asks too.

pub use kernel::near::{distance, edits};

/// Of `held` (the index's words, each with how many entries say it), the
/// one to try in place of `word`: the fewest edits away, at most
/// `most`, then the one most entries say, then the first in order. A
/// word that is a beginning (`prefix`) is held against as much of each
/// as it has letters, and gives the whole of the one tried.
pub fn nearest(word: &str, prefix: bool, held: &[(String, u64)], most: usize) -> Option<String> {
    if most == 0 {
        return None;
    }
    let word = word.to_lowercase();
    let letters = word.chars().count();
    let mut best: Option<(usize, u64, &str)> = None;
    for (term, entries) in held {
        if *term == word {
            continue;
        }
        let away = if prefix {
            // As much of it as was typed, a letter more or less.
            (letters.saturating_sub(1)..=letters + 1)
                .map(|take| distance(&word, &term.chars().take(take).collect::<String>(), most))
                .min()
                .unwrap_or(most + 1)
        } else {
            distance(&word, term, most)
        };
        if away > most {
            continue;
        }
        let better = match best {
            None => true,
            Some((was, said, _)) => away < was || (away == was && *entries > said),
        };
        if better {
            best = Some((away, *entries, term));
        }
    }
    best.map(|(_, _, term)| term.to_string())
}
