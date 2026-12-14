//! What a council's seats come to, once each has answered or could not:
//! counted by what the council is for (`outcome`). A verdict is how many
//! chose the word for it and how many the word against, every seat
//! having said; a score is how many scored and the lowest, highest,
//! middle and mean of what they gave; a summary is how many answered.
//! Counted and never ranked: no seat is above another, and nothing here
//! says who said best. A function of plain values, below `deciding`,
//! which offers it as the block `council.tally` with its cases.

use serde_json::{Value, json};

/// Every outcome a council may be for.
pub const OUTCOMES: &[&str] = &["verdict", "score", "summary"];

/// What one seat said: who, the word or number it ended with (nothing
/// where it chose none, or could not answer), and its words.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Seat {
    pub by: String,
    pub decision: String,
    pub words: String,
}

/// What the seats came to: a word, a sentence that says it, and the figures.
#[derive(Clone, Debug, PartialEq)]
pub struct Came {
    /// `passed`, `failed` or `undecided`; `scored` or `unscored`; `answered` or `unanswered`.
    pub came: &'static str,
    pub says: String,
    pub figures: Value,
}

/// What a score has to come to, beside its scale (card 1076, P4): a least
/// mean to pass (`pass`; none where it is not more than 0), and how many
/// scores it takes to be counted at all (`least`; where 0, more than half
/// of the seats where a pass mark is said, and one otherwise).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bar {
    pub pass: Option<f64>,
    pub least: i64,
}

/// What `seats` come to for `outcome`: of a verdict, `needed` to approve
/// (more than half where 0) of the words `yes` and `no`; of a score, each
/// a number from 0 to `scale`, anything else none.
pub fn counted(
    outcome: &str,
    seats: &[Seat],
    needed: i64,
    words: (&str, &str),
    scale: i64,
) -> Result<Came, String> {
    counted_by(outcome, seats, needed, words, scale, Bar::default())
}

