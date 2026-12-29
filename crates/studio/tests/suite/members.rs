//! What is made after membership is given what it opens in the write that makes it (decision 0012, §4): a project its
//! maker and its workspace's default, a workspace its maker and, while the factory says so, everybody `whole`
//! somewhere; and a project moved says who gains and who loses it.

use serde_json::json;
use studio::membered::{HELD, Reach};

use crate::{Rig, ada, agent};

#[tokio::test]
async fn a_project_made_names_its_maker_and_opens_to_its_workspace_as_the_workspace_says() {
    let rig = Rig::new().await;
    let studio = &rig.studio;
    studio.workspaces.create("Front", &ada()).await.unwrap();
    let maker = agent("maker", &["projects"]);
    studio.projects.create_in("Shop", None, &maker, false, Some("front")).await.unwrap();
    let kept = studio.identity.membered().kept();
    assert!(
        kept.projects["shop"].contains("agent:maker"),
        "an agent that makes one is named on it, not its maker"
    );
    assert!(!kept.closed.contains("shop"), "open to its workspace, as a workspace's new projects are");

    studio.identity.set_new_projects_open("front", false, &ada()).await.unwrap();
    studio.projects.create_in("Yard", None, &ada(), false, Some("front")).await.unwrap();
    let kept = studio.identity.membered().kept();
    assert!(kept.closed.contains("yard") && kept.projects["yard"].contains("user:ada"));
    assert!(!kept.closed.contains("shop"), "what is there already is as it was");
}

#[tokio::test]
async fn a_workspace_made_takes_in_its_maker_and_while_the_factory_says_so_everybody_whole_somewhere() {
    let rig = Rig::new().await;
    let (studio, identity) = (&rig.studio, &rig.studio.identity);
    studio.workspaces.create("Front", &ada()).await.unwrap();
    identity.put_member("front", "agent:worker", Reach::Whole, &ada()).await.unwrap();
    identity.put_member("front", "agent:visitor", Reach::Named, &ada()).await.unwrap();

    studio.workspaces.create("Side", &ada()).await.unwrap();
    let side = identity.membered().kept().workspaces["side"].clone();
    assert_eq!(side.get("user:ada"), Some(&Reach::Whole), "its maker");
    assert_eq!(side.get("agent:worker"), Some(&Reach::Whole), "whole somewhere, so whole here");
    assert_eq!(side.get("agent:visitor"), None, "named somewhere and nowhere whole: not taken in");

    identity.set_new_workspaces_open(false, &ada()).await.unwrap();
    studio.workspaces.create("Back", &ada()).await.unwrap();
    let back = identity.membered().kept().workspaces["back"].clone();
    assert_eq!(back.keys().collect::<Vec<_>>(), ["user:ada"], "its maker alone");

    // Taken away, its members go with it, and keep what they hold elsewhere.
    studio.workspaces.remove("back", None, &ada()).await.unwrap();
    let kept = identity.membered().kept();
    assert!(!kept.workspaces.contains_key("back") && kept.workspaces["side"].contains_key("user:ada"));
}

#[tokio::test]
async fn a_held_agent_given_a_workspace_by_hand_opens_it_and_no_project_of_a_later_one() {
    let rig = Rig::new().await;
    let (studio, identity) = (&rig.studio, &rig.studio.identity);
    studio.workspaces.create("Front", &ada()).await.unwrap();
    studio.projects.create_in("Shop", None, &ada(), false, Some("front")).await.unwrap();
    for (name, held) in [("fern", json!({ "project_only": true })), ("moss", json!({ "by": "user:grace" }))] {
        rig.journal.write(move |writing| writing.keep(HELD, name, &held)).await.unwrap();
        identity.put_member("front", &format!("agent:{name}"), Reach::Whole, &ada()).await.unwrap();
    }

    studio.workspaces.create("Side", &ada()).await.unwrap();
    studio.projects.create_in("Yard", None, &ada(), false, Some("side")).await.unwrap();
    for member in ["agent:fern", "agent:moss"] {
        let opens = identity.opens_of(member, false);
        assert!(opens.workspace_opened("front") && opens.project_opened("shop"), "{member}: given by hand");
        assert!(!opens.workspace_opened("side") && !opens.project_opened("yard"), "{member}: made later");
    }
}

#[tokio::test]
async fn a_project_moved_says_who_gains_it_and_who_loses_it() {
    let rig = Rig::new().await;
    let (studio, identity) = (&rig.studio, &rig.studio.identity);
    studio.workspaces.create("Front", &ada()).await.unwrap();
    studio.workspaces.create("Side", &ada()).await.unwrap();
    studio.projects.create_in("Shop", None, &ada(), false, Some("front")).await.unwrap();
    identity.put_member("front", "agent:front", Reach::Whole, &ada()).await.unwrap();
    identity.put_member("side", "agent:side", Reach::Whole, &ada()).await.unwrap();
    identity.put_member("side", "agent:near", Reach::Named, &ada()).await.unwrap();
    identity.name_member("shop", "agent:named", &ada()).await.unwrap();

    studio.workspaces.place_project("shop", Some("side"), &ada()).await.unwrap();
    let said = rig.events("identity.member.moved").await.pop().unwrap();
    assert_eq!((said.data["was"].as_str(), said.data["workspace"].as_str()), (Some("front"), Some("side")));
    let names = |key: &str| -> Vec<String> {
        said.data[key].as_array().unwrap().iter().map(|one| one.as_str().unwrap().to_string()).collect()
    };
    assert!(
        names("gains").contains(&"agent:side".to_string())
            && !names("gains").contains(&"agent:near".to_string())
    );
    assert!(names("loses").contains(&"agent:front".to_string()));
    let all = [names("gains"), names("loses")].concat();
    assert!(!all.contains(&"agent:named".to_string()), "named on it, they open it wherever it is");
    assert!(!all.contains(&"user:ada".to_string()), "whole in both, nothing changes for her");
}
