//! What a package says of its own version and of what it needs (card 298):
//! read and listed, refused where it is not a version or not what is
//! wanted of one, and each need the program or the packages installed do
//! not meet said in a sentence; and several installed together asked of
//! each other as if all were in place.

use extensions::Extension;
use serde_json::json;

fn manifest(more: &str) -> String {
    format!(
        "extension: reach\ntitle: Reach\nprogram: reach\nactions:\n  knock:\n    description: Knock.\n    args: [\"knock\"]\n{more}"
    )
}

#[test]
fn a_packages_version_and_what_it_needs_are_read_and_listed() {
    let read = Extension::load(&manifest(
        "version: 1.2.0\nrequires:\n  version: \">= 0.5\"\n  packages:\n    tracker: \">= 1.0, < 2\"\n    helper: \"*\"\n",
    ))
    .unwrap();
    assert_eq!(read.versioned.version.as_deref(), Some("1.2.0"));
    let listed = read.listed();
    assert_eq!(listed["version"], "1.2.0");
    assert_eq!(
        listed["requires"],
        json!({ "version": ">= 0.5", "packages": { "tracker": ">= 1.0, < 2", "helper": "*" } })
    );
    // One that says neither lists nothing of them.
    let plain = Extension::load(&manifest("")).unwrap().listed();
    assert_eq!((&plain["version"], &plain["requires"]), (&json!(null), &json!(null)));
}

#[test]
fn a_version_or_a_need_that_does_not_read_is_refused_where_it_is_written() {
    let refused = |more: &str| Extension::load(&manifest(more)).err().unwrap().join("\n");
    assert!(refused("version: 1.2\n").contains("`version` must be three numbers"));
    assert!(refused("version: 1.2.x\n").contains("`version` cannot be read: `1.2.x` is not a version"));
    assert!(
        refused("requires:\n  version: \"0.5\"\n")
            .contains("`requires.version` cannot be read: `0.5` says no comparison")
    );
    assert!(refused("requires:\n  packages: [tracker]\n").contains("`requires.packages` must be a mapping"));
    assert!(refused("requires:\n  colour: blue\n").contains("`requires.colour` is not a known field"));
}

#[test]
fn each_need_the_program_or_the_packages_installed_do_not_meet_is_said_in_a_sentence() {
    let read = Extension::load(&manifest(
        "requires:\n  version: \">= 9\"\n  packages:\n    tracker: \">= 1.0\"\n    helper: \">= 2\"\n    other: \"*\"\n    old: \">= 1\"\n",
    ))
    .unwrap();
    let installed = |name: &str| match name {
        "tracker" => Some(Some("1.4.0".to_string())),
        "helper" => Some(Some("1.9.0".to_string())),
        "old" => Some(None),
        _ => None,
    };
    let unmet = read.versioned.unmet("reach", "0.5.0", &installed);
    assert_eq!(unmet.len(), 4, "{unmet:#?}");
    assert!(
        unmet[0].starts_with("`reach` needs ") && unmet[0].contains("at >= 9, and this is 0.5.0"),
        "{}",
        unmet[0]
    );
    assert!(
        unmet
            .iter()
            .any(|one| one.contains("`reach` needs `helper` at >= 2, and `helper` 1.9.0 is installed"))
    );
    assert!(unmet.iter().any(|one| one.contains("the `old` installed says no version")));
    assert!(unmet.iter().any(|one| one.contains("needs the package `other` (*), which is not installed")));
    // Met, nothing is said.
    let met = |name: &str| Some(Some(if name == "helper" { "2.0.0" } else { "1.0.0" }.to_string()));
    let all =
        Extension::load(&manifest("requires:\n  version: \">= 0.5\"\n  packages:\n    helper: \">= 2\"\n"))
            .unwrap();
    assert!(all.versioned.unmet("reach", "0.5.0", &met).is_empty());
}

#[test]
fn a_version_put_in_place_of_a_package_another_needs_is_said_to_break_that_need_unless_it_meets_it() {
    let read = Extension::load(&manifest(
        "requires:\n  packages:\n    tracker: \">= 1.0, < 2\"\n    helper: \"*\"\n",
    ))
    .unwrap();
    let versioned = &read.versioned;
    let said = versioned.broken_by("reach", "tracker", Some("2.0.0")).unwrap();
    assert_eq!(
        said,
        "`tracker` 2.0.0 would not meet what `reach` needs of it, `tracker` at >= 1.0, < 2, which `reach` says \
         in its `requires`: install a version of `tracker` that does, or update or remove `reach` first"
    );
    assert!(
        versioned
            .broken_by("reach", "tracker", None)
            .unwrap()
            .starts_with("a `tracker` that says no version")
    );
    // One that meets it, one it needs at any version, and one it needs nothing of break nothing.
    assert_eq!(versioned.broken_by("reach", "tracker", Some("1.4.0")), None);
    assert_eq!(versioned.broken_by("reach", "helper", None), None);
    assert_eq!(versioned.broken_by("reach", "other", Some("0.1.0")), None);
}

#[test]
fn packages_installed_together_are_asked_of_each_other_as_if_all_were_in_place_and_of_those_left() {
    use extensions::versioned::{Versioned, unmet_together};
    let at = |version: &str, packages: &[(&str, &str)]| Versioned {
        version: Some(version.into()),
        program: None,
        packages: packages.iter().map(|(name, wanted)| (name.to_string(), wanted.to_string())).collect(),
    };
    // The old `tracker` needs `helper` below 2 and the new one needs 2: together the new ones meet each other.
    let (helper, tracker) = (at("2.0.0", &[]), at("2.0.0", &[("helper", ">= 2")]));
    let old = (at("1.0.0", &[]), at("1.0.0", &[("helper", "< 2")]));
    let left = [("helper", &old.0), ("tracker", &old.1)];
    assert!(unmet_together(&[("helper", &helper), ("tracker", &tracker)], "0.5.0", &left).is_empty());
    // Alone, each is held back by the other's copy installed.
    assert_eq!(unmet_together(&[("tracker", &tracker)], "0.5.0", &left).len(), 1);
    assert_eq!(unmet_together(&[("helper", &helper)], "0.5.0", &left).len(), 1);

    // One of the set that does not meet another's need, and one left that the set breaks, are each said.
    let low = at("1.5.0", &[]);
    let reach = at("1.0.0", &[("helper", "< 2")]);
    let left = [("helper", &old.0), ("tracker", &old.1), ("reach", &reach)];
    let said = unmet_together(&[("helper", &helper), ("tracker", &tracker)], "0.5.0", &left);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].starts_with("`helper` 2.0.0 would not meet what `reach` needs of it"), "{said:?}");
    let said = unmet_together(&[("helper", &low), ("tracker", &tracker)], "0.5.0", &left);
    assert_eq!(
        said,
        [
            "`tracker` needs `helper` at >= 2, and the `helper` installed with it is 1.5.0: install versions of the \
          two that meet each other"
        ]
    );
}
