//! `trash restore <id>` from a terminal and said to the factory's bot in a channel (card 1636): one request, made
//! where both doors make it (`catalogue::trash`), refused by the same route in the same words, and a project given
//! back by either.

use crate::Rig;
use crate::fleets::{event_after, now};

/// The project `name` removed whole into the Trash: what it is called there.
async fn removed(rig: &Rig, name: &str) -> String {
    rig.run(&["project", "create", "--bare", name]).await.ok();
    let removed = rig.run(&["project", "remove", name]).await.ok();
    let (_, trashed) = removed.split_once("into the Trash as `").unwrap_or_else(|| panic!("{removed}"));
    trashed.split('`').next().unwrap().to_string()
}

/// Says `words` in #general with `env`: what the bot answered.
async fn said(rig: &Rig, env: &[(&str, String)], words: &str) -> String {
    let mark = now(rig);
    rig.run_with(env, &["post", "general", words]).await.ok();
    let answer = event_after(rig, mark, "channel.message", |event| {
        event.data["author"].as_str().is_some_and(|author| author.starts_with("bot:"))
    })
    .await;
    answer.data["body"].as_str().unwrap().to_string()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_project_is_given_back_by_one_request_from_a_terminal_or_a_channel_and_refused_there_in_the_same_words()
 {
    let rig = Rig::signed_in().await;
    rig.run(&["channel", "create", "general"]).await.ok();
    let (yard, barn) = (removed(&rig, "yard").await, removed(&rig, "barn").await);

    // A key that reads projects and writes none, under an account that holds everything.
    let key = rig.run(&["key", "narrow", "--scope", "channels", "--scope", "projects:read"]).await.ok();
    let key = key.split_whitespace().find(|word| word.starts_with("key_")).unwrap().to_string();
    let token = brand::env_var("TOKEN");
    let narrow = [(token.as_str(), key)];
    let refused = rig.run_with(&narrow, &["trash", "restore", &yard]).await;
    assert!(refused.code != 0 && refused.err.contains("(needs `projects:write`)"), "{}", refused.err);
    let answer = said(&rig, &narrow, &format!("@conductor trash restore {yard}")).await;
    let route = answer.strip_prefix("That was refused: ").and_then(|why| why.strip_suffix('.'));
    let route = route.unwrap_or_else(|| panic!("{answer}"));
    assert!(
        route.contains("(needs `projects:write`)") && refused.err.contains(route),
        "{answer}\n{}",
        refused.err
    );
    assert!(!rig.run(&["project", "list"]).await.ok().contains("yard"));

    // Switched off in the workspace's channels, from the terminal, it is not done there; switched on, it is.
    let off = rig.run(&["bots", "off", "Ada's workspace", "trash", "restore"]).await.ok();
    assert_eq!(off.trim(), "conductor takes none of these in the channels of Ada's workspace: trash restore");
    let answer = said(&rig, &[], &format!("@conductor trash restore {barn}")).await;
    assert!(answer.starts_with("`trash restore` is switched off in this workspace's channels"), "{answer}");
    let on = rig.run(&["bots", "on", "Ada's workspace", "trash restore"]).await.ok();
    assert!(
        on.trim().ends_with("takes every command it may be said in the channels of Ada's workspace"),
        "{on}"
    );
    let refused = rig.run(&["bots", "off", "Ada's workspace"]).await;
    assert!(refused.code != 0 && refused.err.contains("say the command"), "{}", refused.err);
    assert!(rig.run(&["help", "bots"]).await.ok().contains("bots off <workspace> <command...>"));

    // Given back by each: from the terminal as ever, and in the channel of the workspace it was in.
    let back = rig.run(&["trash", "restore", &yard]).await.ok();
    assert!(back.starts_with("gave back project `yard`"), "{back}");
    let answer = said(&rig, &[], &format!("@conductor trash restore {barn}")).await;
    assert_eq!(answer, format!("`{barn}` is given back: a project of this workspace."));
    let listed = rig.run(&["project", "list"]).await.ok();
    assert!(listed.contains("yard") && listed.contains("barn"), "{listed}");
}
