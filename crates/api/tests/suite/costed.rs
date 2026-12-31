//! What one card costs the factory, held to a budget as a build's time
//! is (`[card]` of `build-budget.toml`; *What a card is held to* in
//! `docs/build-times.md`). Cards are worked through the fleet that ships
//! by stand-ins, reviewed and merged, one at a time, each in a factory at
//! rest before and after: one with nothing laid into its stage's lists,
//! one with a command laid into its round by a row, and one with a
//! second review of two seats laid in after the usual one. For each the
//! journal's own counts are read: what was said, what was made and run,
//! the pieces of work every journal's database did and how many of them
//! wrote (what `db.work` counts), the commits, and the frames written to
//! the project's log, with what the factory does whichever card's moment
//! it falls in counted apart (`Cost::own`), so that the pieces of work,
//! the writes and the commits are the same in every run. No time is
//! held: those are the machine's. And the
//! plain card is worked beside three cards and beside 253, with every
//! database counting its own steps, and held to costing the same: what
//! reads its board whole for one card is a cost that grows with the board.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add_row, change, remove_row, rig_told, shop};
use crate::lanes::move_card;

mod counted;
use counted::{Cost, Ran, Watching, card, measured, stepping, work_by_whom, work_since};

/// How big a frame of a log is: a page and its head.
const FRAME_BYTES: u64 = 2048 + 24;

/// A card's runs by what they were runs of and what set them off, each
/// kind with how many there were and the events said of each: kept with
/// what the card cost, so that a card that came to a run more than usual
/// says which (card 233: a council card once came to 321 events and 33
/// runs where 316 and 32 are usual, and nothing said which run it was).
fn ran_by_kind(runs: &[Ran]) -> String {
    let mut by: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for run in runs {
        by.entry(&run.kind).or_default().push(run.events);
    }
    let line =
        |(kind, events): (&str, Vec<usize>)| format!("    {kind}: {}, of {events:?} events", events.len());
    by.into_iter().map(line).collect::<Vec<_>>().join("\n")
}

/// What one card's runs had that the other's did not, by what they were
/// runs of and what set them off, each with its runs whole.
fn ran_apart(little: &[Ran], much: &[Ran]) -> String {
    let count = |runs: &[Ran]| {
        let mut by: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for run in runs {
            by.entry(run.kind.clone()).or_default().push(run.said.clone());
        }
        by
    };
    let (few, many) = (count(little), count(much));
    let mut said = Vec::new();
    for kind in few.keys().chain(many.keys()).collect::<BTreeSet<_>>() {
        let (was, now) =
            (few.get(kind).map_or(&[][..], Vec::as_slice), many.get(kind).map_or(&[][..], Vec::as_slice));
        if was.len() != now.len() {
            said.push(format!("  {kind}: {} beside four cards and {} beside 254", was.len(), now.len()));
            for (side, runs) in [("four", was), ("254", now)] {
                for run in runs {
                    said.push(format!("    beside {side}: {run}"));
                }
            }
        }
    }
    if said.is_empty() {
        "  none: the same runs by what they were of and what set them off".into()
    } else {
        said.join("\n")
    }
}

/// The shop and its fleet, at rest once a first card has been worked: that
/// one pays for each table's first pages and what is first kept of each
/// text, and is held to nothing. Its clock stands still, so nothing the
/// factory does on a timer (measurements written out, a turn's time running
/// out) comes in the middle of a card. Its databases count their own steps
/// where `counting` says so.
async fn warmed(counting: bool) -> (Rig, Watching) {
    let clock = kernel::ManualClock::new();
    let (rig, _) = rig_told(move |config| config.clock = Some(Arc::new(clock))).await;
    shop(&rig, json!({ "reviewers": 2 })).await;
    change(&rig, "stages", "review", json!({ "seats": 1, "needed": 1 })).await;
    let mut watching = Watching::new(&rig);
    if counting {
        stepping(&rig, &mut watching).await;
    }
    watching.rested(&rig).await;
    card(&rig, &mut watching, "Warm the factory").await;
    (rig, watching)
}

/// What a card cost, with the pieces of work that were done for it by
/// whose they were, and its runs.
type Whole = (Cost, BTreeMap<String, (u64, f64)>, Vec<Ran>);

