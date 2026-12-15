//! Permission to apply one blueprint (`run:<name>`), from the terminal: a
//! key made with it applies that blueprint and is refused another, `give`
//! takes it, and `help key` says it, held by the real binary (card 282).

use crate::{Rig, scratch};

fn stands(name: &str) -> String {
    format!(
        "var meta = {{ name: \"{name}\", ends: [\"on\"], hears: [{{ name: \"heard\", on: \"channel.message\" }}] }};\n\
         function next(view) {{ return {{ end: \"on\" }}; }}\n"
    )
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_key_made_to_run_one_blueprint_applies_it_from_the_terminal_and_is_refused_another_by_name() {
    let rig = Rig::signed_in().await;
    let dir = scratch("runnamed");
    for name in ["alpha", "beta"] {
        let file = dir.join(format!("{name}.js"));
        std::fs::write(&file, stands(name)).unwrap();
        rig.run(&["blueprint", "load", file.to_str().unwrap()]).await.ok();
    }
    let made = rig.run(&["key", "alpha-only", "--scope", "run:alpha"]).await.ok();
    let token = made.lines().next().unwrap().to_string();
    let applied = rig.run(&["apply", "alpha", "--token", &token]).await.ok();
    assert!(applied.contains("started"), "{applied}");
    let refused = rig.run(&["apply", "beta", "--token", &token]).await;
    assert_ne!(refused.code, 0);
    assert!(refused.err.contains("is not allowed to apply `beta` (needs `run:beta`"), "{}", refused.err);

    // A pattern is no blueprint's name.
    let wrong = rig.run(&["key", "many", "--scope", "run:std/*"]).await;
    assert_ne!(wrong.code, 0, "{}", wrong.out);

    let help = rig.run(&["help", "key"]).await.ok();
    assert!(help.contains("`run:<name>` lets a key, a person or an agent apply one blueprint"), "{help}");
}

#[tokio::test]
async fn the_owner_gives_one_blueprints_permission_by_its_name_and_a_member_holds_it_already() {
    let rig = Rig::signed_in().await;
    rig.run(&["tier", "premium"]).await.ok();
    let identity = &rig.node.as_ref().unwrap().app.studio.identity;
    let ada = identity.accounts().await.unwrap().remove(0).principal();
    let code = identity.invite(&ada, None).await.unwrap();
    identity.register("grace@example.com", "Grace", "correct horse", Some(&code), true).await.unwrap();
    // A member may apply every blueprint, which holds each one's.
    let given = rig.run(&["give", "grace@example.com", "run:std/agent"]).await.ok();
    assert!(given.contains("holds `run:std/agent` already"), "{given}");
    // And taken back, which a member's role holds still.
    let kept = rig.run(&["give", "grace@example.com", "run:std/agent", "--not"]).await;
    assert!(
        !kept.err.contains("this daemon has no"),
        "the scope is one segment of the address: {}",
        kept.err
    );
}
