//! `connect`: a file of a project made a table once from the terminal:
//! asked, shown while it waits (with no agent, the factory's own guess),
//! accepted, and listed among the pipelines as where the table came from.

use crate::Rig;

#[tokio::test(flavor = "multi_thread")]
async fn a_file_is_connected_from_the_terminal_shown_while_it_waits_and_accepted() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let dir = rig.node.as_ref().unwrap().app.studio.projects.dir_of("shop").unwrap();
    std::fs::write(dir.join("people.csv"), "name,joined\nAda,30/11/2026\nGrace,01/12/2026\n").unwrap();
    let mut waits = rig.node.as_ref().unwrap().app.journal.follow_every(Default::default(), "step.started");
    let asked = rig.run(&["connect", "shop", "people.csv"]).await.ok();
    assert!(asked.starts_with("Connecting people.csv (2 rows) as in_"), "{asked}");
    let id = asked.split(" as ").nth(1).unwrap().split('.').next().unwrap().to_string();
    crate::soon("the proposal to wait", async {
        while waits.next().await.unwrap().source.step.as_deref() != Some("decided") {}
    })
    .await;
    let shown = rig.run(&["connect", "show", &id]).await.ok();
    for line in [
        "waits for whoever asked to approve it",
        "No agent proposed a contract",
        "change = \"date:%d/%m/%Y\"",
    ] {
        assert!(shown.contains(line), "{line}\n{shown}");
    }
    let refused = rig.run(&["connect", "shop", "people.csv"]).await;
    assert!(refused.code != 0 && refused.err.contains("being connected already"), "{}", refused.err);

    let mut ended = rig.node.as_ref().unwrap().app.journal.follow_every(Default::default(), "run.finished");
    assert!(rig.run(&["connect", "accept", &id]).await.ok().starts_with("Approved"));
    crate::soon("it to be made", async {
        while ended.next().await.unwrap().source.instance.as_deref() != Some(id.as_str()) {}
    })
    .await;
    let listed = rig.run(&["pipeline", "list", "shop"]).await.ok();
    for line in
        ["People  made people  once", "1 Source  file people.csv, connected once", "4 Writes  +2 added"]
    {
        assert!(listed.contains(line), "{line}\n{listed}");
    }
    assert!(rig.run(&["connect", "list", "shop"]).await.ok().contains("made people: 2 rows"));
}
