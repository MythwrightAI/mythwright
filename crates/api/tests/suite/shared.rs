//! Projects whose fleets report in one channel (`settings::reports`): a
//! project made to report in a channel there is makes none of its own,
//! several fleets' lines there each say their project, an architect asked
//! there answers for its own project alone, a fleet moved by its team's
//! setting reports where it was moved and leaves its old channel free to
//! be removed, and a channel a fleet may not report in is refused with
//! what to do.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

/// Makes `name`, a workspace's channel, and gives its id.
async fn channel(rig: &Rig, name: &str) -> String {
    let made = rig.send("/api/channels", json!({ "name": name })).await;
    made["id"].as_str().unwrap().to_string()
}

/// Makes `name` with what a project starts with, its fleet reporting in
/// `channel` where one is said.
async fn project(rig: &Rig, name: &str, channel: Option<&str>) -> Value {
    rig.send("/api/projects", json!({ "name": name, "set_up": true, "channel": channel })).await
}

/// The names of the channels there are.
async fn channels(rig: &Rig) -> Vec<String> {
    let listed = rig.read("/api/channels").await;
    listed["channels"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["name"].as_str().unwrap().to_string())
        .collect()
}

/// Who is in a channel, by name.
async fn members(rig: &Rig, channel: &str) -> Vec<String> {
    let found = rig.read(&format!("/api/channels/{channel}")).await;
    let members = found["members"].as_array().unwrap().clone();
    members.iter().map(|one| one["name"].as_str().unwrap().to_string()).collect()
}

/// What was said in a channel, each message whole, oldest first.
async fn said(rig: &Rig, channel: &str) -> Vec<Value> {
    rig.read(&format!("/api/channels/{channel}/messages")).await["messages"].as_array().unwrap().clone()
}

/// What a project's team file says, as its rows say it now.
async fn team(rig: &Rig, project: &str) -> String {
    rig.read(&format!("/api/projects/{project}/settings/team")).await["text"].as_str().unwrap().to_string()
}

/// Has `project`'s fleet report in `channel`, or its own for `null`.
async fn report_in(rig: &Rig, project: &str, channel: Value) -> (StatusCode, Value) {
    let path = format!("/api/projects/{project}/fleet/channel");
    rig.call(Method::PUT, &path, Some(&rig.token), Some(json!({ "channel": channel }))).await
}

async fn turns(rig: &Rig, agent: &str) -> Vec<Value> {
    rig.read(&format!("/api/agents/{agent}/turns")).await["turns"].as_array().unwrap().clone()
}

#[tokio::test]
async fn two_projects_made_to_report_in_one_channel_make_none_of_their_own_and_each_line_there_says_its_project()
 {
    let rig = Rig::new().await;
    let shared = channel(&rig, "self-education").await;
    let statistics = project(&rig, "Statistics", Some("self-education")).await;
    assert!(statistics["set_up"]["fleet"].is_string(), "{statistics}");
    assert_eq!(statistics["reports"], "self-education", "{statistics}");
    project(&rig, "Physics", Some(&shared)).await;
    // Neither has a channel of its own: there is the one they share.
    assert_eq!(channels(&rig).await, ["self-education"]);
    let there = members(&rig, "self-education").await;
    for agent in ["statistics-architect-1", "statistics-worker-1", "physics-architect-1", "physics-worker-1"]
    {
        assert!(there.iter().any(|one| one == agent), "{agent} among {there:?}");
    }
    // Each fleet said it is up there, its line saying its project, and
    // that naming the project is enough where others listen too.
    for name in ["statistics", "physics"] {
        rig.event("channel.message", move |event| {
            event.data["about"] == name
                && event.data["body"].as_str().is_some_and(|body| body.starts_with("The fleet for"))
        })
        .await;
    }
    let lines = said(&rig, "self-education").await;
    let up: Vec<(&str, &str)> = lines
        .iter()
        .filter(|one| one["body"].as_str().unwrap().starts_with("The fleet for"))
        .map(|one| (one["about"].as_str().unwrap(), one["body"].as_str().unwrap()))
        .collect();
    assert_eq!(up.len(), 2, "{lines:#?}");
    for (about, body) in up {
        assert!(body.starts_with(&format!("The fleet for {about} is up.")), "{body}");
    }
    let physics_up = lines.iter().find(|one| one["about"] == "physics").unwrap()["body"].as_str().unwrap();
    assert!(physics_up.contains("or name physics, and physics-architect-1 answers"), "{physics_up}");
    // Its team says where it reports, by the channel's name.
    for project in ["statistics", "physics"] {
        assert!(team(&rig, project).await.contains("\nchannel = \"self-education\"\n"), "{project}");
        let reports = rig.read(&format!("/api/projects/{project}/fleet/channel")).await;
        assert_eq!(reports["channel"], "self-education", "{reports}");
    }
    // A project of its own channel says none.
    project(&rig, "Shop", None).await;
    assert!(!team(&rig, "shop").await.contains("channel ="));
    assert_eq!(rig.read("/api/projects/shop/fleet/channel").await["channel"], Value::Null);
}

