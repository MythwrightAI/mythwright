//! How what somebody reads looks for them, kept with their account
//! (`people::appearance`): what a setting is held to, case for case with
//! the table the client reads, whose it is, and who is told what is said
//! of it.

use journal::EventQuery;
use kernel::principal::MEMBER_SCOPES;
use kernel::{ErrorKind, Principal, PrincipalKind};
use people::appearance::{SETTINGS, UNCHOSEN, checked};
use serde_json::{Value, json};

use crate::Rig;

/// The table the client reads too: the words of each setting, and
/// settings with the sentence each comes to, or nothing for one that is kept.
fn table() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/cases/appearancecases.json");
    let kept = std::fs::read_to_string(path).expect("the table of settings is in the client's sources");
    serde_json::from_str(&kept).expect("the table is its words and a list of cases")
}

fn person(id: &str, scopes: &[&str]) -> Principal {
    Principal {
        kind: PrincipalKind::User,
        id: id.into(),
        name: id.into(),
        scopes: scopes.iter().map(|scope| scope.to_string()).collect(),
        key: None,
        held_back: Vec::new(),
        opens: kernel::Opens::Every,
    }
}

#[test]
fn a_setting_is_kept_or_refused_in_its_sentence_case_for_case() {
    let table = table();
    for (name, words, usual) in SETTINGS {
        assert_eq!(table["words"][name], json!(words), "the client offers the words of `{name}` kept here");
        assert!(
            words.contains(&usual) || usual == UNCHOSEN,
            "what `{name}` is where nothing is said is one of its words, or none until one is chosen"
        );
    }
    let cases = table["cases"].as_array().unwrap();
    assert!(cases.len() > 10, "the table is there");
    for case in cases {
        let came = checked(&case[0]).err();
        assert_eq!(came.as_deref(), case[1].as_str(), "{}", case[0]);
    }
}

#[test]
fn what_is_not_said_is_as_it_usually_is() {
    let kept = checked(&json!({ "width": "wide" })).unwrap();
    assert_eq!(
        (kept.text.as_str(), kept.width.as_str(), kept.colour.as_str()),
        ("usual", "wide", "automatic")
    );
    let none = checked(&json!({})).unwrap();
    assert_eq!(
        (none.text.as_str(), none.width.as_str(), none.colour.as_str()),
        ("usual", "standard", "automatic")
    );
}

#[test]
fn a_setting_kept_before_contents_were_a_word_of_it_shows_them() {
    let before = json!({ "text": "larger", "width": "wide", "colour": "dark" });
    let kept: people::appearance::Setting = serde_json::from_value(before).unwrap();
    assert_eq!((kept.width.as_str(), kept.contents.as_str()), ("wide", "shown"));
    let hidden = checked(&json!({ "contents": "hidden" })).unwrap();
    assert_eq!((hidden.text.as_str(), hidden.contents.as_str()), ("usual", "hidden"));
}

#[test]
fn a_setting_kept_before_the_typeface_was_a_word_of_it_reads_sans() {
    let before = json!({ "text": "larger", "width": "wide", "colour": "dark", "contents": "hidden" });
    let kept: people::appearance::Setting = serde_json::from_value(before).unwrap();
    assert_eq!((kept.contents.as_str(), kept.typeface.as_str()), ("hidden", "sans"));
    let serif = checked(&json!({ "typeface": "serif" })).unwrap();
    assert_eq!((serif.text.as_str(), serif.typeface.as_str()), ("usual", "serif"));
}

#[test]
fn a_setting_kept_before_folds_were_a_word_of_it_folds_by_boxes() {
    let before = json!({ "text": "larger", "width": "wide", "colour": "dark", "contents": "hidden", "typeface": "serif" });
    let kept: people::appearance::Setting = serde_json::from_value(before).unwrap();
    assert_eq!((kept.typeface.as_str(), kept.folds.as_str()), ("serif", "boxes"));
    let chevrons = checked(&json!({ "folds": "chevrons" })).unwrap();
    assert_eq!((chevrons.text.as_str(), chevrons.folds.as_str()), ("usual", "chevrons"));
}

#[test]
fn a_setting_kept_before_a_tables_pages_were_a_word_of_it_shows_fifty_rows_and_off_is_kept_as_said() {
    let before = json!({ "text": "larger", "width": "wide", "colour": "dark", "contents": "hidden", "typeface": "serif", "folds": "chevrons" });
    let kept: people::appearance::Setting = serde_json::from_value(before).unwrap();
    assert_eq!((kept.folds.as_str(), kept.rows.as_str()), ("chevrons", "50"));
    assert_eq!(checked(&json!({})).unwrap().rows, "50");
    assert_eq!(checked(&json!({ "rows": "off" })).unwrap().rows, "off");
}

