//! What `cargo xtask rate` works out, as functions: the steps it is asked
//! for, and what one step came to from what was counted while it ran.
//!
//! A step is a rate (cards made ready a second) and a number of cards to
//! keep in flight. The stand-in agents are held for as long as makes that
//! number by Little's law (in flight = rate x time in flight), so the
//! factory has as many cards under way at once as it was asked to keep;
//! everything the factory does on top of the agents' time is its own
//! share. What is counted of each card is when it was asked for, when its
//! worker and its reviewer were each started and let go, and when the
//! command laid in after its merge ran; of the daemon, a sample a second
//! from `/proc`. The program that runs the steps is `rating.rs`.

use std::fmt::Write as _;

use crate::json::{Json, quoted};

/// The steps a run takes when none are named: from a card every ten
/// seconds to three a second, and from ten cards in flight to a thousand.
/// 0.35 a second is 30,000 merges a day.
pub const BASELINE: &str = "0.1x10,0.35x100,1x100,3x100,3x500,3x1000";

/// How long past the agents' own time a card is given to be through,
/// before what is counted is taken as the steady state.
pub const SETTLING_S: f64 = 30.0;

/// The most agents a row of the fleet's team may bring up
/// (`deciding::counted::MOST`): a row asked for more is refused where it
/// is written.
pub const MOST_OF_A_ROLE: u32 = 1000;

/// The least steady time a step must leave, for its figures to be read.
pub const LEAST_WINDOW_S: f64 = 60.0;

/// One step of a run.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    /// Cards made ready a second.
    pub rate: f64,
    /// Cards to be in flight at once, from made ready to merged.
    pub in_flight: u32,
}

impl Step {
    /// How long each worker is held: what keeps `in_flight` cards under
    /// way at `rate`, or, where that would need more workers than a role
    /// may have, what keeps nine in ten of them busy.
    pub fn agent_s(&self) -> f64 {
        (f64::from(self.in_flight) / self.rate).min(0.9 * f64::from(self.workers()) / self.rate)
    }

    /// Workers enough that no card waits for one: a fifth more than are
    /// held at once, and two; and no more than a role may have.
    pub fn workers(&self) -> u32 {
        (self.in_flight + self.in_flight.div_ceil(5) + 2).min(MOST_OF_A_ROLE)
    }

    /// Reviewers enough for reviews that answer at once: four seconds'
    /// worth of cards, and never fewer than two.
    pub fn reviewers(&self) -> u32 {
        ((self.rate * 4.0).ceil() as u32).max(2)
    }

    /// When the steady state is taken to begin, in seconds from the first
    /// card: once the first cards have had their agents' time and some.
    pub fn steady_from(&self) -> f64 {
        self.agent_s() + SETTLING_S
    }

    /// How long a step must run to leave a steady window to read.
    pub fn least_span(&self) -> f64 {
        self.steady_from() + LEAST_WINDOW_S
    }

    pub fn name(&self) -> String {
        format!("{}/s, {} in flight", trimmed(self.rate), self.in_flight)
    }
}

