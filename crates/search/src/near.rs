//! A word typed wrong, tried as a word the index holds near it: how far
//! two words are (letters put in, taken out, changed, or two side by side
//! swapped), how far a word may be from what is tried in its place, and
//! which of the index's words is tried.

/// How many edits make `one` into `other`: a letter put in, taken out or
/// changed, or two letters side by side swapped; more than `most` is
/// said as `most + 1`, as soon as it is known.
pub fn distance(one: &str, other: &str, most: usize) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (one.chars().collect(), other.chars().collect());
    if a.len().abs_diff(b.len()) > most {
        return most + 1;
    }
    let width = b.len() + 1;
    let mut rows = vec![vec![0usize; width]; a.len() + 1];
    for (j, cell) in rows[0].iter_mut().enumerate() {
        *cell = j;
    }
    for i in 1..=a.len() {
        rows[i][0] = i;
        let mut least = rows[i][0];
        for j in 1..=b.len() {
            let changed = usize::from(a[i - 1] != b[j - 1]);
            let mut best = (rows[i - 1][j] + 1).min(rows[i][j - 1] + 1).min(rows[i - 1][j - 1] + changed);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                best = best.min(rows[i - 2][j - 2] + 1);
            }
            rows[i][j] = best;
            least = least.min(best);
        }
        if least > most {
            return most + 1;
        }
    }
    rows[a.len()][b.len()].min(most + 1)
}

/// How many edits a word of so many letters may be from what is tried in
/// its place: none below `one_from`, one below `two_from`, two from there.
pub fn edits(letters: usize, one_from: usize, two_from: usize) -> usize {
    if letters >= two_from {
        2
    } else if letters >= one_from {
        1
    } else {
        0
    }
}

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
