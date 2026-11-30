//! Every bot from the terminal (`bots`): the factory's own first, then
//! each bot of a channel with where it is, what it answers to, what runs
//! it and its blueprint; and the same as the API hands it with `--json`.

use serde_json::Value;

use crate::Rig;

#[tokio::test]
async fn every_bot_is_listed_from_the_terminal_the_factorys_own_first() {
    let rig = Rig::signed_in().await;
    rig.run(&["channel", "create", "general"]).await.ok();
    let alone = rig.run(&["bots"]).await.ok();
    assert!(alone.starts_with("conductor  the factory's bot, in 0 channels  @conductor"), "{alone}");
    assert!(alone.contains("no other bot is in a channel you read"), "{alone}");

    let params = ["--param", "channel=general", "--param", "name=uptime", "--param", "run="];
    let mut applied = vec!["apply", "std/bot", "--key", "bot-uptime"];
    applied.extend(params);
    rig.run(&applied).await.ok();
    let listed = rig.run(&["bots"]).await.ok();
    let lines: Vec<&str> = listed.lines().collect();
    assert!(lines[0].starts_with("conductor  the factory's bot"), "{listed}");
    let uptime = lines.iter().find(|line| line.starts_with("uptime")).unwrap_or_else(|| panic!("{listed}"));
    for said in ["#general", "@uptime", "running in_", "std/bot@4"] {
        assert!(uptime.contains(said), "`{said}` in {uptime}");
    }

    let json: Value = serde_json::from_str(&rig.run(&["bots", "--json"]).await.ok()).unwrap();
    assert_eq!(json["speaker"]["name"], "conductor");
    assert_eq!(json["bots"][0]["answers"], "@uptime");
    let told = rig.run(&["help", "bots"]).await.ok();
    assert!(told.contains("Lists every bot, as the Members page's Bots does."), "{told}");
}
