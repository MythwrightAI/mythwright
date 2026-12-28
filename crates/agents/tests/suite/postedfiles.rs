//! What an agent is told of a project's file attached to a message, and what somebody is shown of a channel's
//! documents, where they do not open the project it is of (decision 0012): that there is one and it is kept from
//! them, and neither whose it is nor where.

use kernel::{Opens, Principal};
use serde_json::{Value, json};
use studio::docs::Doc;
use studio::membered::Reach;
use studio::{Belongs, Place};

use crate::plan::{plan, step};
use crate::{Rig, ada, own};

/// `builder` of `shop` and `digger` of `yard`, both in `digging`, a channel of the workspace `lab` and of no project:
/// the channel's id.
async fn digging(rig: &Rig) -> String {
    rig.agent("builder", "fake").await;
    rig.studio.projects.create("Yard", None, &ada()).await.unwrap();
    let digger = agents::SlotSpec {
        name: "digger".into(),
        adapter: Some("fake".into()),
        project: Some("yard".into()),
        ..Default::default()
    };
    rig.agents.ensure(digger, &ada()).await.unwrap();
    rig.studio.workspaces.create("lab", &ada()).await.unwrap();
    let channels = &rig.studio.channels;
    let made = channels.create("digging", None, "", &ada()).await.unwrap();
    rig.studio.workspaces.place_channel(&made.id, Belongs::Workspace("lab"), &ada()).await.unwrap();
    for name in ["builder", "digger"] {
        let actor = format!("agent:{name}");
        rig.studio.identity.put_member("lab", &actor, Reach::Named, &ada()).await.unwrap();
        channels.join(&own(), &made.id, &actor, name).await.unwrap();
        let who = rig.agents.principal_of(&rig.agents.slot(name).await.unwrap());
        assert_eq!((who.opens("shop"), who.opens("yard")), (name == "builder", name == "digger"));
    }
    made.id
}

/// Says `body` in `channel` with a file of `shop` and a copy attached.
async fn says(rig: &Rig, channel: &str, body: &str) {
    let files = &rig.studio.channels.attachments;
    let file = files.add_file(&own(), channel, "user:ada", "shop", "beds/plan.md").await.unwrap();
    let copy = files.add(&own(), channel, &ada(), "notes.txt", None, b"nine".to_vec()).await.unwrap();
    let with = [file.id, copy.id];
    let place = Place { attachments: &with, ..Place::default() };
    rig.studio.channels.post_at(channel, &ada(), body, place).await.unwrap();
}

#[tokio::test]
async fn an_agent_is_told_the_command_that_reads_a_projects_file_only_where_it_may_read_it() {
    let rig = Rig::new().await;
    let channel = digging(&rig).await;
    let dir = rig.studio.projects.dir_of("shop").unwrap();
    std::fs::create_dir_all(dir.join("beds")).unwrap();
    std::fs::write(dir.join("beds/plan.md"), "the medlars").unwrap();
    // Said before, and so shown as what was said earlier, and said to both.
    says(&rig, &channel, "the first plan").await;
    says(&rig, &channel, "@builder @digger the plan").await;
    rig.turns_finished(2).await;
    let told = |name: &str| {
        let seen = rig.fake.seen.lock().unwrap();
        seen.iter().find(|seen| seen.slot == name).unwrap().prompt.clone()
    };
    let read = format!(
        "attached: plan.md (text/markdown), the file `beds/plan.md` of `shop` (`{} file read shop beds/plan.md`)",
        brand::CLI
    );
    let kept = "attached: plan.md (text/markdown), a file of a project that is kept from you";
    let copy = "attached: notes.txt (text/plain), read with";
    let (builder, digger) = (told("builder"), told("digger"));
    let times = |prompt: &str, words: &str| prompt.matches(words).count();
    assert_eq!(
        (times(&builder, &read), times(&builder, kept), times(&builder, copy)),
        (2, 0, 2),
        "{builder}"
    );
    assert_eq!((times(&digger, &read), times(&digger, kept), times(&digger, copy)), (0, 2, 2), "{digger}");
    assert!(!digger.contains("beds") && !digger.contains("shop"), "{digger}");
}

/// What a message that names `beds/plan.md` of `shop` has attached to it.
async fn names_a_file(rig: &Rig, channel: &str) -> Vec<studio::Attachment> {
    let files = &rig.studio.channels.attachments;
    vec![files.add_file(&own(), channel, "user:ada", "shop", "beds/plan.md").await.unwrap()]
}

#[tokio::test]
async fn whoever_posts_a_projects_file_learns_whether_somebody_who_reads_it_does_not_open_the_project() {
    let rig = Rig::new().await;
    let channel = digging(&rig).await;
    let named = names_a_file(&rig, &channel).await;
    let files = &rig.studio.channels.attachments;
    let copy = files.add(&own(), &channel, &ada(), "notes.txt", None, b"nine".to_vec()).await.unwrap();
    let copy = vec![copy];
    // `digger` reads it there, and opens `yard` alone.
    assert!(rig.agents.kept_from_some(&channel, &named).await);
    assert!(!rig.agents.kept_from_some(&channel, &copy).await, "a copy is everybody's");
    // In the project's own channel whoever reads it opens the project.
    let own_channel = rig.studio.channels.create("shop-talk", Some("shop"), "", &ada()).await.unwrap();
    let named = names_a_file(&rig, &own_channel.id).await;
    assert!(!rig.agents.kept_from_some(&own_channel.id, &named).await);
}

