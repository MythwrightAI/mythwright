//! What is in the Trash, from the terminal: who deleted each thing named
//! as the page names them, with who that is only where two who deleted
//! something share a name.

use crate::{Rig, run_in, scratch};

/// A factory from before card 1875 may have a project made over one that is in the Trash: made here by hand, with the
/// first set aside as the second is made.
#[tokio::test]
async fn a_project_made_over_one_in_the_trash_is_said_with_who_made_each_and_the_name_makes_no_other_now() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Plain"]).await.ok();
    let forgot = rig.run(&["project", "forget", "plain"]).await.ok();
    let (_, trashed) = forgot.split_once("into the Trash as `").unwrap();
    let trashed = trashed.split('`').next().unwrap();
    let refused = rig.run(&["project", "create", "--bare", "Plain"]).await;
    assert_ne!(refused.code, 0);
    assert!(refused.err.contains(&format!("`{} trash restore {trashed}`", brand::CLI)), "{}", refused.err);

    let set = async |from: &'static str, to: &'static str| {
        let node = rig.node.as_ref().unwrap();
        let set = node.app.journal.db().call(move |connection| {
            connection.execute("UPDATE trash SET kind = ?2 WHERE kind = ?1", [from, to])
        });
        assert_eq!(set.await.unwrap(), 1);
    };
    set("project", "aside").await;
    rig.run(&["project", "create", "--bare", "Plain"]).await.ok();
    set("aside", "project").await;
    let who = rig.run(&["project", "list", "--who"]).await.ok();
    let said = who.lines().find(|line| line.starts_with("plain: ")).unwrap_or_else(|| panic!("{who}"));
    assert!(said.contains(trashed) && said.contains("change the secrets"), "{said}");
    assert!(!rig.run(&["project", "list"]).await.ok().contains("plain: "), "said where it is asked");
}

#[tokio::test]
async fn the_trash_names_who_deleted_each_thing_and_says_who_that_is_only_where_two_share_a_name() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Plain"]).await.ok();
    rig.run(&["project", "create", "--bare", "Other"]).await.ok();
    rig.run(&["project", "forget", "plain"]).await.ok();
    let listed = rig.run(&["trash"]).await.ok();
    assert!(listed.contains("project `Plain` (plain)  by Ada  goes "), "{listed}");

    // Another Ada, from a home of her own, deletes something too.
    let invited = rig.run(&["invite", "ada.two@example.com"]).await.ok();
    let code = invited.lines().next().unwrap().trim_start_matches("invitation code: ").to_string();
    let home = scratch("another-ada");
    let other = async |args: &[&str]| run_in(&home, &rig.url, &[], args).await;
    let register =
        ["register", "--email", "ada.two@example.com", "--name", "Ada", "--password", "correct horse"];
    other(&[&register[..], &["--invite", &code]].concat()).await.ok();
    other(&["project", "forget", "other"]).await.ok();
    let listed = rig.run(&["trash"]).await.ok();
    let lines: Vec<&str> = listed.lines().filter(|line| line.contains("project `")).collect();
    assert_eq!(lines.len(), 2, "{listed}");
    assert!(lines.iter().all(|line| line.contains("  by Ada (user:")), "each said with who it is: {listed}");
}
