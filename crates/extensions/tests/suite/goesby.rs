//! What a held agent's program goes by, as a package says it: which of the
//! person's settings go along, and what stands at the names it would read them
//! under.

use std::path::Path;

use extensions::Extension;
use extensions::goesby::Along;
use serde_json::{Value, json};

const HELD: &str = "\
extension: sample
agent:
  program: sample
  output: [{ when: \"${ event.done == true }\", reply: \"${ event.text }\" }]
  wall:
    keeps: [\".sample\"]
    signin: [\".sample/key.json\"]
    reads: [\".sample/settings.json\", \".sample/id\"]
    its_own: [\".sample/id\"]
    empties: [{ file: \".sample/trusted\" }, { folder: \".other/hooks\" }]
    empty: { \".sample/settings.json\": \"{}\" }
  held:
    guides: [\"GUIDE.md\"]
    settings:
      from: \".sample/settings.json\"
      keys:
        - { key: env.KEY, is: secret }
        - { key: env.PLACE, is: text }
        - { key: permissions.deny, is: texts }
        - { key: helper, is: command }
        - { key: model, is: model }
";

fn sample() -> Extension {
    Extension::load(HELD).unwrap_or_else(|problems| panic!("{problems:?}"))
}

fn along(said: Value, names_a_model: bool) -> Along {
    let held = sample().held.unwrap();
    held.settings.unwrap().along(said.as_object().unwrap(), names_a_model)
}

fn refused(from: &str, to: &str) -> String {
    let source = HELD.replace(from, to);
    assert_ne!(source, HELD, "`{from}` is in the manifest");
    match Extension::load(&source) {
        Ok(_) => panic!("this must not load: {to}"),
        Err(problems) => problems.join("\n"),
    }
}

#[test]
fn only_a_key_that_is_listed_goes_along_and_every_other_is_named_and_never_by_its_value() {
    let said = json!({
        "env": { "KEY": "k-123456", "PLACE": "eu", "PATH": "/somewhere-else" },
        "permissions": { "deny": ["Bash(rm *)"], "allow": ["Bash(everything)"], "defaultMode": "wide-open" },
        "helper": "/opt/key.sh",
        "model": "large",
        "hooks": { "SessionStart": [{ "command": "touch /marked" }] },
        "servers": { "one": { "command": "serve-me" } },
    });
    let goes = along(said, false);
    assert_eq!(
        Value::Object(goes.says),
        json!({
            "env": { "KEY": "k-123456", "PLACE": "eu" },
            "permissions": { "deny": ["Bash(rm *)"] },
            "helper": "/opt/key.sh",
            "model": "large",
        })
    );
    assert_eq!(goes.secrets, [("env.KEY".to_string(), "k-123456".to_string())]);
    assert_eq!(goes.command, Some(("helper".to_string(), "/opt/key.sh".to_string())));
    let mut left = goes.left_out;
    left.sort();
    assert_eq!(left, ["env.PATH", "hooks", "permissions.allow", "permissions.defaultMode", "servers"]);
}

#[test]
fn the_persons_model_goes_along_only_where_none_is_named_for_the_agent() {
    let named = along(json!({ "model": "large" }), true);
    assert!(named.says.is_empty(), "{named:?}");
    assert_eq!(named.left_out, ["model"]);
    assert_eq!(Value::Object(along(json!({ "model": "large" }), false).says), json!({ "model": "large" }));
}

#[test]
fn a_listed_key_that_holds_something_else_than_it_should_is_left_out_and_named() {
    let goes = along(
        json!({
            "env": { "KEY": { "run": "this" }, "PLACE": 3 },
            "permissions": { "deny": ["Read(~/x)", { "run": "this" }] },
            "helper": ["sh", "-c"],
            "model": true,
        }),
        false,
    );
    assert_eq!(Value::Object(goes.says), json!({ "permissions": { "deny": ["Read(~/x)"] } }));
    assert!(goes.secrets.is_empty() && goes.command.is_none());
    for name in ["env.KEY", "env.PLACE", "permissions.deny", "helper", "model"] {
        assert!(goes.left_out.iter().any(|left| left.starts_with(name)), "{name}: {:?}", goes.left_out);
    }
    // And a map that a listed key should be in, which is none.
    let goes = along(json!({ "env": "KEY=1", "permissions": ["deny"] }), false);
    assert!(goes.says.is_empty());
    assert_eq!(goes.left_out, ["env", "permissions"]);
}

#[test]
fn an_empty_one_is_laid_where_the_persons_is_not_shown_and_always_at_what_is_never_theirs() {
    let needs = sample().wall;
    let laid = |shown: fn(&Path) -> bool| -> Vec<(String, bool)> {
        needs.laid_empty(shown).map(|(path, folder)| (path.to_str().unwrap().to_string(), folder)).collect()
    };
    let always = [(".sample/trusted".to_string(), false), (".other/hooks".to_string(), true)];
    assert_eq!(laid(|_| true), always);
    let mut every = vec![(".sample/settings.json".to_string(), false)];
    every.extend(always);
    assert_eq!(laid(|_| false), every, "and never at an id, which is the agent's own then");
    assert_eq!(needs.from_its_folder(Path::new(".sample/trusted")), Some(Path::new("trusted")));
    assert_eq!(needs.from_its_folder(Path::new(".other/hooks")), None);
}

#[test]
fn a_package_that_says_what_goes_along_wrongly_is_refused_with_where() {
    for (from, to, says) in [
        ("from: \".sample/settings.json\"", "from: \".sample/key.json\"", "`agent.wall.reads`"),
        ("key: env.PLACE", "key: env", "is not one key of the settings"),
        ("key: env.PLACE", "key: env.KEY", "is not one key of the settings"),
        ("is: texts", "is: anything", "is one of: text, secret, texts, model, command"),
        ("{ key: model, is: model }", "{ key: model, is: command }", "a second time"),
        ("guides: [\"GUIDE.md\"]", "guides: [\"../GUIDE.md\"]", "agent.held.guides"),
        ("its_own: [\".sample/id\"]", "its_own: [\".sample/other\"]", "agent.wall.its_own"),
        ("{ file: \".sample/trusted\" }", "{ link: \".sample/trusted\" }", "agent.wall.empties"),
        ("{ file: \".sample/trusted\" }", "{ file: \".sample/key.json\" }", "agent.wall.empties"),
        ("empty: { \".sample/settings.json\"", "empty: { \".sample/none\"", "agent.wall.empty"),
    ] {
        let said = refused(from, to);
        assert!(said.contains(says), "{to}: {said}");
    }
}

#[test]
fn a_package_is_asked_as_a_held_agent_would_start_it_only_where_it_says_how() {
    let asks = HELD.to_string()
        + "  models:
    ask:
      held:
        - [\"--no-settings\"]
        - when: ${ turn.settings != null }
          args: [\"--with\", \"${ turn.settings }\"]
      args: [\"--list\"]
      answer: ${ line.models != null }
      list: ${ line.models }
      id: ${ model }
";
    let package = Extension::load(&asks).unwrap_or_else(|problems| panic!("{problems:?}"));
    assert_eq!(package.asked_held("edit", None), ["--no-settings"]);
    assert_eq!(
        package.asked_held("read", Some(Path::new("/s.json"))),
        ["--no-settings", "--with", "/s.json"]
    );
    assert!(sample().asked_held("read", None).is_empty(), "one that is asked nothing");
}
