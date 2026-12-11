//! What a `date` field keeps: a day (`2026-11-30`), or a day with the time
//! it was at (`2026-11-30T18:17`, `2026-11-30T18:17:05+01:00`,
//! `2026-11-30T17:17:05Z`), as ISO 8601 writes one (card 1093: a merge
//! train's Landed, a build's Date).
//!
//! The words are kept as they came, so a table sorts them as words: a day
//! before every time of it, and times of one zone in order. The first ten
//! letters are always the day, which is what a filter, a calendar and a
//! group go by; the client says the time in the reader's zone where the
//! words say theirs.

/// Whether text is a day as a date field keeps one: `2026-11-30`.
pub fn is_day(text: &str) -> bool {
    let parts: Vec<&str> = text.split('-').collect();
    match parts.as_slice() {
        [year, month, day] => {
            number(year, 4).is_some()
                && number(month, 2).is_some_and(|month| (1..=12).contains(&month))
                && number(day, 2).is_some_and(|day| (1..=31).contains(&day))
        }
        _ => false,
    }
}

/// Whether text is a day with its time, as a date field keeps one: the
/// day, `T`, hours and minutes, seconds (with a fraction) where said, and
/// the zone (`Z`, `+01:00`) where said.
pub fn is_moment(text: &str) -> bool {
    let Some((day, time)) = text.split_once('T') else { return false };
    if !is_day(day) {
        return false;
    }
    let (clock, zone) = match time.find(['Z', '+', '-']) {
        Some(at) => time.split_at(at),
        None => (time, ""),
    };
    let zoned = match zone.as_bytes() {
        [] | [b'Z'] => true,
        [b'+' | b'-', ..] => {
            let (hours, minutes) = (zone.get(1..3).unwrap_or(""), zone.get(4..).unwrap_or(""));
            zone.get(3..4) == Some(":") && within(hours, 23) && within(minutes, 59)
        }
        _ => false,
    };
    let (whole, fraction) = clock.split_once('.').unwrap_or((clock, "0"));
    // Hours, minutes and seconds where said: what is between the colons.
    let parts: Vec<&str> = whole.split(COLON).collect();
    let clocked = match parts.as_slice() {
        [hours, minutes] => within(hours, 23) && within(minutes, 59),
        [hours, minutes, seconds] => within(hours, 23) && within(minutes, 59) && within(seconds, 60),
        _ => false,
    };
    let fraction = (1..=9).contains(&fraction.len()) && fraction.bytes().all(|byte| byte.is_ascii_digit());
    zoned && clocked && fraction && (!clock.contains('.') || parts.len() == 3)
}

/// Whether text is what a date field keeps: a day, or a day with its time.
pub fn is_date(text: &str) -> bool {
    is_day(text) || is_moment(text)
}

const COLON: char = ':';

fn number(part: &str, digits: usize) -> Option<u32> {
    (part.len() == digits && part.bytes().all(|byte| byte.is_ascii_digit()))
        .then(|| part.parse().ok())
        .flatten()
}

fn within(part: &str, most: u32) -> bool {
    number(part, 2).is_some_and(|value| value <= most)
}
