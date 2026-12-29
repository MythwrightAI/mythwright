//! A card a review stage left for a person stays left: its team given its
//! settings anew with the stage's own row as it was (a row added to
//! `segments`) reviews it no more, merges it no more and says nothing of it
//! again. Where the row changed as well, the stage looks as it did before it
//! looked each time.

use super::*;

/// A row of `segments` laid in another stage: this one's own row says what it said.
fn a_row_of_another_stage() -> Value {
    json!([{ "id": "seg-1", "title": "Strict", "stage": "work", "order": 15, "does": "std/run", "command": "exit 1" }])
}

/// How a card came to be left for a person.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Left {
    /// Those who looked at it neither approved it nor sent it back.
    Undecided,
    /// It was approved, and its merge was stuck.
    Stuck,
    /// The stage is not for it, and its merge was stuck.
    PassedThrough,
    /// Its review was stopped.
    Stopped,
}

const EACH: [Left; 4] = [Left::Undecided, Left::Stuck, Left::PassedThrough, Left::Stopped];

/// What was done with the card and said of it.
#[derive(Debug, PartialEq)]
struct Of {
    reviews: usize,
    merges: usize,
    left: usize,
    waits: usize,
}

impl Rig {
    async fn of(&self, card: &str) -> Of {
        let merges = |event: &Event| {
            event.data["blueprint"] == "test/stuck@1" && event.data["key"].as_str().unwrap().contains(card)
        };
        Of {
            reviews: self.begun(card).await,
            merges: self.count("instance.started", merges).await,
            left: self.said("card.left", card).await,
            waits: self.said("card.waits", card).await,
        }
    }

    /// The review of `card` that was begun.
    async fn review_of(&self, card: &str) -> String {
        let of = |event: &Event| {
            event.data["blueprint"] == "test/thing@1" && event.data["key"].as_str().unwrap().contains(card)
        };
        self.event("instance.started", 1, of).await;
        let query =
            journal::EventQuery { topics: "instance.started".into(), limit: 1000, ..Default::default() };
        let all = self.journal.read(query).await.unwrap();
        all.iter().find(|event| of(event)).unwrap().source.instance.clone().unwrap()
    }

    /// The team is given its settings anew, `cells` of the stage's row with them, and every card its stage then
    /// looks at has been asked about.
    async fn given_anew(&mut self, segments: Value, cells: Value) {
        self.segments = segments;
        let run = self.apply(cells).await;
        self.taken(&run).await;
        // Heard in the stage's line, after everything it had heard before.
        let before = self.said("review.due", "shop-2").await;
        let pressed = json!({ "id": "shop-2", "project": "shop", "status": "review", "released": true });
        self.emit("board.item.pressed", pressed).await;
        self.event("review.due", before + 1, |event| event.data["card"] == "shop-2").await;
        let due = self.count("review.due", |_| true).await;
        self.event("run.finished", due, |event| event.data["flow"] == "on.due").await;
    }
}

/// A stage of `version` whose card was left, `how`.
async fn left(how: Left, version: &str) -> Rig {
    let mut rig = Rig::new("std/reviewing", version).await;
    rig.shared.passes.store(how == Left::PassedThrough, Ordering::SeqCst);
    let run = rig.apply(json!({ "agents": 1, "merges": "test/stuck", "skip": ["bug"] })).await;
    rig.taken(&run).await;
    rig.event("run.finished", 1, |event| event.data["flow"] == "on.first").await;

    *rig.shared.column.lock().unwrap() = vec!["shop-1".into()];
    let came = json!({ "id": "shop-1", "project": "shop", "from": "doing", "to": "review" });
    rig.emit("board.item.moved", came).await;
    match how {
        Left::PassedThrough => {}
        Left::Stopped => {
            let review = rig.review_of("shop-1").await;
            rig.engine.stop_by(&review, &Principal::system()).await.unwrap();
        }
        Left::Undecided | Left::Stuck => {
            let review = rig.review_of("shop-1").await;
            let topic = if how == Left::Stuck { "review.passed" } else { "review.undecided" };
            let said = json!({
                "card": "shop-1", "project": "shop", "stage": "review", "review": review, "by": "shop-reviewer-1",
                "words": "I can't tell.", "approved": 1, "against": 0, "seats": 1,
            });
            let source = Source { instance: Some(review), ..Source::default() };
            rig.journal.emit(topic, source, said).await.unwrap();
        }
    }
    let said = if how == Left::Stopped { "card.waits" } else { "card.left" };
    rig.event(said, 1, |event| event.data["card"] == "shop-1").await;
    rig
}

/// What is done with a card left `how`, and said of it, up to where it is left.
fn once(how: Left) -> Of {
    Of {
        reviews: usize::from(how != Left::PassedThrough),
        merges: usize::from(how == Left::Stuck || how == Left::PassedThrough),
        left: usize::from(how != Left::Stopped),
        waits: usize::from(how == Left::Stopped),
    }
}

#[tokio::test]
async fn a_card_left_for_a_person_stays_left_however_often_its_team_is_given_its_settings_anew() {
    let mut wrong = Vec::new();
    for how in EACH {
        let mut rig = left(how, "24").await;
        assert_eq!(rig.of("shop-1").await, once(how), "{how:?}: as it is left");
        // A row is added to the segments, and taken away again.
        for segments in [a_row_of_another_stage(), json!([])] {
            rig.given_anew(segments, json!({})).await;
        }
        let now = rig.of("shop-1").await;
        if now != once(how) {
            wrong.push(format!("{how:?}: {now:?}, and it was left with {:?}", once(how)));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[tokio::test]
async fn a_card_left_for_a_person_is_looked_at_again_where_its_stages_row_changed_as_it_was_before() {
    for how in EACH {
        for version in ["23", "24"] {
            let mut rig = left(how, version).await;
            // More reviewers came, and with them a row of the segments: whoever is there may look at it again.
            rig.given_anew(a_row_of_another_stage(), json!({ "agents": 2 })).await;
            let (before, now) = (once(how), rig.of("shop-1").await);
            match how {
                Left::PassedThrough => assert_eq!((now.merges, now.left), (2, 2), "{version}"),
                _ => assert_eq!((now.reviews, now.left), (2, before.left), "{how:?} {version}"),
            }
        }
    }
}
