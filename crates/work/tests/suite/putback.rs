//! How often an agent's own moves have a card worked again: a card taken through its moves one at a time, by whoever
//! makes each, with what its row keeps written and read again between them as the board does.

use work::putback::{Does, Move, Mover, PutBack, Rules, Stage};

fn columns() -> Vec<String> {
    ["backlog", "queued", "worked", "looked", "ship", "shipped"].map(str::to_string).to_vec()
}

fn stage(title: &str, column: &str, does: Does, rounds: u64) -> Stage {
    Stage { title: title.into(), column: column.into(), does, rounds }
}

/// Cards are given out from Queued, worked in Worked, looked over in Looked and shipped from Ship.
fn stages(rounds: u64) -> Vec<Stage> {
    vec![
        stage("Queue", "queued", Does::Works, 2),
        stage("look", "looked", Does::Looks, rounds),
        stage("Ship", "ship", Does::Other, 2),
    ]
}

/// A card, where it is and what its row says.
#[derive(Clone)]
struct Card {
    stages: Vec<Stage>,
    at: String,
    kept: Vec<String>,
    rounds: u64,
    given: u64,
}

impl Card {
    fn new(rounds: u64) -> Card {
        Card { stages: stages(rounds), at: "backlog".into(), kept: Vec::new(), rounds: 0, given: 0 }
    }

    fn go(&mut self, to: &str, mover: Mover<'_>, counts: bool) {
        let columns = columns();
        let moving = Move { card: "shop-1", columns: &columns, from: &self.at, to };
        self.kept = PutBack::read(&self.kept).moved(&moving, mover, counts).kept();
        self.at = to.to_string();
    }

    fn person(&mut self, to: &str) -> &mut Card {
        self.go(to, Mover::Person, true);
        self
    }

    /// Each column in turn, by a stage.
    fn stage(&mut self, to: &[&str]) -> &mut Card {
        to.iter().for_each(|to| self.go(to, Mover::Stage, true));
        self
    }

    /// An agent's own move: whether it is said to be no sending back, or why it is refused.
    fn agent(&mut self, to: &str) -> Result<bool, String> {
        let columns = columns();
        let moving = Move { card: "shop-1", columns: &columns, from: &self.at, to };
        let rules = Rules { stages: &self.stages, hand: "worked", rounds: self.rounds, given: self.given };
        let allowed = PutBack::read(&self.kept).asked(&moving, &rules, "tool")?;
        self.go(to, Mover::Agent(&allowed), true);
        Ok(allowed.uncounted)
    }

    /// Routed by an agent while it cannot be moved: it stays where it is.
    fn route(&mut self, to: &str) -> Result<(), String> {
        let columns = columns();
        let moving = Move { card: "shop-1", columns: &columns, from: &self.at, to };
        let rules = Rules { stages: &self.stages, hand: "worked", rounds: self.rounds, given: self.given };
        let kept = PutBack::read(&self.kept);
        let allowed = kept.asked(&moving, &rules, "tool")?;
        self.kept = kept.routed(&moving, Some(&allowed)).kept();
        Ok(())
    }

    /// The same by a person, or onward: asked nothing.
    fn routed(&mut self, to: &str) {
        let columns = columns();
        let moving = Move { card: "shop-1", columns: &columns, from: &self.at, to };
        self.kept = PutBack::read(&self.kept).routed(&moving, None).kept();
    }

    /// How often it was taken back from `column`, as its row keeps it.
    fn back(&self, column: &str) -> &str {
        let line = self.kept.iter().find(|line| line.ends_with(&format!(" {column}")));
        line.map_or("", |line| line.split(' ').next().unwrap())
    }

    /// Whether an agent may, with the card left as it is.
    fn may(&self, to: &str) -> bool {
        self.clone().agent(to).is_ok()
    }

    /// Given out and worked until it comes to be looked over.
    fn worked(&mut self) -> &mut Card {
        self.stage(&["worked", "looked"])
    }
}

/// A card a person put to be worked, that has come to be looked over.
fn looked(rounds: u64) -> Card {
    let mut card = Card::new(rounds);
    card.person("queued").worked();
    card
}