async fn whose_card(rig: &Rig, watching: &mut Watching, title: &str) -> Whole {
    let whom = work_by_whom(rig).await;
    let (cost, ran) = card(rig, watching, title).await;
    (cost, work_since(rig, whom).await, ran)
}

/// The pieces of work of `whose_card`, a line each: by database, by
/// whether they wrote and by whose, with how many and how long they took.
fn worked(done: &BTreeMap<String, (u64, f64)>) -> String {
    let line = |(who, (count, ms)): (&String, &(u64, f64))| format!("    {who}: {count}, {ms:.2} ms");
    done.iter().map(line).collect::<Vec<_>>().join("\n")
}

/// Every figure of the two cards compared, each under where it was worked,
/// with what was taken off each, count by count.
fn came_to(at: [&str; 2], few: &Whole, many: &Whole) -> String {
    let said = |at, (cost, whose, _): &Whole| {
        format!(
            "  {at}: {cost:?}\n    counted apart, and taken off: {}\n{}",
            cost.apart.said(),
            worked(whose)
        )
    };
    format!("{}\n{}", said(at[0], few), said(at[1], many))
}

/// Cards added to the shop's board in a column, each a card nobody
/// does anything with there: their ids.
async fn many_in(rig: &Rig, column: &str, how_many: usize) -> Vec<String> {
    let mut ids = Vec::new();
    for n in 0..how_many {
        let card = json!({ "title": format!("Waits in {column}, {n}"), "status": column });
        ids.push(rig.send("/api/board/shop/items", card).await["id"].as_str().unwrap().to_string());
    }
    ids
}

/// How many of the databases' own steps reading what the card called
/// `title` cost, by round, takes (`GET /api/board/items/{id}/cost`).
async fn cost_read(rig: &Rig, watching: &Watching, title: &str) -> u64 {
    let board = rig.read("/api/board/shop").await;
    let card = board["items"].as_array().unwrap().iter().find(|card| card["title"] == title).cloned();
    let id = card.unwrap()["id"].as_str().unwrap().to_string();
    let before = watching.counts(rig);
    let cost = rig.read(&format!("/api/board/items/{id}/cost")).await;
    let steps = watching.counts(rig).since(&before).steps.values().sum();
    assert_eq!(cost["rounds"][0]["decided"]["came"], "passed", "{cost}");
    steps
}

#[tokio::test]
async fn what_a_card_costs_is_the_same_beside_three_cards_as_beside_two_hundred_and_fifty_three() {
    if crate::one_journal() {
        return;
    }
    let (rig, mut watching) = warmed(true).await;

    // Two waiting beside the one done: a card worked there is the fourth.
    many_in(&rig, "draft", 2).await;
    watching.rested(&rig).await;
    let few = whose_card(&rig, &mut watching, "Add a cart").await;
    // Then two hundred more waiting, and fifty done.
    many_in(&rig, "draft", 200).await;
    many_in(&rig, "done", 50).await;
    watching.rested(&rig).await;
    let many = whose_card(&rig, &mut watching, "Add a till").await;

    let counted = came_to(["on a board of four cards", "on one of 254"], &few, &many);
    println!("a card worked:\n{counted}");
    // What the factory does whichever card's moment it falls in is
    // counted apart (`Cost::own`): the cards added between the two bring
    // some ten keepings of handlers' places into the second card, and
    // where each falls goes by how the factory's work fell before it (a
    // card of the same board came to seven and to ten, and the two
    // windows came to 214 and 227 writes). Without it either card came to
    // 590 pieces of work and 204 writes in every run.
    println!("the runs that differ:\n{}", ran_apart(&few.2, &many.2));
    let (little, much) = (few.0.own(), many.0.own());
    let (little, much) = (&little, &much);
    let mut grew = Vec::new();
    // And what a card cost, read for one card, reads that card's turns
    // and history by their indexes and nothing of the cards beside it.
    let (cart, till) =
        (cost_read(&rig, &watching, "Add a cart").await, cost_read(&rig, &watching, "Add a till").await);
    println!("what a card cost, read: {cart} steps beside four cards and {till} beside 254");
    if till > cart + cart / 50 {
        grew.push(format!(
            "reading what a card cost: {cart} steps on a board of four cards and {till} on one of 254"
        ));
    }
    for ((figure, was), (_, now)) in little.figures().into_iter().zip(much.figures()) {
        // Frames are what was written to the log, which a board read whole
        // writes nothing to, and they move by where pages fall from one
        // card to the next: two single cards of the same board differed by
        // seven in a hundred once the runner kept less. What a
        // read of the board costs is held below, by the databases' steps.
        if figure == "frames" {
            continue;
        }
        // What a card's steps keep of what each was handed names the card
        // and its rows by their ids, which are longer on a board of 254:
        // a few bytes, of no read of the board.
        if figure == "decided" {
            continue;
        }
        // Played with gathering forced (`ways gathered`), a commit keeps
        // whatever was waiting as it was begun, so how many there are is
        // how the machine's work fell from one run to the next (the same
        // card came to 185 and to 196 on one board): what the card asked
        // for is the writes, and the databases' steps below, which hold.
        if figure == "commits" && journal::gathering_forced() {
            continue;
        }
        // The same, to the one: nothing of what is left moves from one
        // run to the next.
        if now != was {
            grew.push(format!("{figure}: {was} on a board of four cards and {now} on one of 254"));
        }
    }
    // Every step of a database's own is counted, so an index a level
    // deeper is a few more for each thing looked up in it: a board of 254
    // read whole once is some thousands.
    if much.steps > little.steps + little.steps / 50 {
        let (was, now) = (little.steps, much.steps);
        grew.push(format!(
            "the databases' own steps: {was} on a board of four cards and {now} on one of 254"
        ));
    }
    assert!(
        grew.is_empty(),
        "what a card costs is not the same with the cards beside it on its board:\n{}\n\nThe runs that differ, \
         by what they were runs of and what set them off:\n{}\n\nWhat was counted, with the pieces of work each \
         card asked for, by database, by whether they wrote and by whose they were:\n{counted}\n\nSomething \
         that reads the board whole for one card is where the time grew. Ask for one card by its id \
         (`Collections::one`), and for the cards of one column, or those that wait on others, by what they \
         say (`studio::column`).",
        grew.join("\n"),
        ran_apart(&few.2, &many.2),
    );
}

