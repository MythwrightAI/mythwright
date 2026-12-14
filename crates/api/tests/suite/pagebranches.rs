//! A page's branches (card 1221, the page builder's P7; spec 1246 q8): a concept of a page kept as a page beside it,
//! with a name, made from the page or from another branch. It has its own room to be written together in, its own
//! history and its own way to the Trash, and goes there with its page; it is in no tree, list, graph, search or route
//! of a site. Chosen, its text and settings are the page's, as one revision of the page that names it; the others are
//! kept or sent to the Trash. Making or choosing one takes writing the page.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

fn id(made: &Value) -> String {
    made["id"].as_str().unwrap_or_else(|| panic!("no id: {made}")).to_string()
}

/// Makes a branch of `page` called `name` (from the branch `from` names, where one is) as the owner.
async fn branch(rig: &Rig, page: &str, name: &str, from: Option<&str>) -> Value {
    rig.send(&format!("/api/pages/{page}/branches"), json!({ "name": name, "from": from })).await
}

/// What a page or branch says now.
async fn data(rig: &Rig, page: &str) -> Value {
    rig.read(&format!("/api/pages/{page}")).await["page"]["data"].clone()
}

async fn revisions(rig: &Rig, page: &str) -> Vec<Value> {
    rig.read(&format!("/api/pages/{page}/revisions")).await["revisions"].as_array().unwrap().clone()
}