#[test]
fn an_agent_sends_a_card_back_as_often_as_its_stage_says_and_no_more_whichever_way_it_goes() {
    let ways: [&[&str]; 7] = [
        &["queued"],
        &["worked"],
        &["backlog", "queued"],
        &["backlog", "worked"],
        &["ship", "queued"],
        &["ship", "backlog", "queued"],
        &["shipped", "backlog", "queued"],
    ];
    for rounds in [0, 1, 2, 5] {
        for way in ways {
            let mut card = looked(rounds);
            let mut turns = 1;
            let refused = loop {
                if let Some(refused) = way.iter().find_map(|to| card.agent(to).err()) {
                    break refused;
                }
                turns += 1;
                assert!(turns < 20, "{way:?} with {rounds} has no end");
                match card.at.as_str() {
                    "queued" => card.worked(),
                    _ => card.stage(&["looked"]),
                };
            };
            assert_eq!(turns, rounds + 1, "{way:?} with {rounds}: {refused}");
            assert!(refused.contains("which is as often as Look allows: it waits for a person"), "{refused}");
        }
    }
}

#[test]
fn a_card_out_of_rounds_may_be_passed_closed_or_put_aside_by_an_agent_and_not_looked_at_again() {
    let mut card = looked(2);
    card.rounds = 2;
    for (to, may) in
        [("ship", true), ("shipped", true), ("backlog", true), ("queued", false), ("worked", false)]
    {
        assert_eq!(card.may(to), may, "to {to}");
    }
    card.agent("backlog").unwrap();
    for (to, may) in
        [("ship", true), ("shipped", true), ("looked", false), ("queued", false), ("worked", false)]
    {
        assert_eq!(card.may(to), may, "put aside, to {to}");
    }
    // Put aside twice, by a way over a column behind it, it is where it was.
    card.agent("shipped").unwrap();
    card.agent("backlog").unwrap();
    assert!(!card.may("queued"));
}

#[test]
fn what_a_refusal_says_is_how_often_who_allows_it_and_how_a_person_has_it_worked_again() {
    let mut card = looked(2);
    card.rounds = 2;
    assert_eq!(
        card.agent("queued").unwrap_err(),
        "shop-1 was sent back 2 times, which is as often as Look allows: it waits for a person. Say on the card what \
         you would have done. A person has it worked again with `tool board move shop-1 queued --give 1`."
    );
    // Looked at again is not worked again: a person is told of where it is worked from.
    card.agent("backlog").unwrap();
    let again = card.agent("looked").unwrap_err();
    assert!(again.starts_with("shop-1 was sent back 2 times,"), "{again}");
    assert!(again.contains("board move shop-1 queued --give 2"), "{again}");
    let mut once = looked(1);
    (once.rounds, once.given) = (3, 2);
    let once = once.agent("worked").unwrap_err();
    assert!(
        once.contains("3 times, which is as often as Look allows with the 2 more it was given"),
        "{once}"
    );
}

#[test]
fn a_row_that_says_more_than_was_kept_is_heeded_where_it_is_looked_over_and_the_last_round_is_not_cut_short()
{
    // From before anything was kept: the row says it was sent back as often as it may be.
    let mut old = Card { at: "looked".into(), rounds: 2, ..Card::new(2) };
    assert!(!old.may("queued"));
    old.agent("backlog").unwrap();
    assert!(!old.may("queued"));
    // Put aside before that, nothing is known of it, and it goes round once more.
    let mut aside = Card { at: "backlog".into(), rounds: 2, ..Card::new(2) };
    aside.agent("queued").unwrap();
    aside.worked();
    assert!(!aside.may("queued"));
    // In its last round the row says as many as it may have, and nothing is wrong: it asks, and is put back.
    let mut last = looked(2);
    last.stage(&["queued", "worked", "looked", "queued", "worked"]);
    last.rounds = 2;
    assert_eq!(last.agent("queued"), Ok(true), "which is no sending back from where it is looked over");
    last.worked();
    assert!(!last.may("queued"));
}

#[test]
fn a_card_from_before_anything_was_kept_is_held_past_where_it_is_looked_over_too_whoever_moved_it_on() {
    let old = |at: &str, rounds: u64| Card { at: at.into(), rounds, ..Card::new(2) };
    let mut on = Vec::new();
    // It stood there already, or an agent, a stage or a person moved it on since.
    on.push(old("shipped", 2));
    let mut by_agent = old("looked", 2);
    by_agent.agent("shipped").unwrap();
    on.push(by_agent);
    on.push(old("looked", 2).stage(&["ship", "shipped"]).clone());
    on.push(old("looked", 2).person("shipped").clone());
    for card in &on {
        for to in ["queued", "worked", "looked"] {
            assert!(!card.may(to), "{:?} to {to}", card.kept);
        }
        // By a way round it is held as well.
        let mut aside = card.clone();
        aside.agent("backlog").unwrap();
        assert!(!aside.may("queued"), "{:?}", aside.kept);
    }
    // One with a round left has that round, and is then held.
    let mut left = old("shipped", 1);
    left.agent("queued").unwrap();
    assert!(!left.worked().may("queued"));
    // Kept of that column already, what is kept is what is gone by: a person's word that cleared it holds.
    let mut kept = looked(2);
    kept.stage(&["ship"]).rounds = 2;
    assert!(kept.may("queued"));
    // Before that column the row is not read: in its last round it says as many as it may have.
    for at in ["backlog", "worked"] {
        assert!(old(at, 2).may("queued"), "from {at}");
    }
}