#[test]
fn a_setting_kept_before_writing_was_a_word_of_it_fades_the_tabs_and_rail_and_stays_is_kept_as_said() {
    let before = json!({ "text": "larger", "width": "wide", "colour": "dark", "contents": "hidden", "typeface": "serif", "folds": "chevrons", "rows": "75" });
    let kept: people::appearance::Setting = serde_json::from_value(before).unwrap();
    assert_eq!((kept.rows.as_str(), kept.writing.as_str()), ("75", "fades"));
    assert_eq!(checked(&json!({})).unwrap().writing, "fades");
    assert_eq!(checked(&json!({ "writing": "stays" })).unwrap().writing, "stays");
    let refused = checked(&json!({ "writing": "hides" })).unwrap_err();
    assert!(refused.contains("`writing` is one of fades, stays"), "{refused}");
}

#[test]
fn a_setting_kept_while_a_documents_properties_had_a_panel_is_read_without_it_and_the_word_is_said_no_more() {
    let before = json!({ "text": "larger", "width": "wide", "colour": "dark", "contents": "hidden", "typeface": "serif", "folds": "chevrons", "rows": "75", "properties": "hidden" });
    let kept: people::appearance::Setting = serde_json::from_value(before).unwrap();
    assert_eq!((kept.rows.as_str(), kept.typeface.as_str()), ("75", "serif"));
    let refused = checked(&json!({ "properties": "hidden" })).unwrap_err();
    assert!(refused.contains("`properties` is nothing said of how what one reads looks"), "{refused}");
}

#[tokio::test]
async fn a_setting_is_its_owners_said_to_them_alone_and_kept_whole() {
    let rig = Rig::new().await;
    let appearance = &rig.appearance;
    let ada = person("ada", &["*"]);
    let grace = person("grace", MEMBER_SCOPES);
    let none = appearance.of(&ada).await.unwrap();
    assert_eq!((none.appearance, none.nth), (None, 0), "nothing kept until something is");

    let wide = json!({ "width": "wide" });
    let kept = appearance.keep(&grace, &wide).await.unwrap();
    assert_eq!((kept.nth, kept.appearance.as_ref().unwrap().width.as_str()), (1, "wide"));
    assert_eq!(appearance.keep(&grace, &wide).await.unwrap().nth, 1, "the same again is no write");
    assert_eq!(appearance.of(&ada).await.unwrap().appearance, None, "somebody else's is nobody else's");
    let changed = appearance.keep(&grace, &json!({ "text": "larger", "colour": "dark" })).await.unwrap();
    let whole = changed.appearance.unwrap();
    assert_eq!(
        (changed.nth, whole.text.as_str(), whole.width.as_str(), whole.colour.as_str()),
        (2, "larger", "standard", "dark"),
        "kept whole: what is not said is as usual"
    );

    let said =
        rig.journal.read(EventQuery { topics: "appearance.*".into(), ..Default::default() }).await.unwrap();
    assert_eq!(said.len(), 2, "each change said once, and nothing that came to what was kept");
    assert_eq!(
        said[0].data["appearance"],
        json!({
            "text": "usual",
            "width": "wide",
            "colour": "automatic",
            "contents": "shown",
            "typeface": "sans",
            "folds": "boxes",
            "rows": "50",
            "writing": "fades",
            "links": "ask",
            "attaching": "10"
        })
    );
    let told = |who: &Principal| said.iter().filter(|event| rig.journal.may_tell(who, event)).count();
    assert_eq!((told(&grace), told(&ada)), (2, 0));
}

#[test]
fn a_setting_kept_before_links_was_a_word_of_it_or_with_one_it_no_longer_has_asks_and_the_browser_is_kept_as_said()
 {
    let before =
        json!({ "text": "larger", "width": "wide", "colour": "dark", "rows": "75", "writing": "stays" });
    let kept: people::appearance::Setting = serde_json::from_value(before).unwrap();
    assert_eq!((kept.writing.as_str(), kept.links.as_str()), ("stays", "ask"));
    let drawer: people::appearance::Setting = serde_json::from_value(
        json!({ "text": "larger", "width": "wide", "colour": "dark", "links": "drawer" }),
    )
    .unwrap();
    assert_eq!(drawer.worn().links, "ask", "a word links no longer has is worn as usual");
    assert_eq!(checked(&json!({})).unwrap().links, "ask");
    assert_eq!(checked(&json!({ "links": "browser" })).unwrap().links, "browser");
    assert_eq!(checked(&json!({ "links": "beside" })).unwrap().links, "beside");
    let refused = checked(&json!({ "links": "drawer" })).unwrap_err();
    assert!(refused.contains("`links` is one of ask, beside, browser"), "{refused}");
}

#[test]
fn a_setting_kept_before_attaching_was_a_word_of_it_asks_past_ten_and_never_is_kept_as_said() {
    let before = json!({ "text": "larger", "width": "wide", "colour": "dark", "links": "browser" });
    let kept: people::appearance::Setting = serde_json::from_value(before).unwrap();
    assert_eq!((kept.links.as_str(), kept.attaching.as_str()), ("browser", "10"));
    assert_eq!(checked(&json!({})).unwrap().attaching, "10");
    assert_eq!(checked(&json!({ "attaching": "off" })).unwrap().attaching, "off");
    assert_eq!(checked(&json!({ "attaching": "25" })).unwrap().attaching, "25");
    let refused = checked(&json!({ "attaching": "11" })).unwrap_err();
    assert!(refused.contains("`attaching` is one of 5, 10, 25, 50, off"), "{refused}");
}

