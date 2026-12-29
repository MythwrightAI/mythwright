//! Agents of no project that work where they are asked (card 870, A3): a
//! turn about something of a project is worked in that project, by an
//! agent of no project whose slot says `asked`, and is that project's from
//! the write that queues it; one whose slot says `own` works in its own
//! folder whatever it is asked, as every agent of no project did before.

use std::path::PathBuf;

use agents::{SlotSpec, TurnInfo, TurnRequest};
use kernel::queues::OnStop;
use serde_json::json;

use crate::plan::{plan, tolerated};
use crate::{Rig, ada, soon};

/// The project `name` in the workspace `studio`, with a card's worktree in it, and its folder. An agent made after
/// the workspace is `whole` in it, and so opens the project (decision 0012).
pub(crate) async fn project(rig: &Rig, name: &str) -> PathBuf {
    if rig.studio.workspaces.get("studio").await.is_err() {
        rig.studio.workspaces.create("Studio", &ada()).await.unwrap();
    }
    rig.studio.projects.create_in(name, None, &ada(), true, Some("studio")).await.unwrap();
    let id = kernel::text::slug(name);
    let dir = rig.studio.projects.dir_of(&id).unwrap();
    std::fs::create_dir_all(dir.join(format!(".lanes/{id}-1"))).unwrap();
    dir.canonicalize().unwrap()
}

/// An agent of no project in the role `worker`, working where `works` says,
/// or as a new one does where it says nothing; in `channel`, where said.
pub(crate) async fn roamer(
    rig: &Rig,
    name: &str,
    works: Option<&str>,
    channel: Option<&str>,
) -> agents::Slot {
    let spec = SlotSpec {
        name: name.into(),
        adapter: Some("fake".into()),
        role: Some("worker".into()),
        works: works.map(str::to_string),
        channel: channel.map(str::to_string),
        ..SlotSpec::default()
    };
    rig.agents.ensure(spec, &ada()).await.unwrap()
}

/// Work asked of `slot` about something of `place`, as whoever asks says it.
pub(crate) fn asked(slot: &str, place: Option<&str>, prompt: &str) -> TurnRequest {
    TurnRequest {
        slot: slot.into(),
        kind: "task".into(),
        thread: format!("a-thread-{}", &kernel::id::secret()[..6]),
        prompt: prompt.into(),
        place: place.map(str::to_string),
        ..TurnRequest::default()
    }
}

/// The turn `id`, once it has ended.
pub(crate) async fn ended(rig: &Rig, id: &str) -> TurnInfo {
    soon("the turn to end", rig.agents.wait(id)).await.unwrap()
}

/// Where the adapter last ran `slot`'s program, and what it was told and handed.
fn last_of(rig: &Rig, slot: &str) -> crate::Seen {
    rig.fake.seen.lock().unwrap().iter().rev().find(|seen| seen.slot == slot).cloned().unwrap()
}

/// What the row of the turn `id` says its project is, from whichever file keeps it.
async fn project_of(rig: &Rig, id: &str) -> Vec<Option<String>> {
    let id = id.to_string();
    let read = move |connection: &mut rusqlite::Connection| {
        let mut statement = connection.prepare("SELECT project FROM turns WHERE id = ?1")?;
        statement.query_map([&id], |row| row.get(0))?.collect::<rusqlite::Result<Vec<Option<String>>>>()
    };
    rig.of_turns(read).await.into_iter().flatten().collect()
}

