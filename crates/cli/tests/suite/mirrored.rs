//! A project's settings files from a terminal: asked for, changed by
//! hand as a person or an agent would, and applied, or refused with the
//! line of what is wrong and nothing written.

use crate::Rig;

#[tokio::test]
async fn a_team_file_asked_for_changed_by_hand_and_applied_changes_the_rows_and_a_wrong_one_changes_nothing()
{
    let rig = Rig::signed_in().await;
    let cli = brand::CLI;
    rig.run(&["project", "create", "Shop"]).await.ok();
    let listed = rig.run(&["settings", "list", "shop"]).await.ok();
    assert!(listed.contains("team") && listed.contains("not written yet"), "{listed}");
    let wrote = rig.run(&["settings", "export", "shop", "team"]).await.ok();
    let path = format!("{}/teams/shop.toml", brand::ID);
    assert!(wrote.contains(&format!("Wrote {path} from the rows, at version 1.")), "{wrote}");
    let file = rig.project("shop").join(&path);
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(text.contains("[[agents]]\ntitle = \"reviewer\"\ncount = 0\n"), "{text}");

    // A reviewer, as a person (or an agent on a card) would write it.
    std::fs::write(
        &file,
        text.replacen("title = \"reviewer\"\ncount = 0\n", "title = \"reviewer\"\ncount = 1\n", 1),
    )
    .unwrap();
    let journal = &rig.node.as_ref().unwrap().app.journal;
    let mut refused = journal.follow_every(journal.now(), "settings.refused");
    rig.run(&["settings", "follow", "shop"]).await.ok();
    let event = crate::soon("the followed team file was refused", refused.next()).await.unwrap();
    let why = event.data["why"].as_str().unwrap();
    assert!(why.contains(&format!("{cli} settings apply shop team")), "{why}");
    let applied = rig.run(&["settings", "apply", "shop", "team"]).await.ok();
    assert!(
        applied.contains(&format!(
            "Applied {path}: 0 added, 1 changed, 0 taken away (into the Trash); the rows are at version 2."
        )),
        "{applied}"
    );
    let rows = rig.run(&["record", "list", "shop", "agents", "--json"]).await.ok();
    let rows: serde_json::Value = serde_json::from_str(&rows).unwrap();
    let reviewer =
        rows["records"].as_array().unwrap().iter().find(|row| row["data"]["title"] == "reviewer").cloned();
    assert_eq!(reviewer.unwrap()["data"]["count"], 1);
    assert!(std::fs::read_to_string(&file).unwrap().contains("version = 2\n"));
    let versions = rig.run(&["settings", "versions", "shop", "team"]).await.ok();
    assert!(versions.contains("changed `count` of `reviewer` in `agents` (user:"), "{versions}");

    // A file that says what cannot be is refused with its line, and the
    // rows are as they were.
    let wrong = rig.dir.join("wrong.toml");
    std::fs::write(
        &wrong,
        "kind = \"team\"\nversion = 2\n\n[[agents]]\ntitle = \"worker\"\ncount = \"two\"\n",
    )
    .unwrap();
    let refused = rig.run(&["settings", "apply", "shop", "team", "--from", wrong.to_str().unwrap()]).await;
    assert_ne!(refused.code, 0);
    assert!(refused.err.contains("line 6, in `agents`: `count` must be a number"), "{}", refused.err);
    assert!(rig.run(&["settings", "list", "shop"]).await.ok().contains("says the rows"));
    let help = rig.run(&["help", "settings"]).await.ok();
    assert!(help.contains(&format!("{cli} settings apply <project> team")), "{help}");
}

#[tokio::test]
async fn every_settings_file_is_shown_exported_applied_and_listed_in_help() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "Shop", "--with", "pipelines"]).await.ok();
    rig.run(&["apply", "std/automations", "--project", "shop"]).await.ok();
    rig.run(&["apply", "std/flags", "--project", "shop", "--param", "project=shop"]).await.ok();
    for kind in settings::file::KINDS {
        rig.run(&["settings", "export", "shop", kind.name]).await.ok();
        let shown = rig.run(&["settings", "show", "shop", kind.name]).await.ok();
        assert!(shown.contains(&format!("kind = \"{}\"", kind.name)), "{shown}");
        let file = rig.project("shop").join(settings::file::path_of(kind, "shop"));
        assert_eq!(std::fs::read_to_string(file).unwrap().trim_end(), shown.trim_end());
        rig.run(&["settings", "apply", "shop", kind.name]).await.ok();
        rig.run(&["settings", "versions", "shop", kind.name]).await.ok();
    }

    let help = rig.run(&["help", "settings"]).await.ok();
    let paths: Vec<_> = help.split_whitespace().filter(|word| word.ends_with("/<project>.toml")).collect();
    let expected: Vec<_> =
        settings::file::KINDS.iter().map(|kind| settings::file::path_of(kind, "<project>")).collect();
    assert_eq!(paths, expected);
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn one_command_enables_the_watcher_and_the_same_row_switches_it_off() {
    let daemon = crate::daemon::Daemon::start_told("serve", None, None, &["--workspace", "on"]).await;
    let app = kernel::text::slug(brand::DISPLAY);
    let list = ["record", "list", &app, "reminders", "--json"];
    let before = daemon.run(&list).await.ok();
    assert!(!before.contains("watcher"), "{before}");
    daemon.run(&["record", "add", &app, "reminders", "title=Watcher", "find=watcher", "on=true"]).await.ok();
    let after: serde_json::Value = serde_json::from_str(&daemon.run(&list).await.ok()).unwrap();
    let switch =
        after["records"].as_array().unwrap().iter().find(|row| row["data"]["find"] == "watcher").unwrap();
    assert_eq!(switch["data"]["on"], true);
    let id = switch["id"].as_str().unwrap();
    daemon.run(&["record", "set", id, "on=false"]).await.ok();
    let off: serde_json::Value = serde_json::from_str(&daemon.run(&list).await.ok()).unwrap();
    assert!(
        off["records"].as_array().unwrap().iter().any(|row| row["id"] == id && row["data"]["on"] == false)
    );
}
