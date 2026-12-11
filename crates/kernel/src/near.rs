//! How far two words are: letters put in, taken out or changed, or two
//! side by side swapped; and how far a word may be from what is tried in
//! its place. Asked by search, for a word typed wrong, and by the factory's
//! bot, for a command typed nearly right.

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
