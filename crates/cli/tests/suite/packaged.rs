//! A package written by hand, for a product there is not, added from the
//! command line: what it brings is listed, applied and done, a behaviour
//! it brings found by its name, what its program reads from the person's
//! environment said, what a package from before still says of
//! behaviours passed over, and what it brought gone once it is removed.
#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_package_from_before_that_brings_blueprints_is_added_saying_they_are_passed_over_and_none_is_run() {
    // A package for a product there is not, as a package was written when
    // it brought behaviours.
    let rig = crate::Rig::signed_in().await;
    let folder = rig.dir.join("reach");
    std::fs::create_dir_all(&folder).unwrap();
    let manifest = "\
extension: reach
title: Reach
blueprints:
  open: |
    blueprint: reach/open
    steps:
      knock: { do: noop }
";
    std::fs::write(folder.join("extension.yaml"), manifest).unwrap();

    let added = rig.run(&["package", "add", folder.to_str().unwrap()]).await.ok();
    assert_eq!(
        added,
        "`reach` is installed\nnote: its manifest still says texts of 0.1.0's blueprints, which are no longer run \
         and are passed over: reach/open\n"
    );
    let listed = rig.run(&["package", "list"]).await.ok();
    let came = format!("from the folder {}", folder.display());
    assert_eq!(
        listed,
        format!("reach  Reach  ready    {came}\n"),
        "it brings nothing to run, and says where it came from"
    );
    let gone = rig.run(&["apply", "reach/open"]).await;
    assert_eq!(gone.code, 1, "{}", gone.out);
    assert!(gone.err.contains("there is no blueprint called `reach/open`"), "{}", gone.err);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_package_that_brings_a_behaviour_is_added_and_applied_by_its_name() {
    // A package for a product there is not, which brings one behaviour.
    let rig = crate::Rig::signed_in().await;
    let folder = rig.dir.join("reach");
    std::fs::create_dir_all(folder.join("blueprints")).unwrap();
    let manifest = "\
extension: reach
title: Reach
blueprints:
  open: blueprints/open.js
";
    let script = "\
var meta = { name: \"reach/open\", version: \"2\", takes: [{ name: \"door\", kind: \"number\", default: 9 }], ends: [\"done\"] };
function next(view) { return { end: \"done\", said: { came: \"blueprint\", door: view.about.door } }; }
";
    std::fs::write(folder.join("extension.yaml"), manifest).unwrap();
    std::fs::write(folder.join("blueprints/open.js"), script).unwrap();
    let cli = brand::CLI;

    let added = rig.run(&["package", "add", folder.to_str().unwrap()]).await.ok();
    assert_eq!(added, format!("`reach` is installed\nit brings `reach/open`: `{cli} apply reach/open`\n"));
    let applied = rig.run(&["apply", "reach/open", "--param", "door=3"]).await.ok();
    assert!(applied.ends_with("outputs: {\"came\":\"blueprint\",\"door\":3}\n"), "{applied}");

    // A behaviour that does not load refuses the package, and nothing is installed.
    std::fs::write(
        folder.join("blueprints/open.js"),
        script.replace("\"2\"", "\"3\"").replace("function", "func"),
    )
    .unwrap();
    let refused = rig.run(&["package", "add", folder.to_str().unwrap()]).await;
    assert_eq!(refused.code, 1, "{}", refused.out);
    assert!(refused.err.contains("the package's blueprint `reach/open` does not load"), "{}", refused.err);
    let again = rig.run(&["apply", "reach/open", "--key", "again"]).await.ok();
    assert!(again.contains("\"came\":\"blueprint\""), "the package installed before is as it was: {again}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_package_that_brings_actions_says_which_and_its_behaviour_does_them_from_the_command_line() {
    // A package for a product there is not, whose program is a script.
    let rig = crate::Rig::signed_in().await;
    let folder = rig.dir.join("reach");
    std::fs::create_dir_all(folder.join("blueprints")).unwrap();
    let program = folder.join("reach-program");
    std::fs::write(&program, "#!/bin/sh\necho \"knocked $2 times on door $1\"\n").unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
    let manifest = format!(
        "\
extension: reach
title: Reach
program: {}
variables: [REACH_TOKEN, REACH_HOST]
actions:
  knock:
    description: Knock on a door.
    with:
      door: {{ type: int, required: true, description: \"Which door.\" }}
      times: {{ type: int, default: 3, description: \"How often.\" }}
    args: [\"${{ with.door }}\", \"${{ with.times }}\"]
    out:
      heard: ${{ trim(answer) }}
blueprints:
  open: blueprints/open.js
",
        program.display()
    );
    let script = "\
var meta = { name: \"reach/open\", does: [\"reach.knock\"], holds: [\"extensions:reach\"], ends: [\"done\"] };
function next(view) {
  var knock = (view.done || []).filter(function (one) { return one.key === \"knock\"; })[0];
  if (!knock || knock.status === \"in hand\") return { do: [{ key: \"knock\", do: \"reach.knock\", with: { door: 9 } }] };
  return { end: \"done\", said: { heard: knock.output.heard } };
}
";
    std::fs::write(folder.join("extension.yaml"), manifest).unwrap();
    std::fs::write(folder.join("blueprints/open.js"), script).unwrap();
    let cli = brand::CLI;

    let added = rig.run(&["package", "add", folder.to_str().unwrap()]).await.ok();
    assert_eq!(
        added,
        format!(
            "`reach` is installed\nit brings actions for a blueprint to decide: reach.knock (`{cli} actions \
             reach.knock`)\nits program reads from your environment: REACH_TOKEN, REACH_HOST, and of it nothing \
             else\nit brings `reach/open`: `{cli} apply reach/open`\n"
        )
    );
    let listed = rig.run(&["package", "list"]).await.ok();
    assert_eq!(
        listed,
        format!(
            "reach  Reach  ready  reach/open  from the folder {}\nactions they bring, for a blueprint to decide (`{cli} actions \
             <name>` says more):\n  reach.knock  door, [times] -> heard  Knock on a door.\n`reach` reads from your \
             environment: REACH_TOKEN, REACH_HOST\n",
            folder.display()
        ),
        "each with what it takes, what may be left out in brackets, and what it gives"
    );

    // Among the device's actions, described as they are.
    let all = rig.run(&["actions"]).await.ok();
    assert!(all.lines().any(|line| line.starts_with("reach.knock") && line.ends_with("Knock on a door.")));
    let one = rig.run(&["actions", "reach.knock"]).await.ok();
    assert!(
        one.starts_with("reach.knock: Knock on a door.\nneeds: extensions:reach\nwith:\n")
            && one.contains("  door   int  required  Which door.")
            && one.contains("  times  int            How often."),
        "{one}"
    );

    let applied = rig.run(&["apply", "reach/open"]).await.ok();
    assert!(applied.ends_with("outputs: {\"heard\":\"knocked 3 times on door 9\"}\n"), "{applied}");

    // Removed, its actions are gone with it.
    rig.run(&["package", "remove", "reach"]).await.ok();
    let all = rig.run(&["actions"]).await.ok();
    assert!(!all.lines().any(|line| line.starts_with("reach.knock")), "{all}");
}
