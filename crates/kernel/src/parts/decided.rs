//! What each card of a told line's part of cards came to, worked out of
//! what its history says since the line was told: passed, failed, or still
//! to be decided. Nothing is stored for it. A card is passed or failed at
//! many doors (the line, the card's own page, a terminal, the board), and
//! every one of them is in its history, so the line says the same of it
//! whichever was used.

use super::{Cards, Line, Verdict};

/// The last verdict on a card since its line was told.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decided {
    pub verdict: Verdict,
    /// Who decided it, by name, and as an actor.
    pub who: String,
    pub actor: String,
    pub ts: i64,
    /// Why, as it was said with it: of a card failed, what is wrong.
    pub why: String,
    /// Whether it is what the card comes to now. A card brought back where
    /// the line found it, or asked about again, is to be decided again, and
    /// this is only what was said of it last.
    pub stands: bool,
}

/// When a line was first told, and when it was last: told again, it asks
/// of its cards again.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Told {
    pub first: i64,
    pub last: i64,
}

const MOVED: &str = "board.item.moved";
pub(super) const APPROVED: &str = "card.approved";
/// A card failed where it stands, moved nowhere by it.
pub const FAILED: &str = "card.failed";

impl Cards {
    /// What a card in `status` came to since the line was told, by its
    /// history (`lines`, oldest first); nothing where nobody decided it.
    ///
    /// A review approval counts only with a move to pass_to. Moved out of the column the line
    /// found it in to where a failed card goes, it is failed, with what was
    /// said as it was moved; moved to where a passed one goes, it is passed.
    /// Any other move decides nothing. Failed where it stood, it is failed
    /// until it moves on from there, which is it brought back.
    pub fn decided(&self, lines: &[Line], status: &str, told: Told) -> Option<Decided> {
        // Of a label's, a card that was given the label after is the line's from then on only.
        let given = lines.iter().rposition(|line| !self.label.is_empty() && line.gives(&self.label));
        let lines = &lines[given.map_or(0, |at| at + 1)..];
        let home = self.found_in(lines, status, told);
        let mut last: Option<Decided> = None;
        let mut where_it_stood = false;
        let mut asked_again = false;
        let mut review = None;
        // Telling and history share only millisecond timestamps. Include ties,
        // even if the verdict came just before the telling in that millisecond.
        for line in lines.iter().filter(|line| line.ts >= told.first) {
            if !asked_again && line.ts >= told.last {
                asked_again = true;
                review = None;
                last.iter_mut().for_each(|last| last.stands = false);
            }
            if line.topic == APPROVED && !line.through.is_empty() {
                review = Some(line);
                continue;
            }
            if line.topic == MOVED && line.from == line.to {
                continue;
            }
            if !matches!(line.topic.as_str(), MOVED | APPROVED | FAILED) {
                continue;
            }
            let pending = review.take();
            if where_it_stood && line.topic == MOVED {
                last.iter_mut().for_each(|last| last.stands = false);
                where_it_stood = false;
                continue;
            }
            let left = line.topic == MOVED && line.from == home && line.to != home;
            let mut source = line;
            let verdict = match line.topic.as_str() {
                APPROVED => Verdict::Pass,
                FAILED => Verdict::Fail,
                MOVED if line.to == home => {
                    last.iter_mut().for_each(|last| last.stands = false);
                    continue;
                }
                _ if left && line.to == self.fail_to => Verdict::Fail,
                // Where an approval took it there, the approval is what is said of it.
                _ if left && !self.pass_to.is_empty() && line.to == self.pass_to => {
                    if last.as_ref().is_some_and(|last| last.stands && last.verdict == Verdict::Pass) {
                        continue;
                    }
                    source = pending.unwrap_or(line);
                    Verdict::Pass
                }
                _ => continue,
            };
            where_it_stood = line.topic == FAILED;
            last = Some(Decided {
                verdict,
                who: [&source.by, &source.who, &source.actor]
                    .into_iter()
                    .find(|who| !who.is_empty())
                    .cloned()
                    .unwrap_or_default(),
                actor: source.actor.clone(),
                ts: source.ts,
                why: source.why.trim().to_string(),
                stands: true,
            });
        }
        // Told again after everything that was said of it, it is asked about again.
        if !asked_again && told.last > told.first {
            last.iter_mut().for_each(|last| last.stands = false);
        }
        last
    }

    /// The column the line found a card in: the part's, or of a label's the
    /// one the card first left since the line was told, or is in still.
    fn found_in(&self, lines: &[Line], status: &str, told: Told) -> String {
        if !self.column.is_empty() {
            return self.column.clone();
        }
        let first = lines.iter().find(|line| line.topic == MOVED && line.ts >= told.last);
        first.map_or(status, |line| line.from.as_str()).to_string()
    }

    /// Whether a card still waits to be decided from the line: it is one
    /// the part lists where it is now, and no verdict on it stands.
    pub fn waits(&self, status: &str, labels: &[String], decided: Option<&Decided>) -> bool {
        self.lists(status, labels) && !decided.is_some_and(|decided| decided.stands)
    }
}

/// How many of a part's cards wait to be decided, in words: `1 of 2 left`,
/// or `none left`; nothing of a part that lists none.
pub fn left(waiting: usize, of: usize) -> String {
    match (waiting, of) {
        (_, 0) => String::new(),
        (0, _) => "none left".to_string(),
        (waiting, of) => format!("{waiting} of {of} left"),
    }
}
