//! A package written by hand, for a product there is not, added from the
//! command line: what it brings is listed, applied and done, a behaviour
//! it brings found by its name and the text beside it by its version, and
//! what it brought gone once it is removed.
#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;

#[tokio::test(flavor = "multi_thread")]
async fn a_package_that_brings_blueprints_is_added_listed_and_applied_from_the_command_line() {
    // A package for a product there is not, which runs no program.
    let rig = crate::Rig::signed_in().await;
    let folder = rig.dir.join("reach");
    std::fs::create_dir_all(&folder).unwrap();
    let manifest = "\
extension: reach
title: Reach
blueprints:
  open: |
    blueprint: reach/open
    params:
      door: 9
    steps:
      knock: { do: noop }
    outputs:
      door: ${ params.door }
";
    std::fs::write(folder.join("extension.yaml"), manifest).unwrap();
    let cli = brand::CLI;

    let added = rig.run(&["extension", "add", folder.to_str().unwrap()]).await.ok();
    assert_eq!(added, format!("`reach` is installed\nit brings `reach/open`: `{cli} apply reach/open`\n"));
    let listed = rig.run(&["extension", "list"]).await.ok();
    assert_eq!(
        listed, "reach  Reach  ready  reach/open\n",
        "what it brings, and that nothing it needs is missing"
    );

    let applied = rig.run(&["apply", "reach/open", "--param", "door=3"]).await.ok();
    assert!(applied.ends_with("outputs: {\"door\":3}\n"), "{applied}");

    let removed = rig.run(&["extension", "remove", "reach"]).await.ok();
    assert!(removed.starts_with("`reach` is removed"), "{removed}");
    let gone = rig.run(&["apply", "reach/open", "--key", "again"]).await;
    assert_eq!(gone.code, 1, "{}", gone.out);
    assert!(gone.err.contains("there is no blueprint called `reach/open`"), "{}", gone.err);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_package_that_brings_a_behaviour_is_added_and_applied_by_its_name_and_its_text_by_its_version() {
    // A package for a product there is not, whose behaviour stands in for
    // the blueprint it brings too.
    let rig = crate::Rig::signed_in().await;
    let folder = rig.dir.join("reach");
    std::fs::create_dir_all(folder.join("behaviours")).unwrap();
    let manifest = "\
extension: reach
title: Reach
behaviours:
  open: behaviours/open.js
blueprints:
  open: |
    blueprint: reach/open
    version: 1
    steps:
      knock: { do: noop }
    outputs:
      came: text
";
    let script = "\
var meta = { name: \"reach/open\", version: \"2\", takes: [{ name: \"door\", kind: \"number\", default: 9 }], ends: [\"done\"] };
function next(view) { return { end: \"done\", said: { came: \"behaviour\", door: view.about.door } }; }
";
    std::fs::write(folder.join("extension.yaml"), manifest).unwrap();
    std::fs::write(folder.join("behaviours/open.js"), script).unwrap();
    let cli = brand::CLI;

    let added = rig.run(&["extension", "add", folder.to_str().unwrap()]).await.ok();
    assert_eq!(added, format!("`reach` is installed\nit brings `reach/open`: `{cli} apply reach/open`\n"));
    let applied = rig.run(&["apply", "reach/open", "--param", "door=3"]).await.ok();
    assert!(applied.ends_with("outputs: {\"came\":\"behaviour\",\"door\":3}\n"), "{applied}");
    let text = rig.run(&["apply", "reach/open@1", "--key", "text"]).await.ok();
    assert!(text.ends_with("outputs: {\"came\":\"text\"}\n"), "the text is reached by its version: {text}");

    // A behaviour that does not load refuses the package, and nothing is installed.
    std::fs::write(
        folder.join("behaviours/open.js"),
        script.replace("\"2\"", "\"3\"").replace("function", "func"),
    )
    .unwrap();
    let refused = rig.run(&["extension", "add", folder.to_str().unwrap()]).await;
    assert_eq!(refused.code, 1, "{}", refused.out);
    assert!(refused.err.contains("the package's behaviour `reach/open` does not load"), "{}", refused.err);
    let again = rig.run(&["apply", "reach/open", "--key", "again"]).await.ok();
    assert!(again.contains("\"came\":\"behaviour\""), "the package installed before is as it was: {again}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_package_that_brings_actions_says_which_and_a_blueprint_does_them_from_the_command_line() {
    // A package for a product there is not, whose program is a script.
    let rig = crate::Rig::signed_in().await;
    let folder = rig.dir.join("reach");
    std::fs::create_dir_all(&folder).unwrap();
    let program = folder.join("reach-program");
    std::fs::write(&program, "#!/bin/sh\necho \"knocked $2 times on door $1\"\n").unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
    let manifest = format!(
        "\
extension: reach
title: Reach
program: {}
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
  open: |
    blueprint: reach/open
    permissions: [extensions:reach]
    steps:
      knock: {{ do: reach.knock, with: {{ door: 9 }} }}
    outputs:
      heard: ${{ steps.knock.out.heard }}
",
        program.display()
    );
    std::fs::write(folder.join("extension.yaml"), manifest).unwrap();
    let cli = brand::CLI;

    let added = rig.run(&["extension", "add", folder.to_str().unwrap()]).await.ok();
    assert_eq!(
        added,
        format!(
            "`reach` is installed\nit brings actions for a blueprint to `do`: reach.knock (`{cli} actions \
             reach.knock`)\nit brings `reach/open`: `{cli} apply reach/open`\n"
        )
    );
    let listed = rig.run(&["extension", "list"]).await.ok();
    assert_eq!(
        listed,
        format!(
            "reach  Reach  ready  reach/open\nactions they bring, for a blueprint to `do` (`{cli} actions \
             <name>` says more):\n  reach.knock  door, [times] -> heard  Knock on a door.\n"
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

    // Removed, a blueprint that does one is told what is missing.
    rig.run(&["extension", "remove", "reach"]).await.ok();
    let source = rig.dir.join("knock.bp");
    std::fs::write(&source, "blueprint: knock\nsteps:\n  it: { do: reach.knock, with: { door: 1 } }\n")
        .unwrap();
    let gone = rig.run(&["apply", source.to_str().unwrap()]).await;
    assert_eq!(gone.code, 1, "{}", gone.out);
    assert!(gone.err.contains("there is no action called `reach.knock`"), "{}", gone.err);
}