/// A number with no zeros after its point.
fn trimmed(number: f64) -> String {
    let text = format!("{number:.3}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// Steps as they are said: `RATExIN_FLIGHT`, with commas between
/// (`0.35x100,3x1000`).
pub fn steps(said: &str) -> Result<Vec<Step>, String> {
    let mut steps = Vec::new();
    for part in said.split(',').map(str::trim).filter(|part| !part.is_empty()) {
        let (rate, in_flight) = part
            .split_once('x')
            .ok_or_else(|| format!("`{part}` is not a step: say one as RATExIN_FLIGHT, as `0.35x100`"))?;
        let rate: f64 =
            rate.parse().map_err(|_| format!("`{rate}` of `{part}` is not a number of cards a second"))?;
        let in_flight: u32 = in_flight
            .parse()
            .map_err(|_| format!("`{in_flight}` of `{part}` is not a whole number of cards"))?;
        if !(rate > 0.0 && rate <= 100.0) {
            return Err(format!("`{part}`: a rate is more than none and at most 100 cards a second"));
        }
        if in_flight == 0 {
            return Err(format!("`{part}`: at least one card is to be in flight"));
        }
        steps.push(Step { rate, in_flight });
    }
    if steps.is_empty() {
        return Err("no steps were said: say them as `0.35x100,3x1000`".to_string());
    }
    Ok(steps)
}

/// A length of time as it is said: seconds (`90`, `90s`) or minutes (`10m`).
pub fn seconds(said: &str) -> Result<f64, String> {
    let said = said.trim();
    let (number, by) = match said.strip_suffix('m') {
        Some(minutes) => (minutes, 60.0),
        None => (said.strip_suffix('s').unwrap_or(said), 1.0),
    };
    match number.parse::<f64>() {
        Ok(number) if number > 0.0 => Ok(number * by),
        _ => Err(format!("`{said}` is not a length of time: say it as `600`, `600s` or `10m`")),
    }
}

/// What was counted of one card, in seconds from the step's first card.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Card {
    /// When it was asked to be added, ready.
    pub asked: f64,
    /// When that answered.
    pub answered: Option<f64>,
    /// When its worker was started (said so) and let go.
    pub worked: Option<(f64, Option<f64>)>,
    /// When its reviewer was started and let go.
    pub looked: Option<(f64, Option<f64>)>,
    /// When the command laid in after its merge ran.
    pub merged: Option<f64>,
}

impl Card {
    /// The agents' own time: from each one's start to when it was let go.
    pub fn agents_s(&self) -> f64 {
        [self.worked, self.looked]
            .into_iter()
            .flatten()
            .map(|(from, to)| to.map_or(0.0, |to| to - from))
            .sum()
    }

    /// From asked to merged.
    pub fn through_s(&self) -> Option<f64> {
        self.merged.map(|merged| merged - self.asked)
    }

    /// From asked to merged with the agents' time taken out: the
    /// factory's own share (its runner, its database, its git).
    pub fn factory_s(&self) -> Option<f64> {
        self.through_s().map(|through| through - self.agents_s())
    }
}

/// What the daemon had cost when it was looked at, as `/proc` counts it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sample {
    /// Seconds from the step's first card.
    pub at: f64,
    /// The daemon's own processor time, every thread of it.
    pub cpu_s: f64,
    /// The processor time of what it started and has ended (git, the
    /// agents' programs, commands).
    pub children_cpu_s: f64,
    /// Bytes its own threads sent to the disk.
    pub written: u64,
    /// Bytes sent to the disk by it and by what it started and has ended.
    pub written_with_children: u64,
    /// Calls to write its own threads made.
    pub write_calls: u64,
    pub rss_kb: u64,
    pub peak_kb: u64,
    pub threads: u64,
    /// The size of its data folder: its journals and what is beside them.
    pub data_bytes: u64,
    /// How long, in all, every program of the machine had been waiting on
    /// the disk at once, in milliseconds (`full` of `/proc/pressure/io`).
    pub io_full_ms: u64,
}

/// How long the whole machine waited on its disk between `from` and `to`
/// (seconds from the first card), and the ten seconds in which it waited
/// most: how long then, and when they began. A stall in which nothing
/// merges and this is most of its ten seconds is the disk's, and every
/// program's, not the daemon's: its database's one thread and its gits
/// wait in the system for the disk with everything else (card 512).
pub fn disk_waited(samples: &[Sample], from: f64, to: f64) -> (f64, f64, f64) {
    let within: Vec<&Sample> = samples.iter().filter(|sample| sample.at >= from && sample.at <= to).collect();
    let (Some(first), Some(last)) = (within.first(), within.last()) else { return (0.0, 0.0, from) };
    let mut most = (0.0, from);
    for (nth, sample) in within.iter().enumerate() {
        let Some(later) = within[nth..].iter().take_while(|later| later.at <= sample.at + 10.0).last() else {
            continue;
        };
        let waited = later.io_full_ms.saturating_sub(sample.io_full_ms) as f64 / 1000.0;
        if waited > most.0 {
            most = (waited, sample.at);
        }
    }
    (last.io_full_ms.saturating_sub(first.io_full_ms) as f64 / 1000.0, most.0, most.1)
}

/// What each of the daemon's threads had cost when it was looked at: its
/// number, its name and its processor time in seconds.
pub type Threads = Vec<(u64, String, f64)>;