/// The same, a score held to `bar`: passed or failed by its mean where a
/// pass mark is said and enough scored, no score where too few did.
pub fn counted_by(
    outcome: &str,
    seats: &[Seat],
    needed: i64,
    (yes, no): (&str, &str),
    scale: i64,
    bar: Bar,
) -> Result<Came, String> {
    let all = seats.len() as i64;
    if all == 0 {
        return Err("a council is counted once it has a seat at least".into());
    }
    let of = |some: i64| format!("{some} of {all}");
    match outcome {
        "verdict" => {
            if yes.is_empty() || no.is_empty() || yes == no {
                return Err(format!(
                    "a verdict is counted by two words, one for it and one against; they are `{yes}` and `{no}`"
                ));
            }
            let needed = if needed > 0 { needed } else { all / 2 + 1 };
            if needed > all {
                return Err(format!("{needed} cannot approve of {all} seats"));
            }
            let chose = |word: &str| seats.iter().filter(|seat| seat.decision == word).count() as i64;
            let (approved, against) = (chose(yes), chose(no));
            let (came, says) = if approved >= needed {
                ("passed", format!("Approved: {} chose `{yes}` ({needed} needed).", of(approved)))
            } else if against > 0 {
                let says = format!(
                    "Not approved: {} chose `{yes}`, {against} `{no}` ({needed} needed).",
                    of(approved)
                );
                ("failed", says)
            } else {
                (
                    "undecided",
                    format!("Undecided: {} chose `{yes}`, none `{no}` ({needed} needed).", of(approved)),
                )
            };
            let figures = json!({ "seats": all, "needed": needed, "approved": approved, "against": against,
                "neither": all - approved - against });
            Ok(Came { came, says, figures })
        }
        "score" => {
            if scale < 1 {
                return Err(format!("a score is from 0 to a number of 1 or more; it is {scale}"));
            }
            let mut given: Vec<f64> = seats
                .iter()
                .filter_map(|seat| seat.decision.trim().parse::<f64>().ok())
                .filter(|score| (0.0..=scale as f64).contains(score))
                .collect();
            given.sort_by(f64::total_cmp);
            let pass = bar.pass.filter(|pass| *pass > 0.0);
            if let Some(pass) = pass.filter(|pass| *pass > scale as f64) {
                return Err(format!("a score of 0 to {scale} cannot pass at {pass}"));
            }
            let least = match (bar.least, pass) {
                (least, _) if least > 0 => least,
                (_, Some(_)) => all / 2 + 1,
                _ => 1,
            };
            if least > all {
                return Err(format!("{least} scores cannot be given by {all} seats"));
            }
            if !given.is_empty() && (given.len() as i64) < least {
                let says = format!("No score: {} scored, {least} needed.", of(given.len() as i64));
                let figures = json!({ "seats": all, "scored": given.len(), "scale": scale, "least": least });
                return Ok(Came { came: "unscored", says, figures });
            }
            let Some((lowest, highest)) = given.first().zip(given.last()) else {
                let says = format!("No score: none of the {all} seats gave one.");
                return Ok(Came {
                    came: "unscored",
                    says,
                    figures: json!({ "seats": all, "scored": 0, "scale": scale }),
                });
            };
            let tenth = |n: f64| (n * 10.0).round() / 10.0;
            let mean = tenth(given.iter().sum::<f64>() / given.len() as f64);
            let middle = given.len() / 2;
            let median = if given.len() % 2 == 1 {
                given[middle]
            } else {
                tenth((given[middle - 1] + given[middle]) / 2.0)
            };
            let scored = format!(
                "{mean} of {scale} on average by {} (from {lowest} to {highest}",
                of(given.len() as i64)
            );
            let mut figures = json!({ "seats": all, "scored": given.len(), "scale": scale, "mean": mean,
                "median": median, "lowest": lowest, "highest": highest });
            let Some(pass) = pass else {
                return Ok(Came { came: "scored", says: format!("Scored {scored})."), figures });
            };
            figures["pass"] = json!(pass);
            figures["least"] = json!(least);
            Ok(match mean >= pass {
                true => Came {
                    came: "passed",
                    says: format!("Passed: scored {scored}; {pass} to pass)."),
                    figures,
                },
                false => Came {
                    came: "failed",
                    says: format!("Not passed: scored {scored}; {pass} to pass)."),
                    figures,
                },
            })
        }
        "summary" => {
            let answered =
                seats.iter().filter(|seat| !seat.by.is_empty() && !seat.words.trim().is_empty()).count();
            let came = if answered > 0 { "answered" } else { "unanswered" };
            let says = format!("{} answered.", of(answered as i64));
            Ok(Came { came, says, figures: json!({ "seats": all, "answered": answered }) })
        }
        _ => Err(format!(
            "a council is for a `verdict`, a `score` or a `summary`; `{outcome}` is none of them"
        )),
    }
}

/// The ways a council's seats are asked: each for itself, or after they
/// have talked it over in the thread.
pub const MODES: &[&str] = &["independent", "discuss"];

/// The kinds a seat may be of: an agent's turn, a person asked in their
/// inbox, or a bot's command and what it prints; and from card 1076's P7 an
/// agent drawn each session from a role (`role:<word>`) or a list
/// (`among:<name> <name> …`).
pub const SEAT_KINDS: &[&str] = &["agent", "person", "bot", "role", "among"];

/// The kinds of seat an agent sits in: one named, or one drawn.
pub const AGENT_KINDS: &[&str] = &["agent", "role", "among"];

/// What a seat may be, as a refusal says it.
const SEAT_WORDS: &str = "`agent:<name>`, `role:<word>` (any agent of that role), `among:<name> <name> …` (one of them), `person:<handle>` or `bot:<command>`";