#[test]
fn where_a_page_stands_is_nothing_until_it_is_chosen_and_then_kept() {
    let before = json!({ "text": "larger", "width": "wide", "colour": "dark", "contents": "hidden", "typeface": "serif", "folds": "chevrons" });
    let kept: people::appearance::Setting = serde_json::from_value(before).unwrap();
    assert_eq!((kept.folds.as_str(), kept.page.as_deref()), ("chevrons", None));
    assert_eq!(serde_json::to_value(&kept).unwrap().get("page"), None, "nothing chosen is nothing said");
    assert_eq!(checked(&json!({ "page": null })).unwrap().page, None);
    let left = checked(&json!({ "page": "left" })).unwrap();
    assert_eq!(
        left.page.as_deref(),
        Some("left"),
        "Left chosen is kept as chosen, apart from nothing chosen"
    );
    let full = checked(&json!({ "page": "full", "width": "wide" })).unwrap();
    assert_eq!((full.width.as_str(), full.page.as_deref()), ("wide", Some("full")));
    assert_eq!(serde_json::to_value(&full).unwrap()["page"], json!("full"));
}

#[tokio::test]
async fn reading_and_changing_take_what_themes_take_and_an_agent_keeps_none() {
    let rig = Rig::new().await;
    let appearance = &rig.appearance;
    assert_eq!(appearance.of(&person("grace", &["clock:read"])).await.unwrap_err().kind, ErrorKind::Denied);
    let reads = person("grace", &["themes:read"]);
    assert!(appearance.of(&reads).await.is_ok());
    assert_eq!(appearance.keep(&reads, &json!({})).await.unwrap_err().kind, ErrorKind::Denied);
    let writes = person("grace", &["themes:write"]);
    assert!(appearance.keep(&writes, &json!({ "colour": "light" })).await.is_ok());
    let refused = appearance.keep(&writes, &json!({ "width": "full" })).await.unwrap_err();
    assert_eq!(refused.kind, ErrorKind::Invalid);
    assert!(refused.message.contains("is none of them"), "{refused:?}");
    let agent = Principal { kind: PrincipalKind::Agent, ..person("worker", &["*"]) };
    assert!(appearance.of(&agent).await.unwrap_err().message.contains("an agent or a device has none"));
}

#[tokio::test]
async fn channel_history_checks_both_limits_as_they_will_stand_and_keeps_the_rest() {
    let rig = Rig::new().await;
    let store = &rig.appearance;
    let grace = person("grace", MEMBER_SCOPES);
    let ada = person("ada", &["*"]);
    let usual = json!({"first":25,"step":25,"ratio":2.0,"most":200});
    assert_eq!(json!(store.of(&grace).await.unwrap().back), usual);
    let kept = store
        .keep(&grace, &json!({"width":"wide","back":{"step":300,"most":400,"ratio":1.5}}))
        .await
        .unwrap();
    assert_eq!(json!(kept.back), json!({"first":25,"step":300,"ratio":1.5,"most":400}));
    for invalid in [
        json!({"first":0}),
        json!({"step":501}),
        json!({"most":501}),
        json!({"first":2.5}),
        json!({"step":1.1}),
        json!({"most":"500"}),
        json!({"ratio":0.9}),
        json!({"ratio":10.1}),
        json!({"ratio":true}),
        json!({"most":299}),
        json!({"step":401}),
        json!({"other":25}),
        json!([]),
    ] {
        let refused = store.keep(&grace, &json!({"back":invalid})).await.unwrap_err();
        assert_eq!(refused.kind, ErrorKind::Invalid);
        assert!(refused.message.ends_with('.'), "{refused:?}");
    }
    assert_eq!(store.of(&grace).await.unwrap(), kept);
    let partial = store.keep(&grace, &json!({"back":{"first":12}})).await.unwrap();
    assert_eq!(json!(partial.back), json!({"first":12,"step":300,"ratio":1.5,"most":400}));
    let patch = json!({"back":{"first":1,"step":500,"most":500,"ratio":10}});
    let changed = store.keep(&grace, &patch).await.unwrap();
    assert_eq!(changed.appearance.as_ref().unwrap().width, "wide");
    assert_eq!(store.keep(&grace, &patch).await.unwrap(), changed);
    assert_eq!(store.keep(&grace, &json!({"text":"larger"})).await.unwrap().back, changed.back);
    assert_eq!(json!(store.of(&ada).await.unwrap().back), usual);
    store.keep(&ada, &json!({"back":{"ratio":1}})).await.unwrap();
    assert_eq!(store.of(&grace).await.unwrap().back, changed.back);
    assert_eq!(json!(store.keep(&grace, &json!({"back":null})).await.unwrap().back), usual);
}
