//! `board activity`: a board's Analytics from the terminal: everything
//! that happened to its cards newest first, held to who and since when,
//! who looked at it, and who did what, counted.

use crate::Rig;

#[tokio::test]
async fn a_boards_activity_views_and_counts_are_said_from_the_terminal() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "Shop"]).await.ok();
    rig.run(&["board", "add", "shop", "A", "till", "--body", "What it is for."]).await.ok();
    rig.run(&["board", "add", "shop", "A", "bell"]).await.ok();
    rig.run(&["board", "move", "shop-1", "doing"]).await.ok();
    rig.run(&["record", "comment", "shop-2", "Brass", "or", "steel?"]).await.ok();
    rig.run(&["board", "shop"]).await.ok();

    // What the keeper of histories writes it writes as it hears: read again until the comment is there.
    let mut said = String::new();
    for _ in 0..200 {
        said = rig.run(&["board", "activity", "shop"]).await.ok();
        if said.contains("Brass") {
            break;
        }
        rig.run(&["status"]).await.ok();
    }
    let lines: Vec<&str> = said.lines().collect();
    assert!(lines[0].contains("shop-2 A bell: ") && lines[0].contains("said: Brass or steel?"), "{said}");
    assert!(
        lines.iter().any(|line| line.contains("shop-1 A till: ") && line.contains("moved it from")),
        "{said}"
    );
    assert!(lines.last().unwrap().contains("added it to"), "oldest last: {said}");

    let mine = rig
        .run(&["board", "activity", "shop", "--by", "me", "--since", "1d", "--kind", "commented"])
        .await
        .ok();
    assert_eq!(mine.lines().count(), 1, "{mine}");
    let nobody = rig.run(&["board", "activity", "shop", "--by", "agent:nobody"]).await.ok();
    assert!(nobody.contains("nothing has happened on shop's board that fits"), "{nobody}");
    let one = rig.run(&["board", "activity", "shop", "--limit", "1"]).await.ok();
    assert!(one.contains("(more: --before "), "{one}");

    let views = rig.run(&["board", "activity", "shop", "--views"]).await.ok();
    assert!(views.starts_with("who") && views.contains("views") && views.contains("day"), "{views}");
    let counts = rig.run(&["board", "activity", "shop", "--counts"]).await.ok();
    let heads = counts.lines().next().unwrap_or_default();
    assert!(
        heads.starts_with("who") && heads.contains("finished") && heads.contains("commented"),
        "{counts}"
    );
    let json = rig.run(&["board", "activity", "shop", "--counts", "--json"]).await.ok();
    let laid: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(laid["counts"][0]["made"], 2, "{laid}");
    assert!(rig.run(&["help", "analytics"]).await.ok().contains("board activity <project>"));
    assert!(rig.run(&["help"]).await.ok().contains("board activity <project>"));
}