/// The threads that kept a processor busiest between two looks, each by
/// its name and number with the part of one processor it kept busy, the
/// busiest first: one near a whole processor is a part of the daemon that
/// does one thing at a time and is full. A thread begun between the looks
/// counts from nothing; one ended between them is not counted.
pub fn busiest(first: &Threads, last: &Threads, length_s: f64, most: usize) -> Vec<(String, f64)> {
    let mut found: Vec<(String, f64)> = last
        .iter()
        .map(|(tid, name, cpu)| {
            let was = first.iter().find(|(then, _, _)| then == tid).map_or(0.0, |(_, _, cpu)| *cpu);
            (format!("{name} ({tid})"), (cpu - was) / length_s.max(f64::EPSILON))
        })
        .collect();
    found.sort_by(|a, b| b.1.total_cmp(&a.1));
    found.truncate(most);
    found
}

/// What one step came to.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Summary {
    pub span_s: f64,
    /// The steady window, from and to, in seconds from the first card.
    pub window: (f64, f64),
    pub made: usize,
    pub merged: usize,
    pub made_in_window: usize,
    pub merged_in_window: usize,
    /// Cards merged a second in the window.
    pub merge_rate: f64,
    /// Cards in flight (asked and not merged) as the window began, as it
    /// ended, and at most.
    pub in_flight: (usize, usize, usize),
    /// Cards asked for that no worker had been started for, as the window
    /// ended, and at most.
    pub waiting: (usize, usize),
    /// Whether merges kept up with the rate and nothing piled up.
    pub held: bool,
    pub why_not: String,
    /// The factory's own share of a card, median and the 99th hundredth,
    /// of cards merged in the window.
    pub factory_s: (f64, f64),
    /// From asked to merged, median and 99th.
    pub through_s: (f64, f64),
    /// How long adding a card ready took to answer, median and 99th.
    pub answer_s: (f64, f64),
    /// From asked to its worker started, median and 99th.
    pub to_worker_s: (f64, f64),
    /// The daemon's processor, in processors kept busy, and a card's share.
    pub cpu_cores: f64,
    pub cpu_s_per_card: f64,
    pub children_cpu_s_per_card: f64,
    pub written_mb_per_card: f64,
    pub written_with_children_mb_per_card: f64,
    pub written_mb_per_s: f64,
    pub write_calls_per_card: f64,
    pub events_per_card: f64,
    /// What the data folder grew by, a card, and how big it was at the end.
    pub journal_mb_per_card: f64,
    pub journal_mb: f64,
    pub rss_mb: (f64, f64),
    pub peak_mb: f64,
    pub threads: u64,
    /// The daemon's busiest threads in the window (`busiest`).
    pub busiest: Vec<(String, f64)>,
    /// What the daemon measured of itself over the window's whole minutes
    /// (`measured`): its databases' pieces of work that wrote and that
    /// only read, a card.
    pub db_writes_per_card: f64,
    pub db_reads_per_card: f64,
    /// The actions whose steps took longest, a card: each with the
    /// milliseconds a card and how long one step took on average.
    pub slowest_steps: Vec<(String, f64, f64)>,
    /// The handlers whose runs took the most time, each as
    /// `blueprint:handler` with the part of the window its runs took
    /// (more than 1 where several ran at once), how many ran a card and
    /// how long one took on average. A handler of a behaviour that does
    /// one thing at a time near 1 is a part that is full.
    pub busiest_runs: Vec<(String, f64, f64, f64)>,
}

/// The value at the `q` part of a list (nearest rank), and 0 for none.
pub fn quantile(values: &[f64], q: f64) -> f64 {
    let mut sorted: Vec<f64> = values.iter().copied().filter(|v| v.is_finite()).collect();
    if sorted.is_empty() {
        return 0.0;
    }
    sorted.sort_by(f64::total_cmp);
    let rank = ((q * sorted.len() as f64).ceil() as usize).clamp(1, sorted.len());
    sorted[rank - 1]
}

fn both(values: &[f64]) -> (f64, f64) {
    (quantile(values, 0.5), quantile(values, 0.99))
}

/// Which sample is the nearest at or after `at`, or the last.
fn sample_at(samples: &[Sample], at: f64) -> usize {
    samples.iter().position(|sample| sample.at >= at).unwrap_or(samples.len().saturating_sub(1))
}