/// A table of the shop's own, nothing of the fleet's, whose rows each
/// name a card and are each written by a run of a behaviour of the
/// project's (as a table of a command's runs is, or of how long each card
/// took), with so many rows more in it.
async fn notes(rig: &Rig, from: usize, how_many: usize) {
    const NOTE: &str = "blueprint: note\npermissions: [records]\nparams:\n  title: { type: string }\nsteps:\n  kept:\n    do: record.add\n    with:\n      project: shop\n      collection: notes\n      fields: { title: \"${params.title}\", card: shop-1 }\n      declaring: { title: { type: text }, card: { type: record, of: board } }\n";
    for n in from..from + how_many {
        let body = json!({
            "source": NOTE, "project": "shop", "key": format!("note-{n}"),
            "params": { "title": format!("Note {n}") }, "wait": true,
        });
        let applied = rig.send("/api/apply", body).await;
        assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    }
}

/// The figure of `Figures` that a move is held to.
const STEPS: &str = "the databases' own steps";

/// Every figure one measurement came to, by what it is.
type Figures = BTreeMap<String, u64>;

/// What a card nobody works costs moved to done and back, in a factory at
/// rest before and after.
async fn moved(rig: &Rig, watching: &mut Watching, card: &str) -> Figures {
    let places = measured(rig, runner::PLACES_KEPT).await;
    let whom = work_by_whom(rig).await;
    let before = watching.counts(rig);
    move_card(rig, card, "done", None).await;
    move_card(rig, card, "draft", None).await;
    let spent = watching.rested(rig).await.since(&before);
    let whose = work_since(rig, whom).await;
    let mut figures = Figures::from([
        (STEPS.to_string(), spent.steps.values().sum()),
        ("pieces of work".into(), spent.done),
        ("writes".into(), spent.writes),
        ("commits".into(), spent.commits),
        ("frames".into(), spent.frames),
        ("handlers' places kept".into(), measured(rig, runner::PLACES_KEPT).await - places),
        ("times the test looked again".into(), spent.again),
        ("steps of those looks, taken out".into(), spent.looks),
    ]);
    figures.extend(spent.steps.into_iter().map(|(journal, steps)| (format!("{STEPS}, in {journal}"), steps)));
    figures.extend(whose.into_iter().map(|(who, (count, _))| (format!("pieces of work, {who}"), count)));
    figures
}

