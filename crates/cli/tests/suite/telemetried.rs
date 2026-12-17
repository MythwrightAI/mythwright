//! `telemetry`: a project's telemetry from the terminal, as its Telemetry page has it: switched on with its key shown
//! once, said, a service's key made and withdrawn, what its signals are held to said and changed, a window of its
//! captures downloaded and every signal's read again, and switched off; each refusal the daemon's own sentence.

use crate::Rig;

#[tokio::test]
async fn a_projects_telemetry_is_switched_said_keyed_set_downloaded_and_read_again_from_the_terminal() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "shop"]).await.ok();
    assert!(rig.run(&["telemetry", "shop"]).await.ok().starts_with("shop's telemetry is off"));

    // On: its pipelines set, and its key made and shown once.
    let on = rig.run(&["telemetry", "on", "shop"]).await.ok();
    assert!(on.starts_with("shop's telemetry is on, received at /api/otlp/shop"), "{on}");
    assert!(on.contains("its key: ") && on.contains("(shown once"), "{on}");
    let said = rig.run(&["telemetry", "shop"]).await.ok();
    assert!(
        said.contains("key otel-shop: out") && said.contains("spans: table") && !said.contains("its key"),
        "{said}"
    );

    // A service's key, shown once, listed, and withdrawn alone.
    let made = rig.run(&["telemetry", "service", "shop", "checkout"]).await.ok();
    assert!(
        made.starts_with("made otel-shop/checkout for checkout: ") && made.contains("shown once"),
        "{made}"
    );
    assert!(rig.run(&["telemetry", "shop"]).await.ok().contains("service checkout: key otel-shop/checkout"));
    let withdrawn = rig.run(&["telemetry", "service", "shop", "checkout", "--withdraw"]).await.ok();
    assert!(withdrawn.contains("checkout's key is withdrawn"), "{withdrawn}");
    let again = rig.run(&["telemetry", "service", "shop", "checkout", "--withdraw"]).await;
    assert!(again.code != 0 && again.err.contains("has no key for the service `checkout`"), "{}", again.err);

    // What it is held to, changed and said; the daemon's own sentence where it refuses.
    let set = rig
        .run(&["telemetry", "set", "shop", "--written", "1048576", "--level", "info", "--capture", "on"])
        .await
        .ok();
    assert!(set.contains("setting is changed"), "{set}");
    let setting = rig.run(&["telemetry", "setting", "shop"]).await.ok();
    assert!(setting.starts_with("1048576 bytes written a minute"), "{setting}");
    assert!(setting.contains("level: INFO") && setting.contains("captured: on, 7 days"), "{setting}");
    let usual = rig.run(&["telemetry", "set", "shop", "--level", "usual"]).await.ok();
    assert!(usual.contains("setting is changed"), "{usual}");
    assert!(rig.run(&["telemetry", "setting", "shop"]).await.ok().contains("level: each logs table's own"));
    let slow = rig.run(&["telemetry", "set", "shop", "--written", "12"]).await;
    assert!(slow.code != 0 && slow.err.contains("`written_per_minute` is a number of bytes"), "{}", slow.err);
    let nothing = rig.run(&["telemetry", "set", "shop"]).await;
    assert!(nothing.code != 0 && nothing.err.contains("say what changes"), "{}", nothing.err);

    // A window of one signal's captures, written out as it is read: nothing captured yet is an empty file.
    let file = rig.dir.join("spans.jsonl");
    let out = file.to_str().unwrap();
    let got = rig.run(&["telemetry", "captured", "shop", "--signal", "spans", "--out", out]).await;
    assert!(got.code == 0 && got.err.contains("0 bytes written to"), "{}", got.err);
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "");
    let unsaid = rig.run(&["telemetry", "captured", "shop"]).await;
    assert!(unsaid.code != 0 && unsaid.err.contains("say which signal"), "{}", unsaid.err);
    let replay = rig.run(&["telemetry", "replay", "shop", "--from", "0"]).await.ok();
    assert!(replay.contains("being read again") && replay.contains("otlp.captured.read"), "{replay}");

    // Off: its key withdrawn, its tables kept.
    let off = rig.run(&["telemetry", "off", "shop"]).await.ok();
    assert!(off.starts_with("shop's telemetry is off") && off.contains("none out"), "{off}");
}
