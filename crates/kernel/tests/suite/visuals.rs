//! A page's visuals as plain values: what a page holds of them, the file
//! each is, and what asking for one, one coming out and one asked for
//! again come to.

use kernel::topics::visual::{
    FAILED, MADE, MAKING, MOST_WRITTEN, Maker, Outcome, PICK, ROW, STOPPED, TABLE, Visual, Written, again,
    anchor_of, asked, attached_before, attached_name, came_out, file_of, first_row, fits, headings, kept,
    key_of, left, next_id, passage_kept, placed, read_as_shown, section, slug, table, to_pick, unpicked,
    unpicked_why, visuals_of, why_of, written_of, written_of_row, written_set,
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
        attached: None,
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
fn a_visual_of_a_page_of_no_project_is_attached_under_a_name_of_its_asking_and_says_which_once_made() {
    assert_eq!(attached_name("visuals/loose-page-1.html", 7), "loose-page-1@7.html");
    assert_eq!(attached_name("visuals/odd", 7), "odd@7");
    // What was attached for an asking before another is known by its name, and nothing else is.
    assert!(attached_before("visuals/loose-page-1.html", 9, "loose-page-1@7.html"));
    assert!(!attached_before("visuals/loose-page-1.html", 7, "loose-page-1@7.html"));
    assert!(!attached_before("visuals/loose-page-1.html", 9, "loose-page-12@7.html"));
    assert!(!attached_before("visuals/loose-page-1.html", 9, "loose-page-1@x.html"));
    assert!(!attached_before("visuals/loose-page-1.html", 9, "notes.html"));
    // Made, it names the attachment it is kept as; one that is a file of a project names none.
    let page = [Visual { attached: Some("ratt_old".into()), ..one("v1", MAKING) }];
    let made = Outcome { status: MADE.into(), attached: Some("ratt_new".into()), ..Outcome::default() };
    assert_eq!(came_out(&page, "v1", &made).unwrap().unwrap()[0].attached.as_deref(), Some("ratt_new"));
    let failed = Outcome { status: FAILED.into(), why: "No tutor.".into(), ..Outcome::default() };
    assert_eq!(came_out(&page, "v1", &failed).unwrap().unwrap()[0].attached.as_deref(), Some("ratt_old"));
    // Kept with the page only where it is one: a page from before reads none.
    let held = kept(&[one("v1", MADE)]);
    assert!(!held[0].as_str().unwrap().contains("attached"), "{held}");
    assert_eq!(visuals_of(Some(&held))[0].attached, None);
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

#[test]
fn a_projects_pages_are_given_visuals_as_they_are_written_three_at_most_unless_it_says_otherwise() {
    assert_eq!(written_of(None), Written { on: true, most: 3 });
    assert_eq!(written_of(Some(&json!({ "on": false, "most": 1 }))), Written { on: false, most: 1 });
    assert_eq!(written_of(Some(&json!("nonsense"))), Written::default());
    let off = written_set(Written::default(), Some(&json!(false)), None).unwrap();
    assert_eq!(off, Written { on: false, most: 3 });
    assert_eq!(written_set(off, None, Some(&json!(5))).unwrap(), Written { on: false, most: 5 });
    for (on, most, says) in [
        (Some(json!("yes")), None, "true or false"),
        (None, Some(json!(MOST_WRITTEN + 1)), "from 0 to 10"),
        (None, Some(json!(-1)), "from 0 to 10"),
        (None, Some(json!("two")), "from 0 to 10"),
    ] {
        let refused = written_set(Written::default(), on.as_ref(), most.as_ref()).unwrap_err();
        assert!(refused.contains(says), "{refused}");
    }
}

/// A row as the project's settings hold it.
fn row(said: serde_json::Value) -> serde_json::Map<String, serde_json::Value> {
    said.as_object().cloned().unwrap_or_default()
}

#[test]
fn the_setting_is_a_row_of_the_projects_settings_read_as_on_and_three_where_a_cell_says_nothing() {
    assert_eq!(written_of_row(&row(json!({ "title": ROW }))), Written { on: true, most: 3 });
    assert_eq!(written_of_row(&row(json!({ "on": false, "most": 1 }))), Written { on: false, most: 1 });
    // A number the client writes as `2.0` is two; one past the most, written before it was checked, is the most.
    assert_eq!(written_of_row(&row(json!({ "on": true, "most": 2.0 }))), Written { on: true, most: 2 });
    assert_eq!(written_of_row(&row(json!({ "most": 40 }))), Written { on: true, most: MOST_WRITTEN });
    assert_eq!(written_of_row(&row(json!({ "on": null, "most": "two" }))), Written::default());
    // A project is first given it as the journal kept it before it was a row, else on and three.
    assert_eq!(first_row(None), row(json!({ "title": ROW, "on": true, "most": 3 })));
    assert_eq!(
        first_row(Some(&json!({ "on": false, "most": 5 }))),
        row(json!({ "title": ROW, "on": false, "most": 5 }))
    );
    // Its table sits beside the board, is the model's, and is called what the setting is.
    let declared = table();
    assert_eq!(
        (&declared["name"], &declared["model"], &declared["beside"], &declared["title"]),
        (&json!(TABLE), &json!("page-visuals"), &json!("board"), &json!(ROW))
    );
    assert!(declared["description"].as_str().unwrap().contains("never limited"), "{declared}");
}

#[test]
fn a_cell_of_the_setting_is_checked_as_it_is_written_from_none_to_ten() {
    for (cell, said) in [
        ("on", json!(true)),
        ("on", json!(null)),
        ("most", json!(0)),
        ("most", json!(10)),
        ("most", json!(4.0)),
        ("title", json!(ROW)),
    ] {
        assert_eq!(fits(&row(json!({ cell: said.clone() })), cell), Ok(()), "{cell} = {said}");
    }
    for (cell, said, says) in [
        ("on", json!("yes"), "true or false"),
        ("most", json!(11), "from 0 to 10"),
        ("most", json!(-1), "from 0 to 10"),
        ("most", json!(2.5), "from 0 to 10"),
        ("most", json!("two"), "from 0 to 10"),
    ] {
        let refused = fits(&row(json!({ cell: said.clone() })), cell).unwrap_err();
        assert!(refused.contains(says) && refused.contains(ROW), "{cell} = {said}: {refused}");
    }
}

#[test]
fn a_writer_is_asked_for_as_many_passages_as_its_page_lacks_of_the_most_and_none_where_it_is_off() {
    let usual = Written::default();
    assert_eq!([to_pick(usual, 0), to_pick(usual, 2), to_pick(usual, 3), to_pick(usual, 9)], [3, 1, 0, 0]);
    assert_eq!(to_pick(Written { on: false, most: 3 }, 0), 0);
    assert_eq!(to_pick(Written { on: true, most: 0 }, 0), 0);
}

#[test]
fn a_passage_a_writer_named_is_anchored_to_its_words_as_the_page_reads_them() {
    assert_eq!(
        read_as_shown(
            "A **queue** grows when [requests](https://example.org/q) come  faster\nthan `serve()` ends them."
        ),
        "A queue grows when requests come faster than serve() ends them."
    );
    assert_eq!(read_as_shown("[not a link"), "[not a link");
    assert_eq!(anchor_of("  Each **column** lands. "), Some(json!({ "quote": "Each column lands." })));
    assert_eq!(anchor_of("  `` "), None);
    let long = "word ".repeat(200);
    assert_eq!(
        anchor_of(&long).unwrap()["quote"].as_str().unwrap().chars().count(),
        399,
        "held to what a quote holds, trimmed"
    );
}

#[test]
fn a_named_passage_is_read_under_its_heading_with_the_words_around_it() {
    let body = "# Queues\n\nIntro.\n\n## Fan-out\n\nOne request goes to forty shards and waits for the slowest.\n\nMore.";
    let (heading, around) = placed(body, "One request goes to forty   shards");
    assert_eq!(heading, "Fan-out");
    assert!(around.contains("Intro.") && around.contains("More."), "{around}");
    assert_eq!(placed(body, "Not on the page at all"), (String::new(), String::new()));
    assert_eq!(
        placed("Ünïcödé café — naïve résumé", "café").0,
        "",
        "no heading over it, and nothing cut inside a letter"
    );
}

#[test]
fn why_a_visual_was_not_made_is_the_first_line_of_what_failed_without_the_steps_it_came_up_through() {
    for (failed, why) in [
        ("There is no tutor.", "There is no tutor."),
        (
            "step `turn` failed: tutor could not do it: You have hit your spend limit.\nIt resets at 5pm.",
            "tutor could not do it: You have hit your spend limit.",
        ),
        ("step `a` failed: step `b` failed: \n  Signed out.  \n", "Signed out."),
        ("", ""),
    ] {
        assert_eq!(why_of(failed), why, "{failed}");
    }
    let page = [one("v1", MAKING)];
    let failed = Outcome {
        status: FAILED.into(),
        why: "step `turn` failed: Spent.\nMore.".into(),
        ..Outcome::default()
    };
    assert_eq!(came_out(&page, "v1", &failed).unwrap().unwrap()[0].why, "Spent.");
}

#[test]
fn a_visual_left_being_made_by_a_maker_that_is_over_is_not_made_and_why_is_what_it_ended_with_or_that_it_stopped()
 {
    let making = one("v1", MAKING);
    let error = "step `turn` failed: tutor could not do it: Out of credit.\nTop up.";
    for (maker, why) in [
        (Maker::Live, None),
        (Maker::None, Some(STOPPED)),
        (Maker::Over(None), Some(STOPPED)),
        (Maker::Over(Some("")), Some(STOPPED)),
        (Maker::Over(Some(error)), Some("tutor could not do it: Out of credit.")),
    ] {
        assert_eq!(left(&making, maker).as_deref(), why, "{maker:?}");
    }
    for status in [MADE, FAILED] {
        assert_eq!(left(&one("v1", status), Maker::None), None, "{status}: said already");
    }
    assert_eq!(key_of("@-topics-3", &Visual { at: 7, ..making }), "visual-@-topics-3-v1-7");
}

#[test]
fn a_section_is_the_words_under_its_heading_to_the_next_as_great_and_a_line_of_code_is_no_heading() {
    let body = "# Caching\n\nWhy keep things.\n\n## Write **back**\n\nLater.\n\n```python\n# not a heading\nx = 1\n```\n\n\
                ### Dirty lines\n\nMarked.\n\n## Write through\n\nAt once.\n";
    assert_eq!(
        headings(body),
        [(1, "Caching"), (2, "Write back"), (3, "Dirty lines"), (2, "Write through")]
            .map(|(level, said)| (level, said.to_string()))
    );
    let cases: &[(&str, Option<(&str, &str)>)] = &[
        (
            "write back",
            Some((
                "Write back",
                "Later.\n\n```python\n# not a heading\nx = 1\n```\n\n### Dirty lines\n\nMarked.",
            )),
        ),
        ("Write **through**", Some(("Write through", "At once."))),
        ("Dirty lines", Some(("Dirty lines", "Marked."))),
        ("not a heading", None),
        ("Writing", None),
    ];
    for (asked, found) in cases {
        let found = found.map(|(said, words)| (said.to_string(), words.to_string()));
        assert_eq!(section(body, asked), found, "{asked}");
    }
}

#[test]
fn a_heading_in_a_tabs_block_is_a_heading_of_the_page_and_its_section_ends_with_its_tab() {
    let body = "# Thursday\n\nBefore.\n\n````tabs\n## Notes\nA quiet day.\n\n### Later\nMore.\n## News\n```button\ntext: Read\nto: /news\n```\n\
                ## Markets\nUp a little.\n````\n\nAfter the tabs.\n";
    assert_eq!(
        headings(body),
        [(1, "Thursday"), (2, "Notes"), (3, "Later"), (2, "News"), (2, "Markets")]
            .map(|(level, said)| (level, said.to_string()))
    );
    let cases: &[(&str, Option<(&str, &str)>)] = &[
        ("Notes", Some(("Notes", "A quiet day.\n\n### Later\nMore."))),
        ("news", Some(("News", "```button\ntext: Read\nto: /news\n```"))),
        // The last tab's section ends with the block, and not at the next heading after it.
        ("Markets", Some(("Markets", "Up a little."))),
        ("Thursday", Some(("Thursday", &body["# Thursday\n\n".len()..body.len() - 1]))),
    ];
    for (asked, found) in cases {
        let found = found.map(|(said, words)| (said.to_string(), words.to_string()));
        assert_eq!(section(body, asked), found, "{asked}");
    }
    // Written with three marks, where it holds no block of code, it is the same.
    assert_eq!(headings("```tabs\n## Notes\n## News\n```").len(), 2);
    // A block in another language is code, whatever it holds.
    assert!(headings("```text\n## Notes\n```").is_empty());
}

#[test]
fn tabs_inside_a_tab_are_code_as_the_client_shows_them_and_their_headings_none_of_the_page() {
    let body = "`````tabs\n## Outer\nWords.\n\n````tabs\n## Inner\nDeeper.\n````\n## Second\nLast.\n`````\n\n# After\n";
    assert_eq!(
        headings(body),
        [(2, "Outer"), (2, "Second"), (1, "After")].map(|(level, said)| (level, said.to_string()))
    );
    assert_eq!(section(body, "Inner"), None);
    assert_eq!(
        section(body, "Outer"),
        Some(("Outer".to_string(), "Words.\n\n````tabs\n## Inner\nDeeper.\n````".to_string()))
    );
}

#[test]
fn a_page_whose_visuals_could_not_be_picked_as_it_was_written_says_why_once() {
    let names = vec!["dev".to_string(), "prod".to_string()];
    let why = unpicked_why("shop", &names, "@-topics-3", "mw");
    assert_eq!(
        why,
        "No visuals were picked as this page was written: shop runs everything under one of its environments (dev, \
         prod), and none could be chosen by itself. Ask for them under one with `mw page visualise @-topics-3 --pick \
         --environment dev`, or turn picking off with `mw page visuals shop off`"
    );
    let said = unpicked(&[one("v1", MADE)], &why, ("system", "writer"), "shop", 7).unwrap();
    let last = said.last().unwrap();
    assert_eq!(
        (
            last.id.as_str(),
            last.kind.as_str(),
            last.status.as_str(),
            last.heading.as_str(),
            last.why.as_str()
        ),
        ("v2", PICK, FAILED, ROW, why.as_str())
    );
    assert_eq!(unpicked(&said, &why, ("system", "writer"), "shop", 8), None, "said once");
}