/// How many cards were in flight at `at`.
fn in_flight_at(cards: &[Card], at: f64) -> usize {
    cards.iter().filter(|card| card.asked <= at && card.merged.is_none_or(|merged| merged > at)).count()
}

/// How many cards were asked for and had no worker started at `at`.
fn waiting_at(cards: &[Card], at: f64) -> usize {
    cards.iter().filter(|card| card.asked <= at && card.worked.is_none_or(|(from, _)| from > at)).count()
}

/// What a step came to. `span_s` is how long cards were made ready for;
/// `threads` is what each sample found of the daemon's threads, one for
/// each of `samples`; `events` is how many events the factory numbered in
/// the window.
pub fn summarise(
    step: &Step,
    span_s: f64,
    cards: &[Card],
    samples: &[Sample],
    threads: &[Threads],
    events: u64,
) -> Summary {
    let end = samples.last().map_or(span_s, |last| last.at.min(span_s));
    let from = step.steady_from().min(end);
    let (first_at, last_at) = (sample_at(samples, from), sample_at(samples, end));
    let get = |at: usize| samples.get(at).copied().unwrap_or_default();
    let (first, last) = (get(first_at), get(last_at));
    let none = Threads::new();
    let looked = |at: usize| threads.get(at).unwrap_or(&none);
    let window = (first.at.min(end), last.at);
    let length = (window.1 - window.0).max(f64::EPSILON);
    let merged_in: Vec<&Card> =
        cards.iter().filter(|card| card.merged.is_some_and(|m| m > window.0 && m <= window.1)).collect();
    let per = merged_in.len().max(1) as f64;
    let mb = |bytes: u64| bytes as f64 / 1e6;
    let times = |each: &dyn Fn(&Card) -> Option<f64>| -> Vec<f64> {
        merged_in.iter().filter_map(|c| each(c)).collect()
    };
    let mut most_in_flight = 0;
    let mut most_waiting = 0;
    for sample in samples.iter().filter(|sample| sample.at <= end) {
        most_in_flight = most_in_flight.max(in_flight_at(cards, sample.at));
        most_waiting = most_waiting.max(waiting_at(cards, sample.at));
    }
    let in_flight = (in_flight_at(cards, window.0), in_flight_at(cards, window.1), most_in_flight);
    let waiting = (waiting_at(cards, window.1), most_waiting);
    let merge_rate = merged_in.len() as f64 / length;
    let mut why_not = Vec::new();
    if length < LEAST_WINDOW_S {
        why_not.push(format!("the steady window was {length:.0} s, too short to read"));
    }
    if merge_rate < step.rate * 0.95 {
        why_not
            .push(format!("{merge_rate:.3} cards merged a second against {} made ready", trimmed(step.rate)));
    }
    // A pile that grows by more than a tenth of what is to be in flight, or
    // by ten seconds' worth of cards, over the window.
    let grew = in_flight.1 as f64 - in_flight.0 as f64;
    if grew > (f64::from(step.in_flight) * 0.1).max(step.rate * 10.0) {
        why_not.push(format!("{grew:.0} more cards in flight at the end of the window than at its start"));
    }
    if waiting.0 as f64 > (step.rate * 10.0).max(3.0) {
        why_not.push(format!("{} cards waited for a worker as it ended", waiting.0));
    }
    Summary {
        span_s,
        window,
        made: cards.iter().filter(|card| card.asked <= end).count(),
        merged: cards.iter().filter(|card| card.merged.is_some_and(|m| m <= end)).count(),
        made_in_window: cards.iter().filter(|card| card.asked > window.0 && card.asked <= window.1).count(),
        merged_in_window: merged_in.len(),
        merge_rate,
        in_flight,
        waiting,
        held: why_not.is_empty(),
        why_not: why_not.join("; "),
        factory_s: both(&times(&Card::factory_s)),
        through_s: both(&times(&Card::through_s)),
        answer_s: both(&times(&|card: &Card| card.answered.map(|at| at - card.asked))),
        to_worker_s: both(&times(&|card: &Card| card.worked.map(|(at, _)| at - card.asked))),
        cpu_cores: (last.cpu_s - first.cpu_s) / length,
        cpu_s_per_card: (last.cpu_s - first.cpu_s) / per,
        children_cpu_s_per_card: (last.children_cpu_s - first.children_cpu_s) / per,
        written_mb_per_card: mb(last.written.saturating_sub(first.written)) / per,
        written_with_children_mb_per_card: mb(last
            .written_with_children
            .saturating_sub(first.written_with_children))
            / per,
        written_mb_per_s: mb(last.written.saturating_sub(first.written)) / length,
        write_calls_per_card: last.write_calls.saturating_sub(first.write_calls) as f64 / per,
        events_per_card: events as f64 / per,
        journal_mb_per_card: (mb(last.data_bytes) - mb(first.data_bytes)) / per,
        journal_mb: mb(last.data_bytes),
        rss_mb: (first.rss_kb as f64 / 1024.0, last.rss_kb as f64 / 1024.0),
        peak_mb: last.peak_kb as f64 / 1024.0,
        threads: last.threads,
        busiest: busiest(looked(first_at), looked(last_at), length, 5),
        ..Summary::default()
    }
}

