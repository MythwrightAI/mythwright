//! Who opens which project and workspace (decision 0008): each change one write with its event, said as withdrawn,
//! changed by whoever manages the factory alone; a row naming somebody deciding their reach over their groups'; and an
//! account invited given its rows in the write that makes it, so that one that fails leaves its invitation unused.

use kernel::{ErrorKind, Opens, Principal};
use people::{CredentialKind, Identity, Reach, Tier};

use crate::Rig;

/// The owner and an invited member, Grace, with her account's id.
async fn two(identity: &Identity) -> (Principal, String) {
    let owner = identity.register("ada@example.com", "Ada", "correct horse", None, true).await.unwrap();
    let owner = owner.account.principal();
    identity.set_tier(&owner, Tier::Premium).await.unwrap();
    let code = identity.invite(&owner, None).await.unwrap();
    let grace =
        identity.register("grace@example.com", "Grace", "correct horse", Some(&code), true).await.unwrap();
    (owner, grace.account.id)
}

/// The factory's workspaces, as the crate that keeps them would have made them: this suite opens people alone.
async fn workspaces(rig: &Rig, ids: &[&str]) {
    let ids: Vec<String> = ids.iter().map(|id| id.to_string()).collect();
    rig.journal
        .db()
        .call(move |connection| {
            connection.execute("CREATE TABLE IF NOT EXISTS workspaces (id TEXT PRIMARY KEY)", [])?;
            for id in &ids {
                connection.execute("INSERT INTO workspaces (id) VALUES (?1)", [id])?;
            }
            Ok(())
        })
        .await
        .unwrap();
}

async fn said(rig: &Rig, topic: &str) -> Vec<kernel::Event> {
    rig.journal.read(journal::EventQuery { topics: topic.into(), ..Default::default() }).await.unwrap()
}

#[tokio::test]
async fn each_change_of_who_opens_what_is_one_write_with_its_event_and_says_withdrawn() {
    let rig = Rig::new().await;
    let identity = &rig.identity;
    let (owner, grace) = two(identity).await;
    let grace = format!("user:{grace}");
    let mut withdrawn = identity.withdrawn();
    let mut changed = || {
        let seen = withdrawn.has_changed().unwrap();
        withdrawn.mark_unchanged();
        seen
    };
    changed();

    identity.name_member("shop", &grace, &owner).await.unwrap();
    assert!(changed(), "naming somebody says withdrawn");
    identity.put_member("home", &grace, Reach::Named, &owner).await.unwrap();
    assert!(changed());
    identity.put_member("home", &grace, Reach::Whole, &owner).await.unwrap();
    assert!(changed(), "a reach changed says it too");
    identity.open_project("shop", false, &owner).await.unwrap();
    assert!(changed());
    identity.set_new_projects_open("home", false, &owner).await.unwrap();
    assert!(changed());
    identity.set_new_workspaces_open(false, &owner).await.unwrap();
    assert!(changed());

    let kept = identity.membered().kept();
    assert!(kept.projects["shop"].contains(&grace));
    assert_eq!(kept.workspaces["home"][&grace], Reach::Whole);
    assert!(kept.closed.contains("shop") && kept.shut.contains("home") && !kept.new_workspaces_open);

    // What memory says is what the rows say, read again.
    identity.membered().reload(&rig.journal).await.unwrap();
    let read = identity.membered().kept();
    assert_eq!(serde_json::to_value(&read).unwrap(), serde_json::to_value(&kept).unwrap());

    identity.unname_member("shop", &grace, &owner).await.unwrap();
    assert!(changed());
    identity.take_member("home", &grace, &owner).await.unwrap();
    assert!(changed());
    let kept = identity.membered().kept();
    assert!(!kept.projects["shop"].contains(&grace) && !kept.workspaces["home"].contains_key(&grace));
    let gone = identity.take_member("home", &grace, &owner).await.unwrap_err();
    assert_eq!(gone.kind, ErrorKind::NotFound, "{gone}");

    for (topic, count) in [
        ("identity.member.named", 1),
        ("identity.member.put", 2),
        ("identity.member.open", 1),
        ("identity.member.new_projects", 1),
        ("identity.member.new_workspaces", 1),
        ("identity.member.taken_off", 1),
        ("identity.member.taken_out", 1),
    ] {
        let events = said(&rig, topic).await;
        assert_eq!(events.len(), count, "{topic}");
        assert_eq!(
            events[0].source.actor.as_deref(),
            Some(owner.actor().as_str()),
            "said as whoever made it"
        );
    }
}