#[test]
fn a_card_put_back_before_it_was_looked_over_is_worked_again_as_often_and_no_more() {
    for way in [&["queued"][..], &["backlog", "queued"], &["backlog", "worked"]] {
        let mut card = Card::new(2);
        // Given out first by an agent, it is worked for the first time, not again.
        assert_eq!(card.agent("queued"), Ok(false));
        card.stage(&["worked"]);
        for turn in 0..2 {
            way.iter().for_each(|to| assert!(card.agent(to).is_ok(), "{way:?}, turn {turn}"));
            if card.at == "queued" {
                card.stage(&["worked"]);
            }
        }
        let refused = way.iter().find_map(|to| card.agent(to).err()).expect("held");
        assert!(refused.contains("was put back to be worked 2 times"), "{refused}");
        assert!(refused.contains("which is as often as Look allows"), "{refused}");
        assert!(refused.contains(&format!("`tool board move shop-1 {}`", way.last().unwrap())), "{refused}");
        // Moved by a person, it begins anew; and so it does once it came to be looked over.
        let mut moved = card.clone();
        moved.person("queued").stage(&["worked"]);
        assert!(moved.may("queued"), "{way:?}");
        card.stage(&["worked", "looked"]);
        assert!(card.may("queued"), "its first sending back is one it may have");
        card.agent("queued").unwrap();
        card.stage(&["worked"]);
        assert!(card.may("queued"), "{way:?}");
    }
}

#[test]
fn a_card_an_agent_moves_about_before_anybody_took_it_up_is_not_worked_again() {
    let mut card = Card::new(0);
    for _ in 0..5 {
        assert_eq!(card.agent("queued"), Ok(false));
        assert_eq!(card.agent("backlog"), Ok(false));
    }
    assert_eq!(card.agent("queued"), Ok(false));
}

#[test]
fn a_person_and_a_stage_are_heeded_and_what_they_gave_a_card_is_not_cut_short() {
    // Sent back by its stage as often as it may be, put aside by one or by a person: an agent may put it on.
    for person in [false, true] {
        let mut card = looked(1);
        card.stage(&["queued", "worked", "looked"]);
        match person {
            true => card.person("backlog"),
            false => card.stage(&["backlog"]),
        };
        assert!(card.may("queued"), "person: {person}");
    }
    // Held after an agent put it aside, it is a person's word that lets it go on, by wherever they put it.
    let mut held = looked(1);
    held.agent("queued").unwrap();
    held.worked().agent("backlog").unwrap();
    assert!(!held.may("queued"));
    held.person("queued").stage(&["worked"]);
    assert!(held.may("queued"));
    // Given one more, it is worked and looked over once more, and held again.
    let mut given = looked(2);
    given.rounds = 2;
    given.given = 1;
    given.go("queued", Mover::Person, false);
    given.worked();
    given.agent("queued").unwrap();
    given.rounds = 3;
    given.worked();
    assert!(!given.may("queued"));
}

#[test]
fn a_sending_back_that_is_no_verdict_is_not_counted() {
    let mut card = looked(1);
    for _ in 0..4 {
        card.go("queued", Mover::Stage, false);
        card.worked();
    }
    assert!(card.may("queued"));
}

#[test]
fn a_board_with_no_stage_refuses_nothing_and_one_with_no_look_over_holds_to_what_is_usual() {
    let mut none = Card { stages: Vec::new(), ..looked(0) };
    none.rounds = 9;
    for _ in 0..9 {
        assert_eq!(none.agent("queued"), Ok(false));
        assert_eq!(none.agent("worked"), Ok(false));
        assert_eq!(none.agent("looked"), Ok(false));
    }
    let mut plain = Card { stages: vec![stage("Queue", "queued", Does::Works, 9)], ..Card::new(0) };
    plain.person("queued").stage(&["worked"]);
    for _ in 0..2 {
        plain.agent("queued").unwrap();
        plain.stage(&["worked"]);
    }
    let refused = plain.agent("queued").unwrap_err();
    assert!(refused.contains("2 times") && refused.contains("as often as a card may be:"), "{refused}");
}

