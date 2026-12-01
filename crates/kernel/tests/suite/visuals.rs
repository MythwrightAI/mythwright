//! A page's visuals as plain values: what a page holds of them, the file
//! each is, and what asking for one, one coming out and one asked for
//! again come to.

use kernel::topics::visual::{
    FAILED, MADE, MAKING, Outcome, Visual, again, asked, came_out, file_of, kept, next_id, passage_kept,
    slug, visuals_of,
};
use serde_json::json;

fn one(id: &str, status: &str) -> Visual {
    Visual { id: id.into(), kind: "passage".into(), status: status.into(), ..Visual::default() }
}

#[test]
fn a_pages_visuals_are_read_from_what_it_holds_and_what_is_no_visual_is_passed_over() {
    let held = json!([
        "{\"id\": \"v1\", \"status\": \"made\", \"file\": \"visuals/a-1.html\"}",
        "nothing",
        { "status": "made" },
        { "id": "v3", "cost": 0.2 }
    ]);
    let read = visuals_of(Some(&held));
    assert_eq!(read.iter().map(|one| one.id.as_str()).collect::<Vec<_>>(), ["v1", "v3"]);
    assert_eq!(read[1].cost, Some(0.2));
    // Kept as a record keeps a list: each as text, read back the same.
    assert_eq!(visuals_of(Some(&kept(&read))), read);
    assert!(visuals_of(Some(&json!("v1"))).is_empty());
    assert!(visuals_of(None).is_empty());
}

#[test]
fn each_visual_is_named_one_past_the_greatest_the_page_holds() {
    assert_eq!(next_id(&[]), "v1");
    assert_eq!(next_id(&[one("v1", MADE), one("v4", MADE), one("odd", MADE)]), "v5");
}

#[test]
fn a_visual_is_a_file_of_its_projects_visuals_named_after_its_page() {
    assert_eq!(file_of("Linear algebra: the basics", "v3"), "visuals/linear-algebra-the-basics-3.html");
    assert_eq!(file_of("Ünïcode 😀 only", "v1"), "visuals/n-code-only-1.html");
    assert_eq!(slug("???"), "page");
    assert_eq!(slug(&"a".repeat(80)).len(), 40);
    assert!(!slug("ends with a dash -").ends_with('-'));
}

#[test]
fn a_passage_kept_with_a_visual_is_cut_where_it_is_long() {
    assert_eq!(passage_kept("  three words here "), "three words here");
    let long = passage_kept(&"word ".repeat(1000));
    assert_eq!(long.chars().count(), 2000);
    assert!(long.ends_with('…'));
}

#[test]
fn asking_for_a_visual_says_its_kind_and_what_it_is_of() {
    assert_eq!(asked("passage", "Some words", ""), Ok(()));
    assert_eq!(asked("simulation", "", "How the ideas connect"), Ok(()));
    assert!(asked("film", "words", "").unwrap_err().contains("`film`"));
    assert!(asked("passage", " ", "").unwrap_err().contains("say which"));
}

#[test]
fn a_visual_being_made_comes_out_made_or_not_and_nothing_else_is_changed() {
    let page = [one("v1", MAKING), one("v2", MADE)];
    let made = Outcome {
        asked_at: None,
        status: MADE.into(),
        why: "ignored".into(),
        made_by: "tutor".into(),
        cost: Some(0.05),
    };
    let now = came_out(&page, "v1", &made).unwrap().unwrap();
    assert_eq!(
        (now[0].status.as_str(), now[0].why.as_str(), now[0].made_by.as_str(), now[0].cost),
        (MADE, "", "tutor", Some(0.05))
    );
    assert_eq!(now[1], page[1]);
    let failed = Outcome { status: FAILED.into(), why: "There is no tutor.".into(), ..Outcome::default() };
    assert_eq!(came_out(&page, "v1", &failed).unwrap().unwrap()[0].why, "There is no tutor.");
    // Taken away, or not being made: nothing changes.
    assert_eq!(came_out(&page, "v9", &made), Ok(None));
    assert_eq!(came_out(&page, "v2", &made), Ok(None));
    // An answer to an asking since replaced (asked again, or taken away and another named so) changes nothing.
    let late = Outcome { asked_at: Some(3), ..made.clone() };
    assert_eq!(came_out(&[Visual { at: 4, ..one("v1", MAKING) }], "v1", &late), Ok(None));
    assert!(came_out(&[Visual { at: 3, ..one("v1", MAKING) }], "v1", &late).unwrap().is_some());
    assert!(
        came_out(&page, "v1", &Outcome { status: "done".into(), ..Outcome::default() })
            .unwrap_err()
            .contains("`done`")
    );
}

#[test]
fn a_visual_asked_for_again_is_being_made_as_asked_now_and_one_being_made_is_not_asked_twice() {
    let page = [Visual { why: "no tutor".into(), agent: "".into(), ..one("v1", FAILED) }, one("v2", MAKING)];
    let now = again(&page, "v1", " Slower, please. ", Some("scout"), "user:ada", 7).unwrap();
    assert_eq!(
        (
            now[0].status.as_str(),
            now[0].why.as_str(),
            now[0].asked.as_str(),
            now[0].agent.as_str(),
            now[0].by.as_str(),
            now[0].at
        ),
        (MAKING, "", "Slower, please.", "scout", "user:ada", 7)
    );
    assert_eq!(
        again(&page, "v1", "", None, "user:ada", 8).unwrap()[0].agent,
        "",
        "the agent it was asked of, where none is named"
    );
    assert_eq!(again(&page, "v2", "", None, "user:ada", 8), None);
    assert_eq!(again(&page, "v7", "", None, "user:ada", 8), None);
}
