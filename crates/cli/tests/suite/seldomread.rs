//! What is seldom wanted, from the terminal: what revoking a key would stop, an environment's secrets and what
//! removing it would stop, who a project's environments as a whole are kept to, what the program is and what each
//! release brought, the changes an inbox line told of, and Markdown shown as a library page.

use crate::Rig;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_is_seldom_wanted_is_read_from_the_terminal() {
    let rig = Rig::signed_in().await;

    // A key's revoke looked at first: nothing is revoked.
    let made: serde_json::Value =
        serde_json::from_str(&rig.run(&["key", "ci", "--json"]).await.ok()).unwrap_or_default();
    let id = made["id"].as_str().or_else(|| made["key"]["id"].as_str()).unwrap_or_default().to_string();
    assert!(!id.is_empty(), "{made}");
    let looked = rig.run(&["key", "revoke", &id, "--look"]).await.ok();
    assert!(looked.starts_with("revoking ci (") && looked.contains("nothing is revoked yet"), "{looked}");
    assert!(rig.run(&["keys"]).await.ok().contains("ci"), "the key is still there");

    // An environment's secrets, what removing it would stop, and the environments as a whole kept to somebody.
    rig.run(&["project", "create", "shop", "--with", "environments"]).await.ok();
    rig.run(&["project", "environment", "shop", "staging", "add"]).await.ok();
    let secrets = rig.run(&["project", "environment", "shop", "staging", "secrets"]).await.ok();
    assert_eq!(secrets.trim(), "`staging` keeps no secrets");
    let would = rig.run(&["project", "environment", "shop", "staging", "remove", "--look"]).await.ok();
    assert!(would.contains("staging"), "{would}");
    assert!(rig.run(&["project", "environment", "shop"]).await.ok().contains("staging"), "it is not removed");
    let kept = rig.run(&["project", "environment", "shop", "members", "add", "Ada"]).await.ok();
    assert!(kept.contains("the environments of `shop`: kept to"), "{kept}");
    let open = rig.run(&["project", "environment", "shop", "members", "--none"]).await.ok();
    assert!(open.contains("open to whoever may read the project"), "{open}");

    // What the program is, a guide, and its releases.
    let about = rig.run(&["about"]).await.ok();
    assert!(about.contains("guides (`") && about.contains("about guide <name>"), "{about}");
    let releases = rig.run(&["about", "releases"]).await.ok();
    assert!(releases.contains("about releases --whole"), "{releases}");
    let wrong = rig.run(&["about", "nothing"]).await;
    assert!(wrong.code != 0 && wrong.err.contains("is not something `about` says"), "{}", wrong.err);

    // A line that is not in one's inbox is said to be so, as the route says it.
    let none = rig.run(&["inbox", "changes", "inb_nothing"]).await;
    assert!(
        none.code != 0 && none.err.contains("there is no line `inb_nothing` in your inbox"),
        "{}",
        none.err
    );

    // Markdown shown as a library page, written to a file.
    let source = rig.dir.join("plan.md");
    std::fs::write(&source, "# The plan\n\nCount the till.\n").unwrap();
    let out = rig.dir.join("plan.html");
    let wrote =
        rig.run(&["page", "preview", source.to_str().unwrap(), "--out", out.to_str().unwrap()]).await.ok();
    assert!(wrote.starts_with("wrote The plan as a page to "), "{wrote}");
    assert!(std::fs::read_to_string(&out).unwrap().contains("Count the till."));

    assert!(rig.run(&["help", "about"]).await.ok().contains("about releases [--whole]"));
    assert!(rig.run(&["help", "environments"]).await.ok().contains("<env> secrets"));
}
