//! A page's words written whole from the terminal, what it said before, the pages that link to it, and a workspace's
//! graph of its things, each as the client reads and saves them.

use serde_json::Value;

use crate::Rig;

#[tokio::test]
async fn a_pages_words_are_written_its_past_and_links_read_and_a_workspaces_graph_said_from_the_terminal() {
    let rig = Rig::signed_in().await;
    let made =
        rig.run(&["page", "make", "Bells", "--body", "First words of the bells.", "--json"]).await.ok();
    let made: Value = serde_json::from_str(&made).unwrap();
    let bells = made["id"].as_str().unwrap_or_else(|| panic!("no id: {made}")).to_string();

    // Its words written whole, as said and from a file, and its title.
    let saved = rig.run(&["page", "write", "Bells", "--body", "Second words."]).await.ok();
    assert!(saved.starts_with("saved ") && !saved.contains("meanwhile"), "{saved}");
    let file = rig.dir.join("bells.md");
    std::fs::write(&file, "Third words, from a file.\n").unwrap();
    rig.run(&["page", "write", &bells, "--file", file.to_str().unwrap(), "--title", "Brass bells"])
        .await
        .ok();
    let shown = rig.run(&["page", "show", &bells]).await.ok();
    assert!(shown.contains("Brass bells") && shown.contains("Third words, from a file."), "{shown}");
    let nothing = rig.run(&["page", "write", &bells]).await;
    assert!(nothing.code != 0 && nothing.err.contains("say what it is to say"), "{}", nothing.err);
    let twice = rig.run(&["page", "write", &bells, "--body", "x", "--file", file.to_str().unwrap()]).await;
    assert!(twice.code != 0 && twice.err.contains("say its words once"), "{}", twice.err);

    // What it said before, oldest first.
    let past = rig.run(&["page", "revisions", &bells]).await.ok();
    assert!(past.contains("First words of the bells."), "{past}");

    // A page that links to it, and the workspace's graph of the two.
    assert!(rig.run(&["page", "linked", &bells]).await.ok().contains("no page links to"));
    let link = format!("Ring [the bells](topic:{bells}) at noon.");
    rig.run(&["page", "make", "Noon", "--body", &link]).await.ok();
    let linked = rig.run(&["page", "linked", &bells]).await.ok();
    assert!(linked.contains("Noon"), "{linked}");

    let spaces: Value = serde_json::from_str(&rig.run(&["workspace", "list", "--json"]).await.ok()).unwrap();
    let space = spaces["workspaces"][0]["id"].as_str().unwrap_or_else(|| panic!("{spaces}")).to_string();
    let graph = rig.run(&["workspace", "graph", &space, "--kind", "topic"]).await.ok();
    assert!(graph.contains("Brass bells") && graph.contains("Noon → Brass bells (link)"), "{graph}");
    let wrong = rig.run(&["workspace", "graph", &space, "--kind", "bells"]).await;
    assert!(wrong.code != 0 && wrong.err.contains("is no kind of thing a graph holds"), "{}", wrong.err);
}
