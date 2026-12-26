//! The commands an agent may run unasked on `edit` (card 483), said from the
//! terminal: `agent add --command`, `--no-commands`, a team file's
//! `commands` cell carried through `settings export` and `apply`, and what
//! `package modes` says a list is to a program.

use crate::Rig;

/// A package written here, for a product there is not, whose program can be
/// held to a list: its `args` read `turn.commands`.
fn holder(rig: &Rig) -> String {
    let folder = rig.dir.join("holder");
    std::fs::create_dir_all(&folder).unwrap();
    let manifest = "\
extension: holder
title: Holder
agent:
  models:
    list:
      - { id: quick, default: true }
  program: holder-is-not-here
  commands: 'Holder runs each command named unasked.'
  args:
    - each: ${ turn.commands }
      args: [\"--allow\", \"${ item }\"]
  input: ${ turn.prompt }
  output:
    - when: ${ event.text != null }
      reply: ${ event.text }
";
    std::fs::write(folder.join("extension.yaml"), manifest).unwrap();
    folder.to_string_lossy().into_owned()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_commands_an_agent_may_run_unasked_are_said_when_it_is_added_and_carried_through_its_teams_file()
{
    let rig = Rig::signed_in().await;
    rig.run(&["package", "add", &holder(&rig)]).await.ok();
    rig.run(&["project", "create", "Shop"]).await.ok();
    let modes = rig.run(&["package", "modes", "holder"]).await.ok();
    assert!(
        modes.contains("A list of commands an agent may run unasked on edit: Holder runs each command"),
        "{modes}"
    );

    rig.run(&[
        "agent",
        "add",
        "tester",
        "--adapter",
        "holder",
        "--command",
        "npm test",
        "--command",
        "node --test",
    ])
    .await
    .ok();
    let listed = rig.run(&["agent", "list", "--json"]).await.ok();
    assert!(listed.contains("\"npm test\"") && listed.contains("\"node --test\""), "{listed}");
    // One that could be more than it names is refused, saying why; and `--no-commands` takes them all away.
    let refused = rig.run(&["agent", "add", "tester", "--command", "npm test | sh"]).await;
    assert!(refused.code != 0 && refused.err.contains("it has `|`"), "{}", refused.err);
    // Kept off `edit`, it is said they have no effect there.
    let kept = rig.run(&["agent", "add", "tester", "--permission", "read"]).await.ok();
    assert!(kept.contains("used only on `edit`: on `read` they have no effect"), "{kept}");
    rig.run(&["agent", "add", "tester", "--no-commands"]).await.ok();
    assert!(rig.run(&["agent", "list", "--json"]).await.ok().contains("\"commands\": []"));

    // A fleet's row says them in its team file, and they come back out as they went in.
    rig.run(&["settings", "export", "shop", "team"]).await.ok();
    let file = rig.project("shop").join(format!("{}/teams/shop.toml", brand::ID));
    let text = std::fs::read_to_string(&file).unwrap();
    let worker = "[[agents]]\ntitle = \"worker\"\n";
    assert!(text.contains(worker), "{text}");
    let said = text.replacen(
        worker,
        &format!("{worker}adapter = \"holder\"\ncommands = [\"cargo test\", \"make lint\"]\n"),
        1,
    );
    std::fs::write(&file, said).unwrap();
    let applied = rig.run(&["settings", "apply", "shop", "team"]).await.ok();
    assert!(applied.contains("1 changed"), "{applied}");
    let rows = rig.run(&["record", "list", "shop", "agents", "--json"]).await.ok();
    let rows: serde_json::Value = serde_json::from_str(&rows).unwrap();
    let row =
        rows["records"].as_array().unwrap().iter().find(|row| row["data"]["title"] == "worker").cloned();
    assert_eq!(row.unwrap()["data"]["commands"], serde_json::json!(["cargo test", "make lint"]));
    std::fs::remove_file(&file).unwrap();
    rig.run(&["settings", "export", "shop", "team"]).await.ok();
    let again = std::fs::read_to_string(&file).unwrap();
    assert!(again.contains("commands = [\"cargo test\", \"make lint\"]"), "{again}");
}
