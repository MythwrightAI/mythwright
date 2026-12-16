//! `automation`: a table's automations made, listed with what each came to, tried on a row with nothing done,
//! changed and switched from the terminal, as the client's Automations part does, each checked by the daemon.

use crate::Rig;

const DAYS: &str = "blueprint: days
steps:
  days:
    do: collection.ensure
    with:
      name: days
      fields:
        title: { type: text, required: true }
        mood: { type: choice, of: [calm, busy] }
        notes: { type: text }
";

const BUSY: &str = r#"[{"field": "mood", "is": "any", "value": ["busy"]}]"#;
const NOTE: &str = r#"[{"do": "set", "field": "notes", "to": "seen"}]"#;

#[tokio::test]
async fn an_automation_is_made_listed_tried_changed_and_switched_from_the_terminal() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let file = rig.dir.join("days.bp");
    std::fs::write(&file, DAYS).unwrap();
    assert!(rig.run(&["apply", file.to_str().unwrap(), "--project", "shop"]).await.ok().contains(" ok in "));
    assert_eq!(rig.run(&["automation", "list", "shop"]).await.ok().trim(), "no automations");
    rig.run(&["record", "add", "shop", "days", "title=Monday", "mood=busy"]).await.ok();

    // Tried first: whether the newest row matches and what it would do, with nothing done.
    let tried = rig.run(&["automation", "try", "shop", "days", "--if", BUSY, "--then", NOTE]).await.ok();
    assert!(tried.contains("(Monday) matches; nothing was done") && tried.contains("set:"), "{tried}");
    // Made, and it is on.
    let made = rig
        .run(&["automation", "add", "shop", "days", "--if", BUSY, "--then", NOTE, "--title", "Busy days"])
        .await
        .ok();
    assert!(made.contains("it is on"), "{made}");
    let listed = rig.run(&["automation", "list", "shop", "days"]).await.ok();
    assert!(listed.contains("on  days  when matches: Busy days"), "{listed}");
    let id = listed.split_whitespace().next().unwrap().to_string();
    let everywhere = rig.run(&["automation", "list"]).await.ok();
    assert!(everywhere.contains(&id), "{everywhere}");

    // Changed, switched off and on.
    assert!(
        rig.run(&["automation", "set", &id, "--title", "Rushed days", "--limit", "10"])
            .await
            .ok()
            .contains("it is on")
    );
    assert!(rig.run(&["automation", "off", &id]).await.ok().contains("it is off"));
    let listed = rig.run(&["automation", "list", "shop"]).await.ok();
    assert!(listed.contains("off  days  when matches: Rushed days"), "{listed}");
    assert!(rig.run(&["automation", "on", &id]).await.ok().contains("it is on"));

    // What it does is asked for, a limit is a number, and the daemon's own sentence where it refuses.
    let bare = rig.run(&["automation", "add", "shop", "days"]).await;
    assert!(bare.code != 0 && bare.err.contains("missing what it does: `--then`"), "{}", bare.err);
    let limit = rig.run(&["automation", "set", &id, "--limit", "often"]).await;
    assert!(limit.code != 0 && limit.err.contains("`--limit` is how many times an hour"), "{}", limit.err);
    let unread = rig.run(&["automation", "add", "shop", "days", "--then", "[{"]).await;
    assert!(unread.code != 0 && !unread.err.is_empty(), "{}", unread.out);
    let nothing = rig.run(&["automation", "set", &id]).await;
    assert!(nothing.code != 0 && nothing.err.contains("say what changes"), "{}", nothing.err);
}
