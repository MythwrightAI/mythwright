//! A flag is taken only by a command that reads it (`crate::args` of the
//! command line). A program from before a switch was there answered as
//! though all were well, having done what it was asked without it.

use crate::Rig;

/// The flags every command takes, as the refusal says them.
fn everywhere() -> &'static str {
    "(`--url`, `--config`, `--profile`, `--token`, `--as`, `--json`, `--workers` and `--help`)"
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_flag_a_command_does_not_read_is_refused_before_anything_is_sent_naming_it_and_the_command() {
    let rig = Rig::signed_in().await;
    let cli = brand::CLI;

    let status = rig.run(&["status", "--bogus"]).await;
    assert_eq!(status.code, 2, "{}", status.out);
    assert_eq!(
        status.err.trim(),
        format!(
            "error: `{cli} status` takes no `--bogus`, so nothing was sent: it takes only the flags every \
             command takes {}. `{cli} help status` says what it does",
            everywhere()
        )
    );
    assert!(status.out.is_empty(), "nothing is printed of a status that was never asked: {}", status.out);

    // A command that sends something sends nothing: the agent is not added.
    let added = rig.run(&["agent", "add", "helper", "--bogus", "--surely-not"]).await;
    assert_eq!(added.code, 2, "{}", added.out);
    assert!(
        added.err.contains(&format!(
            "`{cli} agent add` takes no `--bogus` or `--surely-not`, so nothing was sent"
        )) && added.err.contains("`--web`")
            && added.err.contains(&format!("besides the flags every command takes {}", everywhere())),
        "it says which flags it takes: {}",
        added.err
    );
    let agents = rig.run(&["agent", "list"]).await.ok();
    assert!(!agents.contains("helper"), "{agents}");

    let made = rig.run(&["project", "create", "--bare", "Shop", "--nope"]).await;
    assert_eq!(made.code, 2, "{}", made.err);
    assert!(made.err.contains(&format!("`{cli} project create` takes no `--nope`")), "{}", made.err);
    assert!(!rig.run(&["project", "list"]).await.ok().contains("shop"));

    // A flag another word of the same command reads is no flag of this one.
    let listed = rig.run(&["channel", "list", "--kept"]).await;
    assert_eq!(listed.code, 2, "{}", listed.out);
    assert!(listed.err.contains(&format!("`{cli} channel list` takes no `--kept`")), "{}", listed.err);

    // And one that talks to no daemon refuses before it does anything.
    let laid = rig.run(&["docs", "export", "--chek", rig.dir.to_str().unwrap()]).await;
    assert_eq!(laid.code, 2, "{}", laid.out);
    assert!(
        laid.err.contains(&format!("`{cli} docs export` takes no `--chek`, so nothing was sent")),
        "{}",
        laid.err
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_flags_every_command_takes_are_taken_by_each() {
    let rig = Rig::signed_in().await;
    let status = rig.run(&["status", "--json", "--url", &rig.url, "--workers", "2"]).await.ok();
    assert!(status.trim_start().starts_with('{'), "{status}");
    rig.run(&["whoami", "--json", "--workers", "2"]).await.ok();
    rig.run(&["project", "list", "--url", &rig.url]).await.ok();
    rig.run(&["version", "--json"]).await.ok();
    let help = rig.run(&["agent", "--help"]).await.ok();
    assert!(help.contains("agent add"), "{help}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_flag_a_word_after_the_command_reads_is_taken() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    rig.run(&["apply", "std/board", "--project", "shop"]).await.ok();
    // `channel create` reads `--kept`, as `channel list` does not.
    let kept = rig.run(&["channel", "create", "yard", "--kept"]).await.ok();
    assert!(kept.starts_with("created"), "{kept}");
    // `board add` reads `--status` and `--body`.
    let card = rig
        .run(&["board", "add", "shop", "Add", "a", "cart", "--status", "ready", "--body", "One."])
        .await
        .ok();
    assert!(card.contains("to ready: Add a cart"), "{card}");
}

async fn answer(rig: &Rig, args: &[&str]) -> serde_json::Value {
    let out = rig.run(&[args, &["--json"]].concat()).await.ok();
    serde_json::from_str(&out).unwrap_or_else(|_| panic!("{out}"))
}

#[tokio::test]
async fn project_brief_keeps_the_whole_page_with_either_spelling() {
    let rig = Rig::signed_in().await;
    let blank = rig.run(&["project", "brief", "Shop", "--brief", "  "]).await;
    assert_ne!(blank.code, 0);
    assert!(blank.err.contains("--brief"), "{}", blank.err);
    let body = "A shop that sells shelves.";
    for (name, flags) in
        [("Shop", vec!["--brief", body]), ("Annex", vec!["--brief=A shop that sells shelves."])]
    {
        let begun = answer(&rig, &[&["project", "brief", name][..], &flags].concat()).await;
        let id = begun["page"].as_str().unwrap_or_else(|| panic!("{begun}"));
        let read = answer(&rig, &["page", "show", id]).await;
        assert_eq!(read["page"]["data"]["body"], body, "{read}");
    }
}

#[tokio::test]
async fn project_interview_starts_the_named_blueprint() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "brief", "Shop"]).await.ok();
    let file = rig.dir.join("questions.js");
    std::fs::write(
        &file,
        r#"
var meta = { name: "questions", ends: ["done"],
  takes: [{name:"project",kind:"text"},{name:"channel",kind:"text"},{name:"title",kind:"text"}] };
function next(view) { return { end: "done" }; }
"#,
    )
    .unwrap();
    rig.run(&["blueprint", "load", file.to_str().unwrap()]).await.ok();
    let begun = answer(&rig, &["project", "interview", "shop", "--blueprint", "questions"]).await;
    assert_eq!(begun["found"], false, "{begun}");
    assert_eq!(begun["blueprint"], "questions", "{begun}");
    let all = answer(&rig, &["processes", "--all", "--project", "shop"]).await;
    assert!(
        all["instances"]
            .as_array()
            .unwrap()
            .iter()
            // An instance names the version it runs: `questions@<version>`.
            .any(|one| one["id"] == begun["instance"]
                && one["blueprint"].as_str().is_some_and(|name| name.starts_with("questions@"))),
        "{all}"
    );
}

