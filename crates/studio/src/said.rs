//! What was said on a record, read from its history for whoever is to be
//! told it: an agent given a card again is told what others said on it
//! since its last turn (`record.said`). Which lines those are is worked
//! out of the lines by `kernel::parts::discussed`, with its cases; the
//! action is `acting`'s.

use kernel::parts::Line;

use crate::history;

/// A record's history as `kernel::parts` goes by it.
pub fn lines(history: &[history::Line]) -> Vec<Line> {
    let each = history.iter().map(|line| Line {
        seq: line.seq,
        ..Line::of(&line.topic, line.actor.as_deref().unwrap_or_default(), &line.who, line.ts, &line.data)
    });
    each.collect()
}