#[tokio::test]
async fn an_agent_of_no_project_asked_by_a_projects_step_works_in_the_worktree_it_hands_and_the_turn_is_that_projects()
 {
    let rig = Rig::new().await;
    let shop = project(&rig, "Shop").await;
    let slot = roamer(&rig, "roamer", None, None).await;
    assert_eq!(slot.works, "asked", "a new one of no project works where it is asked");
    // A step of the shop's handing a card's worktree, by role: it is the only worker there is.
    let task = json!({ "prompt": "Make it.", "role": "worker", "cwd": ".lanes/shop-1" });
    let ask = plan("placed-task", &[], vec![tolerated("ask", "agent.task", task)], json!({}));
    let run = rig.run(ask, json!({})).await;
    let step = run.steps.iter().find(|step| step.step == "ask").unwrap();
    assert_eq!(step.output["slot"], "roamer", "{:?} {:?}", step.output, step.error);
    let seen = last_of(&rig, "roamer");
    assert_eq!(seen.workdir, shop.join(".lanes/shop-1"));
    assert_eq!(seen.env.get(&brand::env_var("PROJECT")).map(String::as_str), Some("shop"));
    assert!(!seen.env.contains_key(&brand::env_var("MEASURE_KEY_FILE")), "{:?}", seen.env);
    assert!(
        seen.system.contains("Your working directory is `.lanes/shop-1`, in the project `shop`."),
        "{}",
        seen.system
    );
    // Its row says the shop, and the shop's own journal keeps it where it keeps its agents' turns.
    let id = rig.agents.turns("roamer", 10).await.unwrap()[0].id.clone();
    assert_eq!(project_of(&rig, &id).await, vec![Some("shop".to_string())]);
    if !crate::one_journal() {
        let kept: i64 = rig
            .turns_of("shop")
            .db()
            .call(move |c| c.query_row("SELECT count(*) FROM turns WHERE id = ?1", [&id], |row| row.get(0)))
            .await
            .unwrap();
        assert_eq!(kept, 1, "kept in the shop's journal");
    }
    // Its slot is as it was: of no project, opening what its rows say.
    assert_eq!(rig.agents.slot("roamer").await.unwrap().project, None);
}

#[tokio::test]
async fn one_that_works_in_its_own_folder_does_so_whatever_it_is_asked_and_is_passed_over_for_a_worktree() {
    let rig = Rig::new().await;
    project(&rig, "Shop").await;
    roamer(&rig, "homebody", Some("own"), None).await;
    let id = rig.agents.enqueue(asked("homebody", Some("shop"), "About the shop.")).await.unwrap();
    assert_eq!(ended(&rig, &id).await.status, "done");
    let seen = last_of(&rig, "homebody");
    assert_eq!(seen.workdir, rig.dir.join("slots/homebody"));
    assert!(!seen.env.contains_key(&brand::env_var("PROJECT")));
    assert_eq!(project_of(&rig, &id).await, vec![Some(String::new())], "its turn is nobody's");
    // Work that hands a folder finds nobody of the role who can work in it.
    let task =
        json!({ "prompt": "Make it.", "role": "worker", "cwd": ".lanes/shop-1", "if_available": true });
    let ask = plan("own-task", &[], vec![tolerated("ask", "agent.task", task)], json!({}));
    let run = rig.run(ask, json!({})).await;
    let step = run.steps.iter().find(|step| step.step == "ask").unwrap();
    assert_eq!(step.output["available"], false, "{:?}", step.output);
}

#[tokio::test]
async fn asked_in_a_projects_channel_it_works_in_that_project_and_in_a_channel_of_none_in_its_own_folder() {
    let rig = Rig::new().await;
    let lab = project(&rig, "Lab").await;
    rig.studio.channels.create("lab", Some("lab"), "", &ada()).await.unwrap();
    rig.studio.channels.create("yard", None, "", &ada()).await.unwrap();
    roamer(&rig, "roamer", None, Some("lab")).await;
    roamer(&rig, "roamer", None, Some("yard")).await;
    rig.studio.channels.post("lab", &ada(), "@roamer how is the lab?", None).await.unwrap();
    rig.fake.saw(1).await;
    assert_eq!(last_of(&rig, "roamer").workdir, lab);
    rig.studio.channels.post("yard", &ada(), "@roamer and the yard?", None).await.unwrap();
    rig.fake.saw(2).await;
    assert_eq!(last_of(&rig, "roamer").workdir, rig.dir.join("slots/roamer"));
}

#[tokio::test]
async fn a_placed_turn_cut_off_by_a_stop_is_worked_again_where_it_was_placed() {
    let mut rig = Rig::new().await;
    let shop = project(&rig, "Shop").await;
    roamer(&rig, "roamer", None, None).await;
    let id = rig.agents.enqueue(asked("roamer", Some("shop"), "Hold on. [gate:held]")).await.unwrap();
    rig.fake.saw(1).await;
    rig.restart().await;
    rig.fake.open("held");
    let turn = ended(&rig, &id).await;
    assert_eq!((turn.status.as_str(), turn.restarts), ("done", 1), "{:?}", turn.error);
    assert_eq!(last_of(&rig, "roamer").workdir, shop);
}

