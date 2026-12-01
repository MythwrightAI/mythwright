//! A topic or a wiki of the factory's as pages of a project's site: where a
//! wiki's pages are, and a page drawn in its template with the topic, the
//! site's navigation and the wiki's tree each in its slot. What draws the
//! topic itself is the client's renderer, run by the daemon (the API
//! suite's `designtopics.rs`); here a stand-in draws it.

use std::sync::Arc;

use design::publish::{self, Body, Design};
use design::topical::{self, Placed, Topic, Topics};
use serde_json::{Value, json};

fn lines(pages: &[(&str, Option<&str>, &str)]) -> Vec<(String, Option<String>, String)> {
    pages
        .iter()
        .map(|(id, parent, title)| (id.to_string(), parent.map(str::to_string), title.to_string()))
        .collect()
}

#[test]
fn a_wiki_is_at_its_route_and_each_page_under_it_at_its_title_under_the_page_above() {
    let placed = topical::wiki_placed(
        "/docs",
        &lines(&[
            ("@-topics-1", None, "Guide"),
            ("@-topics-2", Some("@-topics-1"), "Getting started!"),
            ("@-topics-3", Some("@-topics-2"), "Setup"),
            ("@-topics-4", Some("@-topics-1"), "Getting Started"),
            ("@-topics-5", Some("@-topics-9"), "Lost"),
        ]),
    );
    let addresses: Vec<(&str, &str)> =
        placed.iter().map(|one| (one.topic.as_str(), one.address.as_str())).collect();
    assert_eq!(
        addresses,
        [
            ("@-topics-1", "/docs"),
            ("@-topics-2", "/docs/getting-started"),
            ("@-topics-3", "/docs/getting-started/setup"),
            ("@-topics-4", "/docs/getting-started-2"),
        ],
        "two pages beside each other of one title are told apart, and a page whose parent is not there is left out"
    );
    assert!(placed.iter().all(|one| one.route == "/docs"));
    assert_eq!(placed[0].parent, None);
    let top = topical::wiki_placed(
        "/",
        &lines(&[("@-topics-1", None, "Home"), ("@-topics-2", Some("@-topics-1"), "About")]),
    );
    assert_eq!(top[1].address, "/about");
}

const TEMPLATE: &str = r#"{ "name": "article-page", "props": [{ "name": "site", "type": "text", "default": "Site" }],
  "root": { "id": "root", "kind": "frame", "children": [
    { "id": "header", "kind": "frame", "props": { "tag": "header" }, "children": [
      { "id": "name", "kind": "text", "props": { "tag": "strong", "text": "" }, "binds": { "text": "site" } },
      { "id": "nav", "kind": "slot", "props": { "name": "nav" } } ] },
    { "id": "pages", "kind": "slot", "props": { "name": "pages" } },
    { "id": "main", "kind": "frame", "props": { "tag": "main" }, "children": [
      { "id": "content", "kind": "slot", "props": { "name": "content" }, "children": [
        { "id": "said", "kind": "text", "props": { "text": "Words go here." } } ] } ] } ] } }"#;

/// A design whose site has a page of a topic and a wiki, each drawn by a stand-in that says what it was asked.
fn design() -> Design {
    let screens = [(
        "home".to_string(),
        r#"{ "name": "home", "root": { "id": "page", "kind": "frame" } }"#.to_string(),
    )];
    let site = json!({
        "title": "Ponds",
        "pages": [
            { "route": "/", "screen": "home" },
            { "route": "/about", "topic": "@-topics-7", "template": "article-page" },
            { "route": "/docs", "wiki": "@-topics-1", "template": "article-page" }
        ],
        "nav": [{ "label": "About", "to": "/about" }, { "label": "Docs", "to": "/docs" }]
    });
    let components = [("article-page".to_string(), TEMPLATE.to_string())];
    let mut design = Design::of(None, &components, &screens, &site.to_string()).expect("the site checks");
    let mut placed = vec![Placed {
        address: "/about".into(),
        route: "/about".into(),
        topic: "@-topics-7".into(),
        parent: None,
        title: "About us".into(),
    }];
    placed.extend(topical::wiki_placed(
        "/docs",
        &lines(&[("@-topics-1", None, "Guide"), ("@-topics-2", Some("@-topics-1"), "Setup")]),
    ));
    let topic = |id: &str, title: &str| Topic {
        id: id.into(),
        title: title.into(),
        body: format!("The words of {title}."),
        pictures: vec![("ratt_9".into(), "a frog.png".into())],
        ..Topic::default()
    };
    let read = [topic("@-topics-7", "About us"), topic("@-topics-1", "Guide")]
        .into_iter()
        .map(|one| (one.id.clone(), one))
        .collect();
    let drawer: topical::Drawer = Arc::new(|asked: &Value| {
        Ok(json!({
            "html": format!("<article data-asked=\"{}\">{}</article>", asked["id"].as_str().unwrap(), asked["body"].as_str().unwrap()),
            "pictures": ["ratt_9"],
            "frames": [{ "project": "ponds", "path": "sims/flow.html" }],
            "asked": asked,
        }))
    });
    design.topics = Topics { read, placed, drawer: Some(drawer) };
    design
}

