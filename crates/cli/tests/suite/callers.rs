//! `caller`: whose what a service outside sends is, as it is set, listed and taken away (card 1851). What a call comes
//! to is the API suite's (`calledof.rs`).

use serde_json::Value;

use crate::Rig;

/// The factory with the project `shop`, and a caller `payments` that says when it signs, described with no word of a
/// project: what was said of it.
async fn payments() -> (Rig, String) {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "Shop"]).await.ok();
    let file = rig.dir.join("signing.txt");
    std::fs::write(&file, "s3cr3t").unwrap();
    rig.run(&["secret", "set", "pay-signing", "--file", file.to_str().unwrap()]).await.ok();
    let said = rig.run(&DESCRIBED).await.ok();
    (rig, said)
}

const DESCRIBED: [&str; 17] = [
    "caller",
    "set",
    "payments",
    "--topic",
    "shop.paid",
    "--secret",
    "pay-signing",
    "--header",
    "Pay-Signature",
    "--prefix",
    "v1=",
    "--time-prefix",
    "t=",
    "--signed",
    "{time}.{body}",
    "--within",
    "1h",
];

/// The one caller there is, as the daemon lists it.
async fn listed(rig: &Rig) -> Value {
    let all: Value = serde_json::from_str(&rig.run(&["caller", "list", "--json"]).await.ok()).unwrap();
    assert_eq!(all["callers"].as_array().map(Vec::len), Some(1), "{all}");
    all["callers"][0].clone()
}

#[tokio::test]
async fn a_caller_of_no_project_says_so_and_the_command_it_prints_gives_it_one_and_changes_nothing_else() {
    let (rig, said) = payments().await;
    let command = format!("`{} caller set payments --project <project>`", brand::CLI);
    let sentence = "only whoever opens every project hears it";
    assert!(said.contains("payments is let in at") && said.contains(sentence), "{said}");
    assert!(said.contains(&command), "{said}");
    let list = rig.run(&["caller", "list"]).await.ok();
    assert!(list.contains("of no project") && list.contains(sentence) && list.contains(&command), "{list}");

    // The command as it is printed, with the project in its place.
    let before = listed(&rig).await;
    let words = command.trim_matches('`').replace("<project>", "shop");
    let words: Vec<&str> = words.split_whitespace().skip(1).collect();
    let said = rig.run(&words).await.ok();
    assert!(said.contains("told to whoever opens `shop`") && said.contains("is as it was"), "{said}");
    let mut after = listed(&rig).await;
    assert_eq!(after.as_object_mut().unwrap().remove("project"), Some("shop".into()));
    let mut wanted = before.clone();
    wanted.as_object_mut().unwrap().remove("unplaced");
    assert_eq!(after, wanted);
    let list = rig.run(&["caller", "list"]).await.ok();
    assert!(list.contains("of shop") && !list.contains(sentence), "{list}");

    // Described again whole it is the shop's still, and the answer says so; and it is nobody's once that is said.
    let said = rig.run(&DESCRIBED).await.ok();
    assert!(said.contains("payments is let in at") && said.contains("opens `shop`"), "{said}");
    let said = rig.run(&["caller", "set", "payments", "--no-project"]).await.ok();
    assert!(said.contains(sentence) && said.contains("is as it was"), "{said}");
    assert_eq!(listed(&rig).await, before);
}

#[tokio::test]
async fn a_caller_half_described_or_given_two_ways_at_once_is_refused_and_nothing_is_changed() {
    let (rig, _) = payments().await;
    let before = listed(&rig).await;
    for (more, says) in [
        (&["--project", "shop", "--no-project"][..], "say one of them"),
        (&["--project", "shop", "--within", "5m"], "missing `--topic`"),
        (&[], "missing `--topic`"),
        (&["--project", "nowhere"], "there is no project `nowhere`"),
    ] {
        let ran = rig.run(&[&["caller", "set", "payments"][..], more].concat()).await;
        assert!(ran.code != 0 && ran.err.contains(says), "{more:?}: {}{}", ran.out, ran.err);
        assert_eq!(listed(&rig).await, before, "{more:?}");
    }
}
