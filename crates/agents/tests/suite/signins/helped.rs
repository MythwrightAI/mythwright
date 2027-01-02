//! A program that does not take a key from its environment alone: its package
//! says, where the turn was handed one (`turn.signin`), an argument that names
//! a helper which prints the variable the key is in. The key itself is in no
//! argument, and nowhere else it was not before.

use super::{MANIFEST, Pool, SIGNIN};
use crate::ada;
use crate::goesby::{behind_a_wall, handed_a_key, holding, may, theirs_say};
use crate::homes::does;
use serde_json::json;

/// What the package says of it, among the arguments of a turn.
const HELPED: &str = r#"    - when: ${ turn.signin == "key" }
      args: ["--settings", '{"helper":"printenv STANDIN_KEY"}']
"#;

/// `manifest` with that said just before how a conversation is carried on.
fn helped(manifest: &str) -> String {
    let before = "    - when: ${ turn.session != null }\n      args:";
    assert_eq!(manifest.matches(before).count(), 1, "the manifest says it once");
    manifest.replace(before, &format!("{HELPED}{before}"))
}

#[tokio::test]
async fn a_turn_handed_a_key_is_started_with_the_helper_and_the_key_is_in_no_argument_and_nothing_kept() {
    let pool = Pool::on(&helped(&MANIFEST.replace("SIGNIN", SIGNIN))).await;
    let account = pool.rig.dir.join("account-1");
    std::fs::create_dir_all(&account).unwrap();
    let key = "key-that-is-paid-for";
    pool.holds("paid", "key", key, 1).await;
    pool.holds("plan", "token", "token-of-plan", 1).await;
    pool.holds("account", "folder", &account.to_string_lossy(), 1).await;

    for (agent, draws, args) in [
        ("one", &["paid"][..], r#"run --settings {"helper":"printenv STANDIN_KEY"}"#),
        // Handed anything else, or nothing, it is started as it was.
        ("two", &["plan"], "run"),
        ("three", &["account"], "run"),
        ("four", &[], "run"),
    ] {
        pool.agent(agent, draws).await;
        assert_eq!(pool.does(agent, "work").await.error, None, "{agent}");
        assert_eq!(pool.starts().pop().unwrap()[4], args, "{agent}, which draws {draws:?}");
    }

    // The key is where it was: in the one variable, whatever its program
    // then says of it.
    let said = pool.does("one", "repeat it").await;
    assert_eq!((said.error, said.reply.as_str()), (None, "what I hold is [the sign-in `paid`]"));
    let failed = pool.does("one", "spill it").await;
    assert_eq!(failed.error.as_deref(), Some("rejected: [the sign-in `paid`]"));
    let handed: Vec<Vec<String>> = pool.starts().into_iter().filter(|start| start[0] == key).collect();
    assert_eq!(handed.len(), 3, "each turn of the agent that draws it");
    assert!(handed.iter().all(|start| !start[1..].join("|").contains(key)), "{handed:?}");
    let events = serde_json::to_string(&pool.rig.events("**").await).unwrap();
    let turns = serde_json::to_string(&pool.rig.agents.turns("one", 10).await.unwrap()).unwrap();
    assert!(!events.contains(key) && !turns.contains(key));
    let mut written = holding(&pool.rig.dir, key);
    written.retain(|at| !at.starts_with(&pool.here));
    assert!(written.is_empty(), "but for what the stand-in itself wrote down: {written:?}");
}

/// A program that signs in by its helper alone, run by its shell, and says
/// what it signed in with and how many files or texts of settings it was handed.
const SIGNS_IN: &str = r#"#!/bin/sh
if [ "$1" != --about ]; then
    printf '{"models":[{"key":"quick"}]}\n'
    exit 0
fi
cat > /dev/null
helper=
handed=0
while [ $# -gt 0 ]; do
    if [ "$1" = --settings ]; then
        handed=$((handed + 1))
        helper=$(printf '%s' "$2" | sed -n 's/.*"helper":"\([^"]*\)".*/\1/p')
    fi
    shift
done
if [ -z "$helper" ]; then
    printf '{"text":"Not signed in"}\n'
    exit 0
fi
printf '{"text":"signed in with %s, handed settings %s time"}\n' "$(sh -c "$helper")" "$handed"
"#;

#[tokio::test]
async fn behind_a_real_wall_a_program_that_runs_the_helper_by_its_shell_gets_the_key_on_every_mode() {
    let Some(walled) = behind_a_wall().await else { return };
    let program = walled.here.join("signs-in");
    crate::program(&program, SIGNS_IN);
    let manifest = helped(crate::goesby::MANIFEST).replace("PROGRAM", &program.to_string_lossy());
    walled.rig.agents.add_extension(&manifest, &ada()).await.unwrap();
    // A helper of the person's own never goes along beside it.
    theirs_say(&walled, &json!({ "helper": "/somewhere/else", "env": { "SERVICE_PLACE": "eu" } }));
    handed_a_key(&walled).await;

    for mode in ["read", "edit", "full"] {
        may(&walled, mode).await;
        let turn = does(&walled, None, "sign in").await.unwrap();
        assert_eq!(turn.error, None, "{mode}");
        // The name stands where the program said the key, whole.
        assert_eq!(turn.reply, "signed in with [the sign-in `a-key`], handed settings 1 time", "{mode}");
    }
    let key = "sk-a-value-of-the-factorys";
    let events = serde_json::to_string(&walled.rig.events("**").await).unwrap();
    assert!(!events.contains(key));
    assert!(holding(&walled.rig.dir, key).is_empty(), "{:?}", holding(&walled.rig.dir, key));
}
