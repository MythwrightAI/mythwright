//! Two texts set side by side a line at a time, and three put together:
//! what one side changes against what both began from, what the other
//! changes against the same, and the two changes made one where they do
//! not meet. Where they do meet, a factory's own part (`shaped`) marks both
//! for the person to settle ([`merge`]); a topic's page written while it
//! was changed elsewhere keeps both, its writer's first ([`merge_both`]).
//!
//! Plain functions of text, with their cases in the suites (`shaped`'s
//! `merged.rs`, this crate's `merged.rs`).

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
    merging(base, theirs, new, |out, mine, was, now| {
        for (mark, side) in [(MINE, mine), (BEFORE, was), (BETWEEN, now)] {
            out.push_str(mark);
            out.push('\n');
            out.push_str(&ended(side));
        }
        out.push_str(NOW);
        out.push('\n');
    })
}

/// The same, where both changed a place differently keeping both with no
/// mark: what `mine` says there, then what `now` says, so that nothing of
/// either is lost and the text reads as words. `conflicts` says how many
/// such places there are, for whoever is to say so.
pub fn merge_both(base: &str, mine: &str, now: &str) -> Merged {
    merging(base, mine, now, |out, mine, _was, now| {
        out.push_str(&ended(mine));
        if !mine.is_empty() && !now.is_empty() {
            // A paragraph apart, so that the two are not read as one.
            out.push('\n');
        }
        out.push_str(&ended(now));
    })
}

/// Three texts put together a line at a time, `both` writing a place the
/// two sides changed differently.
fn merging(
    base: &str,
    theirs: &str,
    new: &str,
    both: impl Fn(&mut String, &[&str], &[&str], &[&str]),
) -> Merged {
    let mut text = String::new();
    let conflicts = walked(base, theirs, new, |part| match part {
        Part::Agreed(lines) => text.push_str(lines),
        Part::Both(mine, was, now) => both(&mut text, mine, was, now),
    });
    Merged { text, conflicts }
}

/// What a walk through three texts comes to at each place: what they come to where they agree, or each side and
/// what both began from where both changed it differently.
enum Part<'a> {
    Agreed(&'a str),
    Both(&'a [&'a str], &'a [&'a str], &'a [&'a str]),
}

/// Walks three texts a line at a time, telling `take` each place: how many places both sides changed differently.
fn walked(base: &str, theirs: &str, new: &str, mut take: impl FnMut(Part<'_>)) -> usize {
    let (lb, lt, ln) = (lines(base), lines(theirs), lines(new));
    let in_theirs = matched(&steps(&lb, &lt), lb.len());
    let in_new = matched(&steps(&lb, &ln), lb.len());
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
            take(Part::Agreed(&now.concat()));
        } else if now == was {
            take(Part::Agreed(&mine.concat()));
        } else {
            conflicts += 1;
            take(Part::Both(mine, was, now));
        }
        if stable.is_none() {
            break;
        }
        take(Part::Agreed(lb[k]));
        (i, t, n) = (k + 1, tk + 1, nk + 1);
    }
    conflicts
}

/// A place of two texts put together from what both began from.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(untagged)]
pub enum Place {
    /// What it says where the two agree, or where only one changed it.
    Agreed { agreed: String },
    /// Where both changed it differently: what `mine` says there, what it said before, and what `theirs` says.
    Both { mine: String, was: String, theirs: String },
}

/// `mine` and `theirs`, each changed from `base`, as the places they come to
/// in order: each run of what they agree on one place, and each place both
/// changed differently one of its own, for whoever is to choose there.
/// Put back together with every place's `agreed`, or one side of it, it is a
/// text again.
pub fn places(base: &str, mine: &str, theirs: &str) -> Vec<Place> {
    let mut out: Vec<Place> = Vec::new();
    walked(base, mine, theirs, |part| match part {
        Part::Agreed("") => {}
        Part::Agreed(lines) => match out.last_mut() {
            Some(Place::Agreed { agreed }) => agreed.push_str(lines),
            _ => out.push(Place::Agreed { agreed: lines.to_string() }),
        },
        Part::Both(mine, was, theirs) => {
            out.push(Place::Both { mine: mine.concat(), was: was.concat(), theirs: theirs.concat() })
        }
    });
    out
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
