//! What a search costs (card 1299): the times the measuring set's run
//! wrote (`crates/sifted/tests/suite/timed.rs`), put together as p50 and
//! p95 a group and a query, cold and warm; the history they are kept in;
//! and the `budget` gate holding the last run to `build-budget.toml`.
//!
//! The times are held only where the machine was quiet as the run began
//! and as it ended, as the other budgets' times are; what each query finds
//! is held in every gate by the test itself, whatever the machine.

use std::collections::BTreeMap;

/// The history, a row a group and a query of each mode a run.
pub const HISTORY: &str = "docs/search-history.csv";
pub const COLUMNS: &str =
    "date,at,commit,mode,group,what,samples,p50_ms,p95_ms,entries,profile,cpus,load,quiet";
/// What a group's own row says in `what`, where a query's says its id.
pub const GROUP: &str = "all";
/// The modes, in the order they are said.
pub const MODES: &[&str] = &["cold", "warm"];

/// One query asked once, as the run wrote it.
#[derive(Clone, Debug, PartialEq)]
pub struct Sample {
    pub mode: String,
    pub group: String,
    pub query: String,
    pub ms: f64,
}

/// What the run wrote: what was measured on (`entries`, `bytes`,
/// `seeding_ms`, ...) and the samples, in the order they were taken.
pub fn samples(text: &str) -> Result<(BTreeMap<String, String>, Vec<Sample>), String> {
    let mut said = BTreeMap::new();
    let mut samples = Vec::new();
    for (at, line) in text.lines().enumerate().filter(|(_, line)| !line.trim().is_empty()) {
        if let Some(head) = line.strip_prefix("# ") {
            if let Some((name, value)) = head.split_once('\t') {
                said.insert(name.to_string(), value.to_string());
            }
            continue;
        }
        let cells: Vec<&str> = line.split('\t').collect();
        let ms = cells.get(4).and_then(|ms| ms.parse::<f64>().ok());
        match (cells.as_slice(), ms) {
            ([mode, group, query, _, _], Some(ms)) => samples.push(Sample {
                mode: mode.to_string(),
                group: group.to_string(),
                query: query.to_string(),
                ms,
            }),
            _ => {
                return Err(format!(
                    "line {} of the times does not read as mode, group, query, pass and ms: {line}",
                    at + 1
                ));
            }
        }
    }
    if samples.is_empty() {
        return Err("the run wrote no times".into());
    }
    Ok((said, samples))
}

/// The value at percent `p` of `values` by the nearest rank: the smallest
/// that at least `p` percent of them are at or under. Nothing of none.
pub fn percentile(values: &[f64], p: f64) -> Option<f64> {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let rank = ((p / 100.0) * sorted.len() as f64).ceil().max(1.0) as usize;
    sorted.get(rank.min(sorted.len()).checked_sub(1)?).copied()
}

/// A row of the history: a group (`what` is [`GROUP`]) or a query of one,
/// cold or warm, in one run.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Row {
    pub date: String,
    pub at: String,
    pub commit: String,
    pub mode: String,
    pub group: String,
    pub what: String,
    pub samples: usize,
    pub p50_ms: f64,
    pub p95_ms: f64,
    pub entries: usize,
    pub profile: String,
    pub cpus: usize,
    pub load: Option<f64>,
    pub quiet: bool,
}

impl Row {
    pub fn csv(&self) -> String {
        format!(
            "{},{},{},{},{},{},{},{:.2},{:.2},{},{},{},{},{}",
            self.date,
            self.at,
            self.commit,
            self.mode,
            self.group,
            self.what,
            self.samples,
            self.p50_ms,
            self.p95_ms,
            self.entries,
            self.profile,
            self.cpus,
            self.load.map_or(String::new(), |load| format!("{load:.2}")),
            self.quiet
        )
    }

    pub fn read(line: &str) -> Option<Row> {
        let cells: Vec<&str> = line.split(',').collect();
        if cells.len() != COLUMNS.split(',').count() {
            return None;
        }
        Some(Row {
            date: cells[0].to_string(),
            at: cells[1].to_string(),
            commit: cells[2].to_string(),
            mode: cells[3].to_string(),
            group: cells[4].to_string(),
            what: cells[5].to_string(),
            samples: cells[6].parse().ok()?,
            p50_ms: cells[7].parse().ok()?,
            p95_ms: cells[8].parse().ok()?,
            entries: cells[9].parse().ok()?,
            profile: cells[10].to_string(),
            cpus: cells[11].parse().ok()?,
            load: cells[12].parse().ok(),
            quiet: cells[13] == "true",
        })
    }

    /// Whether it is a group's row, which the budget holds.
    pub fn is_group(&self) -> bool {
        self.what == GROUP
    }

    /// What it is held to in the budget: `search_warm_short_p95_ms`.
    pub fn key(&self, figure: &str) -> String {
        format!("search_{}_{}_{figure}_ms", self.mode, self.group)
    }
}