#[test]
fn a_card_looked_over_twice_is_held_by_each_as_its_own_row_says() {
    let mut stages = stages(3);
    stages[2] = stage("Second look", "ship", Does::Looks, 1);
    let mut card = Card { stages, ..Card::new(0) };
    card.person("queued").worked().stage(&["ship"]);
    card.agent("queued").unwrap();
    card.worked();
    assert!(card.may("queued"), "the first look has rounds left");
    card.stage(&["ship"]);
    let refused = card.agent("queued").unwrap_err();
    assert!(refused.contains("once, which is as often as Second look allows"), "{refused}");
    assert!(
        !card.may("looked")
            || !{
                card.agent("looked").unwrap();
                card.may("queued")
            },
        "nor by the first"
    );
}

#[test]
fn a_card_an_agent_routes_back_while_it_cannot_be_moved_is_counted_then_and_once() {
    // It rides from where it is looked over, or from a later column.
    for rides in ["looked", "ship"] {
        let comes = |card: &mut Card| {
            if rides == "ship" {
                card.stage(&["ship"]);
            }
        };
        for rounds in [0, 1, 2, 5] {
            let mut card = looked(rounds);
            comes(&mut card);
            for turn in 1..=rounds {
                card.route("queued").unwrap_or_else(|why| panic!("{rides}, {turn} of {rounds}: {why}"));
                assert_eq!((card.at.as_str(), card.back("looked")), (rides, turn.to_string().as_str()));
                // The train moves it there, as a stage does, and it comes back.
                card.stage(&["queued"]);
                assert_eq!(card.back("looked"), turn.to_string(), "{:?}", card.kept);
                card.worked();
                comes(&mut card);
            }
            let before = card.kept.clone();
            let refused = card.route("queued").unwrap_err();
            assert!(refused.contains("which is as often as Look allows"), "{refused}");
            assert_eq!(card.kept, before);
            assert!(!card.may("queued"), "nor by a move of its own");
        }
    }
}

#[test]
fn where_an_agent_routed_a_card_counts_nothing_once_the_card_goes_another_way() {
    let riding = || {
        let mut card = looked(1);
        card.stage(&["ship"]);
        card.route("queued").unwrap();
        assert_eq!(card.back("looked"), "1", "{:?}", card.kept);
        card
    };
    // Routed again, whether back or on and by whomever, it is the last that counts.
    let mut again = riding();
    again.route("worked").unwrap();
    assert_eq!(again.back("looked"), "1", "{:?}", again.kept);
    again.routed("shipped");
    assert_eq!(again.back("looked"), "0", "{:?}", again.kept);
    // It lands and goes on, a person moves it, or it goes back for something that is no verdict.
    let mut on = riding();
    on.stage(&["shipped"]);
    assert_eq!(on.back("looked"), "0", "{:?}", on.kept);
    let mut person = riding();
    person.person("queued");
    assert_eq!(person.back("looked"), "0", "{:?}", person.kept);
    let mut dated = riding();
    dated.go("queued", Mover::Stage, false);
    assert_eq!(dated.back("looked"), "0", "{:?}", dated.kept);
    // Moved by an agent itself in place of that, it is that move that counts.
    let mut moved = riding();
    moved.agent("queued").unwrap();
    assert_eq!(moved.back("looked"), "1", "{:?}", moved.kept);
    moved.worked();
    assert!(!moved.may("queued"));
}

#[test]
fn what_is_kept_is_read_again_as_it_was_and_a_line_that_says_nothing_is_left_out() {
    let kept: Vec<String> =
        ["1 again", "2 agent in review", "1 routed ship", "0 other queued"].map(str::to_string).to_vec();
    assert_eq!(PutBack::read(&kept).kept(), kept);
    let spoilt: Vec<String> =
        ["", "again", "x agent looked", "1 nobody looked", "1 agent"].map(str::to_string).to_vec();
    assert!(PutBack::read(&spoilt).is_empty());
    // A move that goes nowhere, or by a column the board has not got, keeps what was kept.
    let columns = columns();
    for (from, to) in [("queued", "queued"), ("queued", "nowhere"), ("nowhere", "queued")] {
        let moving = Move { card: "shop-1", columns: &columns, from, to };
        assert_eq!(PutBack::read(&kept).moved(&moving, Mover::Person, true).kept(), kept);
    }
}
