//! A forum's topics from a terminal (`topic`): made, listed, replied to
//! under one another, answered, moved and followed, each named by its
//! title whatever its capitals.

use crate::Rig;

#[tokio::test(flavor = "multi_thread")]
async fn a_topic_is_made_replied_to_under_a_reply_answered_and_moved_from_a_terminal() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let made = rig
        .run(&[
            "topic",
            "make",
            "Why",
            "the",
            "build",
            "is",
            "slow",
            "--body",
            "It takes minutes.",
            "--status",
            "open",
        ])
        .await
        .ok();
    assert!(
        made.contains("made @-topics-1") && made.contains("open") && made.contains("Why the build is slow"),
        "{made}"
    );

    let first = rig
        .run(&["topic", "reply", "why the BUILD is slow", "Linking", "is", "most", "of", "it."])
        .await
        .ok();
    let seq = first.trim().strip_prefix("said at ").expect(&first).to_string();
    rig.run(&["topic", "reply", "@-topics-1", "Which", "linker?", "--to", &seq]).await.ok();
    let shown = rig.run(&["topic", "show", "Why the build is slow"]).await.ok();
    assert!(shown.contains("It takes minutes."), "{shown}");
    assert!(shown.contains(&format!("{seq}  [")) && shown.contains("] Linking is most of it."), "{shown}");
    assert!(
        shown.contains("\n  ") && shown.contains("] Which linker?"),
        "the second is under the first: {shown}"
    );

    let answered = rig.run(&["topic", "answer", "Why the build is slow", &seq]).await.ok();
    assert!(answered.contains("answered"), "{answered}");
    let moved = rig.run(&["topic", "move", "Why the build is slow", "--project", "shop"]).await.ok();
    assert!(moved.contains("(project shop"), "{moved}");
    let followed = rig.run(&["topic", "follow", "Why the build is slow"]).await.ok();
    assert!(followed.contains("you follow it"), "{followed}");
    let listed = rig.run(&["topic", "list"]).await.ok();
    assert!(listed.contains("answered") && listed.contains("2 replies"), "{listed}");

    // What a topic says is changed as any record is; where it is, not so.
    rig.run(&["record", "set", "@-topics-1", "summary=Mostly linking."]).await.ok();
    let refused = rig.run(&["record", "set", "@-topics-1", "project=elsewhere"]).await;
    assert_ne!(refused.code, 0);
    assert!(refused.err.contains("`topic move`"), "{}", refused.err);
    let none = rig.run(&["topic", "show", "Nothing like it"]).await;
    assert!(none.err.contains("there is no topic `Nothing like it`"), "{}", none.err);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_page_is_made_under_another_moved_under_one_to_the_top_and_shown_where_it_is_from_a_terminal() {
    let rig = Rig::signed_in().await;
    rig.run(&["topic", "make", "Handbook"]).await.ok();
    let made = rig.run(&["topic", "make", "Deploying", "--under", "handbook"]).await.ok();
    assert!(made.contains("made @-topics-2") && made.contains("Deploying"), "{made}");
    rig.run(&["topic", "make", "Getting", "started", "--under", "Handbook"]).await.ok();
    rig.run(&["topic", "make", "Rolling", "back", "--under", "Deploying"]).await.ok();

    let shown = rig.run(&["topic", "show", "Rolling back"]).await.ok();
    assert!(shown.starts_with("in Handbook › Deploying\n"), "{shown}");
    let held = rig.run(&["topic", "show", "Handbook"]).await.ok();
    assert!(held.contains("pages under it (2):"), "{held}");
    assert!(held.find("Deploying").unwrap() < held.find("Getting started").unwrap(), "{held}");

    let moved = rig
        .run(&["topic", "move", "Getting started", "--under", "Handbook", "--before", "Deploying"])
        .await
        .ok();
    assert!(moved.starts_with("under @-topics-1: "), "{moved}");
    let held = rig.run(&["topic", "show", "Handbook"]).await.ok();
    assert!(held.find("Getting started").unwrap() < held.find("Deploying").unwrap(), "{held}");
    let top = rig.run(&["topic", "move", "Deploying", "--top"]).await.ok();
    assert!(top.starts_with("a wiki of its own: "), "{top}");
    let shown = rig.run(&["topic", "show", "Rolling back"]).await.ok();
    assert!(shown.starts_with("in Deploying\n"), "its page went with it: {shown}");

    let itself = rig.run(&["topic", "move", "Deploying", "--under", "Rolling back"]).await;
    assert_ne!(itself.code, 0);
    assert!(itself.err.contains("cannot go under itself or a page that is under it"), "{}", itself.err);
    let both = rig.run(&["topic", "move", "Deploying", "--under", "Handbook", "--top"]).await;
    assert!(both.err.contains("not both"), "{}", both.err);
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let page = rig.run(&["topic", "move", "Rolling back", "--project", "shop"]).await;
    assert!(page.err.contains("`Rolling back` is a page of the wiki `Deploying`"), "{}", page.err);
    let wiki = rig.run(&["topic", "move", "Deploying", "--project", "shop"]).await.ok();
    assert!(wiki.contains("(project shop"), "a wiki is put there with its pages: {wiki}");
    let shown = rig.run(&["topic", "show", "Rolling back"]).await.ok();
    assert!(shown.contains("(project shop"), "{shown}");
    let refused = rig.run(&["record", "set", "@-topics-4", "parent=@-topics-1"]).await;
    assert!(refused.err.contains("`topic make --under`"), "{}", refused.err);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_page_taken_away_from_a_terminal_takes_the_pages_under_it_into_the_trash_and_back() {
    let rig = Rig::signed_in().await;
    rig.run(&["topic", "make", "Handbook"]).await.ok();
    rig.run(&["topic", "make", "Deploying", "--under", "Handbook"]).await.ok();
    rig.run(&["topic", "make", "Rolling", "back", "--under", "Deploying"]).await.ok();
    let gone = rig.run(&["record", "remove", "@-topics-2"]).await.ok();
    assert!(gone.contains("took @-topics-2 away, with the record under it"), "{gone}");
    let held = rig.run(&["topic", "show", "Handbook"]).await.ok();
    assert!(!held.contains("pages under it"), "{held}");
    let none = rig.run(&["topic", "show", "Rolling back"]).await;
    assert_ne!(none.code, 0, "it went with its page: {}", none.out);
    let listed = rig.run(&["trash"]).await.ok();
    let entry = listed.split_whitespace().next().unwrap().to_string();
    assert!(listed.contains("`Deploying` of @, with the record under it"), "{listed}");
    let back = rig.run(&["trash", "restore", &entry]).await.ok();
    assert!(back.contains("with the record that went with it"), "{back}");
    let shown = rig.run(&["topic", "show", "Rolling back"]).await.ok();
    assert!(shown.starts_with("in Handbook › Deploying\n"), "{shown}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_topic_made_from_a_terminal_has_no_status_until_one_is_said_and_loses_it_when_cleared() {
    let rig = Rig::signed_in().await;
    let made = rig.run(&["topic", "make", "Handbook"]).await.ok();
    // Its status is a blank column: the title is where it is on every line.
    assert!(
        made.contains("made @-topics-1  ") && made.contains(&format!("{} Handbook", " ".repeat(9))),
        "{made}"
    );
    assert!(!made.contains("open"), "{made}");
    let shown = rig.run(&["topic", "show", "Handbook"]).await.ok();
    assert!(shown.contains(&format!("@-topics-1  {} Handbook", " ".repeat(9))), "{shown}");
    let said = rig.run(&["topic", "reply", "Handbook", "Start", "here."]).await.ok();
    let seq = said.trim().strip_prefix("said at ").expect(&said).to_string();
    let refused = rig.run(&["topic", "answer", "Handbook", &seq]).await;
    assert_ne!(refused.code, 0);
    assert!(refused.err.contains("not tracked as a question"), "{}", refused.err);

    let asked = rig.run(&["topic", "make", "Which", "store", "--status", "open"]).await.ok();
    assert!(asked.contains("open      Which store"), "{asked}");
    let standing = rig.run(&["topic", "make", "Naming", "branches", "--status", "standing"]).await.ok();
    assert!(standing.contains("standing  Naming branches"), "{standing}");
    let wrong = rig.run(&["topic", "make", "Nothing", "--status", "answered"]).await;
    assert!(wrong.err.contains("`open` or `standing`"), "{}", wrong.err);

    rig.run(&["record", "set", "@-topics-2", "status="]).await.ok();
    let listed = rig.run(&["topic", "list"]).await.ok();
    let line = listed.lines().find(|line| line.contains("Which store")).unwrap();
    assert!(line.starts_with(&format!("@-topics-2  {} Which store", " ".repeat(9))), "cleared: {listed}");
    assert!(listed.contains("standing  Naming branches"), "{listed}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_pages_icon_is_set_to_an_emoji_or_a_name_and_taken_away_from_a_terminal() {
    let rig = Rig::signed_in().await;
    rig.run(&["topic", "make", "Handbook"]).await.ok();
    let icon = || async { rig.run(&["record", "show", "@-topics-1", "--json"]).await.ok() };

    let given = rig.run(&["topic", "icon", "handbook", "📘"]).await.ok();
    assert!(given.starts_with("its icon is 📘: @-topics-1"), "{given}");
    assert!(icon().await.contains("\"icon\": \"📘\""), "{}", icon().await);
    let named = rig.run(&["topic", "icon", "@-topics-1", "Book-Open"]).await.ok();
    assert!(named.starts_with("its icon is book-open:"), "{named}");
    // In a colour of the theme's, said after a colon or apart.
    let blue = rig.run(&["topic", "icon", "Handbook", "rocket:blue"]).await.ok();
    assert!(blue.starts_with("its icon is rocket:blue:"), "{blue}");
    let green = rig.run(&["topic", "icon", "Handbook", "book-open", "--colour", "green"]).await.ok();
    assert!(green.starts_with("its icon is book-open:green:"), "{green}");
    let mauve = rig.run(&["topic", "icon", "Handbook", "book-open", "--colour", "mauve"]).await;
    assert!(mauve.err.contains("one of the theme's") && mauve.err.contains("`mauve`"), "{}", mauve.err);
    rig.run(&["topic", "icon", "Handbook", "book-open"]).await.ok();

    let wrong = rig.run(&["topic", "icon", "Handbook", "a book"]).await;
    assert_ne!(wrong.code, 0);
    assert!(wrong.err.contains("one emoji") && wrong.err.contains("`none`"), "{}", wrong.err);
    assert!(icon().await.contains("\"icon\": \"book-open\""), "refused, it is as it was");

    let none = rig.run(&["topic", "icon", "Handbook", "none"]).await.ok();
    assert!(none.starts_with("it has the plain page's icon:"), "{none}");
    assert!(!icon().await.contains("book-open"), "{}", icon().await);
    // The same field, as any record's is set.
    rig.run(&["record", "set", "@-topics-1", "icon=🚀"]).await.ok();
    assert!(icon().await.contains("\"icon\": \"🚀\""), "{}", icon().await);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_pages_cover_is_one_of_the_gallerys_a_picture_from_a_file_or_of_its_library_and_taken_away_from_a_terminal()
 {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    rig.run(&["topic", "make", "Handbook", "--project", "shop"]).await.ok();
    let data = || async { rig.run(&["record", "show", "@-topics-1", "--json"]).await.ok() };

    let dusk = rig.run(&["topic", "cover", "handbook", "Dusk"]).await.ok();
    assert!(dusk.starts_with("its cover is gradient:dusk: @-topics-1"), "{dusk}");
    let blue = rig.run(&["topic", "cover", "@-topics-1", "colour:blue"]).await.ok();
    assert!(blue.starts_with("its cover is colour:blue:"), "{blue}");

    // A picture from a file is attached to the page, and made its cover; shown from where it is said.
    let file = rig.dir.join("harbour.png");
    std::fs::write(&file, b"\x89PNG a harbour").unwrap();
    let file = file.to_string_lossy().into_owned();
    let pictured = rig.run(&["topic", "cover", "Handbook", "--file", &file, "--position", "30"]).await.ok();
    assert!(
        pictured.starts_with("its cover is attachment:ratt_") && pictured.contains("30% down"),
        "{pictured}"
    );
    let listed = rig.run(&["record", "attachments", "@-topics-1"]).await.ok();
    assert!(listed.contains("harbour.png"), "{listed}");
    let moved = rig.run(&["topic", "cover", "Handbook", "--position", "70"]).await.ok();
    assert!(moved.contains("attachment:ratt_") && moved.contains("70% down"), "the same picture: {moved}");

    let library = rig.run(&["topic", "cover", "Handbook", "--library", "docs/map.png"]).await.ok();
    assert!(library.starts_with("its cover is library:docs/map.png:"), "{library}");
    assert!(data().await.contains("\"cover\": \"library:docs/map.png\""), "{}", data().await);

    for wrong in
        [&["https://example.com/a.png"][..], &["rainbow"], &["--library", "../a.png"], &["--position", "120"]]
    {
        let said = [&["topic", "cover", "Handbook"][..], wrong].concat();
        let refused = rig.run(&said).await;
        assert_ne!(refused.code, 0, "{wrong:?}");
        assert!(
            refused.err.contains("a cover") || refused.err.contains("0 to 100"),
            "{wrong:?}: {}",
            refused.err
        );
    }
    assert!(data().await.contains("library:docs/map.png"), "refused, it is as it was");

    let none = rig.run(&["topic", "cover", "Handbook", "none"]).await.ok();
    assert!(none.starts_with("it has no cover:"), "{none}");
    assert!(!data().await.contains("library:"), "{}", data().await);
    // The same field, as any record's is set.
    rig.run(&["record", "set", "@-topics-1", "cover=gradient:sea"]).await.ok();
    assert!(data().await.contains("\"cover\": \"gradient:sea\""), "{}", data().await);
}

#[tokio::test]
async fn a_visual_of_a_pages_words_is_asked_for_and_taken_away_from_a_terminal_and_a_page_of_no_project_is_told_why_not()
 {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Learn"]).await.ok();
    rig.run(&["topic", "make", "Linear maps", "--body", "A matrix moves every point.", "--project", "learn"])
        .await
        .ok();
    let asked =
        rig.run(&["topic", "visualise", "Linear maps", "A", "matrix", "moves", "every", "point."]).await.ok();
    assert_eq!(asked.trim(), "v1 is being made, as visuals/linear-maps-1.html in learn");
    let gone = rig.run(&["topic", "unvisualise", "Linear maps", "v1"]).await.ok();
    assert!(gone.starts_with("v1 taken away, its file into the Trash"), "{gone}");
    rig.run(&["topic", "make", "Loose page", "--body", "Words."]).await.ok();
    let refused = rig.run(&["topic", "visualise", "Loose page", "Words."]).await;
    assert!(refused.code != 0 && refused.err.contains("of no project"), "{}", refused.err);
    assert!(
        rig.run(&["help", "topic"])
            .await
            .ok()
            .contains("topic visualise <topic> [<words...>] [--heading H] [--simulation] [--agent A]")
    );
}