/// The rows of `samples`, each filled from `like` but for what it is of:
/// for each mode, each group's row and then its queries', groups and
/// queries in the order they were first asked.
pub fn rows(samples: &[Sample], like: &Row) -> Vec<Row> {
    let mut order: Vec<(&str, &str)> = Vec::new();
    for sample in samples {
        if !order.contains(&(sample.group.as_str(), sample.query.as_str())) {
            order.push((&sample.group, &sample.query));
        }
    }
    let mut groups: Vec<&str> = Vec::new();
    for (group, _) in &order {
        if !groups.contains(group) {
            groups.push(group);
        }
    }
    let row = |mode: &str, group: &str, what: &str, times: Vec<f64>| Row {
        mode: mode.to_string(),
        group: group.to_string(),
        what: what.to_string(),
        samples: times.len(),
        p50_ms: percentile(&times, 50.0).unwrap_or_default(),
        p95_ms: percentile(&times, 95.0).unwrap_or_default(),
        ..like.clone()
    };
    let mut rows = Vec::new();
    for mode in MODES.iter().filter(|mode| samples.iter().any(|sample| sample.mode == **mode)) {
        let of = |test: &dyn Fn(&Sample) -> bool| -> Vec<f64> {
            samples
                .iter()
                .filter(|sample| sample.mode == *mode && test(sample))
                .map(|sample| sample.ms)
                .collect()
        };
        for group in &groups {
            rows.push(row(mode, group, GROUP, of(&|sample| sample.group == *group)));
            for (_, query) in order.iter().filter(|(of_group, _)| of_group == group) {
                rows.push(row(mode, group, query, of(&|sample| sample.query == *query)));
            }
        }
    }
    rows
}

pub fn history(text: &str) -> Vec<Row> {
    text.lines().skip(1).filter_map(Row::read).collect()
}

/// The rows of the last run in the history.
pub fn last_run(rows: &[Row]) -> &[Row] {
    let Some(last) = rows.last() else { return &[] };
    let from = rows.iter().rposition(|row| row.at != last.at).map_or(0, |at| at + 1);
    &rows[from..]
}

/// A figure of the budget, by its name, wherever in the file it is.
fn figure(budget: &str, key: &str) -> Option<f64> {
    budget.lines().find_map(|line| {
        let (name, value) = line.split_once('=')?;
        (name.trim() == key).then(|| value.trim().parse().ok())?
    })
}

/// What the `budget` gate holds of the last run of `history`: each group's
/// p50 and p95, cold and warm, to its figure in `budget`, where the run was
/// quiet; a group with no figure is a problem quiet or not, so that a group
/// added to the set is given one. Problems, a sentence each, and what to
/// say where there are none. Nothing at all where the budget holds no
/// search.
pub fn held(budget: &str, history: &str) -> (Vec<String>, Option<String>) {
    if !budget.lines().any(|line| line.trim_start().starts_with("search_")) {
        return (Vec::new(), None);
    }
    let rows = self::history(history);
    let run = last_run(&rows);
    let Some(first) = run.first() else {
        return (
            vec![format!(
                "search has not been measured yet; run `cargo xtask search-costs`, which starts {HISTORY}"
            )],
            None,
        );
    };
    let mut problems = Vec::new();
    for row in run.iter().filter(|row| row.is_group()) {
        for (name, value) in [("p50", row.p50_ms), ("p95", row.p95_ms)] {
            let key = row.key(name);
            match figure(budget, &key) {
                None => problems.push(format!(
                    "the search's {} queries were measured {} and build-budget.toml holds no `{key}`: give it one from a quiet run, with the room the other figures have",
                    row.group, row.mode
                )),
                Some(may) if first.quiet && value > may => problems.push(format!(
                    "the search's {} queries took {value:.1} ms at {name} {} on {} at {} (quiet), and may take {may:.0} ms. `cargo xtask search-costs` says each query's; find what made them slower before raising `{key}` in build-budget.toml",
                    row.group, row.mode, first.date, first.commit
                )),
                Some(_) => {}
            }
        }
    }
    let worst = |mode: &str| {
        run.iter()
            .filter(|row| row.is_group() && row.mode == mode)
            .max_by(|one, other| one.p95_ms.total_cmp(&other.p95_ms))
            .map_or("not measured".to_string(), |row| format!("{:.1} ms ({})", row.p95_ms, row.group))
    };
    let held = if first.quiet {
        "quiet".to_string()
    } else {
        format!(
            "busy at a load of {}, its times not held",
            first.load.map_or("not said".into(), |load| format!("{load:.1}"))
        )
    };
    let note = format!(
        "a search's worst p95 {} cold and {} warm, measured {} at {} ({held})",
        worst("cold"),
        worst("warm"),
        first.date,
        first.commit
    );
    (problems, Some(note))
}
