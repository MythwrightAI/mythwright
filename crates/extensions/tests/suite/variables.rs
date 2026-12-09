//! What a package's program may take of the environment of whoever runs
//! the daemon (`variables`, card 1188): read from its manifest, listed
//! where the package is, and refused, each in a sentence, where a name
//! could name no variable or is one the application sets itself.

use extensions::Extension;
use serde_json::json;

/// A package for a product there is not, whose actions' program may take `variables`.
fn manifest(variables: &str) -> String {
    format!(
        "
extension: reach
title: Reach
program: reach
variables: {variables}
actions:
  knock:
    description: Knock on the door.
    args: [\"knock\"]
"
    )
}

#[test]
fn the_variables_a_manifest_declares_are_read_and_listed_with_the_package() {
    let extension = Extension::load(&manifest("[REACH_TOKEN, reach_host, _REACH2]")).unwrap();
    assert_eq!(extension.variables, ["REACH_TOKEN", "reach_host", "_REACH2"]);
    assert_eq!(extension.listed()["variables"], json!(["REACH_TOKEN", "reach_host", "_REACH2"]));

    // Said of none, the program takes nothing of it.
    let none = Extension::load(&manifest("[]")).unwrap();
    assert!(none.variables.is_empty());
    let unsaid = Extension::load(&manifest("[]").replace("variables: []\n", "")).unwrap();
    assert_eq!(unsaid.listed()["variables"], json!([]));
}

#[test]
fn a_variable_that_names_nothing_or_the_applications_own_or_twice_is_refused_in_a_sentence() {
    let own = brand::env_var("TOKEN");
    let cases = [
        ("[REACH TOKEN]", "lists `REACH TOKEN`, which is not a variable's name"),
        ("[2REACH]", "lists `2REACH`, which is not a variable's name"),
        ("[\"REACH=1\"]", "lists `REACH=1`, which is not a variable's name"),
        ("[\"\"]", "lists ``, which is not a variable's name"),
        (&format!("[{}]", hosting::ADDRESS_ENV), "which the application sets itself"),
        (&format!("[{}]", hosting::PROGRAM_ENV), "which the application sets itself"),
        (&format!("[{}]", hosting::PROFILE_ENV), "which the application sets itself"),
        (&format!("[{}]", hosting::ENVIRONMENT_ENV), "which the application sets itself"),
        (&format!("[{own}]"), "which the application sets itself"),
        ("[REACH_TOKEN, reach_token]", "lists `reach_token` twice"),
        ("REACH_TOKEN", "must be a list of the variables its program may take"),
        ("[{ name: REACH }]", "which is not a variable's name"),
    ];
    for (said, why) in cases {
        let problems = Extension::load(&manifest(said)).err().unwrap_or_else(|| panic!("{said} was taken"));
        assert_eq!(problems.len(), 1, "{said}: {problems:#?}");
        assert!(
            problems[0].starts_with("`variables` ") && problems[0].contains(why),
            "{said}: {problems:#?}"
        );
    }
}