#[tokio::test]
async fn an_agent_from_outside_reads_the_files_of_the_project_it_was_invited_for_as_before() {
    let rig = Rig::new().await;
    let channel = digging(&rig).await;
    // As whoever holds its credential is answered: one that may read files, and one that holds its box alone.
    let invited = async |name: &str, scopes: Option<Vec<String>>| {
        let asked =
            agents::Invite { name: name.into(), project: Some("shop".into()), scopes, ..Default::default() };
        let invitation = rig.agents.invite(asked, &ada()).await.unwrap().invitation;
        let token = rig.agents.join(&invitation).await.unwrap().token;
        rig.studio.identity.authenticate(&token).await.unwrap()
    };
    let usual = kernel::principal::AGENT_SCOPES.iter().map(|scope| scope.to_string()).collect();
    let (walls, boxed) = (invited("walls", Some(usual)).await, invited("boxed", None).await);
    let dir = rig.studio.projects.dir_of("shop").unwrap();
    std::fs::create_dir_all(dir.join("beds")).unwrap();
    std::fs::write(dir.join("beds/plan.md"), "the medlars").unwrap();
    let named = names_a_file(&rig, &channel).await;
    let file = named[0].file.as_ref().unwrap();
    assert_eq!(studio::posted::standing(&rig.studio, &walls, file).await, ("there", 11));
    // It opens the project and may read no project's files, which kept them from it before too.
    assert!(boxed.opens("shop") && boxed.require("projects:read").is_err());
    assert_eq!(studio::posted::standing(&rig.studio, &boxed, file).await, ("kept", 0));
    let digger = rig.agents.principal_of(&rig.agents.slot("digger").await.unwrap());
    assert_eq!(studio::posted::standing(&rig.studio, &digger, file).await, ("kept", 0));
}

#[tokio::test]
async fn a_channels_document_of_a_project_somebody_does_not_open_is_kept_and_names_nothing() {
    let rig = Rig::new().await;
    let channel = digging(&rig).await;
    let fields = json!({ "title": { "type": "text", "required": true }, "path": { "type": "text" } });
    let library = json!({ "name": "guides", "store": "documents", "at": "guides", "fields": fields });
    let stock = json!({ "name": "stock", "fields": { "title": { "type": "text" } } });
    let steps = vec![step("guides", "collection.ensure", library), step("stock", "collection.ensure", stock)];
    let ran = rig.run(plan("tables", &[], steps, json!({})), json!({})).await;
    assert_eq!(ran.status, runner::RunStatus::Ok, "{:?}", ran.error);
    let dir = rig.studio.projects.dir_of("shop").unwrap();
    std::fs::create_dir_all(dir.join("guides")).unwrap();
    std::fs::write(dir.join("guides/install.md"), "# Installing the till\n").unwrap();
    std::fs::write(dir.join("notes.md"), "# Notes\n").unwrap();
    // Each kind of document, there and gone.
    let there = ["shop-guides:install", "shop/notes.md", "table:shop/stock"];
    let gone = ["shop-guides:sold", "shop/sold.md", "table:shop/sold"];
    for doc in there.iter().chain(&gone) {
        let doc = Doc::parse(doc).unwrap();
        assert!(rig.studio.channels.add_doc(&own(), &channel, &doc, &ada()).await.unwrap());
    }
    let grace = Principal { opens: Opens::project("yard"), ..ada() };
    let seen = async |who: &Principal| -> Vec<Value> {
        let kept = rig.studio.channels.docs(&own(), &channel).await.unwrap();
        rig.agents.docs_seen(kept, who).await.iter().map(|one| json!(one)).collect()
    };
    let hers = seen(&ada()).await;
    let said = |all: &[Value], key: &str| -> Vec<String> {
        all.iter().map(|one| one[key].as_str().unwrap_or_default().to_string()).collect()
    };
    assert_eq!(said(&hers, "doc"), [there, gone].concat(), "whoever opens the project reads each as it was");
    assert_eq!(said(&hers, "state"), ["there", "there", "there", "gone", "gone", "gone"]);
    let theirs = seen(&grace).await;
    assert_eq!(said(&theirs, "state"), ["kept"; 6], "{theirs:?}");
    for one in &theirs {
        assert!(one["title"].is_null() && one["project"].is_null() && one["path"].is_null(), "{one}");
        let whole = one.to_string();
        for word in ["shop", "install", "notes", "stock", "sold", "till"] {
            assert!(!whole.contains(word), "`{word}`: {whole}");
        }
    }

    // Nor is she told by adding one whether it is there.
    for (is, not) in there.iter().zip(&gone) {
        let refused = async |doc: &str| {
            let why = rig.agents.may_add_doc(&Doc::parse(doc).unwrap(), &grace).await.unwrap_err();
            (why.kind, why.message)
        };
        let (kind, words) = refused(is).await;
        let last = |doc: &str| doc.rsplit(['/', ':']).next().unwrap().to_string();
        assert_eq!((kind, words.replace(&last(is), &last(not))), refused(not).await, "{is}");
        assert_eq!(kind, kernel::ErrorKind::NotFound);
    }
}
