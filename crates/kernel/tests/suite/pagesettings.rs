//! A topic's page settings as plain values, held to the client's cases.

use kernel::topics::page::{self, Settings};
use serde_json::{Map, Value, json};

#[test]
fn each_page_setting_holds_what_it_may_as_the_client_reads_it() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../ui/src/pagesettingcases.json");
    let cases: Vec<(String, String, Option<String>)> =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    assert!(!cases.is_empty());
    for (field, said, wrong) in cases {
        let data: Map<String, Value> = [(field.clone(), json!(said))].into_iter().collect();
        assert_eq!(page::fits(&data, &field).err(), wrong, "{field} = {said}");
    }
}

#[test]
fn a_page_setting_is_text_and_any_other_field_is_not_asked() {
    let data: Map<String, Value> =
        [("page_hero".to_string(), json!(3)), ("title".to_string(), json!(3))].into_iter().collect();
    assert_eq!(page::fits(&data, "page_hero").unwrap_err(), "A page's `page_hero` is text, and not `3`.");
    assert!(page::fits(&data, "title").is_ok());
    assert!(page::fits(&Map::new(), "page_width").is_ok());
}

#[test]
fn a_pages_settings_are_read_from_its_row_and_what_does_not_read_is_nothing_said() {
    let data = json!({
        "page_template": " article-page ", "page_width": "very wide", "page_hero": "title",
        "page_backgrounds": "header=color.surface-raised; footer=color.accent",
    });
    let settings = Settings::read(data.as_object().unwrap());
    assert_eq!(settings.template.as_deref(), Some("article-page"));
    assert_eq!(settings.width, None);
    assert_eq!(settings.hero.as_deref(), Some("title"));
    let pairs = vec![
        ("header".to_string(), "color.surface-raised".to_string()),
        ("footer".to_string(), "color.accent".to_string()),
    ];
    assert_eq!(settings.backgrounds, pairs);
    assert_eq!(page::backgrounds_written(&pairs), "header=color.surface-raised; footer=color.accent");
    assert_eq!(page::backgrounds_of(&page::backgrounds_written(&pairs)).unwrap(), pairs);
}

#[test]
fn a_pages_web_switch_is_true_or_false_and_off_where_it_says_nothing() {
    let read = |data: Value| Settings::read(data.as_object().unwrap()).web;
    assert!(!read(json!({})), "a page that says nothing is a plain document");
    assert!(read(json!({ "page_web": true })));
    assert!(!read(json!({ "page_web": false })));
    assert!(!read(json!({ "page_web": "on" })), "what does not read is nothing said");
    for said in [json!(true), json!(false), Value::Null] {
        let data: Map<String, Value> = [(page::WEB.to_string(), said)].into_iter().collect();
        assert!(page::fits(&data, page::WEB).is_ok());
    }
    let data: Map<String, Value> = [(page::WEB.to_string(), json!("on"))].into_iter().collect();
    assert_eq!(
        page::fits(&data, page::WEB).unwrap_err(),
        "A page's `page_web` is true or false (on or off), and not `\"on\"`."
    );
}

#[test]
fn a_pages_scheme_typeface_and_text_are_tokens_of_its_library_read_from_its_row() {
    let read = |data: Value| Settings::read(data.as_object().unwrap());
    let said = read(
        json!({ "page_scheme": " scheme.dark ", "page_typeface": "font.family.serif", "page_text": "text.large" }),
    );
    assert_eq!(said.scheme.as_deref(), Some("scheme.dark"));
    assert_eq!(said.typeface.as_deref(), Some("font.family.serif"));
    assert_eq!(said.text.as_deref(), Some("text.large"));
    let wrong = read(json!({ "page_scheme": "dark scheme", "page_text": 20 }));
    assert_eq!((wrong.scheme, wrong.text), (None, None), "what does not read is nothing said");
    let data: Map<String, Value> = [(page::TEXT.to_string(), json!(20))].into_iter().collect();
    assert_eq!(page::fits(&data, page::TEXT).unwrap_err(), "A page's `page_text` is text, and not `20`.");
}