#[tokio::test]
async fn only_whoever_manages_the_factory_says_who_opens_what() {
    let rig = Rig::new().await;
    let identity = &rig.identity;
    let (owner, grace) = two(identity).await;
    let member = identity.account(&grace).await.unwrap();
    let member = identity.principal_of(&member);
    let me = format!("user:{grace}");
    for refused in [
        identity.name_member("shop", &me, &member).await,
        identity.put_member("home", &me, Reach::Whole, &member).await,
        identity.open_project("shop", true, &member).await,
        identity.set_new_projects_open("home", true, &member).await,
        identity.set_new_workspaces_open(true, &member).await,
    ] {
        assert_eq!(refused.unwrap_err().kind, ErrorKind::Denied);
    }
    assert!(identity.membered().kept().projects.is_empty());

    // A member is somebody there: a person by their account, a group by its id, and nothing else.
    let nobody = identity.name_member("shop", "user:acct_nobody", &owner).await.unwrap_err();
    assert_eq!(nobody.kind, ErrorKind::NotFound, "{nobody}");
    let nogroup = identity.name_member("shop", "group:nobody", &owner).await.unwrap_err();
    assert_eq!(nogroup.kind, ErrorKind::NotFound, "{nogroup}");
    let what = identity.name_member("shop", "grace", &owner).await.unwrap_err();
    assert_eq!(what.kind, ErrorKind::Invalid, "{what}");
}

#[tokio::test]
async fn a_row_naming_somebody_decides_their_reach_over_any_of_their_groups() {
    let rig = Rig::new().await;
    let identity = &rig.identity;
    let (owner, grace) = two(identity).await;
    let me = format!("user:{grace}");
    let group = identity.make_group("team", &[], &owner).await.unwrap();
    identity.join_group(&group.id, &me, &owner).await.unwrap();
    let groups = vec![group.id.clone()];
    identity.put_member("home", &format!("group:{}", group.id), Reach::Whole, &owner).await.unwrap();

    let kept = identity.membered().kept();
    assert_eq!(kept.reach_of("home", &me, &groups), Some(Reach::Whole), "where there is no row of their own");
    assert!(kept.opens("shop", Some("home"), &me, &groups));
    assert!(!kept.opens("shop", Some("home"), &me, &[]), "and nothing without the group");

    // An admin who makes Grace `named` keeps her so, though her group is `whole`.
    identity.put_member("home", &me, Reach::Named, &owner).await.unwrap();
    let kept = identity.membered().kept();
    assert_eq!(kept.reach_of("home", &me, &groups), Some(Reach::Named));
    assert!(!kept.opens("shop", Some("home"), &me, &groups));
    identity.name_member("shop", &me, &owner).await.unwrap();
    assert!(
        identity.membered().kept().opens("shop", Some("home"), &me, &groups),
        "named on it, she opens it"
    );

    // A project closed to its workspace lets in nobody but whoever is named on it.
    identity.open_project("yard", false, &owner).await.unwrap();
    identity.put_member("home", &me, Reach::Whole, &owner).await.unwrap();
    let kept = identity.membered().kept();
    assert!(kept.opens("other", Some("home"), &me, &[]));
    assert!(!kept.opens("yard", Some("home"), &me, &groups));
    assert!(!kept.opens("other", None, &me, &groups), "a project in no workspace is opened by naming alone");
}

#[tokio::test]
async fn an_account_invited_is_whole_in_every_workspace_in_the_write_that_makes_it() {
    let rig = Rig::new().await;
    workspaces(&rig, &["home", "lab"]).await;
    let identity = &rig.identity;
    let (_, grace) = two(identity).await;
    let kept = identity.membered().kept();
    let me = format!("user:{grace}");
    for workspace in ["home", "lab"] {
        assert_eq!(kept.workspaces[workspace][&me], Reach::Whole, "{workspace}");
    }
    assert_eq!(
        kept.workspaces.values().map(|members| members.len()).sum::<usize>(),
        2,
        "the owner holds no row"
    );
}

#[tokio::test]
async fn a_failed_registration_leaves_its_invitation_unused_and_writes_nothing() {
    let rig = Rig::new().await;
    workspaces(&rig, &["home"]).await;
    let identity = &rig.identity;
    let (owner, _) = two(identity).await;
    let code = identity.invite(&owner, None).await.unwrap();
    let taken = identity
        .register("grace@example.com", "Grace again", "correct horse", Some(&code), true)
        .await
        .unwrap_err();
    assert_eq!(taken.kind, ErrorKind::Conflict, "{taken}");
    assert_eq!(identity.membered().kept().workspaces["home"].len(), 1, "nothing of hers written");
    assert_eq!(said(&rig, "identity.registered").await.len(), 2);

    // Unused, it works for somebody else.
    let hopper = identity
        .register("hopper@example.com", "Grace Hopper", "correct horse", Some(&code), true)
        .await
        .unwrap();
    assert!(
        identity.membered().kept().workspaces["home"].contains_key(&format!("user:{}", hopper.account.id))
    );
    let used =
        identity.register("ida@example.com", "Ida", "correct horse", Some(&code), true).await.unwrap_err();
    assert_eq!(used.kind, ErrorKind::Denied, "{used}");
}

