//! A topic's page settings and its layout blocks on a project's site (card
//! 714): the settings kept with the topic and held to what they may say,
//! the template they choose drawn where the route names none (the route's
//! own winning where it does), its parts coloured and its words as wide as
//! they say, its cover as the page's hero; and each layout block drawn by
//! the client's renderer, a component and a form among them by the site's,
//! the form kept from the live preview in its table.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

const TABLES: &str = "blueprint: page-tables
permissions: [projects, records]
steps:
  messages:
    do: collection.ensure
    with:
      name: messages
      fields: { name: { type: text }, email: { type: text } }
";

async fn put(rig: &Rig, path: &str, content: &str) {
    let body = json!({ "path": path, "content": content });
    let (status, said) =
        rig.call(Method::PUT, "/api/projects/ponds/file", Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{path}: {said}");
}

async fn read(rig: &Rig, path: &str) -> String {
    rig.read(&format!("/api/projects/ponds/file?path={path}")).await["content"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

async fn set(rig: &Rig, topic: &str, fields: Value) -> (StatusCode, Value) {
    rig.call(
        Method::PATCH,
        &format!("/api/records/{topic}"),
        Some(&rig.token),
        Some(json!({ "fields": fields })),
    )
    .await
}

/// Every kind of layout block, as a page keeps them.
const BLOCKS: &str = "# Ponds\n\n````columns\n## Still\nWater that rests.\n---\n## Moving\n```button\ntext: See prices\nto: /pricing\n```\n````\n\n```section\nbackground: color.surface-raised\nspacing: space.8\nat.phone.spacing: space.nope\n## Who we are\nPond people.\n```\n\n```cards\n### One\n---\n### Two\n```\n\n```gallery\n![A pond](attachment:ratt_nothing)\n```\n\n```component\nname: card\ntitle: Pro\n```\n\n```form\nname: contact\ntable: messages\nfield: Name | text | required\nfield: Email | email | required\nsubmit: Send\n```\n\n```columns\nonly one\n```";

/// A project with the library that ships and a table for messages, a page about it, and a site that shows the page.
async fn ponds(template: Option<&str>) -> (Rig, String) {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Ponds", "set_up": false })).await;
    let init = rig
        .send("/api/apply", json!({ "blueprint": "std/design-library", "project": "ponds", "wait": true }))
        .await;
    assert_eq!(init["finished"]["status"], "ok", "{init}");
    let made = rig.send("/api/apply", json!({ "source": TABLES, "project": "ponds", "wait": true })).await;
    assert_eq!(made["finished"]["status"], "ok", "{made}");
    let about =
        rig.send("/api/pages", json!({ "title": "About ponds", "body": BLOCKS, "project": "ponds" })).await;
    let about = about["id"].as_str().unwrap().to_string();
    let mut page = json!({ "route": "/about", "page": about });
    if let Some(template) = template {
        page["template"] = json!(template);
    }
    put(&rig, "design/site.json", &json!({ "title": "Ponds", "pages": [page] }).to_string()).await;
    (rig, about)
}

#[tokio::test]
async fn a_topics_page_settings_are_kept_with_it_and_refused_where_they_say_what_none_may() {
    let (rig, about) = ponds(None).await;
    let fields = json!({
        "page_template": "article-page", "page_width": "width.wide", "page_hero": "title",
        "page_backgrounds": "header=color.accent; footer=color.text",
    });
    let (status, said) = set(&rig, &about, fields.clone()).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let read = rig.read(&format!("/api/pages/{about}")).await;
    for (field, value) in fields.as_object().unwrap() {
        assert_eq!(&read["page"]["data"][field], value, "{field}: {read}");
    }
    let (status, said) = set(&rig, &about, json!({ "page_hero": "banner" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
    assert_eq!(
        said["error"]["message"],
        "`banner` is no way to show a cover: it is `band`, `title` or `none`."
    );
    let (status, said) = set(&rig, &about, json!({ "page_backgrounds": "header" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
    assert!(said["error"]["message"].as_str().unwrap().starts_with("`header` is no part's colour"), "{said}");
    let read = rig.read(&format!("/api/pages/{about}")).await;
    assert_eq!(read["page"]["data"]["page_hero"], "title", "what was refused changed nothing: {read}");
}

#[tokio::test]
async fn the_site_draws_a_topic_in_the_template_its_settings_choose_coloured_and_as_wide_as_they_say() {
    let (rig, about) = ponds(None).await;
    let (status, said) = set(
        &rig,
        &about,
        json!({
            "page_template": "article-page", "page_width": "width.wide", "page_hero": "title",
            "page_backgrounds": "header=color.accent; root=color.surface-raised; nowhere=color.accent",
            "cover": "gradient:sea",
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let published = rig.send("/api/projects/ponds/design/publish", json!({})).await;
    let page = read(&rig, "site/about/index.html").await;
    assert!(
        page.contains("data-component=\"article-page\""),
        "drawn in the template its settings choose: {page}"
    );
    // Its parts coloured by the library's tokens, and its words as wide as `width.wide`, nothing round them holding them in.
    assert!(page.contains("background: var(--color-accent)"), "{page}");
    assert!(page.contains("background: var(--color-surface-raised)"), "{page}");
    assert!(page.contains("max-width: var(--width-wide)"), "{page}");
    assert!(page.contains("max-width: none"), "{page}");
    // Its cover across the page under the header, the title over it, and said once.
    assert!(page.contains("<div class=\"page-hero\" data-hero=\"title\"><div class=\"page-hero-fill\" data-gradient=\"sea\"></div><h1 class=\"page-hero-title\">About ponds</h1></div>"), "{page}");
    assert_eq!(page.matches("<h1").count(), 1, "{page}");
    assert!(page.find("page-hero").unwrap() < page.find("topic-article").unwrap(), "{page}");
    let notes: Vec<&str> = published["notes"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert!(notes.contains(&"The page `/about` colours `nowhere`, which is no part of `article-page`: it is drawn as `article-page` has it."), "{notes:?}");

    // A route's own template wins over the topic's, and one that is no template is said and drawn with none.
    let site = json!({ "pages": [{ "route": "/about", "page": about, "template": "article-page" }] });
    put(&rig, "design/site.json", &site.to_string()).await;
    set(&rig, &about, json!({ "page_template": "button" })).await;
    let published = rig.send("/api/projects/ponds/design/publish", json!({})).await;
    assert!(read(&rig, "site/about/index.html").await.contains("data-component=\"article-page\""));
    let notes: Vec<&str> = published["notes"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert!(!notes.iter().any(|note| note.contains("button")), "{notes:?}");
    put(&rig, "design/site.json", &json!({ "pages": [{ "route": "/about", "page": about }] }).to_string())
        .await;
    let published = rig.send("/api/projects/ponds/design/publish", json!({})).await;
    let notes: Vec<&str> = published["notes"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert!(notes.contains(&"The page `/about` is drawn in `button` (its page settings), which is no template of the project, a component with a slot: it is drawn with none."), "{notes:?}");
    assert!(!read(&rig, "site/about/index.html").await.contains("data-component=\"article-page\""));
}

/// A form sent to the live site as a sandboxed page sends it: from nowhere.
async fn post(rig: &Rig, way: &str, path: &str, body: &str) -> reqwest::Response {
    crate::client_builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .unwrap()
        .post(format!("{}{way}{path}", rig.url))
        .header("origin", "null")
        .header("sec-fetch-site", "cross-site")
        .header("content-type", "application/x-www-form-urlencoded")
        .body(body.to_string())
        .send()
        .await
        .unwrap()
}

#[tokio::test]
async fn layout_blocks_are_drawn_on_the_site_and_a_form_among_them_is_kept_from_the_live_preview() {
    let (rig, about) = ponds(Some("article-page")).await;
    let published = rig.send("/api/projects/ponds/design/publish", json!({})).await;
    let page = read(&rig, "site/about/index.html").await;
    assert!(page.contains("<div class=\"laid laid-columns\" data-layout=\"columns\" data-count=\"2\"><div class=\"laid-column\">"), "{page}");
    assert!(page.contains("<a class=\"laid-button-link tone-primary\" data-to=\"/pricing\" href=\"../pricing/\">See prices</a>"), "a route from where the page is: {page}");
    // Its keys as the variables the site's sheet reads at each width (card 1221), one the library has not left out.
    assert!(page.contains("<section class=\"laid laid-section\" data-layout=\"section\" data-keys=\"background spacing\" style=\"--laid-bg: var(--color-surface-raised); --laid-space: var(--space-8)\" data-background=\"color.surface-raised\">"), "{page}");
    let sheet = read(&rig, "site/site.css").await;
    assert!(
        sheet.contains("@media (max-width: 767.98px) { .laid { --laid-bg-now: var(--laid-bg-phone,"),
        "{sheet}"
    );
    assert!(
        sheet.contains(".laid:not([data-keys~=\"phone:spacing\"]) { --laid-space-phone: initial; }"),
        "{sheet}"
    );
    assert!(
        page.contains("<div class=\"laid laid-cards\" data-layout=\"cards\"><div class=\"laid-card\">"),
        "{page}"
    );
    assert!(
        page.contains("<div class=\"laid laid-gallery\" data-layout=\"gallery\" data-count=\"1\">"),
        "{page}"
    );
    // The component and the form are drawn by the site's renderer, in classes of their own after the template's.
    let component =
        page.split("data-embed=\"embed-1\">").nth(1).expect("the component is drawn in its place");
    assert!(component.starts_with("<article class=\"n"), "{component}");
    assert!(component.contains("data-component=\"card\""), "{component}");
    let form = page.split("data-embed=\"embed-2\">").nth(1).expect("the form is drawn in its place");
    assert!(form.starts_with("<form "), "{form}");
    assert!(form.contains("name=\"email\""), "{form}");
    assert!(page.contains("<script>"), "a form takes the page's one script: {page}");
    let notes: Vec<&str> = published["notes"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert!(notes.contains(&"On `/about`, a `columns` block of “About ponds” is drawn as its code: Columns are two or three, each ended by a line ---: this has 1."), "{notes:?}");
    assert!(notes.contains(&"On `/about`, a `section` block of “About ponds” is drawn without its key at.phone.spacing: space.nope is no space of the design library."), "{notes:?}");
    assert!(notes.contains(&"The form `contact` has no `url`: published, it is sent nowhere. Give it the `https://` address it is sent to."), "{notes:?}");

    let way = rig.send("/api/sites/way", json!({ "project": "ponds" })).await;
    let way = way["path"].as_str().unwrap().to_string();
    let answer = rig.client.get(format!("{}{way}about/", rig.url)).send().await.unwrap();
    let page = answer.text().await.unwrap();
    let action = format!("action=\"../_forms/{}/contact?back=/about\"", about.replace('@', "%40"));
    assert!(page.contains(&action), "{page}");
    let refused =
        post(&rig, &way, &format!("_forms/{about}/contact?back=%2Fabout"), "name=Ada&email=ada").await;
    assert_eq!(refused.status(), StatusCode::BAD_REQUEST);
    let said = refused.text().await.unwrap();
    assert!(said.contains("<p>Email is no email address: write it like name@example.com.</p>"), "{said}");
    let kept = post(
        &rig,
        &way,
        &format!("_forms/{about}/contact?back=%2Fabout"),
        "name=Ada&email=ada%40example.com",
    )
    .await;
    assert_eq!(kept.status(), StatusCode::SEE_OTHER);
    let records = rig.read("/api/collections/ponds/messages/records").await;
    let data: Vec<&Value> = records["records"].as_array().unwrap().iter().map(|one| &one["data"]).collect();
    assert_eq!(data, [&json!({ "name": "Ada", "email": "ada@example.com" })]);
    let none = post(&rig, &way, &format!("_forms/{about}/nothing?back=%2Fabout"), "name=Ada").await;
    assert_eq!(none.status(), StatusCode::BAD_REQUEST);
    assert!(
        none.text().await.unwrap().contains(&format!("There is no form `nothing` on the page `{about}`."))
    );
}