/// A council's seats as they are said (`agent:<name>`, `person:<handle>`,
/// `bot:<command>`), each as its kind and who or what it is; refused, in
/// a sentence, where one is none of them or the rest of what the council
/// is set to makes no sense of them.
pub fn seated(
    seats: &[String],
    (mode, outcome): (&str, &str),
    needed: i64,
) -> Result<Vec<(String, String)>, String> {
    if !MODES.contains(&mode) {
        return Err(format!(
            "a council's seats answer `independent`ly or `discuss` it first; `{mode}` is neither"
        ));
    }
    if !OUTCOMES.contains(&outcome) {
        return Err(format!(
            "a council is for a `verdict`, a `score` or a `summary`; `{outcome}` is none of them"
        ));
    }
    let mut read = Vec::new();
    for seat in seats {
        let (kind, who) = seat.split_once(':').map_or(("", ""), |(kind, who)| (kind.trim(), who.trim()));
        if !SEAT_KINDS.contains(&kind) || who.is_empty() {
            return Err(format!("a seat is {SEAT_WORDS}; `{seat}` is none of them"));
        }
        // An agent named twice would be asked twice in one session, which a draw never does either.
        if kind == "agent" && read.iter().any(|(was, named)| was == "agent" && named == who) {
            return Err(format!(
                "`agent:{who}` sits on the council twice; an agent sits once a session: name another, or seat a \
                 role (`role:<word>`) to draw from"
            ));
        }
        // A list's names one space apart, as it is drawn from.
        let who = match kind {
            "among" => who.split_whitespace().collect::<Vec<_>>().join(" "),
            _ => who.trim_start_matches('@').to_string(),
        };
        read.push((kind.to_string(), who));
    }
    let all = read.len() as i64;
    if all == 0 {
        return Err(format!("a council has a seat at least: {SEAT_WORDS}"));
    }
    if needed > all {
        return Err(format!("{needed} cannot approve of {all} seats"));
    }
    if mode == "discuss" && read.iter().filter(|(kind, _)| AGENT_KINDS.contains(&kind.as_str())).count() < 2 {
        return Err("a council discusses where two of its seats at least are agents".into());
    }
    Ok(read)
}

/// Each word of a list a council's settings say (`seats`, `askers`), one that is not a word being nothing, which is
/// then refused as no seat or no asker.
pub fn listed(said: Option<&Value>) -> Vec<String> {
    let all = said.and_then(Value::as_array).into_iter().flatten();
    all.map(|one| one.as_str().unwrap_or_default().to_string()).collect()
}

/// Who besides people may ask a council (`askers`), each as the actor its
/// messages are said by (`agent:<name>`), or why not. An agent that sits on
/// it is refused: what it says in a session's thread would ask it again.
pub fn asking(askers: &[String], seats: &[(String, String)]) -> Result<Vec<String>, String> {
    let mut read = Vec::new();
    for asker in askers {
        let (kind, who) = asker.split_once(':').map_or(("", ""), |(kind, who)| (kind.trim(), who.trim()));
        let who = who.trim_start_matches('@');
        if kind != "agent" || who.is_empty() {
            return Err(format!(
                "who may ask a council beside people is each `agent:<name>`; `{asker}` is not one"
            ));
        }
        if seats.iter().any(|(kind, sits)| kind == "agent" && sits == who) {
            return Err(format!(
                "`agent:{who}` sits on the council, so it cannot also ask it: what it says in a session would ask it again"
            ));
        }
        read.push(format!("agent:{who}"));
    }
    Ok(read)
}

/// The word a seat that is no agent chose, read from what it said: a
/// command's last `DECISION: <word>` line, as an agent ends with; else the
/// first word, as a person begins an answer (`approve, it is right`, `7`).
/// Of a verdict one of its two words, of a score a number from 0 to
/// `scale`; nothing where it is neither, or of a summary.
pub fn read(words: &str, outcome: &str, (yes, no): (&str, &str), scale: i64) -> String {
    let bare = |word: &str| {
        word.trim()
            .trim_matches(|one: char| !one.is_alphanumeric() && one != '_' && one != '.')
            .to_lowercase()
    };
    let said = words
        .lines()
        .rev()
        .find_map(|line| {
            let (label, word) = line.trim().trim_matches(['*', '`', '_']).split_once(':')?;
            label.trim().eq_ignore_ascii_case("decision").then(|| bare(word))
        })
        .or_else(|| words.split_whitespace().next().map(bare))
        .unwrap_or_default();
    let fits = match outcome {
        "verdict" => said == yes.to_lowercase() || said == no.to_lowercase(),
        "score" => said.parse::<f64>().is_ok_and(|score| (0.0..=scale as f64).contains(&score)),
        _ => false,
    };
    if fits { said } else { String::new() }
}
