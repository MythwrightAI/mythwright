//! A page's sub-page blocks and table blocks as plain text, held to the cases the client reads too
//! (`crates/kernel/tests/cases/heldcases.json`, `crates/kernel/tests/cases/tabledcases.json`).

use kernel::topics::held;
use kernel::topics::tabled::{self, Field, Shown};
use serde_json::Value;

fn cases(name: &str) -> Value {
    let path = format!("{}/tests/cases/{name}", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn text(case: &Value, key: &str) -> String {
    case[key].as_str().unwrap_or_else(|| panic!("{key} of {case}")).to_string()
}

fn sub_of(case: &Value) -> impl Fn(&str) -> bool + use<> {
    let pages: Vec<String> =
        case["sub"].as_array().unwrap().iter().map(|one| one.as_str().unwrap().to_string()).collect();
    move |page: &str| pages.iter().any(|one| one == page)
}

#[test]
fn which_paragraph_is_a_sub_pages_block_is_read_as_the_client_reads_it() {
    let all = cases("heldcases.json");
    for case in all["held"].as_array().unwrap() {
        let body = text(case, "body");
        let blocks: Vec<String> = held::held(&body, &sub_of(case)).into_iter().map(|one| one.page).collect();
        let wanted: Vec<String> =
            case["blocks"].as_array().unwrap().iter().map(|one| one.as_str().unwrap().to_string()).collect();
        assert_eq!(blocks, wanted, "{}", case["says"]);
        for one in held::held(&body, &sub_of(case)) {
            assert!(
                body[one.start..one.end].starts_with('[') && body[one.start..one.end].ends_with(')'),
                "{}",
                case["says"]
            );
        }
    }
    for case in all["block"].as_array().unwrap() {
        assert_eq!(held::block_of(&text(case, "page"), &text(case, "title")), text(case, "gives"));
    }
}

#[test]
fn a_block_is_put_in_and_taken_out_as_a_paragraph_of_its_own() {
    let all = cases("heldcases.json");
    for case in all["without"].as_array().unwrap() {
        assert_eq!(
            held::without(&text(case, "body"), &text(case, "page"), &sub_of(case)),
            text(case, "gives"),
            "{}",
            case["says"]
        );
    }
    for case in all["with"].as_array().unwrap() {
        let before = case["before"].as_str();
        let made = held::with(&text(case, "body"), &text(case, "paragraph"), before, &sub_of(case));
        assert_eq!(made, text(case, "gives"), "{}", case["says"]);
    }
}

#[test]
fn a_change_of_blocks_alone_never_conflicts_with_another_write() {
    let all = cases("heldcases.json");
    for case in all["merged"].as_array().unwrap() {
        let got = held::merged(&text(case, "base"), &text(case, "mine"), &text(case, "there"), &sub_of(case));
        assert_eq!(got, case["gives"].as_str().map(str::to_string), "{}", case["says"]);
    }
}

#[test]
fn a_table_block_is_read_as_the_client_reads_it() {
    let all = cases("tabledcases.json");
    let layouts: Vec<&str> =
        all["layouts"].as_array().unwrap().iter().map(|one| one.as_str().unwrap()).collect();
    assert_eq!(layouts, tabled::LAYOUTS);
    for case in all["read"].as_array().unwrap() {
        let read = tabled::read(&text(case, "inside"));
        match case.get("error") {
            Some(error) => assert_eq!(read.unwrap_err(), error.as_str().unwrap(), "{}", case["says"]),
            None => {
                let block = read.unwrap_or_else(|error| panic!("{}: {error}", case["says"]));
                let wanted = &case["block"];
                assert_eq!(block.page.as_deref(), wanted["page"].as_str(), "{}", case["says"]);
                assert_eq!(block.full, wanted["full"].as_bool().unwrap(), "{}", case["says"]);
                assert_eq!(block.form.as_deref(), wanted["form"].as_str(), "{}", case["says"]);
                assert_eq!(block.project.as_deref(), wanted["project"].as_str(), "{}", case["says"]);
                let (layout, view) = match block.shown {
                    Shown::Layout(layout) => (Some(layout), None),
                    Shown::View(view) => (None, Some(view)),
                };
                assert_eq!(layout.as_deref(), wanted["layout"].as_str(), "{}", case["says"]);
                assert_eq!(view.as_deref(), wanted["view"].as_str(), "{}", case["says"]);
            }
        }
    }
    for case in all["full"].as_array().unwrap() {
        assert_eq!(
            tabled::full(&text(case, "body"), &sub_of(case)).is_some(),
            case["full"].as_bool().unwrap(),
            "{}",
            case["says"]
        );
    }
    for case in all["bare"].as_array().unwrap() {
        let fields: Vec<Field> = case["fields"]
            .as_array()
            .unwrap()
            .iter()
            .map(|one| Field {
                name: one[0].as_str().unwrap().into(),
                kind: one[1].as_str().unwrap().into(),
                own: one[2].as_bool().unwrap(),
            })
            .collect();
        let drawn = tabled::bare(&text(case, "layout"), &fields);
        let wanted = &case["drawn"];
        assert_eq!(drawn.kind, wanted[0].as_str().unwrap(), "{}", case["says"]);
        assert_eq!(drawn.by.as_deref(), wanted[1].as_str(), "{}", case["says"]);
        assert_eq!(drawn.note.as_deref(), wanted[2].as_str(), "{}", case["says"]);
    }
}

#[test]
fn a_table_blocks_layouts_are_those_of_a_view() {
    assert!(tabled::blocks("```table\npage: @-topics-3\n```\n\n```button\ntext: Go\n```\n").len() == 1);
}
