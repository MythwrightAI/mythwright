//! A site made of the screens (D7), case for case with the client
//! (`ui/src/designsitecases.json`): breakpoints and how a style cascades
//! from the widest down, the site's file and its routes, what is drawn of
//! a table, what a form refuses, and what the daemon's renderer draws.

use design::{bound, breakpoints, forms, render, site, tokens};
use serde_json::{Map, Value, json};

/// The table the client reads too.
fn table() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../ui/src/designsitecases.json");
    let kept = std::fs::read_to_string(path).expect("the table of site cases is in the client's sources");
    serde_json::from_str(&kept).expect("the table is a mapping of cases")
}

fn cases<'a>(table: &'a Value, name: &str) -> &'a Vec<Value> {
    let cases = table[name].as_array().unwrap_or_else(|| panic!("the table has its {name}"));
    assert!(cases.len() >= 4, "the table has its {name}");
    cases
}

/// Every case that came to something else, said together, so that one run shows them all.
fn held(name: &str, came: Vec<(String, Value, Value)>) {
    let wrong: Vec<String> = came
        .iter()
        .filter(|(_, came, meant)| came != meant)
        .map(|(case, came, meant)| format!("{case}\n  came: {came}\n  meant: {meant}"))
        .collect();
    assert!(wrong.is_empty(), "{} of the {name} came to something else:\n{}", wrong.len(), wrong.join("\n"));
}

fn list_of(value: &Value) -> Vec<breakpoints::Breakpoint> {
    value
        .as_array()
        .unwrap()
        .iter()
        .map(|one| breakpoints::Breakpoint {
            name: one["name"].as_str().unwrap().to_string(),
            width: one["width"].as_u64().unwrap() as u32,
        })
        .collect()
}

fn sentence(result: Result<impl Sized, String>) -> Value {
    result.err().map_or(Value::Null, Value::String)
}

#[test]
fn breakpoints_are_the_tokens_under_breakpoint_in_pixels_narrowest_first_case_for_case() {
    let table = table();
    let came = cases(&table, "breakpoints")
        .iter()
        .map(|case| {
            let read = tokens::checked(&case[0]).expect("the case's tokens check");
            let found: Vec<Value> = breakpoints::of(&read).iter().map(|one| one.as_value()).collect();
            (case[0].to_string(), Value::Array(found), case[1].clone())
        })
        .collect();
    held("breakpoints", came);
}

#[test]
fn a_frame_is_drawn_at_the_widest_breakpoint_it_is_as_wide_as_and_each_applies_below_the_next_case_for_case()
{
    let table = table();
    let mut came: Vec<(String, Value, Value)> = cases(&table, "atWidth")
        .iter()
        .map(|case| {
            let list = list_of(&case[0]);
            let at = breakpoints::at_width(&list, case[1].as_f64().unwrap()).map(|one| json!(one.name));
            (case.to_string(), at.unwrap_or(Value::Null), case[2].clone())
        })
        .collect();
    came.extend(cases(&table, "queries").iter().map(|case| {
        let query = breakpoints::query(&list_of(&case[0]), case[1].as_str().unwrap());
        (case.to_string(), query.map_or(Value::Null, Value::String), case[2].clone())
    }));
    held("widths", came);
}

#[test]
fn a_style_cascades_from_the_widest_breakpoint_down_case_for_case() {
    let table = table();
    let came = cases(&table, "cascade")
        .iter()
        .map(|case| {
            let (style, at) = (case[0].as_object().unwrap(), case[1].as_object().unwrap());
            let styled = breakpoints::style_at(style, at, &list_of(&case[2]), case[3].as_str());
            (case.to_string(), Value::Object(styled), case[4].clone())
        })
        .collect();
    held("cascade", came);
}

#[test]
fn a_site_is_kept_or_refused_in_its_sentence_case_for_case() {
    let table = table();
    let came = cases(&table, "sites")
        .iter()
        .map(|case| {
            let screens: Option<Vec<String>> = case[1]
                .as_array()
                .map(|list| list.iter().map(|one| one.as_str().unwrap().to_string()).collect());
            // What the components are, where the case says: each its name and whether it has a slot.
            let components: Option<Vec<(String, bool)>> = case.get(3).and_then(Value::as_array).map(|list| {
                list.iter()
                    .map(|one| (one[0].as_str().unwrap().to_string(), one[1].as_bool().unwrap()))
                    .collect()
            });
            let against = site::Against { screens: screens.as_deref(), components: components.as_deref() };
            (case[0].to_string(), sentence(site::checked(&case[0], against)), case[2].clone())
        })
        .collect();
    held("sites", came);
}

#[test]
fn an_address_is_the_page_whose_route_it_fits_fixed_routes_first_case_for_case() {
    let table = table();
    let came = cases(&table, "routes")
        .iter()
        .map(|case| {
            let pages: Vec<site::Page> = case[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|one| site::Page {
                    route: one["route"].as_str().unwrap().to_string(),
                    screen: one["screen"].as_str().unwrap_or_default().to_string(),
                    wiki: one["wiki"].as_str().map(str::to_string),
                    ..site::Page::default()
                })
                .collect();
            let found = site::matched(&pages, case[1].as_str().unwrap())
                .map_or(Value::Null, |(page, param)| json!({ "route": page.route, "param": param }));
            (case.to_string(), found, case[2].clone())
        })
        .collect();
    held("routes", came);
}

