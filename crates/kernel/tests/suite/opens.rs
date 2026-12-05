//! What a principal opens (decision 0008): every project, or those it was given, the factory's own place opened by
//! everybody; what two open together; and a principal kept from before membership read as opening every one.

use std::collections::BTreeSet;

use kernel::{Opens, Principal};

fn only(projects: &[&str], workspaces: &[&str]) -> Opens {
    Opens::Only {
        projects: projects.iter().map(|one| one.to_string()).collect(),
        workspaces: workspaces.iter().map(|one| one.to_string()).collect(),
    }
}

#[test]
fn a_principal_opens_every_project_or_only_those_it_was_given_and_everybody_the_factorys_own_place() {
    let cases: &[(Opens, &str, bool)] = &[
        (Opens::Every, "shop", true),
        (only(&["shop"], &[]), "shop", true),
        (only(&["shop"], &[]), "yard", false),
        (Opens::nothing(), "shop", false),
        (Opens::nothing(), "@", true),
        (Opens::project("yard"), "yard", true),
        (Opens::project("yard"), "shop", false),
    ];
    for (opens, project, meant) in cases {
        assert_eq!(opens.project_opened(project), *meant, "{opens:?} of {project}");
    }
    assert!(only(&[], &["home"]).workspace_opened("home") && !only(&[], &["home"]).workspace_opened("lab"));
    assert!(Opens::Every.workspace_opened("lab"));
}

#[test]
fn what_two_open_together_is_what_both_open() {
    let cases: &[(Opens, Opens, Opens)] = &[
        (Opens::Every, Opens::Every, Opens::Every),
        (Opens::Every, only(&["shop"], &["home"]), only(&["shop"], &["home"])),
        (only(&["shop", "yard"], &["home"]), Opens::Every, only(&["shop", "yard"], &["home"])),
        (
            only(&["shop", "yard"], &["home", "lab"]),
            only(&["yard", "pier"], &["lab"]),
            only(&["yard"], &["lab"]),
        ),
    ];
    for (one, other, meant) in cases {
        assert_eq!(&one.and(other), meant, "{one:?} and {other:?}");
    }
}

#[test]
fn a_principal_kept_from_before_membership_is_read_as_opening_every_project_and_one_kept_since_as_it_was() {
    let before = serde_json::json!({ "kind": "user", "id": "ada", "name": "Ada", "scopes": ["*"] });
    let read: Principal = serde_json::from_value(before).unwrap();
    assert!(read.opens.every());
    let mut given = read.clone();
    given.opens = Opens::Only { projects: BTreeSet::from(["shop".to_string()]), workspaces: BTreeSet::new() };
    let again: Principal = serde_json::from_value(serde_json::to_value(&given).unwrap()).unwrap();
    assert_eq!(again.opens, given.opens);
    assert!(again.opens("shop") && !again.opens("yard"));
}
