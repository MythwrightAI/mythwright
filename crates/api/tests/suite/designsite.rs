//! A project's site (D7): its pages published as plain files, byte for
//! byte; a page bound to a table published once for each record; the same
//! site served live through a way in, its form kept as a record of its
//! table or refused in its sentence; and nothing of a table drawn for a
//! reader who may not read it.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

const TOKENS: &str = r##"{
  "color": { "$type": "color", "accent": { "$value": "#4f46e5", "$extensions": { "modes": { "dark": "#818cf8" } } } },
  "space": { "$type": "dimension", "4": { "$value": "16px" } },
  "breakpoint": { "$type": "dimension", "phone": { "$value": "390px" }, "desktop": { "$value": "1280px" } }
}"##;

const TABLES: &str = "blueprint: site-tables
permissions: [projects, records]
steps:
  posts:
    do: collection.ensure
    with:
      name: posts
      fields: { title: { type: text, required: true }, slug: { type: text }, body: { type: text } }
  leads:
    do: collection.ensure
    with:
      name: leads
      fields: { email: { type: text }, agree: { type: flag } }
";

async fn put(rig: &Rig, path: &str, content: &Value) {
    let body = json!({ "path": path, "content": serde_json::to_string_pretty(content).unwrap() });
    let (status, said) = rig.call(Method::PUT, "/api/projects/shop/file", Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{path}: {said}");
}

fn screen(name: &str, root: Value) -> Value {
    json!({ "name": name, "device": "desktop", "root": root })
}

/// A shop with a home page, a blog listed from a table and a page for each
/// post, and a contact form kept in another table.
async fn shop() -> Rig {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let made = rig.send("/api/apply", json!({ "source": TABLES, "project": "shop", "wait": true })).await;
    assert_eq!(made["finished"]["status"], "ok", "{made}");
    let body = json!({ "path": "design/tokens.json", "content": TOKENS });
    let (status, said) = rig.call(Method::PUT, "/api/projects/shop/file", Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let svg = json!({ "path": "design/images/dot.svg", "content": "<svg xmlns=\"http://www.w3.org/2000/svg\"/>\n" });
    rig.call(Method::PUT, "/api/projects/shop/file", Some(&rig.token), Some(svg)).await;
    put(&rig, "design/screens/home.json", &screen("home", json!({
        "id": "page", "kind": "frame", "style": { "padding": "{space.4}" }, "at": { "phone": { "padding": 8 } },
        "children": [
            { "id": "title", "kind": "text", "props": { "tag": "h1", "text": "Shop" } },
            { "id": "dot", "kind": "image", "props": { "src": "design/images/dot.svg", "alt": "A dot" } },
            { "id": "more", "kind": "text", "props": { "tag": "a", "href": "/blog", "text": "Blog" } }
        ]
    }))).await;
    put(&rig, "design/screens/blog.json", &screen("blog", json!({
        "id": "page", "kind": "frame", "children": [
            { "id": "title", "kind": "text", "props": { "tag": "h1", "text": "Blog" } },
            { "id": "list", "kind": "frame", "props": { "tag": "ul" }, "children": [
                { "id": "item", "kind": "frame", "props": { "tag": "li" }, "repeat": { "table": "posts", "sort": "title" },
                  "style": { "color": "{color.accent}" },
                  "children": [{ "id": "link", "kind": "text", "props": { "tag": "a", "href": "/blog/{{slug}}", "text": "{{title}}" } }] }
            ] }
        ]
    }))).await;
    put(
        &rig,
        "design/screens/post.json",
        &screen(
            "post",
            json!({
                "id": "page", "kind": "frame", "children": [
                    { "id": "title", "kind": "text", "props": { "tag": "h1", "text": "{{title}}" } },
                    { "id": "body", "kind": "text", "props": { "tag": "p", "text": "{{body}}" } }
                ]
            }),
        ),
    )
    .await;
    put(&rig, "design/screens/contact.json", &screen("contact", json!({
        "id": "page", "kind": "frame", "children": [
            { "id": "title", "kind": "text", "props": { "tag": "h1", "text": "Write to us" } },
            { "id": "form", "kind": "form", "props": { "name": "contact", "table": "leads" }, "children": [
                { "id": "email", "kind": "input", "props": { "name": "email", "label": "Email", "type": "email", "required": true } },
                { "id": "agree", "kind": "checkbox", "props": { "name": "agree", "label": "the terms" } },
                { "id": "send", "kind": "submit", "props": { "text": "Send" } }
            ] }
        ]
    }))).await;
    put(&rig, "design/site.json", &json!({
        "title": "Shop", "url": "https://shop.example",
        "pages": [
            { "route": "/", "screen": "home", "title": "Shop", "description": "What we sell." },
            { "route": "/blog", "screen": "blog", "title": "Blog" },
            { "route": "/blog/:slug", "screen": "post", "title": "{{title}}", "data": { "table": "posts", "by": "slug" } },
            { "route": "/contact", "screen": "contact", "title": "Contact" }
        ],
        "nav": [{ "label": "Home", "to": "/" }, { "label": "Blog", "to": "/blog" }]
    })).await;
    for (title, slug, body) in [("Hello", "hello", "The first."), ("Again", "again", "The second.")] {
        let fields = json!({ "fields": { "title": title, "slug": slug, "body": body } });
        rig.send("/api/collections/shop/posts/records", fields).await;
    }
    rig
}

async fn read(rig: &Rig, path: &str) -> String {
    rig.read(&format!("/api/projects/shop/file?path={path}")).await["content"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

const INDEX: &str = r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Shop</title>
<meta name="description" content="What we sell.">
<meta property="og:title" content="Shop">
<meta property="og:description" content="What we sell.">
<link rel="canonical" href="https://shop.example/">
<link rel="stylesheet" href="site.css">
<style>
.n1 { padding: var(--space-4); }
@media (max-width: 1279.98px) { .n1 { padding: 8px; } }
</style>
</head>
<body>
<nav class="site-nav" aria-label="Site"><a href="./" aria-current="page">Home</a><a href="blog/">Blog</a></nav><main><div class="n1" data-node="page"><h1 class="n2" data-node="title">Shop</h1><img class="n3" data-node="dot" src="assets/design/images/dot.svg" alt="A dot"><a class="n4" data-node="more" href="blog/">Blog</a></div></main>
</body>
</html>
"#;

const CSS: &str = r#"*, *::before, *::after { box-sizing: border-box; margin: 0; padding: 0; }
ul, ol { list-style: none; }
:where(button, input, textarea) { font: inherit; color: inherit; background: none; border: 0; }
a { color: inherit; text-decoration: none; }
img { display: block; max-width: 100%; }
:where([data-field]) { display: flex; flex-direction: column; gap: 4px; }
:where([data-field]:has(> input[type="checkbox"])) { flex-direction: row; flex-wrap: wrap; align-items: center; gap: 6px; }
:where([data-field] > input:not([type="checkbox"]), [data-field] > select, [data-field] > textarea) { padding: 6px 8px; border: 1px solid var(--color-border, currentColor); border-radius: var(--radius-sm, 4px); background: var(--color-surface, Canvas); }
:where(button[type="submit"]) { align-self: flex-start; padding: 8px 14px; border-radius: var(--radius-md, 6px); background: var(--color-accent, CanvasText); color: var(--color-on-accent, Canvas); cursor: pointer; }
:where([data-says]) { flex-basis: 100%; color: var(--color-danger, #b91c1c); }
:where([data-says]:empty) { display: none; }
:root {
  --breakpoint-desktop: 1280px;
  --breakpoint-phone: 390px;
  --color-accent: #4f46e5;
  --space-4: 16px;
}
:root[data-theme="dark"] {
  --color-accent: #818cf8;
}
@media (prefers-color-scheme: dark) {
:root:not([data-theme="light"]) {
  --color-accent: #818cf8;
}
}
html, body { min-height: 100%; }
body { background: var(--color-surface, Canvas); color: var(--color-text, CanvasText); }
.site-nav { display: flex; flex-wrap: wrap; gap: var(--space-4, 16px); padding: var(--space-3, 12px) var(--space-4, 16px); }
.site-nav a[aria-current] { text-decoration: underline; }
[data-go] { cursor: pointer; }
"#;

#[tokio::test]
async fn a_small_site_is_published_as_plain_files_byte_for_byte() {
    let rig = shop().await;
    let published = rig.send("/api/projects/shop/design/publish", json!({})).await;
    assert_eq!(published["folder"], "site", "{published}");
    let files: Vec<&str> = published["files"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert_eq!(
        files,
        [
            "site/index.html",
            "site/blog/index.html",
            "site/blog/hello/index.html",
            "site/blog/again/index.html",
            "site/contact/index.html",
            "site/site.css",
            "site/assets/design/images/dot.svg",
            "site/sitemap.xml",
            "site/robots.txt"
        ]
    );
    assert_eq!(read(&rig, "site/index.html").await, INDEX);
    assert_eq!(read(&rig, "site/site.css").await, CSS);
    assert_eq!(
        read(&rig, "site/assets/design/images/dot.svg").await,
        "<svg xmlns=\"http://www.w3.org/2000/svg\"/>\n"
    );
    assert_eq!(
        read(&rig, "site/sitemap.xml").await,
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n  \
         <url><loc>https://shop.example/</loc></url>\n  <url><loc>https://shop.example/blog</loc></url>\n  \
         <url><loc>https://shop.example/blog/hello</loc></url>\n  <url><loc>https://shop.example/blog/again</loc></url>\n  \
         <url><loc>https://shop.example/contact</loc></url>\n</urlset>\n"
    );
    assert_eq!(
        read(&rig, "site/robots.txt").await,
        "User-agent: *\nAllow: /\nSitemap: https://shop.example/sitemap.xml\n"
    );
    // Only a page with a form carries the script; the others none.
    assert!(!read(&rig, "site/blog/index.html").await.contains("<script"));
    let contact = read(&rig, "site/contact/index.html").await;
    assert!(
        contact.contains("<form class=\"n3\" data-node=\"form\" data-form=\"contact\" method=\"post\">"),
        "{contact}"
    );
    assert!(contact.contains("<script>"), "a form's sentences are its page's one script");
    let notes: Vec<&str> = published["notes"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert_eq!(
        notes,
        [
            "The form `contact` has no `url`: published, it is sent nowhere. Give it the `https://` address it is sent to."
        ]
    );
}

#[tokio::test]
async fn a_page_bound_to_a_table_is_published_once_for_each_record_and_one_gone_goes_to_the_trash() {
    let rig = shop().await;
    rig.send("/api/projects/shop/design/publish", json!({})).await;
    let hello = read(&rig, "site/blog/hello/index.html").await;
    assert!(hello.contains("<title>Hello</title>"), "{hello}");
    assert!(
        hello.contains(
            "<h1 class=\"n2\" data-node=\"title\">Hello</h1><p class=\"n3\" data-node=\"body\">The first.</p>"
        ),
        "{hello}"
    );
    assert!(hello.contains("<link rel=\"stylesheet\" href=\"../../site.css\">"), "{hello}");
    let blog = read(&rig, "site/blog/index.html").await;
    // Each record its item, sorted by title, the rules of the first shared by all.
    assert!(
        blog.contains(
            "<li class=\"n4\" data-node=\"item\"><a class=\"n5\" data-node=\"link\" href=\"../blog/again/\">Again</a></li>\
             <li class=\"n4\" data-node=\"item\"><a class=\"n5\" data-node=\"link\" href=\"../blog/hello/\">Hello</a></li>"
        ),
        "{blog}"
    );
    assert_eq!(blog.matches(".n4 {").count(), 1, "{blog}");

    let posts = rig.read("/api/collections/shop/posts/records").await;
    let again = posts["records"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["data"]["slug"] == "again")
        .unwrap()
        .clone();
    let id = again["id"].as_str().unwrap();
    let (status, said) =
        rig.call(Method::DELETE, &format!("/api/records/{id}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let published = rig.send("/api/projects/shop/design/publish", json!({})).await;
    assert_eq!(published["removed"], json!(["site/blog/again/index.html"]), "{published}");
    let (status, _) = rig.get("/api/projects/shop/file?path=site/blog/again/index.html").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

/// What a page of a site served live under `way` says, and its status.
async fn live(rig: &Rig, way: &str, path: &str) -> (StatusCode, String) {
    let answer = crate::client_builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .unwrap()
        .get(format!("{}{way}{path}", rig.url))
        .send()
        .await
        .unwrap();
    (answer.status(), answer.text().await.unwrap())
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
async fn a_form_of_the_live_site_is_kept_in_its_table_and_refused_in_its_sentence_when_wrong() {
    let rig = shop().await;
    let way = rig.send("/api/sites/way", json!({ "project": "shop" })).await;
    let way = way["path"].as_str().unwrap().to_string();
    assert!(way.starts_with("/sites/in/"), "{way}");
    let (status, page) = live(&rig, &way, "contact/").await;
    assert_eq!(status, StatusCode::OK, "{page}");
    let action = "../_forms/contact/contact?back=/contact";
    assert!(page.contains(&format!("method=\"post\" action=\"{action}\"")), "{page}");
    let (status, page) = live(&rig, &way, "contact").await;
    assert_eq!(status, StatusCode::SEE_OTHER, "a page is a folder's: {page}");
    // Sent there, what was asked after its `?` goes with it as it came; and a site's own address keeps it too.
    let plain = crate::client_builder().redirect(reqwest::redirect::Policy::none()).build().unwrap();
    let sent = |path: String| {
        let (plain, rig) = (&plain, &rig);
        async move {
            let answer =
                plain.get(format!("{}{path}", rig.url)).bearer_auth(&rig.token).send().await.unwrap();
            assert_eq!(answer.status(), StatusCode::SEE_OTHER, "{path}");
            answer.headers()["location"].to_str().unwrap().to_string()
        }
    };
    assert_eq!(sent(format!("{way}contact?step=3&say=a+b%26c")).await, "contact/?step=3&say=a+b%26c");
    assert_eq!(sent(format!("{way}contact?")).await, "contact/");
    assert_eq!(
        sent("/sites/shop?step=3&say=a+b%26c&by=0123abcd".into()).await,
        format!("{way}?step=3&say=a+b%26c")
    );
    assert_eq!(sent("/sites/shop".into()).await, way);

    let refused = post(&rig, &way, "_forms/contact/contact?back=%2Fcontact", "email=ada&agree=on").await;
    assert_eq!(refused.status(), StatusCode::BAD_REQUEST);
    let said = refused.text().await.unwrap();
    assert!(said.contains("<p>Email is no email address: write it like name@example.com.</p>"), "{said}");
    let none = rig.read("/api/collections/shop/leads/records").await;
    assert_eq!(none["records"].as_array().map(Vec::len), Some(0), "{none}");

    let kept =
        post(&rig, &way, "_forms/contact/contact?back=%2Fcontact", "email=ada%40example.com&agree=on").await;
    assert_eq!(kept.status(), StatusCode::SEE_OTHER);
    let to = kept.headers()["location"].to_str().unwrap().to_string();
    assert_eq!(to, format!("{way}contact/?sent=contact"));
    let records = rig.read("/api/collections/shop/leads/records").await;
    let data: Vec<&Value> = records["records"].as_array().unwrap().iter().map(|one| &one["data"]).collect();
    assert_eq!(data, [&json!({ "email": "ada@example.com", "agree": true })]);
    let (_, page) = live(&rig, &way, "contact/?sent=contact").await;
    assert!(page.contains("<p role=\"status\" data-sent>Thank you: it was sent.</p>"), "{page}");

    // A form sent from anywhere else that changes something is refused as ever.
    let (status, _) =
        rig.call(Method::POST, "/api/projects/shop/design/publish", None, Some(json!({}))).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_reader_who_may_not_read_a_table_sees_none_of_its_records() {
    let rig = shop().await;
    let made =
        rig.send("/api/credentials", json!({ "name": "designs only", "scopes": ["projects:read"] })).await;
    let narrow = made["token"].as_str().unwrap().to_string();
    let body = Some(json!({ "project": "shop" }));
    let (status, way) = rig.call(Method::POST, "/api/sites/way", Some(&narrow), body.clone()).await;
    assert_eq!(status, StatusCode::OK, "{way}");
    let (status, blog) = live(&rig, way["path"].as_str().unwrap(), "blog/").await;
    assert_eq!(status, StatusCode::OK);
    assert!(blog.contains("<ul class=\"n3\" data-node=\"list\"></ul>"), "nothing of the posts: {blog}");
    let (status, _) = live(&rig, way["path"].as_str().unwrap(), "blog/hello/").await;
    assert_eq!(status, StatusCode::NOT_FOUND, "a post is no page for whoever may not read it");
    let (_, owners) = rig.call(Method::POST, "/api/sites/way", Some(&rig.token), body).await;
    let (_, blog) = live(&rig, owners["path"].as_str().unwrap(), "blog/").await;
    assert!(blog.contains(">Hello</a>"), "{blog}");
    // Nor is the site theirs to publish.
    let (status, _) =
        rig.call(Method::POST, "/api/projects/shop/design/publish", Some(&narrow), Some(json!({}))).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn a_pipeline_publishes_the_site_with_the_action_design_publish() {
    let rig = shop().await;
    let source = "blueprint: publish-site
permissions: [projects, records]
steps:
  publish:
    do: design.publish
    with:
      to: public/www
";
    let made = rig.send("/api/apply", json!({ "source": source, "project": "shop", "wait": true })).await;
    assert_eq!(made["finished"]["status"], "ok", "{made}");
    assert!(read(&rig, "public/www/index.html").await.starts_with("<!doctype html>"));
    let body = Some(json!({ "to": "../outside" }));
    let (status, said) =
        rig.call(Method::POST, "/api/projects/shop/design/publish", Some(&rig.token), body).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
}

#[tokio::test]
async fn a_border_said_on_one_side_is_kept_and_published_after_every_sides_and_one_with_no_style_is_refused()
{
    let rig = shop().await;
    // A cart's line: a separator under it as an agent writes it, every side's colour laid under it, and a corner of its own.
    put(&rig, "design/screens/home.json", &screen("home", json!({
        "id": "page", "kind": "frame", "children": [
            { "id": "line", "kind": "frame",
              "style": { "border-bottom": "1px solid {color.accent}", "border-color": "transparent", "border-top-left-radius": 4 },
              "at": { "phone": { "border-bottom-width": 2 } } }
        ]
    }))).await;
    rig.send("/api/projects/shop/design/publish", json!({})).await;
    let index = read(&rig, "site/index.html").await;
    assert!(
        index.contains(
            ".n2 { border-color: transparent; border-bottom: 1px solid var(--color-accent); border-top-left-radius: 4px; }\n\
             @media (max-width: 1279.98px) { .n2 { border-bottom-width: 2px; } }"
        ),
        "{index}"
    );
    let wrong = screen(
        "home",
        json!({ "id": "page", "kind": "frame", "style": { "border-bottom": "1px {color.accent}" } }),
    );
    let body = json!({ "path": "design/screens/home.json", "content": serde_json::to_string_pretty(&wrong).unwrap() });
    let (status, said) = rig.call(Method::PUT, "/api/projects/shop/file", Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
    assert!(
        said.to_string().contains(
            "`page` sets `border-bottom` to `1px {color.accent}`, which says no style, and a border with none is not drawn: \
             say `solid`, `dashed`, `dotted` or `double` in it, or `none`."
        ),
        "{said}"
    );
}

#[tokio::test]
async fn a_sites_own_address_opened_in_a_browser_goes_through_the_client_and_on_to_the_site_with_its_query() {
    let rig = shop().await;
    let client = crate::client_builder().redirect(reqwest::redirect::Policy::none()).build().unwrap();
    let at = |path: &str| format!("{}{path}", rig.url);
    let login = json!({ "email": "ada@example.com", "password": "correct horse", "page": true });
    let response = client.post(at("/api/auth/login")).json(&login).send().await.unwrap();
    let session = response.headers()["set-cookie"].to_str().unwrap().split(';').next().unwrap().to_string();
    let signed: Value = response.json().await.unwrap();
    let shows = signed["shows"].as_str().unwrap().to_string();
    let opened = |path: String, cookie: bool| {
        let (client, session) = (&client, &session);
        let mut asked = client.get(at(&path)).header("accept", "text/html");
        if cookie {
            asked = asked.header("cookie", session);
        }
        async move {
            let answer = asked.send().await.unwrap();
            assert_eq!(answer.status(), StatusCode::SEE_OTHER, "{path}");
            answer.headers()["location"].to_str().unwrap().to_string()
        }
    };
    // Signed out, or with the cookie alone: through the client's page, told where to go on to, its query kept.
    for cookie in [false, true] {
        assert_eq!(opened("/sites/shop?from=mail".into(), cookie).await, "/?to=/sites/shop%3Ffrom%3Dmail");
    }
    // Sent on from there with what the page shows beside the cookie: on to the site, as it was asked (card 1288).
    let way = opened(format!("/sites/shop?from=mail&by={shows}"), true).await;
    assert!(way.starts_with("/sites/in/") && way.ends_with("/?from=mail"), "{way}");
    let site = client.get(at(&way)).send().await.unwrap();
    assert_eq!(site.status(), StatusCode::OK, "a way in asks for no one");
}