/// Actions whose steps' time is an agent's or another behaviour's, not
/// the action's own: a turn, a behaviour called by its name, and a call
/// by a name worked out as it runs.
fn wraps(action: &str) -> bool {
    action == "agent.task" || action.contains('/') || action.starts_with("${")
}

impl Summary {
    /// Adds what the daemon measured of itself over the last `minutes`
    /// (`mw metrics db.work --by kind`, `mw metrics step --by action`),
    /// a card, taking the cards merged in that time to be the window's
    /// rate for as long.
    pub fn measured(
        &mut self,
        minutes: u64,
        db_by_kind: &Json,
        steps_by_action: &Json,
        runs_by_handler: &Json,
    ) {
        let cards = (self.merge_rate * minutes as f64 * 60.0).max(1.0);
        let total = |series: &Json, key: &str| series.get("total").get(key).number().unwrap_or(0.0);
        for series in db_by_kind.get("series").list() {
            match series.get("labels").get("kind").text() {
                Some("write") => self.db_writes_per_card = total(series, "count") / cards,
                Some("read") => self.db_reads_per_card = total(series, "count") / cards,
                _ => {}
            }
        }
        let mut steps: Vec<(String, f64, f64)> = steps_by_action
            .get("series")
            .list()
            .iter()
            .filter_map(|series| {
                let action = series.get("labels").get("action").text()?;
                (!wraps(action))
                    .then(|| (action.to_string(), total(series, "sum") / cards, total(series, "avg")))
            })
            .collect();
        steps.sort_by(|a, b| b.1.total_cmp(&a.1));
        steps.truncate(8);
        self.slowest_steps = steps;
        let window_ms = minutes as f64 * 60_000.0;
        let mut runs: Vec<(String, f64, f64, f64)> = runs_by_handler
            .get("series")
            .list()
            .iter()
            .map(|series| {
                let labels = series.get("labels");
                let name = format!(
                    "{}:{}",
                    labels.get("blueprint").text().unwrap_or_default(),
                    labels.get("flow").text().unwrap_or_default()
                );
                (name, total(series, "sum") / window_ms, total(series, "count") / cards, total(series, "avg"))
            })
            .collect();
        runs.sort_by(|a, b| b.1.total_cmp(&a.1));
        runs.truncate(16);
        self.busiest_runs = runs;
    }
}

/// A number for JSON: finite, to so many places.
fn number(value: f64, places: usize) -> String {
    if value.is_finite() { format!("{value:.places$}") } else { "null".to_string() }
}