fn page<'a>(published: &'a publish::Published, path: &str) -> &'a str {
    match published.files.iter().find(|file| file.path == path).map(|file| &file.body) {
        Some(Body::Text(text)) => text,
        other => panic!("{path} is not written as a page: {other:?}"),
    }
}

#[test]
fn a_topic_page_is_its_template_with_the_topic_and_the_sites_navigation_in_their_slots() {
    let published = publish::publish(&design(), &Default::default());
    let about = page(&published, "about/index.html");
    assert!(about.contains("<title>About us</title>"), "{about}");
    assert!(
        about.contains(r#"<article data-asked="@-topics-7">The words of About us.</article>"#),
        "{about}"
    );
    assert!(about.contains(">Ponds</strong>"), "the template's `site` is the site's title: {about}");
    let nav = about.find("class=\"site-nav\"").expect("the site's navigation");
    let header = about.find("data-path=\"header\"").expect("the template's header");
    assert!(nav > header, "the navigation is in the template's header, not over it: {about}");
    assert_eq!(about.matches("class=\"site-nav\"").count(), 1);
    assert_eq!(about.matches("<main").count(), 1, "the template's main is the page's: {about}");
    assert!(!about.contains("Words go here."), "what the slot holds where given nothing is not drawn");
    assert!(!about.contains("<script"), "a topic's page holds no script: {about}");
    let css = page(&published, "site.css");
    assert!(css.contains(".prose-heading"), "the site's sheet lays out what a topic is drawn as");
}

#[test]
fn a_wiki_is_a_page_for_each_of_its_pages_each_with_its_tree_and_the_one_shown_marked() {
    let published = publish::publish(&design(), &Default::default());
    let setup = page(&published, "docs/setup/index.html");
    assert!(setup.contains("<title>Setup</title>"));
    let tree = r#"<nav class="site-pages" aria-label="Pages of Guide"><ul><li><a href="../../docs/">Guide</a><ul><li><a href="../../docs/setup/" aria-current="page">Setup</a></li></ul></li></ul></nav>"#;
    assert!(
        setup.contains(&format!("data-node=\"wiki-pages\">{tree}</div>")),
        "the tree is in the template's slot `pages`: {setup}"
    );
    // A page the reader may not read is said not to be here, and the publish says why.
    assert!(setup.contains("There is nothing here."), "{setup}");
    assert!(
        published
            .notes
            .iter()
            .any(|note| note.contains("`@-topics-2`, which is not there, or not yours to read")),
        "{:?}",
        published.notes
    );
    let guide = page(&published, "docs/index.html");
    assert!(guide.contains(r#"<article data-asked="@-topics-1">"#));
    let map = page(&published, "sitemap.xml");
    for at in ["<loc>/about</loc>", "<loc>/docs</loc>", "<loc>/docs/setup</loc>"] {
        assert!(map.contains(at), "{map}");
    }
}

#[test]
fn what_a_topic_shows_is_written_beside_its_page_its_pictures_and_the_pages_it_runs() {
    let published = publish::publish(&design(), &Default::default());
    let beside: Vec<(&str, &Body)> = published
        .files
        .iter()
        .filter(|file| file.path.starts_with("assets/_topics/") || file.path.starts_with("_frames/"))
        .map(|file| (file.path.as_str(), &file.body))
        .collect();
    assert_eq!(
        beside,
        [
            ("assets/_topics/ratt_9/a-frog.png", &Body::Attached("ratt_9".into())),
            (
                "_frames/ponds/sims/flow.html",
                &Body::Framed { project: "ponds".into(), path: "sims/flow.html".into() }
            ),
        ],
        "each once, however many pages show it"
    );
}

#[test]
fn a_topic_is_asked_with_where_the_other_pages_its_pictures_and_its_frames_are_from_its_page() {
    let mut design = design();
    let asked = Arc::new(std::sync::Mutex::new(Vec::new()));
    let inner = design.topics.drawer.clone().unwrap();
    let kept = asked.clone();
    design.topics.drawer = Some(Arc::new(move |one: &Value| {
        kept.lock().unwrap().push(one.clone());
        inner(one)
    }));
    let (status, html) = publish::live(&design, &Default::default(), "/docs/", None);
    assert_eq!(status, 200, "{html}");
    let asked = asked.lock().unwrap().pop().expect("the topic was drawn");
    assert_eq!(asked["id"], "@-topics-1");
    // Each written from the top of the site, as every link of a site's page is.
    assert_eq!(
        asked["links"],
        json!({ "@-topics-7": "../about/", "@-topics-1": "../docs/", "@-topics-2": "../docs/setup/" })
    );
    assert_eq!(asked["pictures"], json!({ "ratt_9": "../assets/_topics/ratt_9/a-frog.png" }));
    assert_eq!(asked["frames"], "../_frames/");
    assert_eq!(asked["pages"], json!([{ "title": "Setup", "href": "../docs/setup/" }]));
    let (status, _) = publish::live(&design, &Default::default(), "/docs/nothing", None);
    assert_eq!(status, 404, "nothing is under a wiki but its pages");
}
