use super::{Rig, ada, allow, invited_again, local, named, person, scopes};
use agents::Invite;
use kernel::{Opens, Principal};

async fn workspace(rig: &Rig, name: &str, project: &str, by: &Principal) {
    rig.studio.workspaces.create(name, by).await.unwrap();
    rig.studio.projects.create_in(project, None, &ada(), true, Some(name)).await.unwrap();
}

async fn project_only(rig: &Rig) {
    let place = rig.agents.paired("digest").await.unwrap();
    assert_eq!(place.project, "shop");
    let who = rig.agents.principal_of(&rig.agents.slot("fern").await.unwrap());
    assert_eq!(who.opens, Opens::project("shop"));
    let token = invited_again(rig).await;
    let who = rig.studio.identity.authenticate(&token).await.unwrap();
    assert_eq!(who.opens, Opens::project("shop"));
}

#[tokio::test]
async fn owner_allows_only_the_project() {
    let rig = Rig::new().await;
    workspace(&rig, "lab", "yard", &ada()).await;
    workspace(&rig, "store", "market", &ada()).await;
    local(&rig, true).await;
    project_only(&rig).await;
}

#[tokio::test]
async fn a_narrow_approver_gives_no_workspace() {
    let mut rig = Rig::new().await;
    let mut by = person("Robin", &["agents:write", "projects:write", "channels", "inbox"]);
    workspace(&rig, "lab", "yard", &by).await;
    rig.agent("helper", "fake").await;
    rig.studio.workspaces.place_project("shop", Some("lab"), &ada()).await.unwrap();
    by.opens = rig.studio.identity.opens_of(&by.actor(), false);
    assert!(by.opens("shop") && by.opens("yard") && !by.opens.every());
    allow(&rig, false, &by).await;
    assert_eq!(rig.studio.identity.opens_of("agent:fern", false), Opens::project("shop"));
    workspace(&rig, "later", "market", &by).await;
    assert_eq!(rig.studio.identity.opens_of("agent:fern", false), Opens::project("shop"));
    rig.restart().await;
    project_only(&rig).await;
}

#[tokio::test]
async fn a_later_workspace_never_takes_in_a_place() {
    let mut rig = Rig::new().await;
    local(&rig, true).await;
    workspace(&rig, "lab", "yard", &ada()).await;
    for restart in [false, true] {
        if restart {
            rig.restart().await;
        }
        assert_eq!(rig.studio.identity.opens_of("agent:fern", false), Opens::project("shop"));
    }
    project_only(&rig).await;
}

#[tokio::test]
async fn a_new_invitation_ends_a_place_before_it_is_claimed() {
    for root in [true, false] {
        let rig = Rig::new().await;
        local(&rig, root).await;
        rig.agents.invite(named("fern"), &ada()).await.unwrap();
        assert!(rig.agents.paired("digest").await.is_err());
        let team = rig.agents.team("shop").await.unwrap();
        assert!(team["root"].is_null() && team["scopes"].is_null());
        assert_eq!(team["revision"], 2);
    }
}

#[tokio::test]
async fn refusal_and_ordinary_edits_keep_the_place() {
    let rig = Rig::new().await;
    let place = local(&rig, true).await;
    let denied = person("Robin", &[]);
    assert!(rig.agents.invite(named("fern"), &denied).await.is_err());
    let invalid = Invite { lasts: Some(std::time::Duration::ZERO), ..named("fern") };
    assert!(rig.agents.invite(invalid, &ada()).await.is_err());
    rig.agents.sits_as("fern", "worker", &ada()).await.unwrap();
    rig.agents.works_with("fern", "editor", &ada()).await.unwrap();
    rig.agents.ensure(agents::SlotSpec { name: "fern".into(), ..Default::default() }, &ada()).await.unwrap();
    assert_eq!(rig.agents.paired("digest").await.unwrap(), place);
}

#[tokio::test]
async fn a_later_workspace_skips_an_agent_held_to_a_reinvited_place() {
    let rig = Rig::new().await;
    local(&rig, true).await;
    let invitation = Invite { scopes: Some(scopes(&["agents:write"])), ..named("fern") };
    let invitation = rig.agents.invite(invitation, &ada()).await.unwrap();
    let joined = rig.agents.join(&invitation.invitation).await.unwrap();
    let maker = rig.studio.identity.authenticate(&joined.token).await.unwrap();
    let child = Invite { project: Some("shop".into()), scopes: Some(vec![]), ..named("twig") };
    rig.agents.invite(child, &maker).await.unwrap();
    workspace(&rig, "lab", "yard", &ada()).await;
    assert_eq!(rig.studio.identity.opens_of("agent:twig", false), Opens::project("shop"));
}
