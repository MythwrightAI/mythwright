//! Who sits in each seat of one session of a council (card 1076, P7 of `docs/design/councils.md`): drawn once, before
//! any question, so every question, the talk and the captain's view are of the same agents. A seat that names an agent
//! is that agent; one of a role or a list is drawn from those who could take work there, never an agent of another
//! seat of the session nor one it is told to pass over (`not`: its captain); a person's or a bot's seat is as it is.
//! Never waiting: where nobody is left to draw, the seat has nobody, and says why. A function of plain values, which
//! `agents` asks as `agent.draw`, handing it who could take work for each seat in the order it would choose them, and
//! how to pick among them.

/// What one seat came to: an agent who sits in it, its own as it was said (a person, a bot), or nobody and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Drawn {
    Sits(String),
    AsSaid,
    Nobody(String),
}

/// Who sits in each of `seats` (each its kind and who, as `council.seated` reads them), drawing each seat of a role or
/// a list from `could(at)`, those who could take work for the seat at `at`, as `pick(how_many)` picks among those left.
pub fn drawn(
    seats: &[(String, String)],
    not: &[String],
    could: impl Fn(usize) -> Vec<String>,
    mut pick: impl FnMut(usize) -> usize,
) -> Vec<Drawn> {
    // Named agents are theirs before anything is drawn, so a drawn seat never takes one of them.
    let mut taken: Vec<String> = not.to_vec();
    taken.extend(seats.iter().filter(|(kind, _)| kind == "agent").map(|(_, who)| who.clone()));
    seats
        .iter()
        .enumerate()
        .map(|(at, (kind, who))| match kind.as_str() {
            "agent" => Drawn::Sits(who.clone()),
            "role" | "among" => {
                let left: Vec<String> = could(at).into_iter().filter(|one| !taken.contains(one)).collect();
                if left.is_empty() {
                    return Drawn::Nobody(match kind.as_str() {
                        "role" => format!("no agent of `{who}` apart from the other seats"),
                        _ => format!("none of {} apart from the other seats", listed(who)),
                    });
                }
                let one = left[pick(left.len()).min(left.len() - 1)].clone();
                taken.push(one.clone());
                Drawn::Sits(one)
            }
            _ => Drawn::AsSaid,
        })
        .collect()
}

/// A list's names as a sentence says them, each in backticks.
fn listed(names: &str) -> String {
    let all: Vec<String> = names.split_whitespace().map(|one| format!("`{one}`")).collect();
    match all.len() {
        0 => "them".into(),
        1 => all[0].clone(),
        n => format!("{} or {}", all[..n - 1].join(", "), all[n - 1]),
    }
}

/// How a session picks among those left for a seat: at random, its usual, or by the order the agents would be chosen
/// in otherwise (`first`, `turn`, `least`, `rank`, as `picks::Order` says them), which takes the first.
pub const PICKS: &[&str] = &["random", "first", "turn", "least", "rank"];
