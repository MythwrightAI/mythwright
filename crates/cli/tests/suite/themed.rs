//! `theme` and `appearance`: what one wears in the client, from the terminal: a theme made, changed, worn, offered
//! and removed, and how what one reads looks, said, changed a setting at a time and put back as usual; each refusal
//! the daemon's own sentence.

use serde_json::Value;

use crate::Rig;

const NIGHT: &str = r##"{"ground": "#101418", "text": "#e8e8e8", "accent": "#f08a24", "ok": "#4caf50", "bad": "#e53935", "info": "#42a5f5", "agent": "#ab47bc", "card": "#1c2228"}"##;

#[tokio::test]
async fn a_theme_is_made_changed_worn_offered_and_removed_and_the_appearance_set_from_the_terminal() {
    let rig = Rig::signed_in().await;
    assert!(rig.run(&["theme", "list"]).await.ok().contains("you wear the usual theme"));

    let made = rig.run(&["theme", "make", "Night", "shift", "--colours", NIGHT, "--json"]).await.ok();
    let made: Value = serde_json::from_str(&made).unwrap();
    let id = made["id"].as_str().unwrap_or_else(|| panic!("{made}")).to_string();
    assert!(rig.run(&["theme", "wear", &id]).await.ok().contains(&format!("you wear {id}")));
    let listed = rig.run(&["theme"]).await.ok();
    assert!(listed.contains(&format!("{id}  Night shift  (worn)")), "{listed}");

    // Changed one thing at a time, the rest kept; the daemon's sentence for colours that cannot be read.
    rig.run(&["theme", "change", &id, "--name", "Late shift"]).await.ok();
    let listed = rig.run(&["theme", "list"]).await.ok();
    assert!(listed.contains("Late shift"), "{listed}");
    rig.run(&["theme", "change", &id, "--looks", r#"{"size": "larger"}"#]).await.ok();
    let kept: Value = serde_json::from_str(&rig.run(&["theme", "list", "--json"]).await.ok()).unwrap();
    let mine = &kept["own"][0];
    assert!(mine["name"] == "Late shift" && mine["look"]["size"] == "larger", "the rest kept: {kept}");
    let dim = NIGHT.replace("#e8e8e8", "#151a1e");
    let unread = rig.run(&["theme", "change", &id, "--colours", &dim]).await;
    assert!(unread.code != 0 && unread.err.contains("too near the ground"), "{}", unread.err);
    let unknown = rig.run(&["theme", "change", "theme-nothing", "--name", "x"]).await;
    assert!(
        unknown.code != 0 && unknown.err.contains("no theme `theme-nothing` of your own"),
        "{}",
        unknown.err
    );

    // Offered to everybody, and taken back; worn as usual again; removed.
    assert!(rig.run(&["theme", "offer", &id]).await.ok().contains("offered to everybody"));
    assert!(rig.run(&["theme", "list"]).await.ok().contains("offered to everybody"));
    assert!(rig.run(&["theme", "offer", &id, "--withdraw"]).await.ok().contains("offered to nobody"));
    assert!(rig.run(&["theme", "wear", "usual"]).await.ok().contains("the usual theme"));
    assert!(rig.run(&["theme", "remove", &id]).await.ok().contains("is removed"));
    assert!(!rig.run(&["theme", "list"]).await.ok().contains("Late shift"));

    // How what one reads looks: as usual, changed a setting at a time with the rest kept, and usual again.
    assert!(rig.run(&["appearance"]).await.ok().contains("everything is as usual"));
    let set = rig.run(&["appearance", "set", "text=larger"]).await.ok();
    assert!(set.contains("text: larger"), "{set}");
    let set = rig.run(&["appearance", "set", "colour=dark"]).await.ok();
    assert!(set.contains("text: larger") && set.contains("colour: dark"), "{set}");
    let wrong = rig.run(&["appearance", "set", "colour=plaid"]).await;
    assert!(wrong.code != 0 && wrong.err.contains("`colour` is one of"), "{}", wrong.err);
    let usual = rig.run(&["appearance", "usual"]).await.ok();
    assert!(usual.contains("colour: automatic") && !usual.contains("larger"), "{usual}");
}

#[tokio::test]
async fn appearance_shows_changes_and_resets_channel_history() {
    let rig = Rig::signed_in().await;
    let usual = rig.run(&["appearance"]).await.ok();
    assert!(usual.contains("first: 25") && usual.contains("most: 200"), "{usual}");
    rig.run(&["appearance", "set", "first=12", "step=220", "ratio=1.5", "most=250"]).await.ok();
    let kept = rig.run(&["appearance", "set", "colour=dark"]).await.ok();
    for line in ["first: 12", "step: 220", "ratio: 1.5", "most: 250"] {
        assert!(kept.contains(line), "{kept}");
    }
    let refused = rig.run(&["appearance", "set", "most=219"]).await;
    assert!(refused.code != 0 && refused.err.contains("`step`"), "{}", refused.err);
    assert!(rig.run(&["appearance", "usual"]).await.ok().contains("step: 25"));
}
