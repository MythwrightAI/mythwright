//! Who sees a project's environments (decision 0012, PM12): whoever opens the project and is let in by its page, or
//! manages its environments; of a project they do not open, nobody sees anything, whatever else they are.

use std::collections::BTreeSet;

use environments::members::Looking;
use kernel::{Opens, Principal, PrincipalKind};

fn who(scopes: &[&str], opens: Opens) -> Principal {
    Principal {
        kind: PrincipalKind::User,
        id: "grace".into(),
        name: "Grace".into(),
        scopes: scopes.iter().map(|one| one.to_string()).collect(),
        key: None,
        held_back: Vec::new(),
        opens,
    }
}

#[test]
fn the_environments_of_a_project_are_seen_only_by_whoever_opens_it() {
    let shop = Opens::Only { projects: BTreeSet::from(["shop".to_string()]), workspaces: BTreeSet::new() };
    let page: Vec<String> = Vec::new();
    let cases: &[(&[&str], Opens, &str, bool)] = &[
        (&["projects"], shop.clone(), "shop", true),
        (&["projects"], shop.clone(), "yard", false),
        // Managing environments is no way into a project not opened.
        (&[environments::members::MANAGES], shop.clone(), "yard", false),
        (&[environments::members::MANAGES], Opens::Every, "yard", true),
    ];
    for (scopes, opens, project, meant) in cases {
        let looking = Looking::of(&who(scopes, opens.clone()), project);
        assert_eq!(looking.sees_page(&page), *meant, "{scopes:?} {opens:?} of {project}");
    }
}