#[tokio::test]
async fn handed_on_a_placed_turn_goes_only_to_an_agent_of_no_project_that_works_where_it_is_asked() {
    let rig = Rig::new().await;
    let shop = project(&rig, "Shop").await;
    roamer(&rig, "roamer", None, None).await;
    // The one with least in hand and first by name works in its own folder: it is not given it.
    roamer(&rig, "a-homebody", Some("own"), None).await;
    roamer(&rig, "other-roamer", Some("asked"), None).await;
    let busy = rig.agents.enqueue(asked("roamer", None, "Busy. [gate:slot]")).await.unwrap();
    rig.fake.saw(1).await;
    let waiting = rig.agents.enqueue(asked("roamer", Some("shop"), "In the shop.")).await.unwrap();
    let stopped = rig.agents.stop_as("roamer", Some(OnStop::HandOn), &ada()).await.unwrap();
    assert_eq!(stopped.handed, vec![(waiting.clone(), "other-roamer".to_string())]);
    let turn = ended(&rig, &waiting).await;
    assert_eq!((turn.slot.as_str(), turn.status.as_str()), ("other-roamer", "done"));
    assert_eq!(last_of(&rig, "other-roamer").workdir, shop);
    ended(&rig, &busy).await;
}

#[tokio::test]
async fn a_placed_turn_begun_while_its_project_is_in_the_trash_is_refused_and_works_once_it_is_given_back() {
    let rig = Rig::new().await;
    let shop = project(&rig, "Shop").await;
    roamer(&rig, "roamer", None, None).await;
    let busy = rig.agents.enqueue(asked("roamer", None, "Busy. [gate:slot]")).await.unwrap();
    rig.fake.saw(1).await;
    let waiting = rig.agents.enqueue(asked("roamer", Some("shop"), "In the shop.")).await.unwrap();
    let trashed = rig.studio.projects.forget("shop", &ada()).await.unwrap().unwrap();
    rig.fake.open("roamer");
    ended(&rig, &busy).await;
    let refused = ended(&rig, &waiting).await;
    assert_eq!(refused.status, "failed");
    assert!(
        refused.error.as_deref().unwrap_or_default().contains("its project `shop` is gone"),
        "{refused:?}"
    );
    // Given back, what is asked there works there again.
    trash::Trash::of(&rig.studio, &rig.journal).restore(&trashed, false, &ada()).await.unwrap();
    let again = rig.agents.enqueue(asked("roamer", Some("shop"), "Back in the shop.")).await.unwrap();
    assert_eq!(ended(&rig, &again).await.status, "done");
    assert_eq!(last_of(&rig, "roamer").workdir, shop);
}

#[tokio::test]
async fn deleting_a_project_for_good_calls_off_what_agents_of_no_project_were_asked_there_and_nothing_else() {
    let rig = Rig::new().await;
    project(&rig, "Shop").await;
    roamer(&rig, "roamer", None, None).await;
    let busy = rig.agents.enqueue(asked("roamer", None, "Busy. [gate:slot]")).await.unwrap();
    rig.fake.saw(1).await;
    let there = rig.agents.enqueue(asked("roamer", Some("shop"), "In the shop.")).await.unwrap();
    let elsewhere = rig.agents.enqueue(asked("roamer", None, "Anywhere.")).await.unwrap();
    rig.agents.forget_project("shop", &rig.engine, &ada()).await.unwrap();
    let called_off = ended(&rig, &there).await;
    assert_eq!(called_off.status, "failed");
    assert!(
        called_off.error.unwrap_or_default().contains("`shop`, where this was asked, was deleted for good")
    );
    rig.fake.open("roamer");
    ended(&rig, &busy).await;
    assert_eq!(ended(&rig, &elsewhere).await.status, "done");
    assert!(rig.agents.slot("roamer").await.is_ok(), "the agent of no project is not taken away");
}

