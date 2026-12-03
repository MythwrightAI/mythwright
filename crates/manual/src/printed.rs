//! What the command line prints with: lines in columns, a duration, an
//! amount, how long ago. Plain functions of what they are given; they came
//! out of the command line (`cli`'s `client.rs`) when that crate was at its
//! ceiling, so that what prints a thing can live with the thing.

/// Lines of text in columns, each as wide as its widest cell.
pub fn table(rows: &[Vec<String>]) -> String {
    let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
    let widths: Vec<usize> = (0..columns)
        .map(|column| {
            rows.iter().filter_map(|row| row.get(column)).map(|cell| cell.chars().count()).max().unwrap_or(0)
        })
        .collect();
    rows.iter()
        .map(|row| {
            let cells: Vec<String> = row
                .iter()
                .enumerate()
                .map(|(column, cell)| {
                    // The last column is not padded, so lines have no trailing spaces.
                    if column + 1 == row.len() {
                        cell.clone()
                    } else {
                        format!("{cell:<width$}", width = widths[column])
                    }
                })
                .collect();
            cells.join("  ").trim_end().to_string()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// A duration in milliseconds, in the largest units that keep it short.
pub fn took(ms: i64) -> String {
    match ms {
        ..1_000 => format!("{ms}ms"),
        1_000..60_000 => format!("{:.1}s", ms as f64 / 1000.0),
        _ => kernel::duration::format((ms as u64 / 1000) * 1000),
    }
}

/// A number with its thousands told apart: `1,204,000`.
pub fn grouped(whole: u64) -> String {
    let digits = whole.to_string();
    let mut said = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            said.push(',');
        }
        said.push(digit);
    }
    said
}

/// An amount of something that is not a length of time, as the daemon
/// says what a measurement is of (`unit`): money with its sign, anything
/// else as a number, whole once it is large enough for the rest not to
/// matter.
pub fn amount(value: f64, unit: &str) -> String {
    let number = match value.abs() {
        size if size >= 100.0 => grouped(value.round() as u64),
        size if size >= 1.0 => format!("{value:.2}"),
        _ => {
            let small = format!("{value:.4}");
            let small = small.trim_end_matches('0');
            // Never less than two places: `0.50`, not `0.5`.
            let places = small.split_once('.').map_or(0, |(_, places)| places.len());
            format!("{small}{}", "0".repeat(2usize.saturating_sub(places)))
        }
    };
    match unit {
        "usd" => format!("${number}"),
        _ => number,
    }
}

/// A timestamp as a short "how long ago".
pub fn ago(now_ms: i64, then_ms: i64) -> String {
    let seconds = ((now_ms - then_ms) / 1000).max(0);
    match seconds {
        0..60 => format!("{seconds}s ago"),
        60..3600 => format!("{}m ago", seconds / 60),
        3600..86_400 => format!("{}h ago", seconds / 3600),
        _ => format!("{}d ago", seconds / 86_400),
    }
}

pub fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis() as i64)
}
