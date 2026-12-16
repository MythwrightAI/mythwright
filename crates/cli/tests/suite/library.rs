//! A library (`std/docs`) from the terminal: a document is a record.

use crate::Rig;

#[tokio::test]
async fn a_librarys_documents_are_listed_a_line_each_written_and_spoken_on_from_the_terminal() {
    let rig = Rig::signed_in().await;
    let made = rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    assert!(made.contains("shop"), "{made}");
    let applied = rig.run(&["apply", "std/docs", "--project", "shop"]).await.ok();
    assert!(applied.contains(" ok in "), "{applied}");

    let long = "It begins here and goes on for a good deal longer than a line of a list has room for.";
    let body = format!("body={long}\n\nAnd there is more of it under that.");
    let added = rig
        .run(&["record", "add", "shop", "docs", "title=Release notes", "path=guides/releases", &body])
        .await;
    assert_eq!(added.ok().trim(), "added shop-docs:guides:releases to docs");

    // A line a document: of its text, how it begins.
    let listed = rig.run(&["record", "list", "shop", "docs"]).await.ok();
    let line = listed.lines().find(|line| line.starts_with("shop-docs:guides:releases")).expect(&listed);
    assert!(line.contains("body It begins here and goes on for a good deal longer than a lin…"), "{line}");
    assert!(line.contains("path guides/releases.md") && line.contains("title Release notes"), "{line}");
    assert!(!listed.contains("And there is more"), "{listed}");
    // The whole of it is what `show` is for.
    let shown = rig.run(&["record", "show", "shop-docs:guides:releases"]).await.ok();
    assert!(shown.contains("And there is more of it under that."), "{shown}");

    let tagged = rig.run(&["record", "set", "shop-docs:guides:releases", "tags=news,first"]).await.ok();
    assert!(tagged.contains("shop-docs:guides:releases"), "{tagged}");
    // A document is a page, whose discussion is off until it is switched on, which the refusal says how to do.
    let refused = rig.run(&["record", "comment", "shop-docs:guides:releases", "Is", "it?"]).await;
    assert_ne!(refused.code, 0, "{}", refused.out);
    assert!(refused.err.contains("page discussion shop-docs:guides:releases on"), "{}", refused.err);
    rig.run(&["page", "discussion", "shop-docs:guides:releases", "on"]).await.ok();
    let said =
        rig.run(&["record", "comment", "shop-docs:guides:releases", "Is", "this", "the", "place?"]).await;
    assert!(said.ok().contains("shop-docs:guides:releases"));
    let gone = rig.run(&["record", "remove", "shop-docs:guides:releases"]).await.ok();
    assert!(gone.contains("shop-docs:guides:releases"), "{gone}");
    let listed = rig.run(&["record", "list", "shop", "docs"]).await.ok();
    assert!(!listed.contains("shop-docs:guides:releases"), "{listed}");
}

#[tokio::test]
async fn a_librarys_own_page_has_no_discussion_and_a_document_is_moved_under_another_page_of_it_with_its_file()
 {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    rig.run(&["apply", "std/docs", "--project", "shop"]).await.ok();
    rig.run(&["record", "add", "shop", "docs", "title=Release notes", "path=guides/releases", "body=Notes."])
        .await
        .ok();
    rig.run(&["record", "add", "shop", "docs", "title=How to", "path=howto", "body=The ways."]).await.ok();
    // A library and its folders are what their documents are under: each document has a discussion of its own.
    for page in ["shop-docs", "shop-docs:guides"] {
        let refused = rig.run(&["page", "discussion", page, "on"]).await;
        assert_ne!(refused.code, 0, "{}", refused.out);
        assert!(refused.err.contains("has no discussion of its own"), "{}", refused.err);
        assert!(refused.err.contains(&format!("page discussion {page}:<document> on")), "{}", refused.err);
    }
    // Moved under another page of its library, its file goes there, and it is known by where it is now.
    let moved =
        rig.run(&["page", "move", "shop-docs:guides:releases", "--under", "shop-docs:howto"]).await.ok();
    assert!(moved.contains("Release notes"), "{moved}");
    let shown = rig.run(&["page", "show", "shop-docs:howto:releases"]).await.ok();
    assert!(shown.contains("Notes."), "{shown}");
    let gone = rig.run(&["page", "show", "shop-docs:guides:releases"]).await;
    assert_ne!(gone.code, 0, "{}", gone.out);
}

#[tokio::test]
async fn a_library_is_placed_under_a_page_and_put_back_with_the_libraries_from_the_terminal() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    rig.run(&["apply", "std/docs", "--project", "shop"]).await.ok();
    // Numbered as it is made: the daemon makes the pages it keeps of the project's parts beside it, and some may be first.
    let made = rig.run(&["page", "make", "Handbook"]).await.ok();
    let id =
        made.strip_prefix("made ").and_then(|said| said.split_whitespace().next()).expect("the page's id");
    let placed = rig.run(&["page", "move", "library:shop", "--under", "Handbook"]).await.ok();
    assert!(placed.starts_with(&format!("under {id}: ")), "{made}{placed}");
    let listed = rig.run(&["page", "show", "library:shop"]).await.ok();
    assert!(listed.contains("Shop Docs"), "named by its project: {listed}");
    let back = rig.run(&["page", "move", "shop-docs", "--top"]).await.ok();
    assert!(back.starts_with("with the libraries: "), "{back}");
}