#[tokio::test]
async fn an_architect_in_a_shared_channel_answers_what_names_it_or_its_project_alone_and_answers_for_its_project()
 {
    let rig = Rig::new().await;
    channel(&rig, "self-education").await;
    project(&rig, "Statistics", Some("self-education")).await;
    project(&rig, "Physics", Some("self-education")).await;
    let post = |body: &'static str| {
        let rig = &rig;
        async move { rig.send("/api/channels/self-education/messages", json!({ "body": body })).await }
    };
    let answered = |agent: &'static str| {
        let rig = &rig;
        async move { rig.event("agent.turn.finished", move |event| event.data["slot"] == agent).await }
    };
    // Naming the project is enough.
    post("statistics: what is a p-value?").await;
    answered("statistics-architect-1").await;
    // What names no project, or two, is for nobody; what names one by `@` is for it.
    post("What should I read next?").await;
    post("How do physics and statistics meet?").await;
    post("@physics-architect-1 what comes after optics?").await;
    answered("physics-architect-1").await;
    assert_eq!(turns(&rig, "statistics-architect-1").await.len(), 1);
    assert_eq!(turns(&rig, "physics-architect-1").await.len(), 1);
    // Each was told it answers for its own project there.
    let asked = turns(&rig, "statistics-architect-1").await;
    let prompt = asked[0]["prompt"].as_str().unwrap();
    assert!(
        prompt.starts_with("You are statistics-architect-1, of the project statistics. This channel is not"),
        "{prompt}"
    );
    assert!(prompt.contains("you answer for statistics alone"), "{prompt}");
    // And what other fleets said there is shown it as theirs.
    let asked = turns(&rig, "physics-architect-1").await;
    let prompt = asked[0]["prompt"].as_str().unwrap();
    assert!(prompt.contains(" · statistics] The fleet for statistics is up."), "{prompt}");
    // Its answer is its project's.
    let answers: Vec<Value> = said(&rig, "self-education")
        .await
        .into_iter()
        .filter(|one| one["author"] == "agent:physics-architect-1")
        .collect();
    assert!(!answers.is_empty() && answers.iter().all(|one| one["about"] == "physics"), "{answers:#?}");
}