impl Summary {
    /// The summary as a JSON object, for what a rate writes out
    /// (`target/rate/rate-<commit>.json`, or `--out`).
    pub fn json(&self) -> String {
        let pair =
            |(a, b): (f64, f64), places: usize| format!("[{}, {}]", number(a, places), number(b, places));
        let mut out = String::from("{");
        let mut put = |key: &str, value: String| {
            if out.len() > 1 {
                out.push_str(", ");
            }
            let _ = write!(out, "{}: {value}", quoted(key));
        };
        put("span_s", number(self.span_s, 1));
        put("window_s", pair(self.window, 1));
        put("made", self.made.to_string());
        put("merged", self.merged.to_string());
        put("made_in_window", self.made_in_window.to_string());
        put("merged_in_window", self.merged_in_window.to_string());
        put("merge_rate", number(self.merge_rate, 3));
        put(
            "in_flight_start_end_most",
            format!("[{}, {}, {}]", self.in_flight.0, self.in_flight.1, self.in_flight.2),
        );
        put("waiting_end_most", format!("[{}, {}]", self.waiting.0, self.waiting.1));
        put("held", self.held.to_string());
        put("why_not", quoted(&self.why_not));
        put("factory_s_median_p99", pair(self.factory_s, 3));
        put("through_s_median_p99", pair(self.through_s, 3));
        put("answer_s_median_p99", pair(self.answer_s, 3));
        put("to_worker_s_median_p99", pair(self.to_worker_s, 3));
        put("cpu_cores", number(self.cpu_cores, 3));
        put("cpu_s_per_card", number(self.cpu_s_per_card, 4));
        put("children_cpu_s_per_card", number(self.children_cpu_s_per_card, 4));
        put("written_mb_per_card", number(self.written_mb_per_card, 3));
        put("written_with_children_mb_per_card", number(self.written_with_children_mb_per_card, 3));
        put("written_mb_per_s", number(self.written_mb_per_s, 3));
        put("write_calls_per_card", number(self.write_calls_per_card, 1));
        put("events_per_card", number(self.events_per_card, 1));
        put("journal_mb_per_card", number(self.journal_mb_per_card, 3));
        put("journal_mb", number(self.journal_mb, 1));
        put("rss_mb_start_end", pair(self.rss_mb, 1));
        put("peak_mb", number(self.peak_mb, 1));
        put("threads", self.threads.to_string());
        let busiest: Vec<String> = self
            .busiest
            .iter()
            .map(|(name, part)| format!("[{}, {}]", quoted(name), number(*part, 3)))
            .collect();
        put("busiest_threads", format!("[{}]", busiest.join(", ")));
        put("db_writes_per_card", number(self.db_writes_per_card, 1));
        put("db_reads_per_card", number(self.db_reads_per_card, 1));
        let slowest: Vec<String> = self
            .slowest_steps
            .iter()
            .map(|(action, ms, avg)| format!("[{}, {}, {}]", quoted(action), number(*ms, 2), number(*avg, 2)))
            .collect();
        put("slowest_steps_ms_per_card_and_avg_ms", format!("[{}]", slowest.join(", ")));
        let runs: Vec<String> = self
            .busiest_runs
            .iter()
            .map(|(name, part, count, avg)| {
                format!(
                    "[{}, {}, {}, {}]",
                    quoted(name),
                    number(*part, 3),
                    number(*count, 2),
                    number(*avg, 1)
                )
            })
            .collect();
        put("busiest_handlers_part_of_window_runs_per_card_avg_ms", format!("[{}]", runs.join(", ")));
        out.push('}');
        out
    }
}

/// The steps as a table in Markdown, as `docs/build-times.md` keeps it.
pub fn table(rows: &[(Step, Summary)]) -> String {
    let mut out = String::from(
        "| step | merged a second | in flight (start, end) | held | factory's share, median / p99 | processor | a card: processor | written | journal | database writes | events | memory (start, end) | busiest thread |\n\
         |---|---:|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---|\n",
    );
    for (step, s) in rows {
        let _ = writeln!(
            out,
            "| {} | {:.3} | {}, {} | {} | {:.2} / {:.2} s | {:.2} cores | {:.3} s | {:.2} MB | {:.2} MB | {:.0} | {:.0} | {:.0}, {:.0} MB | {} |",
            step.name(),
            s.merge_rate,
            s.in_flight.0,
            s.in_flight.1,
            if s.held { "yes".to_string() } else { format!("no: {}", s.why_not) },
            s.factory_s.0,
            s.factory_s.1,
            s.cpu_cores,
            s.cpu_s_per_card,
            s.written_mb_per_card,
            s.journal_mb_per_card,
            s.db_writes_per_card,
            s.events_per_card,
            s.rss_mb.0,
            s.rss_mb.1,
            s.busiest.first().map_or(String::new(), |(name, part)| format!("{name}, {part:.2}")),
        );
    }
    out
}