/// The same of each of `cards`, one after another: a side's measurements.
async fn each_moved(rig: &Rig, watching: &mut Watching, cards: &[String]) -> Vec<Figures> {
    let mut side = Vec::new();
    for card in cards {
        side.push(moved(rig, watching, card).await);
    }
    side
}

/// The middle of the steps a side's measurements came to.
fn middle(side: &[Figures]) -> u64 {
    let mut steps: Vec<u64> = side.iter().map(|one| one[STEPS]).collect();
    steps.sort_unstable();
    steps[steps.len() / 2]
}

/// A side's measurements in the order they were made, a line a figure.
fn measurements(side: &[Figures]) -> String {
    let line = |name: &String| {
        let each: Vec<String> = side.iter().map(|one| one.get(name).unwrap_or(&0).to_string()).collect();
        format!("    {name}: {}", each.join(", "))
    };
    let names: BTreeSet<&String> = side.iter().flat_map(BTreeMap::keys).collect();
    names.into_iter().map(line).collect::<Vec<_>>().join("\n")
}

#[tokio::test]
async fn what_a_card_costs_is_the_same_beside_a_table_of_three_rows_as_beside_one_of_sixty() {
    if crate::one_journal() {
        return;
    }
    let (rig, mut watching) = warmed(true).await;

    // Another table of the project, of three rows and then of sixty, each
    // written by a run: a card's journey reads none of it, and none of
    // the runs that wrote it.
    // And a card nobody works, moved and moved back: what one move costs,
    // where everything a move does is nearly all of what is counted. It is
    // measured five times a side and the middle figures are compared: what
    // reads the table does so all five times, and the factory's own work
    // that falls into one or two of them moves no middle. Each time it is a
    // card not moved before, so that neither side's has more moves behind it.
    let waits = many_in(&rig, "draft", 10).await;
    notes(&rig, 0, 3).await;
    watching.rested(&rig).await;
    let few = whose_card(&rig, &mut watching, "Add a cart").await;
    let few_moved = each_moved(&rig, &mut watching, &waits[..5]).await;
    notes(&rig, 3, 57).await;
    watching.rested(&rig).await;
    let many = whose_card(&rig, &mut watching, "Add a till").await;
    let many_moved = each_moved(&rig, &mut watching, &waits[5..]).await;
    let (little, much) = (measurements(&few_moved), measurements(&many_moved));
    let counted = format!("  beside three rows:\n{little}\n  beside sixty:\n{much}");
    let (was, now) = (middle(&few_moved), middle(&many_moved));
    println!("a card moved and moved back: {was} steps beside three rows, {now} beside sixty\n{counted}");
    assert!(
        now <= was + was / 50,
        "a move costs more the more rows another table of its project has: the databases' own steps of \
         a card moved and moved back were {was} beside a table of three rows and {now} beside one of sixty, \
         the middle of five each. What each of the five came to, in order:\n{counted}\nA figure higher in all \
         five beside sixty is where a move reads more; one higher in one or two is the factory's own work \
         that fell there."
    );
    let counted = came_to(["beside three rows", "beside sixty"], &few, &many);
    println!("a card worked:\n{counted}");
    let (was, now) = (few.0.steps, many.0.steps);
    assert!(
        now <= was + was / 50,
        "what a card costs grows with the rows of another table of its project: the databases' own steps \
         were {was} beside a table of three rows and {now} beside one of sixty. Something that reads that \
         table, or the runs that wrote it, whole on every move is where they grew. What was counted, with the \
         pieces of work by whose they were:\n{counted}"
    );
}

/// A row of `segments` that runs a command in a card's round, before
/// its work is kept.
fn command() -> Value {
    json!({ "title": "Check", "stage": "work", "order": 15, "does": "std/run",
        "command": crate::standin::line(&["say", "ok"]) })
}

/// A row of `segments` that lays a second review of two seats, both of
/// which have to approve, after the usual one.
fn council() -> Value {
    json!({ "title": "Second look", "stage": "review", "order": 15, "does": "std/review", "seats": 2, "needed": 2 })
}

/// What `[card]` of `build-budget.toml` allows, by name.
fn budget() -> BTreeMap<String, u64> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../build-budget.toml");
    let text = std::fs::read_to_string(&path).unwrap();
    let mut within = false;
    let mut allowed = BTreeMap::new();
    for line in text.lines().map(str::trim) {
        if line.starts_with('#') {
            continue;
        } else if line.starts_with('[') {
            within = line == "[card]";
        } else if within && let Some((key, value)) = line.split_once('=') {
            let value = value.split('#').next().unwrap_or_default().trim();
            allowed.insert(key.trim().to_string(), value.parse().expect("a whole number in [card]"));
        }
    }
    allowed
}