#[tokio::test]
async fn board_move_gives_the_card_an_extra_round() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "brief", "Shop"]).await.ok();
    let card = answer(&rig, &["board", "add", "shop", "Shelves", "--body", "Stock the shelves."]).await;
    let id = card["id"].as_str().unwrap();
    let moved = answer(&rig, &["board", "move", id, "doing", "--give", "1"]).await;
    assert_eq!(moved["given"], 1, "{moved}");
}

#[tokio::test]
async fn flag_ways_sends_the_environment_blueprint_per_and_param() {
    use crate::formed::api;
    use serde_json::json;

    let rig = Rig::signed_in().await;
    api(&rig, "POST", "/api/projects", json!({"name":"Shop", "set_up":["environments","flags"]})).await;
    rig.run(&["record", "add", "shop", "flags", "name=fast-path", "kind=percentage"]).await.ok();
    rig.run(&["flag", "set", "shop", "fast-path", "dev", "30%"]).await.ok();
    let file = rig.dir.join("checkout.js");
    std::fs::write(
        &file,
        r#"
var meta = { name: "checkout", ends: ["done"],
  takes: [{name:"order",kind:"text"},{name:"flag",kind:"text",default:"off"}] };
function next(view) { return { end: "done" }; }
"#,
    )
    .unwrap();
    rig.run(&["blueprint", "load", file.to_str().unwrap()]).await.ok();
    let started = answer(
        &rig,
        &[
            "flag",
            "ways",
            "shop",
            "fast-path",
            "--environment",
            "dev",
            "--blueprint",
            "checkout",
            "--per",
            "order",
            "--param",
            "flag",
        ],
    )
    .await;
    assert_eq!(started["name"], "flag-fast-path-dev", "{started}");
    assert_eq!(started["of"], "checkout");
    assert_eq!(started["per"], "order");
    assert_eq!(started["ways"][0]["share"], 30);
    assert_eq!(started["ways"][0]["with"]["flag"], "on");
    assert_eq!(started["ways"][1]["with"]["flag"], "off");
}

#[tokio::test]
async fn keymap_uses_the_given_context() {
    let rig = Rig::signed_in().await;
    let bound = rig.run(&["keymap", "set", "ctrl+b", "format.bold", "--context", "editor"]).await.ok();
    assert!(bound.contains("runs format.bold in editor"), "{bound}");
}

#[tokio::test]
async fn device_hub_asks_for_the_version_of_its_link_with_either_spelling() {
    let rig = Rig::signed_in().await;
    // The daemon answers for the version it was asked for: this one has no hub to go back to version 1 with, and
    // version 2 is not gone to by asking.
    for (version, answer) in
        [("1", "this device has not joined a hub"), ("2", "let back to version 1 of the link only")]
    {
        let spaced = rig.run(&["device", "hub", "--link", version]).await;
        let equals = rig.run(&["device", "hub", &format!("--link={version}")]).await;
        assert!(spaced.code != 0 && spaced.err.contains(answer), "{}", spaced.err);
        assert_eq!((spaced.code, &spaced.err), (equals.code, &equals.err));
    }
}