/// Saves `fields` of a page as its editor does.
async fn save(rig: &Rig, page: &str, fields: Value) {
    let (status, said) = rig
        .call(
            Method::PATCH,
            &format!("/api/pages/{page}"),
            Some(&rig.token),
            Some(json!({ "fields": fields })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{said}");
}

/// What a search for `words` finds, once the index has taken in everything that happened: each hit as text.
async fn found(rig: &Rig, words: &str) -> String {
    rig.node().app.studio.search.catch_up().await.unwrap();
    rig.read(&format!("/api/search?q={words}")).await["hits"].to_string()
}

#[tokio::test]
async fn a_branch_is_a_page_beside_its_page_with_its_own_room_and_history_in_no_tree_list_graph_or_search() {
    let rig = Rig::new().await;
    let page = id(&rig
        .send("/api/pages", json!({ "title": "Shop", "body": "Our plain shop front, marigold.\n" }))
        .await);
    save(&rig, &page, json!({ "page_web": true, "page_width": "width.wide" })).await;

    let mark = rig.mark();
    let made = branch(&rig, &page, "Calm", None).await;
    let calm = id(&made["branch"]);
    let said = rig.event("topic.branched", |event| event.data["branch"] == calm.as_str()).await;
    assert_eq!(said.data["record"], page.as_str(), "said of the page, whose readers read it again: {said:?}");
    assert_eq!(said.data["name"], "Calm");
    assert!(rig.mark() > mark);
    // A copy of the page's text and settings, of its place, under no page, marked as its page's concept.
    let held = data(&rig, &calm).await;
    let front = "Our plain shop front, marigold.\n";
    assert_eq!(held["title"], "Shop");
    assert_eq!(held["body"], front);
    assert_eq!(held["page_web"], true);
    assert_eq!(held["page_width"], "width.wide");
    assert_eq!(held["branch_of"], page.as_str());
    assert_eq!(held["branch"], "Calm");
    assert_eq!(held["parent"], Value::Null);
    assert_eq!(held["workspace"], data(&rig, &page).await["workspace"]);
    let read = rig.read(&format!("/api/pages/{calm}")).await;
    assert_eq!(read["branched"]["page"]["id"], page.as_str(), "{read}");
    assert_eq!(read["branched"]["name"], "Calm");
    // A page made under the page is the page's alone, not its branch's.
    let under = id(&rig
        .send("/api/pages", json!({ "title": "Hours", "body": "Nine to five.", "under": page }))
        .await);
    let read = rig.read(&format!("/api/pages/{page}")).await;
    assert_eq!(read["branches"], json!([{ "id": calm, "name": "Calm", "title": "Shop" }]), "{read}");
    // The page under it is its page's alone.
    let pages: Vec<&str> =
        read["pages"].as_array().unwrap().iter().filter_map(|one| one["id"].as_str()).collect();
    assert_eq!(pages, [under.as_str()]);

    // Its own room and its own history: written there, the page is not.
    let room =
        rig.send(&format!("/api/pages/{calm}/live"), json!({ "field": "body", "client": "ada-1" })).await;
    assert_eq!(room["base"], front, "a room of its own, from its own text: {room}");
    assert_eq!(room["page"], calm.as_str());
    save(&rig, &calm, json!({ "body": "A calm shop front, quiet and marigold.\n" })).await;
    let body = data(&rig, &page).await["body"].as_str().unwrap().to_string();
    assert!(body.starts_with(front), "{body}");
    assert_eq!(revisions(&rig, &calm).await.len(), 2, "made, then written");
    assert_eq!(revisions(&rig, &page).await.len(), 1, "the page's history is its own");

    // Made from another branch, it is a copy of that one; two of one name are one too many.
    let bold = id(&branch(&rig, &page, "Bold", Some("calm")).await["branch"]);
    assert_eq!(data(&rig, &bold).await["body"], "A calm shop front, quiet and marigold.\n");
    let (status, said) = rig
        .call(
            Method::POST,
            &format!("/api/pages/{page}/branches"),
            Some(&rig.token),
            Some(json!({ "name": "bold" })),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{said}");
    assert!(said.to_string().contains("has a branch called `bold` already"), "{said}");
    // Named by a branch, the page is the branch's page.
    let listed = rig.read(&format!("/api/pages/{bold}/branches")).await;
    assert_eq!(listed["page"]["id"], page.as_str());
    let names: Vec<&str> =
        listed["branches"].as_array().unwrap().iter().filter_map(|one| one["name"].as_str()).collect();
    assert_eq!(names, ["Calm", "Bold"]);

    // In no list, no tree, no graph and no search; the page is still found by its title alone.
    let all = rig.read("/api/pages").await.to_string();
    assert!(!all.contains(&calm) && !all.contains(&bold), "{all}");
    assert_eq!(rig.read("/api/pages/Shop").await["page"]["id"], page.as_str());
    let space = rig.read("/api/workspaces").await["usual"].as_str().unwrap().to_string();
    let tree = rig.read(&format!("/api/workspaces/{space}/tree")).await.to_string();
    assert!(tree.contains(&page) && !tree.contains(&calm), "{tree}");
    let graph = rig.read(&format!("/api/workspaces/{space}/graph")).await.to_string();
    assert!(graph.contains(&page) && !graph.contains(&calm), "{graph}");
    let hits = found(&rig, "marigold").await;
    assert!(hits.contains(&page), "the page is found: {hits}");
    assert!(!hits.contains(&calm) && !hits.contains(&bold), "no branch is: {hits}");
    let hits = found(&rig, "quiet").await;
    assert!(!hits.contains(&calm), "{hits}");

    // Nothing is made under a branch, nor is one moved in the tree.
    let (status, said) = rig
        .call(Method::POST, "/api/pages", Some(&rig.token), Some(json!({ "title": "Inside", "under": calm })))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
    assert!(said.to_string().contains("is a branch of the page"), "{said}");
    let (status, said) = rig
        .call(
            Method::POST,
            &format!("/api/pages/{calm}/move"),
            Some(&rig.token),
            Some(json!({ "under": under })),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");

    // To the Trash as any page, and back.
    let (status, gone) =
        rig.call(Method::DELETE, &format!("/api/records/{bold}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    assert_eq!(
        rig.read(&format!("/api/pages/{page}/branches")).await["branches"].as_array().unwrap().len(),
        1
    );
    let trash = gone["trash"].as_str().unwrap().to_string();
    rig.send(&format!("/api/trash/{trash}/restore"), json!({})).await;
    assert_eq!(data(&rig, &bold).await["branch_of"], page.as_str(), "given back a branch of its page");
    // And with its page: the page in the Trash takes its branches, and they come back with it.
    let (status, gone) =
        rig.call(Method::DELETE, &format!("/api/records/{page}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    let (status, _) = rig.get(&format!("/api/pages/{calm}")).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "gone with its page");
    let trash = gone["trash"].as_str().unwrap().to_string();
    rig.send(&format!("/api/trash/{trash}/restore"), json!({})).await;
    assert_eq!(data(&rig, &calm).await["body"], "A calm shop front, quiet and marigold.\n");
    assert_eq!(
        rig.read(&format!("/api/pages/{page}/branches")).await["branches"].as_array().unwrap().len(),
        2
    );

    // Its own fields are the keeper's: no other door makes a page a branch.
    let (status, said) = rig
        .call(
            Method::PATCH,
            &format!("/api/records/{under}"),
            Some(&rig.token),
            Some(json!({ "fields": { "branch_of": page } })),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
    assert!(said.to_string().contains("page branch"), "{said}");
}

#[tokio::test]
async fn choosing_a_branch_makes_its_text_and_settings_the_pages_as_one_revision_that_names_it() {
    let rig = Rig::new().await;
    let page = id(&rig.send("/api/pages", json!({ "title": "Shop", "body": "The shop as it is.\n" })).await);
    save(&rig, &page, json!({ "page_width": "width.wide", "page_hero": "band" })).await;
    let calm = id(&branch(&rig, &page, "Calm", None).await["branch"]);
    let bold = id(&branch(&rig, &page, "Bold", None).await["branch"]);
    save(&rig, &calm, json!({ "body": "```section\nid: hero\nscheme: scheme.dark\n# Calm\n```\n" })).await;
    save(&rig, &calm, json!({ "page_web": true, "page_hero": "title" })).await;
    let before = revisions(&rig, &page).await.len();

    let mark = rig.mark();
    let chosen = rig
        .send(&format!("/api/pages/{page}/choose"), json!({ "branch": "calm", "trash_others": true }))
        .await;
    assert_eq!(chosen["changed"], true, "{chosen}");
    assert_eq!(chosen["chosen"]["id"], calm.as_str());
    let now = data(&rig, &page).await;
    assert_eq!(now["body"], "```section\nid: hero\nscheme: scheme.dark\n# Calm\n```\n");
    assert_eq!(now["page_web"], true);
    assert_eq!(now["page_hero"], "title");
    assert_eq!(now["page_width"], "width.wide", "what the branch held of the page stays");
    assert_eq!(now["title"], "Shop", "its title is its own");
    // One revision, which names the branch, said as such.
    let history = revisions(&rig, &page).await;
    assert_eq!(history.len(), before + 1, "{history:?}");
    let last = history.last().unwrap();
    assert_eq!(last["branch"], json!({ "id": calm, "name": "Calm" }), "{last}");
    assert_eq!(last["body"], now["body"]);
    let said = rig.event("topic.chosen", |event| event.data["record"] == page.as_str()).await;
    assert_eq!(said.data["branch"]["name"], "Calm");
    assert_eq!(said.data["nth"], json!(history.len()));
    assert!(rig.mark() > mark);
    // The others went to the Trash; the one chosen is kept.
    assert_eq!(chosen["trashed"].as_array().unwrap().len(), 1, "{chosen}");
    let (status, _) = rig.get(&format!("/api/pages/{bold}")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(rig.read("/api/trash").await.to_string().contains(&bold));
    let left = rig.read(&format!("/api/pages/{page}/branches")).await["branches"].clone();
    assert_eq!(left, json!([{ "id": calm, "name": "Calm", "title": "Shop" }]));

    // Chosen again with nothing to change, nothing is written; kept, the others stay.
    let again = rig.send(&format!("/api/pages/{page}/choose"), json!({ "branch": calm })).await;
    assert_eq!(again["changed"], false, "{again}");
    assert_eq!(revisions(&rig, &page).await.len(), history.len());
    let (status, said) = rig
        .call(
            Method::POST,
            &format!("/api/pages/{page}/choose"),
            Some(&rig.token),
            Some(json!({ "branch": "Loud" })),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{said}");
    assert!(said.to_string().contains("has no branch `Loud`"), "{said}");
}

#[tokio::test]
async fn making_or_choosing_a_branch_is_refused_to_whoever_may_not_write_the_page() {
    let rig = Rig::new().await;
    let page = id(&rig.send("/api/pages", json!({ "title": "Shop", "body": "Words." })).await);
    let calm = id(&branch(&rig, &page, "Calm", None).await["branch"]);
    let reader = rig.send("/api/credentials", json!({ "name": "reader", "scopes": ["records:read"] })).await;
    let reader = reader["token"].as_str().unwrap().to_string();
    let (status, listed) =
        rig.call(Method::GET, &format!("/api/pages/{page}/branches"), Some(&reader), None).await;
    assert_eq!(status, StatusCode::OK, "whoever reads the page reads its branches: {listed}");
    let (status, said) = rig
        .call(
            Method::POST,
            &format!("/api/pages/{page}/branches"),
            Some(&reader),
            Some(json!({ "name": "Bold" })),
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{said}");
    let (status, said) = rig
        .call(
            Method::POST,
            &format!("/api/pages/{page}/choose"),
            Some(&reader),
            Some(json!({ "branch": calm })),
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{said}");
    assert_eq!(
        rig.read(&format!("/api/pages/{page}/branches")).await["branches"].as_array().unwrap().len(),
        1
    );
    assert_eq!(revisions(&rig, &page).await.len(), 1, "nothing chosen");
    let (status, said) = rig
        .call(
            Method::POST,
            &format!("/api/pages/{page}/branches"),
            Some(&rig.token),
            Some(json!({ "name": " " })),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
    assert!(said.to_string().contains("A branch is called something"), "{said}");
}

#[tokio::test]
async fn a_branch_is_on_no_route_of_a_site() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Ponds", "set_up": false })).await;
    let init = rig
        .send("/api/apply", json!({ "blueprint": "std/design-library", "project": "ponds", "wait": true }))
        .await;
    assert_eq!(init["finished"]["status"], "ok", "{init}");
    let guide = id(&rig.send("/api/pages", json!({ "title": "Pond guide", "body": "Start here." })).await);
    let calm = id(&branch(&rig, &guide, "Calm", None).await["branch"]);
    save(&rig, &calm, json!({ "body": "A heron waits by the reeds." })).await;
    let site = json!({
        "title": "Ponds",
        "pages": [
            { "route": "/guide", "wiki": guide, "template": "article-page" },
            { "route": "/concept", "page": calm, "template": "article-page" }
        ]
    });
    let body = json!({ "path": "design/site.json", "content": site.to_string() });
    let (status, said) =
        rig.call(Method::PUT, "/api/projects/ponds/file", Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let published = rig.send("/api/projects/ponds/design/publish", json!({})).await;
    let files: Vec<&str> = published["files"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert!(files.contains(&"site/guide/index.html"), "{files:?}");
    for file in files.iter().filter(|file| file.ends_with(".html")) {
        let read = rig.read(&format!("/api/projects/ponds/file?path={file}")).await;
        let text = read["content"].as_str().unwrap_or_default();
        assert!(!text.contains("heron") && !text.contains(&calm), "{file} draws no branch: {text}");
    }
}