#[test]
fn what_a_node_or_a_page_draws_of_a_table_is_kept_or_refused_case_for_case() {
    let table = table();
    let came = cases(&table, "data")
        .iter()
        .map(|case| {
            let checked = bound::data_checked(
                case[0].as_str().unwrap(),
                case[1].as_str().unwrap(),
                &case[2],
                case[3].as_bool().unwrap(),
            );
            (case.to_string(), sentence(checked), case[4].clone())
        })
        .collect();
    held("data", came);
}

fn data_of(value: &Value) -> bound::Data {
    bound::data_checked("", "data", value, true).expect("the case's data checks")
}

fn records(value: &Value) -> Vec<Map<String, Value>> {
    value.as_array().unwrap().iter().map(|one| one.as_object().unwrap().clone()).collect()
}

#[test]
fn a_record_fills_the_fields_text_names_and_the_records_drawn_are_filtered_sorted_and_cut_case_for_case() {
    let table = table();
    let mut came: Vec<(String, Value, Value)> = cases(&table, "fills")
        .iter()
        .map(|case| {
            let filled = bound::fill(case[0].as_str().unwrap(), case[1].as_object());
            (case.to_string(), Value::String(filled), case[2].clone())
        })
        .collect();
    came.extend(cases(&table, "chosen").iter().map(|case| {
        let all = records(&case[1]);
        let slugs: Vec<Value> =
            bound::chosen(&data_of(&case[0]), &all).iter().map(|one| one["slug"].clone()).collect();
        (case.to_string(), Value::Array(slugs), case[2].clone())
    }));
    came.extend(cases(&table, "picked").iter().map(|case| {
        let all = records(&case[1]);
        let picked = bound::picked(&data_of(&case[0]), &all, case[2].as_str()).map(|one| one["slug"].clone());
        (case.to_string(), picked.unwrap_or(Value::Null), case[3].clone())
    }));
    held("bindings", came);
}

#[test]
fn what_is_sent_for_a_field_is_refused_in_a_sentence_naming_it_case_for_case() {
    let table = table();
    let came = cases(&table, "fields")
        .iter()
        .map(|case| {
            let field = forms::Field::of(&case[0]).expect("the case's node is a field");
            let why = forms::wrong(&field, case[1].as_str());
            (case.to_string(), why.map_or(Value::Null, Value::String), case[2].clone())
        })
        .collect();
    held("fields", came);
}

#[test]
fn the_daemons_renderer_draws_what_the_clients_does_case_for_case() {
    let table = table();
    let tokens = serde_json::to_string(&table["tokens"]).unwrap();
    let came = cases(&table, "drawn")
        .iter()
        .map(|case| {
            let components: Vec<(String, String)> = case[1]
                .as_object()
                .unwrap()
                .iter()
                .map(|(name, value)| (name.clone(), value.to_string()))
                .collect();
            let library = render::Library::of(Some(&tokens), &components);
            let drawn = render::draw(&case[0], &Map::new(), &library, render::Context::default());
            (case[0].to_string(), json!({ "html": drawn.html, "css": drawn.css }), case[2].clone())
        })
        .collect();
    held("drawn", came);
}

#[test]
fn the_tokens_are_the_same_variables_the_clients_renderer_writes() {
    let table = table();
    let read = tokens::checked(&table["tokens"]).expect("the tokens check");
    assert_eq!(
        render::tokens_css(&read),
        table["tokensCss"].as_str().expect("the table says the tokens' CSS")
    );
}

#[test]
fn what_a_form_sends_is_made_a_record_of_its_fields() {
    let node = json!({ "id": "f", "kind": "form", "props": { "name": "c" }, "children": [
        { "id": "e", "kind": "input", "props": { "name": "email" } },
        { "id": "n", "kind": "input", "props": { "name": "seats", "type": "number" } },
        { "id": "g", "kind": "checkbox", "props": { "name": "agree" } },
        { "id": "s", "kind": "submit" }
    ] });
    let mut fields = Vec::new();
    forms::fields_in(&node, &mut fields);
    let sent: Map<String, Value> = [("email", "ada@example.com"), ("seats", " 3 "), ("other", "x")]
        .iter()
        .map(|(k, v)| (k.to_string(), json!(v)))
        .collect();
    let made = forms::record_of(&fields, &sent);
    assert_eq!(Value::Object(made), json!({ "email": "ada@example.com", "seats": 3.0, "agree": false }));
}

#[test]
fn a_published_page_starts_from_the_reset_the_canvas_draws_with() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../ui/src/designrender.ts");
    let source = std::fs::read_to_string(path).expect("the client's renderer is in its sources");
    let start = source.find("export const RESET = `").expect("the client's renderer says its reset") + 22;
    let end = start + source[start..].find("`;").expect("the reset ends");
    assert_eq!(design::publish::RESET, &source[start..end]);
}