/// The projects `project` of `workspace` placed as the crate that keeps the workspaces would have placed them, read into
/// memory: this suite opens people alone.
async fn placed(rig: &Rig, places: &[(&str, &str)]) {
    let places: Vec<(String, String)> = places.iter().map(|(p, w)| (p.to_string(), w.to_string())).collect();
    rig.journal
        .db()
        .call(move |connection| {
            connection.execute("CREATE TABLE IF NOT EXISTS workspaces (id TEXT PRIMARY KEY)", [])?;
            connection.execute(
                "CREATE TABLE IF NOT EXISTS workspace_projects (project TEXT PRIMARY KEY, workspace TEXT)",
                [],
            )?;
            for (project, workspace) in &places {
                connection.execute("INSERT OR IGNORE INTO workspaces (id) VALUES (?1)", [workspace])?;
                connection.execute(
                    "INSERT INTO workspace_projects (project, workspace) VALUES (?1, ?2)",
                    [project, workspace],
                )?;
            }
            Ok(())
        })
        .await
        .unwrap();
    rig.identity.membered().reload(&rig.journal).await.unwrap();
}

fn projects(opens: &Opens) -> Vec<String> {
    match opens {
        Opens::Every => vec!["*".to_string()],
        Opens::Only { projects, .. } => projects.iter().cloned().collect(),
    }
}

#[tokio::test]
async fn the_owner_opens_every_project_and_anybody_else_what_their_rows_say_at_each_request() {
    let rig = Rig::new().await;
    let identity = &rig.identity;
    let owner = identity.register("ada@example.com", "Ada", "correct horse", None, true).await.unwrap();
    let ada = owner.account.principal();
    identity.set_tier(&ada, Tier::Premium).await.unwrap();
    placed(&rig, &[("shop", "home"), ("yard", "home"), ("pier", "lab")]).await;
    let code = identity.invite(&ada, None).await.unwrap();
    let grace =
        identity.register("grace@example.com", "Grace", "correct horse", Some(&code), true).await.unwrap();
    let me = format!("user:{}", grace.account.id);

    assert!(identity.authenticate(&owner.token).await.unwrap().opens.every(), "the owner, by role");
    // Invited with nothing said, she is `whole` in every workspace: every project.
    let opened = identity.authenticate(&grace.token).await.unwrap().opens;
    assert_eq!(projects(&opened), ["pier", "shop", "yard"]);
    assert!(opened.workspace_opened("home") && opened.workspace_opened("lab"));

    // Made `named` in one, and named on one project of it; taken out of the other; a project closed to its workspace.
    identity.put_member("home", &me, Reach::Named, &ada).await.unwrap();
    identity.name_member("shop", &me, &ada).await.unwrap();
    identity.take_member("lab", &me, &ada).await.unwrap();
    let opened = identity.authenticate(&grace.token).await.unwrap().opens;
    assert_eq!(projects(&opened), ["shop"], "at her next request, with no new sign-in");
    assert!(
        opened.workspace_opened("home") && !opened.workspace_opened("lab"),
        "a named member opens its own"
    );

    // A key opens its maker's, as she is now.
    let key = identity.issue(CredentialKind::Key, &grace.account.id, "ci", None).await.unwrap();
    assert_eq!(projects(&identity.authenticate(&key).await.unwrap().opens), ["shop"]);
    identity.put_member("home", &me, Reach::Whole, &ada).await.unwrap();
    assert_eq!(projects(&identity.authenticate(&key).await.unwrap().opens), ["shop", "yard"]);
    identity.open_project("yard", false, &ada).await.unwrap();
    assert_eq!(projects(&identity.authenticate(&key).await.unwrap().opens), ["shop"]);
    assert_eq!(
        projects(&identity.holder(&me).await.unwrap().unwrap().opens),
        ["shop"],
        "an event's actor, the same"
    );
    assert_eq!(projects(&identity.opens_of_actor(&me)), ["shop"]);
    assert!(identity.opens_of_actor(&format!("user:{}", owner.account.id)).every());
    assert_eq!(
        projects(&identity.opens_of_actor("conductor:shop")),
        Vec::<String>::new(),
        "no member of anything"
    );

    // An agent opens what its rows say, groups with them.
    let token = identity.issue(CredentialKind::Agent, "helper", "helper", None).await.unwrap();
    assert_eq!(projects(&identity.authenticate(&token).await.unwrap().opens), Vec::<String>::new());
    let group = identity.make_group("crew", &[], &ada).await.unwrap();
    identity.join_group(&group.id, "agent:helper", &ada).await.unwrap();
    identity.put_member("lab", &format!("group:{}", group.id), Reach::Whole, &ada).await.unwrap();
    assert_eq!(projects(&identity.authenticate(&token).await.unwrap().opens), ["pier"]);
}