#[tokio::test]
async fn what_a_card_costs_the_factory_is_held_to_its_budget() {
    if crate::one_journal() {
        return;
    }
    let (rig, mut watching) = warmed(false).await;
    let mut costs = Vec::new();
    costs.push(("plain", "worked, reviewed and merged", whose_card(&rig, &mut watching, "Add a cart").await));
    add_row(&rig, "segments", command()).await;
    watching.rested(&rig).await;
    costs.push((
        "command",
        "with a command laid into its round",
        whose_card(&rig, &mut watching, "Add a till").await,
    ));
    remove_row(&rig, "segments", "Check").await;
    add_row(&rig, "segments", council()).await;
    watching.rested(&rig).await;
    let after = whose_card(&rig, &mut watching, "Add a receipt").await;
    costs.push(("council", "with a second review of two seats laid in", after));
    // Reviewed by the behaviour that ships as the review (every card above
    // was too), named by its version: held to figures of its own.
    remove_row(&rig, "segments", "Second look").await;
    change(&rig, "stages", "review", json!({ "review": "std/review@12" })).await;
    watching.rested(&rig).await;
    let behaved = whose_card(&rig, &mut watching, "Add a shelf").await;
    costs.push(("behaved", "reviewed by the blueprint `std/review@12`", behaved));

    let allowed = budget();
    let mut over = Vec::new();
    for (kind, what, (cost, whose, ran)) in &costs {
        let bytes = cost.frames * FRAME_BYTES;
        println!("a card {what} ({kind}): {cost:?}, {bytes} bytes to the project's log");
        let runs = ran_by_kind(ran);
        println!("  its runs, by what they were of and what set them off:\n{runs}");
        println!(
            "  of what its steps were decided as, {} bytes kept, {} a run",
            cost.decided,
            cost.decided / cost.runs.max(1)
        );
        // Every piece of work, reading or writing, by whose it was: a card that came to a few more than
        // usual says whose they were, where the writes alone said nothing (thirteen reads more, once).
        let whose = worked(whose);
        println!("  pieces of work, by database, by whether they wrote and by whose:\n{whose}");
        // What the factory does whichever card's moment it falls in is
        // counted apart (`Cost::own`), as beside many cards: with it a
        // card's writes came to as many as seven more or fewer from one
        // run to the next, and without it the same in every run.
        // What the runner says of its own steps and runs is half of what
        // a card says, and is passed on to whoever follows and kept only
        // where a text could be owed it (`runner::owed`): no text of the
        // fleet is, so a card keeps none of it (card 510).
        if cost.stored_own > 0 {
            over.push(format!(
                "a card {what} kept {} events on topics the runner says of its own steps and runs \
                 (`runner::PASSED_ON`), which are passed on and kept only where a text could be owed them \
                 (`runner::owed`): something the fleet runs has come to hear them, or to look as if it could",
                cost.stored_own
            ));
        }
        for (figure, now) in cost.own().figures() {
            let key = format!("{kind}_{figure}");
            let most = *allowed
                .get(&key)
                .unwrap_or_else(|| panic!("build-budget.toml says nothing of `{key}` in [card]"));
            if now > most {
                over.push(format!(
                    "a card {what} came to {now} {figure} where it may come to {most} ({}% more; `{key}` in \
                     [card] of build-budget.toml). What was counted apart, and taken off: {}. Its pieces of work, by \
                     database, by whether they wrote and by whose: \
                     \n{whose}\nIts runs, by what they were of and what set them off:\n{runs}",
                    (now - most) * 100 / most.max(1),
                    cost.apart.said()
                ));
            }
        }
    }
    assert!(
        over.is_empty(),
        "what a card costs has grown:\n{}\n\nFind what grew before anything else: run this test with \
         `--nocapture` before the change and after it, and read what each kind of card came to and which \
         crate's writes grew; `docs/build-times.md` (*What one card costs*, *What a card is held to*) says \
         how a card was measured whole and where its writes went. Raise the figure only for something worth \
         having, and say beside it in build-budget.toml what that was and why it is worth what it costs.",
        over.join("\n")
    );
}
