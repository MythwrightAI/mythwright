//! Who a project's environments are kept to (`environments::members`):
//! open by default; the page kept to its members, refused to anybody else
//! with a sentence; one environment kept to its own, absent for anybody
//! else; whoever manages them (`environments:secrets`) seeing all and
//! saying who; and an agent that is not a member reading nothing of one
//! and starting nothing under it, across a restart too.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::held::said;
use crate::kept::person;

const BASE: &str = "/api/projects/shop/environments";

/// `shop`, with `dev`, and `prod` with a variable marked for agents.
async fn shop(rig: &Rig) {
    rig.send("/api/projects", json!({ "name": "shop", "set_up": false })).await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    rig.send(BASE, json!({ "name": "dev" })).await;
    rig.send(BASE, json!({ "name": "prod" })).await;
    let region = json!({ "value": "eu", "agents": true });
    rig.call(Method::PUT, &format!("{BASE}/prod/vars/region"), Some(&rig.token), Some(region)).await;
}

async fn members(rig: &Rig, token: &str, of: &str, body: Value) -> (StatusCode, Value) {
    rig.call(Method::PUT, &format!("{BASE}/{of}members"), Some(token), Some(body)).await
}

/// The names of the environments `token` is shown, or how it was refused.
async fn seen(rig: &Rig, token: &str) -> Result<Vec<String>, (StatusCode, Value)> {
    let (status, listed) = rig.call(Method::GET, BASE, Some(token), None).await;
    if status != StatusCode::OK {
        return Err((status, listed));
    }
    let names = listed["environments"].as_array().unwrap().iter();
    Ok(names.map(|one| one["name"].as_str().unwrap().to_string()).collect())
}