#[cfg(unix)]
#[tokio::test]
async fn placed_in_a_project_its_program_is_walled_to_that_project_with_what_its_tables_keep_from_it_hidden()
{
    use crate::walls::{Walled, journal, shows, stand_in, words};
    let (walls, told) = stand_in();
    let walled = Walled::holding(walls).await;
    let project = journal(&walled).await;
    let rig = &walled.rig;
    // The shop in a workspace its agents of no project, made after, are `whole` in.
    rig.studio.workspaces.create("Studio", &ada()).await.unwrap();
    rig.studio.workspaces.place_project("shop", Some("studio"), &ada()).await.unwrap();
    for (name, works) in [("roamer", "asked"), ("homebody", "own")] {
        let spec = SlotSpec {
            name: name.into(),
            adapter: Some("standin".into()),
            model: Some("quick".into()),
            works: Some(works.into()),
            ..SlotSpec::default()
        };
        rig.agents.ensure(spec, &ada()).await.unwrap();
    }
    let hidden = |said: &[String], folder: &std::path::Path| {
        let folder = folder.to_string_lossy();
        said.windows(2).any(|two| two[0] == "--tmpfs" && two[1] == folder)
    };
    let id = rig.agents.enqueue(asked("roamer", Some("shop"), "Please.\necho done")).await.unwrap();
    let turn = ended(rig, &id).await;
    assert_eq!(turn.status, "done", "{:?}", turn.error);
    let said = words(&told);
    // Shown the shop to work in, as one of its own agents is, and not its own folder.
    assert!(
        shows(&said, "--bind", &project) && shows(&said, "--ro-bind", &project.join(".lanes")),
        "{said:#?}"
    );
    assert!(!shows(&said, "--bind", &rig.dir.join("slots/roamer")), "{said:#?}");
    // What a table of the shop keeps under `private:journal`, which it does not hold, is not there.
    assert!(hidden(&said, &project.join("notes/days")), "{said:#?}");
    assert!(hidden(&said, &project.join(".lanes/shop-1/notes/days")), "{said:#?}");
    // Nor is the shop's measuring key, which is the shop's own agents'.
    rig.agents.keep_measure_key("shop", Some("a key of the shop's")).unwrap();
    let id = rig.agents.enqueue(asked("roamer", Some("shop"), "Again.\necho done")).await.unwrap();
    ended(rig, &id).await;
    let said = words(&told);
    assert!(!said.iter().any(|word| word.ends_with(".measure/shop.key")), "{said:#?}");
    // One that works in its own folder is shown nothing of the shop, whatever it is asked.
    let id = rig.agents.enqueue(asked("homebody", Some("shop"), "Please.\necho done")).await.unwrap();
    assert_eq!(ended(rig, &id).await.status, "done");
    let said = words(&told);
    assert!(!said.iter().any(|word| word.starts_with(&*project.to_string_lossy())), "{said:#?}");
    assert!(shows(&said, "--bind", &rig.dir.join("slots/homebody")), "{said:#?}");
}

#[tokio::test]
async fn it_is_placed_only_in_a_project_it_opens_and_a_placed_turn_is_refused_once_it_opens_that_no_longer() {
    let rig = Rig::new().await;
    let shop = project(&rig, "Shop").await;
    project(&rig, "Vault").await;
    roamer(&rig, "roamer", None, None).await;
    // Closed to its workspace, the vault is opened by nobody not named on it: asked about it, it works in its own.
    rig.studio.identity.open_project("vault", false, &ada()).await.unwrap();
    let id = rig.agents.enqueue(asked("roamer", Some("vault"), "About the vault.")).await.unwrap();
    assert_eq!(ended(&rig, &id).await.status, "done");
    assert_eq!(last_of(&rig, "roamer").workdir, rig.dir.join("slots/roamer"));
    assert_eq!(project_of(&rig, &id).await, vec![Some(String::new())]);
    // Placed in the shop while it opens it, and refused there once it is closed to it.
    let busy = rig.agents.enqueue(asked("roamer", None, "Busy. [gate:slot]")).await.unwrap();
    rig.fake.saw(2).await;
    let waiting = rig.agents.enqueue(asked("roamer", Some("shop"), "In the shop.")).await.unwrap();
    rig.studio.identity.open_project("shop", false, &ada()).await.unwrap();
    rig.fake.open("roamer");
    ended(&rig, &busy).await;
    let refused = ended(&rig, &waiting).await;
    assert_eq!(refused.status, "failed");
    assert!(refused.error.unwrap_or_default().contains("which it opens no longer"));
    // Named on it, it opens it, and works there.
    rig.studio.identity.name_member("shop", "agent:roamer", &ada()).await.unwrap();
    let again = rig.agents.enqueue(asked("roamer", Some("shop"), "In the shop again.")).await.unwrap();
    assert_eq!(ended(&rig, &again).await.status, "done");
    assert_eq!(last_of(&rig, "roamer").workdir, shop);
}
