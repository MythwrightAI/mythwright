//! Pages from a terminal (`page`, the code's topics): made, listed, replied
//! to under one another, answered, moved and followed (a follower told of each reply but
//! their own, by `follow` or `page follow`), each named by its
//! title whatever its capitals, and each with its discussion or without.

use crate::fleets::{event_after, now};
use crate::{Rig, run_in, scratch};

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_topic_is_made_replied_to_under_a_reply_answered_and_moved_from_a_terminal() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let made = rig
        .run(&[
            "page",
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
        made.contains("made @-topics-") && made.contains("open") && made.contains("Why the build is slow"),
        "{made}"
    );
    // Its number is after those of Shop's parts' rows where the keeper made them first (card 905, B3).
    let id = made.split_whitespace().nth(1).expect(&made).to_string();

    let first =
        rig.run(&["page", "reply", "why the BUILD is slow", "Linking", "is", "most", "of", "it."]).await.ok();
    let seq = first.trim().strip_prefix("said at ").expect(&first).to_string();
    rig.run(&["page", "reply", &id, "Which", "linker?", "--to", &seq]).await.ok();
    let shown = rig.run(&["page", "show", "Why the build is slow"]).await.ok();
    assert!(shown.contains("It takes minutes."), "{shown}");
    assert!(shown.contains(&format!("{seq}  [")) && shown.contains("] Linking is most of it."), "{shown}");
    assert!(
        shown.contains("\n  ") && shown.contains("] Which linker?"),
        "the second is under the first: {shown}"
    );

    let answered = rig.run(&["page", "answer", "Why the build is slow", &seq]).await.ok();
    assert!(answered.contains("answered"), "{answered}");
    let moved = rig.run(&["page", "move", "Why the build is slow", "--project", "shop"]).await.ok();
    assert!(moved.contains("(project shop"), "{moved}");
    let followed = rig.run(&["page", "follow", "Why the build is slow"]).await.ok();
    assert!(followed.contains("you follow it"), "{followed}");
    let listed = rig.run(&["page", "list"]).await.ok();
    assert!(listed.contains("answered") && listed.contains("2 replies"), "{listed}");

    // What a topic says is changed as any record is; where it is, not so.
    rig.run(&["record", "set", &id, "summary=Mostly linking."]).await.ok();
    let refused = rig.run(&["record", "set", &id, "project=elsewhere"]).await;
    assert_ne!(refused.code, 0);
    assert!(refused.err.contains("`page move`"), "{}", refused.err);
    let none = rig.run(&["page", "show", "Nothing like it"]).await;
    assert!(none.err.contains("there is no page `Nothing like it`"), "{}", none.err);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_page_is_made_under_another_moved_under_one_to_the_top_and_shown_where_it_is_from_a_terminal() {
    let rig = Rig::signed_in().await;
    rig.run(&["page", "make", "Handbook"]).await.ok();
    let made = rig.run(&["page", "make", "Deploying", "--under", "handbook"]).await.ok();
    assert!(made.contains("made @-topics-2") && made.contains("Deploying"), "{made}");
    rig.run(&["page", "make", "Getting", "started", "--under", "Handbook"]).await.ok();
    rig.run(&["page", "make", "Rolling", "back", "--under", "Deploying"]).await.ok();

    let shown = rig.run(&["page", "show", "Rolling back"]).await.ok();
    assert!(shown.starts_with("in Handbook › Deploying\n"), "{shown}");
    let held = rig.run(&["page", "show", "Handbook"]).await.ok();
    assert!(held.contains("pages under it (2):"), "{held}");
    assert!(held.find("Deploying").unwrap() < held.find("Getting started").unwrap(), "{held}");

    let moved = rig
        .run(&["page", "move", "Getting started", "--under", "Handbook", "--before", "Deploying"])
        .await
        .ok();
    assert!(moved.starts_with("under @-topics-1: "), "{moved}");
    let held = rig.run(&["page", "show", "Handbook"]).await.ok();
    assert!(held.find("Getting started").unwrap() < held.find("Deploying").unwrap(), "{held}");
    let top = rig.run(&["page", "move", "Deploying", "--top"]).await.ok();
    assert!(top.starts_with("a wiki of its own: "), "{top}");
    let shown = rig.run(&["page", "show", "Rolling back"]).await.ok();
    assert!(shown.starts_with("in Deploying\n"), "its page went with it: {shown}");

    let itself = rig.run(&["page", "move", "Deploying", "--under", "Rolling back"]).await;
    assert_ne!(itself.code, 0);
    assert!(itself.err.contains("cannot go under itself or a page that is under it"), "{}", itself.err);
    let both = rig.run(&["page", "move", "Deploying", "--under", "Handbook", "--top"]).await;
    assert!(both.err.contains("not both"), "{}", both.err);
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    // Saying nowhere is refused, never the usual workspace by default (card 905).
    let nowhere = rig.run(&["page", "move", "Rolling back"]).await;
    assert_ne!(nowhere.code, 0);
    assert!(
        nowhere.err.contains("Say where `Rolling back` is to go") && nowhere.err.contains("--top"),
        "{}",
        nowhere.err
    );
    let wiki = rig.run(&["page", "move", "Deploying", "--project", "shop"]).await.ok();
    assert!(wiki.contains("(project shop"), "a wiki is put there with its pages: {wiki}");
    let shown = rig.run(&["page", "show", "Rolling back"]).await.ok();
    assert!(shown.contains("(project shop"), "{shown}");
    // A page under another is its owner's already: given to its own owner it is refused, naming `--top`.
    let own = rig.run(&["page", "move", "Rolling back", "--project", "shop"]).await;
    assert!(
        own.err.contains("`Rolling back` is already the project `shop`'s") && own.err.contains("--top"),
        "{}",
        own.err
    );
    let refused = rig.run(&["record", "set", "@-topics-4", "parent=@-topics-1"]).await;
    assert!(refused.err.contains("`page make --under`"), "{}", refused.err);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_page_taken_away_from_a_terminal_takes_the_pages_under_it_into_the_trash_and_back() {
    let rig = Rig::signed_in().await;
    rig.run(&["page", "make", "Handbook"]).await.ok();
    rig.run(&["page", "make", "Deploying", "--under", "Handbook"]).await.ok();
    rig.run(&["page", "make", "Rolling", "back", "--under", "Deploying"]).await.ok();
    let gone = rig.run(&["record", "remove", "@-topics-2"]).await.ok();
    assert!(gone.contains("took @-topics-2 away, with the record under it"), "{gone}");
    let held = rig.run(&["page", "show", "Handbook"]).await.ok();
    assert!(!held.contains("pages under it"), "{held}");
    let none = rig.run(&["page", "show", "Rolling back"]).await;
    assert_ne!(none.code, 0, "it went with its page: {}", none.out);
    let listed = rig.run(&["trash"]).await.ok();
    let entry = listed.split_whitespace().next().unwrap().to_string();
    assert!(listed.contains("`Deploying` of @, with the record under it"), "{listed}");
    let back = rig.run(&["trash", "restore", &entry]).await.ok();
    assert!(back.contains("with the record that went with it"), "{back}");
    let shown = rig.run(&["page", "show", "Rolling back"]).await.ok();
    assert!(shown.starts_with("in Handbook › Deploying\n"), "{shown}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_topic_made_from_a_terminal_has_no_status_until_one_is_said_and_loses_it_when_cleared() {
    let rig = Rig::signed_in().await;
    let made = rig.run(&["page", "make", "Handbook", "--discussion"]).await.ok();
    // Its status is a blank column: the title is where it is on every line.
    assert!(
        made.contains("made @-topics-1  ") && made.contains(&format!("{} Handbook", " ".repeat(9))),
        "{made}"
    );
    assert!(!made.contains("open"), "{made}");
    let shown = rig.run(&["page", "show", "Handbook"]).await.ok();
    assert!(shown.contains(&format!("@-topics-1  {} Handbook", " ".repeat(9))), "{shown}");
    let said = rig.run(&["page", "reply", "Handbook", "Start", "here."]).await.ok();
    let seq = said.trim().strip_prefix("said at ").expect(&said).to_string();
    let refused = rig.run(&["page", "answer", "Handbook", &seq]).await;
    assert_ne!(refused.code, 0);
    assert!(refused.err.contains("not tracked as a question"), "{}", refused.err);

    let asked = rig.run(&["page", "make", "Which", "store", "--status", "open"]).await.ok();
    assert!(asked.contains("open      Which store"), "{asked}");
    let standing = rig.run(&["page", "make", "Naming", "branches", "--status", "standing"]).await.ok();
    assert!(standing.contains("standing  Naming branches"), "{standing}");
    let wrong = rig.run(&["page", "make", "Nothing", "--status", "answered"]).await;
    assert!(wrong.err.contains("`open` or `standing`"), "{}", wrong.err);

    rig.run(&["record", "set", "@-topics-2", "status="]).await.ok();
    let listed = rig.run(&["page", "list"]).await.ok();
    let line = listed.lines().find(|line| line.contains("Which store")).unwrap();
    assert!(line.starts_with(&format!("@-topics-2  {} Which store", " ".repeat(9))), "cleared: {listed}");
    assert!(listed.contains("standing  Naming branches"), "{listed}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_pages_icon_is_set_to_an_emoji_or_a_name_and_taken_away_from_a_terminal() {
    let rig = Rig::signed_in().await;
    rig.run(&["page", "make", "Handbook"]).await.ok();
    let icon = || async { rig.run(&["record", "show", "@-topics-1", "--json"]).await.ok() };

    let given = rig.run(&["page", "icon", "handbook", "📘"]).await.ok();
    assert!(given.starts_with("its icon is 📘: @-topics-1"), "{given}");
    assert!(icon().await.contains("\"icon\": \"📘\""), "{}", icon().await);
    let named = rig.run(&["page", "icon", "@-topics-1", "Book-Open"]).await.ok();
    assert!(named.starts_with("its icon is book-open:"), "{named}");
    // In a colour of the theme's, said after a colon or apart.
    let blue = rig.run(&["page", "icon", "Handbook", "rocket:blue"]).await.ok();
    assert!(blue.starts_with("its icon is rocket:blue:"), "{blue}");
    let green = rig.run(&["page", "icon", "Handbook", "book-open", "--colour", "green"]).await.ok();
    assert!(green.starts_with("its icon is book-open:green:"), "{green}");
    let mauve = rig.run(&["page", "icon", "Handbook", "book-open", "--colour", "mauve"]).await;
    assert!(mauve.err.contains("one of the theme's") && mauve.err.contains("`mauve`"), "{}", mauve.err);
    rig.run(&["page", "icon", "Handbook", "book-open"]).await.ok();

    let wrong = rig.run(&["page", "icon", "Handbook", "a book"]).await;
    assert_ne!(wrong.code, 0);
    assert!(wrong.err.contains("one emoji") && wrong.err.contains("`none`"), "{}", wrong.err);
    assert!(icon().await.contains("\"icon\": \"book-open\""), "refused, it is as it was");

    let none = rig.run(&["page", "icon", "Handbook", "none"]).await.ok();
    assert!(none.starts_with("it has the plain page's icon:"), "{none}");
    assert!(!icon().await.contains("book-open"), "{}", icon().await);
    // The same field, as any record's is set.
    rig.run(&["record", "set", "@-topics-1", "icon=🚀"]).await.ok();
    assert!(icon().await.contains("\"icon\": \"🚀\""), "{}", icon().await);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_pages_cover_is_one_of_the_gallerys_a_picture_from_a_file_or_of_its_library_and_taken_away_from_a_terminal()
 {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let made = rig.run(&["page", "make", "Handbook", "--project", "shop"]).await.ok();
    // Its number is after those of Shop's parts' rows where the keeper made them first (card 905, B3).
    let id = made.split_whitespace().nth(1).expect(&made).to_string();
    let data = || async { rig.run(&["record", "show", &id, "--json"]).await.ok() };

    let dusk = rig.run(&["page", "cover", "handbook", "Dusk"]).await.ok();
    assert!(dusk.starts_with(&format!("its cover is gradient:dusk: {id}")), "{dusk}");
    let blue = rig.run(&["page", "cover", &id, "colour:blue"]).await.ok();
    assert!(blue.starts_with("its cover is colour:blue:"), "{blue}");

    // A picture from a file is attached to the page, and made its cover; shown from where it is said.
    let file = rig.dir.join("harbour.png");
    std::fs::write(&file, b"\x89PNG a harbour").unwrap();
    let file = file.to_string_lossy().into_owned();
    let pictured = rig.run(&["page", "cover", "Handbook", "--file", &file, "--position", "30"]).await.ok();
    assert!(
        pictured.starts_with("its cover is attachment:ratt_") && pictured.contains("30% down"),
        "{pictured}"
    );
    let listed = rig.run(&["record", "attachments", &id]).await.ok();
    assert!(listed.contains("harbour.png"), "{listed}");
    let moved = rig.run(&["page", "cover", "Handbook", "--position", "70"]).await.ok();
    assert!(moved.contains("attachment:ratt_") && moved.contains("70% down"), "the same picture: {moved}");

    let library = rig.run(&["page", "cover", "Handbook", "--library", "docs/map.png"]).await.ok();
    assert!(library.starts_with("its cover is library:docs/map.png:"), "{library}");
    assert!(data().await.contains("\"cover\": \"library:docs/map.png\""), "{}", data().await);

    for wrong in
        [&["https://example.com/a.png"][..], &["rainbow"], &["--library", "../a.png"], &["--position", "120"]]
    {
        let said = [&["page", "cover", "Handbook"][..], wrong].concat();
        let refused = rig.run(&said).await;
        assert_ne!(refused.code, 0, "{wrong:?}");
        assert!(
            refused.err.contains("a cover") || refused.err.contains("0 to 100"),
            "{wrong:?}: {}",
            refused.err
        );
    }
    assert!(data().await.contains("library:docs/map.png"), "refused, it is as it was");

    let none = rig.run(&["page", "cover", "Handbook", "none"]).await.ok();
    assert!(none.starts_with("it has no cover:"), "{none}");
    assert!(!data().await.contains("library:"), "{}", data().await);
    // The same field, as any record's is set.
    rig.run(&["record", "set", &id, "cover=gradient:sea"]).await.ok();
    assert!(data().await.contains("\"cover\": \"gradient:sea\""), "{}", data().await);
}

#[tokio::test]
async fn a_visual_of_a_pages_words_is_asked_for_and_taken_away_from_a_terminal_and_one_of_no_project_is_kept_with_its_page()
 {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Learn"]).await.ok();
    rig.run(&["page", "make", "Linear maps", "--body", "A matrix moves every point.", "--project", "learn"])
        .await
        .ok();
    let asked =
        rig.run(&["page", "visualise", "Linear maps", "A", "matrix", "moves", "every", "point."]).await.ok();
    assert_eq!(asked.trim(), "v1 is being made, as visuals/linear-maps-1.html in learn");
    let gone = rig.run(&["page", "unvisualise", "Linear maps", "v1"]).await.ok();
    assert!(gone.starts_with("v1 taken away, its file into the Trash"), "{gone}");
    rig.run(&["page", "make", "Loose page", "--body", "Words."]).await.ok();
    // A page of no project's is made by an agent of the factory's, and kept as an attachment of the page (card 870, A2).
    let loose = rig.run(&["page", "visualise", "Loose page", "Words."]).await.ok();
    assert_eq!(loose.trim(), "v1 is being made, as an attachment of its page");
    assert!(rig.run(&["help", "page"]).await.ok().contains(
        "page visualise <page> [<words...>] [--heading H] [--simulation] [--changes W] [--agent A]"
    ));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_page_made_from_a_terminal_has_no_discussion_until_it_is_switched_on_and_topic_is_no_command() {
    let rig = Rig::signed_in().await;
    let made = rig.run(&["page", "make", "Naming", "branches"]).await.ok();
    assert!(made.contains("Naming branches") && made.contains("no discussion"), "{made}");
    let refused = rig.run(&["page", "reply", "Naming branches", "Why?"]).await;
    assert_ne!(refused.code, 0);
    assert!(refused.err.contains("`Naming branches` has no discussion"), "{}", refused.err);
    assert!(refused.err.contains("page discussion @-topics-1 on"), "it says how: {}", refused.err);
    let refused = rig.run(&["page", "follow", "Naming branches"]).await;
    assert!(refused.err.contains("has no discussion"), "{}", refused.err);

    let on = rig.run(&["page", "discussion", "naming BRANCHES", "on"]).await.ok();
    assert!(on.starts_with("its discussion is on: @-topics-1"), "{on}");
    rig.run(&["page", "reply", "Naming branches", "After", "the", "card."]).await.ok();
    let asked = rig.run(&["page", "make", "Which", "store", "--discussion"]).await.ok();
    assert!(!asked.contains("no discussion"), "{asked}");
    rig.run(&["page", "make", "Handbook"]).await.ok();
    let listed = rig.run(&["page", "list", "--discussions"]).await.ok();
    assert!(listed.contains("Naming branches, 1 reply") || listed.contains("Naming branches  ("), "{listed}");
    assert!(listed.contains("Which store") && !listed.contains("Handbook"), "{listed}");
    let all = rig.run(&["page", "list"]).await.ok();
    assert!(all.contains("Handbook") && all.contains("no discussion"), "{all}");
    let asked_now = rig.run(&["page", "list", "--status", "open"]).await.ok();
    assert_eq!(asked_now.trim(), "no page is so", "{asked_now}");

    let off = rig.run(&["page", "discussion", "Naming branches", "off"]).await.ok();
    assert!(off.starts_with("its discussion is off:") && off.contains("no discussion"), "{off}");
    let shown = rig.run(&["page", "show", "Naming branches"]).await.ok();
    assert!(shown.contains("After the card."), "what was said is kept: {shown}");
    let wrong = rig.run(&["page", "discussion", "Naming branches", "maybe"]).await;
    assert!(wrong.err.contains("usage:") && wrong.err.contains("discussion <page> on|off"), "{}", wrong.err);

    // Renamed outright: what was `topic` is no command now.
    let gone = rig.run(&["topic", "list"]).await;
    assert_ne!(gone.code, 0, "{}", gone.out);
    let help = rig.run(&["help", "page"]).await.ok();
    assert!(help.contains("page discussion <page> on | off") && help.contains("New discussion"), "{help}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_page_followed_from_a_terminal_tells_its_follower_of_each_reply_but_their_own_until_unfollowed() {
    let rig = Rig::signed_in().await;
    rig.run(&["page", "make", "Deploying", "--discussion"]).await.ok();
    let invited = rig.run(&["invite", "nell@example.com"]).await.ok();
    let code = invited.lines().next().unwrap().trim_start_matches("invitation code: ").to_string();
    let home = scratch("nell-pagefollow");
    let nell = async |args: &[&str]| run_in(&home, &rig.url, &[], args).await;
    let registered =
        ["register", "--email", "nell@example.com", "--name", "Nell", "--password", "correct horse"];
    nell(&[&registered[..], &["--invite", &code]].concat()).await.ok();
    // What she follows is told her once she chooses it (card 760).
    nell(&["inbox", "on", "followed"]).await.ok();

    // Followed by its title, as anything is followed, and listed with what else she follows.
    let followed = nell(&["follow", "page:Deploying"]).await.ok();
    assert!(
        followed.starts_with("you follow page:") && followed.contains("Deploying  (at once)"),
        "{followed}"
    );
    let listed = nell(&["following"]).await.ok();
    assert!(listed.contains("Deploying  (at once)"), "{listed}");

    // Her own reply tells her nothing; Ada's tells her, by the page's one line.
    nell(&["page", "reply", "Deploying", "I", "will", "write", "it", "up."]).await.ok();
    let before = now(&rig);
    rig.run(&["page", "reply", "Deploying", "Which", "tag", "do", "we", "deploy?"]).await.ok();
    let raised = event_after(&rig, before, "inbox.told", |event| event.data["kind"] == "followed").await;
    assert_eq!(raised.data["count"], 1, "raised once, by Ada's reply alone: {:?}", raised.data);
    let told = nell(&["inbox"]).await.ok();
    assert!(told.contains("Which tag do we deploy?") && !told.contains("write it up"), "{told}");
    assert!(told.ends_with("1 unread\n"), "{told}");

    // Unfollowed, a reply tells her nothing: named in the next, she is told as anybody named is, and that alone.
    let unfollowed = nell(&["unfollow", "page:Deploying"]).await.ok();
    assert!(unfollowed.contains("you follow Deploying no longer"), "{unfollowed}");
    assert_eq!(nell(&["following"]).await.ok().trim(), "you follow nothing");
    nell(&["inbox", "read", "--all"]).await.ok();
    rig.run(&["page", "reply", "Deploying", "Tag,", "then", "push."]).await.ok();
    let before = now(&rig);
    rig.run(&["page", "reply", "Deploying", "@nell", "is", "this", "right?"]).await.ok();
    event_after(&rig, before, "inbox.told", |event| event.data["kind"] == "commented").await;
    let told = nell(&["inbox"]).await.ok();
    assert!(told.contains("@nell is this right?") && !told.contains("then push"), "{told}");
    assert!(told.ends_with("1 unread\n"), "{told}");

    // Followed again from the page's own command, and taken back the same way.
    assert!(nell(&["page", "follow", "Deploying"]).await.ok().contains("you follow it"));
    assert!(nell(&["following"]).await.ok().contains("Deploying"));
    nell(&["page", "follow", "Deploying", "--not"]).await.ok();
    assert_eq!(nell(&["following"]).await.ok().trim(), "you follow nothing");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn page_list_prints_the_same_lines_and_keeps_words_in_json_by_default() {
    let rig = Rig::signed_in().await;
    let empty = rig.run(&["page", "list"]).await.ok();
    assert_eq!(empty.trim(), "there are no pages yet");
    rig.run(&["page", "make", "Plans", "--body", "Details"]).await.ok();
    let lines = rig.run(&["page", "list"]).await.ok();
    assert!(lines.contains("Plans") && !lines.contains("Details"), "{lines}");
    assert_eq!(lines, rig.run(&["page", "list", "--words", "on"]).await.ok());
    let full = rig.run(&["page", "list", "--json"]).await.ok();
    let mut expected: serde_json::Value = serde_json::from_str(&full).unwrap();
    let data = expected["pages"][0]["data"].as_object_mut().unwrap();
    assert_eq!(data.remove("body"), Some(serde_json::json!("Details")));
    assert_eq!(data.remove("summary"), Some(serde_json::Value::Null));
    let short = rig.run(&["page", "list", "--json", "--words", "off"]).await.ok();
    assert_eq!(serde_json::from_str::<serde_json::Value>(&short).unwrap(), expected);
}