#[tokio::test]
async fn the_page_kept_to_its_members_is_refused_to_anybody_else_and_an_environment_is_absent_to_whoever_it_is_kept_from()
 {
    let rig = Rig::new().await;
    shop(&rig).await;
    let (grace, hopper) = (person(&rig, "Grace").await, person(&rig, "Hopper").await);

    // Open: whoever may read the project sees every one.
    assert_eq!(seen(&rig, &grace.token).await.unwrap(), ["dev", "prod"]);
    // Saying who is a member is for whoever manages them.
    let (status, refused) = members(&rig, &grace.token, "", json!({ "add": ["Grace"] })).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(said(&refused).contains("environments:secrets"), "{refused}");

    // The page kept to Grace: Hopper is refused it, with a sentence, and each of its environments.
    let (status, kept) = members(&rig, &rig.token, "", json!({ "add": ["grace@example.com"] })).await;
    assert_eq!((status, &kept["members"]), (StatusCode::OK, &json!([grace.actor])), "{kept}");
    let told = rig.event("project.environment.members", |_| true).await;
    assert_eq!(told.data["members"], json!([grace.actor]));
    assert_eq!(seen(&rig, &grace.token).await.unwrap(), ["dev", "prod"]);
    let (status, refused) = seen(&rig, &hopper.token).await.unwrap_err();
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(said(&refused).contains("the environments of `shop` are kept to their members"), "{refused}");
    let (status, _) = rig.call(Method::GET, &format!("{BASE}/dev"), Some(&hopper.token), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // `prod` kept to Hopper alone: Grace, a member of the page and not of it, has it absent, as one not there.
    let (status, kept) = members(&rig, &rig.token, "prod/", json!({ "add": ["Hopper"] })).await;
    assert_eq!((status, &kept["environment"]["members"]), (StatusCode::OK, &json!([hopper.actor])), "{kept}");
    let changed = rig.event("project.environment.changed", |event| event.data["members"] == true).await;
    assert_eq!(changed.data["environment"], "prod");
    assert_eq!(seen(&rig, &grace.token).await.unwrap(), ["dev"]);
    let (status, absent) = rig.call(Method::GET, &format!("{BASE}/prod"), Some(&grace.token), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{absent}");
    assert!(said(&absent).contains("has no environment called `prod`"), "{absent}");
    // Hopper is still kept from the page, member of one of its environments or not.
    assert!(seen(&rig, &hopper.token).await.is_err());

    // Whoever manages them sees every one, and is told they do.
    let all = rig.read(BASE).await;
    assert_eq!((all["environments"].as_array().unwrap().len(), &all["manages"]), (2, &json!(true)), "{all}");
    assert_eq!(all["members"], json!([grace.actor]));

    // Open again: Hopper sees both, Grace `dev` alone.
    let (status, open) = members(&rig, &rig.token, "", json!({ "members": [] })).await;
    assert_eq!((status, &open["members"]), (StatusCode::OK, &json!([])), "{open}");
    assert_eq!(seen(&rig, &hopper.token).await.unwrap(), ["dev", "prod"]);
    assert_eq!(seen(&rig, &grace.token).await.unwrap(), ["dev"]);
    let (status, removed) = members(&rig, &rig.token, "prod/", json!({ "remove": [hopper.actor] })).await;
    assert_eq!((status, &removed["environment"]["members"]), (StatusCode::OK, &json!([])), "{removed}");
    assert_eq!(seen(&rig, &grace.token).await.unwrap(), ["dev", "prod"]);

    // Somebody who is nobody here, and a name said of them all, are refused.
    let (status, refused) = members(&rig, &rig.token, "", json!({ "add": ["nobody"] })).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{refused}");
    assert!(said(&refused).contains("nobody here is `nobody`"), "{refused}");
    let (status, refused) = rig.post(BASE, json!({ "name": "members" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
}

/// What is applied by [`reads`]: the variables it reads of where it runs.
const READS: &str =
    "blueprint: reads\nsteps:\n  one: { do: noop }\noutputs:\n  vars: ${ environment.vars }\n";

async fn reads(rig: &Rig, token: &str, key: &str) -> (StatusCode, Value) {
    let body = json!({ "source": READS, "project": "shop", "environment": "prod", "key": key, "wait": true });
    rig.call(Method::POST, "/api/apply", Some(token), Some(body)).await
}

#[tokio::test]
async fn an_agent_that_is_not_a_member_reads_nothing_of_the_environment_and_starts_nothing_under_it() {
    let mut rig = Rig::new().await;
    shop(&rig).await;
    let grace = person(&rig, "Grace").await;
    let scopes = ["projects", "blueprints", "shell", "secrets:use"];
    let invited =
        rig.send("/api/agent/invite", json!({ "name": "scout", "project": "shop", "scopes": scopes })).await;
    let (status, joined) = rig
        .call(Method::POST, "/api/agent/join", None, Some(json!({ "invitation": invited["invitation"] })))
        .await;
    assert_eq!(status, StatusCode::OK, "{joined}");
    let scout = joined["token"].as_str().unwrap().to_string();

    // `prod` kept to Grace: the agent is not shown it, and nothing it applies goes under it.
    members(&rig, &rig.token, "prod/", json!({ "add": ["Grace"] })).await;
    let (status, _) = rig.call(Method::GET, &format!("{BASE}/prod"), Some(&scout), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, refused) = reads(&rig, &scout, "first").await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(said(&refused).contains("`prod` of `shop` is kept to its members"), "{refused}");

    // A member, it reads what is marked for agents and nothing more.
    let (status, added) = members(&rig, &rig.token, "prod/", json!({ "add": ["scout"] })).await;
    assert_eq!(added["environment"]["members"], json!([grace.actor, "agent:scout"]), "{status} {added}");
    let (status, applied) = reads(&rig, &scout, "second").await;
    assert_eq!(status, StatusCode::OK, "{applied}");
    assert_eq!(applied["finished"]["outputs"]["vars"], json!({ "region": "eu" }), "{applied}");

    // The page kept to Grace alone keeps it out again, a member of `prod` or not, and so after a restart.
    members(&rig, &rig.token, "", json!({ "add": ["Grace"] })).await;
    let (status, refused) = reads(&rig, &scout, "third").await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    rig.restart().await;
    let (status, refused) = reads(&rig, &scout, "fourth").await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    members(&rig, &rig.token, "", json!({ "members": [] })).await;
    let (status, applied) = reads(&rig, &scout, "fifth").await;
    assert_eq!(status, StatusCode::OK, "{applied}");
}
