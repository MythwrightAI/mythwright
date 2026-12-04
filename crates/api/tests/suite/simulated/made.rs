//! A project made with what it starts with, as the simulation plays it:
//! somebody adds a project of a folder that is a repository, asking for
//! the usual (a board, a fleet and its docs), with its worker run by a
//! stand-in; a card is made ready, worked, and passed by a person. Every
//! place of the setting up is one the daemon is stopped at: a project
//! stopped half set up is set up the rest of the way when it is back
//! (`std/project` is kept as it goes), and one stopped before its setting
//! up began is given what it lacks by whoever added it, looking first.
//! Nothing it runs is a text.

use serde_json::{Value, json};

use kernel::Event;

use crate::lanes::git;
use crate::observed::{agents, alive, node_with_stand_ins, rows};
use crate::simulation::{Came, Grain, Place, Play, Scenario, simulate};

#[derive(Clone)]
pub(crate) struct Made;

/// The fleet a project is asked to start with, its worker a stand-in and
/// nobody to review, so that a worked card waits for a person.
fn fleet() -> Value {
    let worker =
        json!({ "title": "worker", "role": "worker", "count": 1, "adapter": "writer", "permission": "edit" });
    // What its worker says for a person goes to the channel, as it did
    // before: a saying waiting an hour on the card would be under way at
    // the end of every play (`asksplayed.rs` plays that).
    let mut stages = behaviours::tables::first_stages();
    stages[0]["asks_first"] = json!("channel");
    json!({ "name": "fleet", "with": { "agents": [worker], "stages": stages } })
}

/// Whether what sets the shop up has ever been begun.
async fn begun(play: &Play) -> bool {
    let all = play.rig.read("/api/processes?project=shop").await;
    all["instances"].as_array().is_some_and(|all| {
        all.iter().any(|one| one["blueprint"].as_str().is_some_and(|name| name.starts_with("std/project")))
    })
}

/// What runs in the shop that is a text: an instance of a behaviour is
/// called by its name and version, a text by its name alone.
async fn texts(play: &Play) -> Value {
    let all = play.rig.read("/api/processes?project=shop").await;
    let texts: Vec<Value> = all["instances"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|one| one["blueprint"].as_str().is_some_and(|name| !name.contains('@')))
        .map(|one| one["blueprint"].clone())
        .collect();
    json!(texts)
}

/// Where something of the setting up is first begun.
fn begins(place: &Place) -> bool {
    place.topic == "instance.started" && place.nth == 1
}

impl Scenario for Made {
    const ACTS: usize = 3;

    async fn stage(&self) -> Play {
        let (rig, at) = node_with_stand_ins("api-simulated").await;
        let dir = at.join("shop");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("README.md"), "The shop.\n").unwrap();
        git(&dir, &["init", "--quiet", "."]);
        git(&dir, &["config", "user.name", "Ada"]);
        git(&dir, &["config", "user.email", "ada@example.com"]);
        git(&dir, &["add", "-A"]);
        git(&dir, &["commit", "--quiet", "-m", "first"]);
        let mut play = Play::on(rig, &at).await;
        play.notes.insert("dir", dir.display().to_string());
        play
    }

    async fn act(&self, nth: usize, play: &mut Play) {
        match nth {
            // As somebody does who looks first: a project that is not there
            // is added; one that is there and was never set up is given what
            // it was to start with; one being set up is left to it.
            0 => {
                let there = play.rig.read("/api/projects").await;
                let shop =
                    there["projects"].as_array().is_some_and(|all| all.iter().any(|one| one["id"] == "shop"));
                let asked = json!(["board", fleet(), "docs"]);
                if !shop {
                    let made = json!({ "name": "Shop", "path": play.note("dir"), "set_up": asked });
                    play.rig.send("/api/projects", made).await;
                } else if !begun(play).await {
                    play.rig.send("/api/projects/shop/starts", json!({ "names": asked })).await;
                }
            }
            // A new project's board starts in backlog.
            1 => {
                let id = match crate::simulated::card_called(play, "Add a cart").await {
                    Some(card) => card["id"].as_str().unwrap().to_string(),
                    None => crate::fleets::add(&play.rig, "Add a cart", &[]).await,
                };
                crate::simulated::put(play, &id, "backlog", "ready", None).await;
                play.notes.insert("card", id);
            }
            _ => crate::simulated::put(play, play.note("card"), "review", "done", None).await,
        }
    }

    /// It is set up when what sets it up has run to its end and gone well.
    fn heard(&self, nth: usize, play: &Play, event: &Event) -> bool {
        match nth {
            0 => {
                event.topic == "run.finished"
                    && event.data["blueprint"].as_str().is_some_and(|name| name.starts_with("std/project@"))
                    && event.data["flow"] == "main"
                    && event.data["status"] == "ok"
            }
            1 => crate::simulated::waits(event, play.note("card")),
            _ => crate::simulated::tidied(play) == 1,
        }
    }

    /// What the card came to, and what the project was given: its tables'
    /// rows, who was brought up, and what runs in it, by what it runs.
    async fn came_to(&self, play: &Play) -> Came {
        crate::simulated::shop_came_to(play, &["shop-worker-1"])
            .await
            .with("who is in the fleet", rows(&play.rig, "shop", "agents").await)
            .with("what is done with a card", rows(&play.rig, "shop", "stages").await)
            .with("agents", agents(&play.rig).await)
            .with("what runs in it", alive(&play.rig, Some("shop")).await)
            .with("texts that run in it", texts(play).await)
    }

    fn either(&self, place: &Place) -> Option<&'static str> {
        crate::either::coming_up(place)
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_project_made_while_the_daemon_stops_anywhere_is_given_all_it_was_to_start_with_and_runs_no_text() {
    let found = simulate(
        "a project made, and a card worked by its fleet",
        Made,
        Grain::asked_or(Grain::Where(begins)),
    )
    .await;
    found.holds();
}