#[tokio::test]
async fn a_fleet_moved_by_its_teams_setting_reports_where_it_was_moved_and_its_old_channel_can_then_be_removed()
 {
    let rig = Rig::new().await;
    channel(&rig, "self-education").await;
    project(&rig, "Shop", None).await;
    rig.event("channel.message", |event| {
        event.data["body"].as_str().is_some_and(|body| body.starts_with("The fleet for shop is up."))
    })
    .await;
    let remove = |name: &'static str| {
        let rig = &rig;
        async move { rig.call(Method::DELETE, &format!("/api/channels/{name}"), Some(&rig.token), None).await }
    };
    // Its own channel is where it reports, and is not removed from under it.
    let (status, refused) = remove("shop").await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");

    // Its team's file says another channel, and is applied.
    let text = team(&rig, "shop").await;
    let moved = text.replacen("\n[[agents]]", "channel = \"self-education\"\n\n[[agents]]", 1);
    let applied = rig.send("/api/projects/shop/settings/team/apply", json!({ "text": moved })).await;
    assert!(applied["text"].as_str().unwrap().contains("\nchannel = \"self-education\"\n"), "{applied}");
    let there = members(&rig, "self-education").await;
    for agent in ["shop-architect-1", "shop-worker-1"] {
        assert!(there.iter().any(|one| one == agent), "{agent} among {there:?}");
    }
    // Said in both.
    let here = said(&rig, "self-education").await;
    let line = here.iter().find(|one| one["about"] == "shop").unwrap();
    assert!(line["body"].as_str().unwrap().starts_with("The fleet for shop reports here now"), "{line}");
    let left = said(&rig, "shop").await;
    let last = left.last().unwrap()["body"].as_str().unwrap();
    assert!(last.starts_with("The fleet for shop reports in #self-education now"), "{last}");
    let versions = rig.read("/api/projects/shop/settings/team").await["versions"].clone();
    assert!(versions.to_string().contains("made the fleet report in #self-education"), "{versions}");

    // What it says from now on is said there: of a stage, by the stage, and of the fleet, by the fleet.
    rig.send("/api/collections/shop/stages/records", json!({ "fields": { "title": "qa" } })).await;
    for says in ["The stage qa names a column", "The stage qa is for the role qa"] {
        let told = rig
            .event("channel.message", move |event| {
                event.data["body"].as_str().is_some_and(|body| body.starts_with(says))
            })
            .await;
        assert_eq!(
            (told.data["channel_name"].as_str(), told.data["about"].as_str()),
            (Some("self-education"), Some("shop"))
        );
    }

    // Its old channel is free: removed as any other.
    let (status, gone) = remove("shop").await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    // Asked again where it already is, nothing moves.
    let (status, again) = report_in(&rig, "shop", json!("self-education")).await;
    assert_eq!((status, again["moved"].as_bool()), (StatusCode::OK, Some(false)), "{again}");
    assert_eq!(again["channel"], "self-education");
}

#[tokio::test]
async fn a_channel_a_fleet_may_not_report_in_is_refused_with_what_to_do_and_nothing_is_changed() {
    let rig = Rig::new().await;
    channel(&rig, "general").await;
    let kept = rig.send("/api/channels", json!({ "name": "quiet", "kept": true })).await;
    let kept = kept["id"].as_str().unwrap().to_string();
    let old = channel(&rig, "old").await;
    rig.send(&format!("/api/channels/{old}/archive"), json!({})).await;
    project(&rig, "Shop", None).await;
    let refusals = [
        (
            json!("nonesuch"),
            StatusCode::NOT_FOUND,
            "there is no channel #nonesuch for `shop`'s fleet to report in",
        ),
        (json!(kept), StatusCode::BAD_REQUEST, "is private, read by its members alone"),
        (json!("old"), StatusCode::BAD_REQUEST, "#old is archived, and nothing is said in it"),
    ];
    for (named, status, says) in &refusals {
        let (came, refused) = report_in(&rig, "shop", named.clone()).await;
        assert_eq!(came, *status, "{named}: {refused}");
        let why = refused["error"]["message"].as_str().unwrap();
        assert!(why.contains(says), "{named}: {why}");
    }
    // Its team's file saying one is refused whole, saying the same.
    let text = team(&rig, "shop").await;
    let wrong = text.replacen("\n[[agents]]", "channel = \"nonesuch\"\n\n[[agents]]", 1);
    let (status, refused) =
        rig.post("/api/projects/shop/settings/team/apply", json!({ "text": wrong })).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{refused}");
    assert_eq!(team(&rig, "shop").await, text, "nothing of it was written");
    assert_eq!(rig.read("/api/projects/shop/fleet/channel").await["channel"], Value::Null);
    // A project made to report in one is not made at all; nor one with no fleet to report.
    let (status, refused) =
        rig.post("/api/projects", json!({ "name": "Depot", "set_up": true, "channel": "nonesuch" })).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{refused}");
    let (status, refused) = rig
        .post("/api/projects", json!({ "name": "Depot", "set_up": ["board"], "channel": "general" }))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(refused["error"]["message"].as_str().unwrap().contains("needs its fleet"), "{refused}");
    let projects = rig.read("/api/projects").await;
    assert!(!projects.to_string().contains("\"depot\""), "{projects}");
    // A project with no fleet has nothing to report anywhere.
    rig.send("/api/projects", json!({ "name": "Bare", "set_up": false })).await;
    let (status, refused) = report_in(&rig, "bare", json!("general")).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{refused}");
    assert!(refused["error"]["message"].as_str().unwrap().contains("fleet init bare"), "{refused}");
}
