//! A project's library among the pages (card 1474): a link to one read and written as the client reads and writes it,
//! and the libraries a page holds kept and read back.

use kernel::topics::libraries::{Held, LibraryLink, address, chosen, held_in, held_of, kept, library_link};
use serde_json::{Value, json};

/// The table of links to libraries, which the client reads too.
fn cases() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../ui/src/librarylinkcases.json");
    let kept =
        std::fs::read_to_string(path).expect("the table of links to libraries is in the client's sources");
    serde_json::from_str(&kept).expect("the table is a mapping of cases")
}

fn names(said: &Value) -> Vec<&str> {
    said.as_array().unwrap().iter().map(|one| one.as_str().unwrap()).collect()
}

#[test]
fn a_link_to_a_library_names_its_project_and_its_name_where_it_says_one_case_for_case_with_the_client() {
    let table = cases();
    for case in table["links"].as_array().unwrap() {
        let wanted = case[1].as_str().map(|project| LibraryLink {
            project: project.to_string(),
            name: case[2].as_str().map(str::to_string),
        });
        assert_eq!(library_link(case[0].as_str().unwrap()), wanted, "{case}");
    }
}

#[test]
fn a_link_that_names_the_project_alone_leads_to_its_one_library_its_docs_or_the_first_by_name() {
    let table = cases();
    for case in table["chosen"].as_array().unwrap() {
        assert_eq!(chosen(&names(&case[0])), case[1].as_str(), "{case}");
    }
    for case in table["addresses"].as_array().unwrap() {
        let (project, name) = (case[0].as_str().unwrap(), case[1].as_str().unwrap());
        let written = address(project, name, &names(&case[2]));
        assert_eq!(written, case[3].as_str().unwrap(), "{case}");
        let read = library_link(&written).unwrap();
        let led = read.name.as_deref().or_else(|| chosen(&names(&case[2])));
        assert_eq!(led, Some(name), "the address written leads back to it: {case}");
    }
}

#[test]
fn the_libraries_a_page_holds_are_kept_as_json_and_read_back_passing_over_what_does_not_read() {
    let held = vec![
        Held { library: "shop-docs".into(), position: 2.5 },
        Held { library: "till-guides".into(), position: 1.0 },
    ];
    let kept = kept(&held);
    assert_eq!(held_of(Some(&kept)), held);
    let mut said = kept.as_array().unwrap().clone();
    said.extend([json!("not json"), json!({ "library": "", "position": 1 }), json!({ "library": "x-docs" })]);
    said.push(json!({ "library": "y-docs", "position": 4 }));
    let read = held_of(Some(&Value::Array(said)));
    assert_eq!(read.len(), 3, "{read:?}");
    assert_eq!(read[2], Held { library: "y-docs".into(), position: 4.0 });
    assert!(held_of(None).is_empty());
    assert!(held_in(json!({ "title": "A page" }).as_object().unwrap()).is_empty());
}
