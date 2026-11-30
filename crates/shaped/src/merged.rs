//! Two texts set side by side a line at a time, and three put together:
//! what a part's new version changes against what it began from, what the
//! factory's own copy changes against the same, and the two changes made
//! one where they do not meet, marked where they do.
//!
//! Plain functions of text, with their cases in the suite (`merged.rs`).

/// What one line of the first text, or the second, is to the other.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Step {
    Same(usize, usize),
    Gone(usize),
    Came(usize),
}

/// The lines of a text, each with its end.
pub fn lines(text: &str) -> Vec<&str> {
    text.split_inclusive('\n').collect()
}

/// The steps from `a` to `b`, by the longest run of lines the two have in
/// common, in order; what both begin and end with is taken first.
fn steps(a: &[&str], b: &[&str]) -> Vec<Step> {
    let start = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let end = a[start..].iter().rev().zip(b[start..].iter().rev()).take_while(|(x, y)| x == y).count();
    let (inner_a, inner_b) = (&a[start..a.len() - end], &b[start..b.len() - end]);
    let (n, m) = (inner_a.len(), inner_b.len());
    // How many lines the rest of each have in common, from each place on.
    let mut common = vec![0u32; (n + 1) * (m + 1)];
    let at = |i: usize, j: usize| i * (m + 1) + j;
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            common[at(i, j)] = if inner_a[i] == inner_b[j] {
                common[at(i + 1, j + 1)] + 1
            } else {
                common[at(i + 1, j)].max(common[at(i, j + 1)])
            };
        }
    }
    let mut out: Vec<Step> = (0..start).map(|i| Step::Same(i, i)).collect();
    let (mut i, mut j) = (0, 0);
    while i < n || j < m {
        if i < n && j < m && inner_a[i] == inner_b[j] {
            out.push(Step::Same(start + i, start + j));
            i += 1;
            j += 1;
        } else if i < n && (j == m || common[at(i + 1, j)] >= common[at(i, j + 1)]) {
            out.push(Step::Gone(start + i));
            i += 1;
        } else {
            out.push(Step::Came(start + j));
            j += 1;
        }
    }
    out.extend((0..end).map(|k| Step::Same(a.len() - end + k, b.len() - end + k)));
    out
}

/// What `b` changes of `a`, as a unified diff with three lines about each
/// change, headed by what each is called; nothing where they are the same.
pub fn diff(a: &str, b: &str, called_a: &str, called_b: &str) -> String {
    let (la, lb) = (lines(a), lines(b));
    let all = steps(&la, &lb);
    let changed: Vec<usize> = all
        .iter()
        .enumerate()
        .filter(|(_, step)| !matches!(step, Step::Same(..)))
        .map(|(at, _)| at)
        .collect();
    if changed.is_empty() {
        return String::new();
    }
    const ABOUT: usize = 3;
    // Changes near enough to share what is about them are one piece.
    let mut pieces: Vec<(usize, usize)> = Vec::new();
    for at in changed {
        let (from, to) = (at.saturating_sub(ABOUT), (at + ABOUT + 1).min(all.len()));
        match pieces.last_mut() {
            Some(last) if from <= last.1 => last.1 = to,
            _ => pieces.push((from, to)),
        }
    }
    let mut out = format!("--- {called_a}\n+++ {called_b}\n");
    for (from, to) in pieces {
        let piece = &all[from..to];
        let first_a = piece.iter().find_map(|step| match step {
            Step::Same(i, _) | Step::Gone(i) => Some(*i),
            Step::Came(_) => None,
        });
        let first_b = piece.iter().find_map(|step| match step {
            Step::Same(_, j) | Step::Came(j) => Some(*j),
            Step::Gone(_) => None,
        });
        let count_a = piece.iter().filter(|step| !matches!(step, Step::Came(_))).count();
        let count_b = piece.iter().filter(|step| !matches!(step, Step::Gone(_))).count();
        let start = |first: Option<usize>, count: usize| match (first, count) {
            (_, 0) => first.unwrap_or(0),
            (Some(first), _) => first + 1,
            (None, _) => 0,
        };
        out.push_str(&format!(
            "@@ -{},{count_a} +{},{count_b} @@\n",
            start(first_a, count_a),
            start(first_b, count_b)
        ));
        for step in piece {
            let (mark, line) = match step {
                Step::Same(i, _) => (' ', la[*i]),
                Step::Gone(i) => ('-', la[*i]),
                Step::Came(j) => ('+', lb[*j]),
            };
            out.push(mark);
            out.push_str(line);
            if !line.ends_with('\n') {
                out.push_str("\n\\ No newline at end of file\n");
            }
        }
    }
    out
}

/// What three texts come to put together.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Merged {
    /// The text: each change of either side to `base` where only one side
    /// changed a place, and where both changed it differently, both, marked.
    pub text: String,
    /// How many places both changed differently.
    pub conflicts: usize,
}

/// The lines that open, divide and close a place both sides changed.
pub const MINE: &str = "<<<<<<< yours";
pub const BEFORE: &str = "||||||| as it shipped before";
pub const BETWEEN: &str = "=======";
pub const NOW: &str = ">>>>>>> as it ships now";

/// Where `base` is what both began from, `theirs` one side's text and
/// `new` the other's: put together a line at a time.
pub fn merge(base: &str, theirs: &str, new: &str) -> Merged {
    let (lb, lt, ln) = (lines(base), lines(theirs), lines(new));
    let in_theirs = matched(&steps(&lb, &lt), lb.len());
    let in_new = matched(&steps(&lb, &ln), lb.len());
    let mut out = String::new();
    let mut conflicts = 0;
    let (mut i, mut t, mut n) = (0, 0, 0);
    loop {
        // The next line of the base that neither side changed.
        let stable = (i..lb.len()).find(|&k| in_theirs[k].is_some() && in_new[k].is_some());
        let (k, tk, nk) = match stable {
            Some(k) => (k, in_theirs[k].unwrap_or(lt.len()), in_new[k].unwrap_or(ln.len())),
            None => (lb.len(), lt.len(), ln.len()),
        };
        let (was, mine, now) = (&lb[i..k], &lt[t..tk], &ln[n..nk]);
        if mine == was || mine == now {
            out.push_str(&now.concat());
        } else if now == was {
            out.push_str(&mine.concat());
        } else {
            conflicts += 1;
            for (mark, side) in [(MINE, mine), (BEFORE, was), (BETWEEN, now)] {
                out.push_str(mark);
                out.push('\n');
                out.push_str(&ended(side));
            }
            out.push_str(NOW);
            out.push('\n');
        }
        if stable.is_none() {
            break;
        }
        out.push_str(lb[k]);
        (i, t, n) = (k + 1, tk + 1, nk + 1);
    }
    Merged { text: out, conflicts }
}

/// The lines, the last ended where it was not: what a mark follows begins
/// a line of its own.
fn ended(side: &[&str]) -> String {
    let mut text = side.concat();
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text
}

/// For each line of the first text, the line of the second it is, where
/// it is one.
fn matched(steps: &[Step], len: usize) -> Vec<Option<usize>> {
    let mut found = vec![None; len];
    for step in steps {
        if let Step::Same(i, j) = step {
            found[*i] = Some(*j);
        }
    }
    found
}

/// Whether a text still holds a place both sides changed, as [`merge`]
/// marks one.
pub fn has_conflicts(text: &str) -> bool {
    let mut marks = text.lines().filter(|line| line.starts_with(MINE) || line.starts_with(NOW));
    marks.next().is_some() && marks.next().is_some()
}
