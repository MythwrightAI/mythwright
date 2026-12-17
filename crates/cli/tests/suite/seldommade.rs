//! What is seldom wanted, made from the terminal: a page's hidden tests kept, read and taken away, a channel opened
//! to make a package with an agent, and a window of a file of a folder of this machine.

use crate::Rig;

const CHALLENGE: &str =
    "# Rates\n\nWrite `rate(d)`.\n\n```python tests=rate\ndef rate(d):\n    return 0\n```\n";

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn hidden_tests_a_package_channel_and_a_file_of_this_machine_are_reached_from_the_terminal() {
    let rig = Rig::signed_in().await;

    // Off, a page's hidden tests are refused as the route refuses them.
    let made: serde_json::Value =
        serde_json::from_str(&rig.run(&["page", "make", "Rates", "--body", CHALLENGE, "--json"]).await.ok())
            .unwrap();
    let page = format!("topic:{}", made["id"].as_str().unwrap());
    let off = rig.run(&["code", "tests", &page]).await;
    assert!(off.code != 0 && off.err.contains("Running blocks of code is off"), "{}", off.err);

    // On, they are kept from a file, listed, read whole and taken away.
    // The package that says runners, found in this checkout by what it brings, as `code on` finds it: a program
    // built for tests carries none to offer.
    let packages = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../extensions");
    let runners = std::fs::read_dir(&packages)
        .unwrap()
        .filter_map(|entry| Some(entry.ok()?.path()))
        .find(|folder| {
            let manifest = std::fs::read_to_string(folder.join("extension.yaml")).unwrap_or_default();
            manifest.lines().any(|line| line.starts_with("runners:"))
        })
        .expect("a package of this checkout says runners");
    rig.run(&["package", "add", runners.to_str().unwrap()]).await.ok();
    assert_eq!(rig.run(&["code", "tests", &page]).await.ok().trim(), format!("{page} keeps no hidden tests"));
    let tests = rig.dir.join("rate.py");
    std::fs::write(&tests, "assert rate(2) == 4\nassert rate(0) == 0\n").unwrap();
    let kept = rig.run(&["code", "tests", &page, "rate", "--file", tests.to_str().unwrap()]).await.ok();
    assert_eq!(kept.trim(), format!("the hidden tests `rate` of {page} are kept"));
    let listed = rig.run(&["code", "tests", &page]).await.ok();
    assert!(
        listed.starts_with("rate") && listed.contains("2 lines") && listed.contains("by Ada"),
        "{listed}"
    );
    let whole = rig.run(&["code", "tests", &page, "rate"]).await.ok();
    assert_eq!(whole, "assert rate(2) == 4\nassert rate(0) == 0\n");
    let wrong = rig.run(&["code", "tests", &page, "rate!", "--file", tests.to_str().unwrap()]).await;
    assert!(wrong.code != 0 && wrong.err.contains("Hidden tests are named by letters"), "{}", wrong.err);
    let both = rig.run(&["code", "tests", &page, "rate", "--file", "x", "--none"]).await;
    assert!(both.code != 0 && both.err.contains("not both"), "{}", both.err);
    let gone = rig.run(&["code", "tests", &page, "rate", "--none"]).await.ok();
    assert_eq!(gone.trim(), format!("{page} keeps no hidden tests `rate` now"));

    // A channel to make a package in, with an agent that runs here; one that does not is refused as the route says.
    rig.run(&["agent", "add", "builder"]).await.ok();
    let opened = rig.run(&["package", "create", "Issue Tracker", "--agent", "builder"]).await.ok();
    assert!(
        opened.starts_with("#extension-issue-tracker is open, with builder told what it is for"),
        "{opened}"
    );
    assert!(rig.run(&["channel", "list"]).await.ok().contains("extension-issue-tracker"));
    let nobody = rig.run(&["package", "create", "notes", "--agent", "nobody"]).await;
    assert!(nobody.code != 0 && nobody.err.contains("nobody"), "{}", nobody.err);
    let unsaid = rig.run(&["package", "create", "notes"]).await;
    assert!(unsaid.code != 0 && unsaid.err.contains("--agent <name>"), "{}", unsaid.err);

    // A file of a folder said here, its last part, a window of it, and one outside every folder refused.
    let runs = rig.dir.join("runs");
    std::fs::create_dir_all(&runs).unwrap();
    let runs = kernel::whole::whole(&runs).unwrap().to_string_lossy().to_string();
    let log = format!("{runs}/build.log");
    std::fs::write(&log, "first line\nsecond line\nthird line\n").unwrap();
    rig.run(&["folders", "add", &runs]).await.ok();
    let read = rig.run(&["folders", "read", &log]).await;
    assert_eq!((read.code, read.out.as_str()), (0, "first line\nsecond line\nthird line\n"), "{}", read.err);
    assert!(read.err.contains("bytes 0 to 34 of 34"), "{}", read.err);
    let window = rig.run(&["folders", "read", &log, "--from", "11", "--upto", "22"]).await.ok();
    assert_eq!(window, "second line");
    let tail = rig.run(&["folders", "read", &log, "--tail", "11"]).await.ok();
    assert_eq!(tail, "third line\n");
    let outside = rig.dir.join("outside.txt");
    std::fs::write(&outside, "not said").unwrap();
    let refused = rig.run(&["folders", "read", outside.to_str().unwrap()]).await;
    assert!(refused.code != 0 && !refused.err.is_empty() && refused.out.is_empty(), "{}", refused.err);

    assert!(rig.run(&["help", "code"]).await.ok().contains("code tests <page> [<name>]"));
    assert!(rig.run(&["help", "folders"]).await.ok().contains("folders read <file>"));
    assert!(rig.run(&["help", "packages"]).await.ok().contains("package create <name> --agent <agent>"));
}

/// A site on the machine's own loopback, as the `offline` gate lets nothing else be asked: an article, and how many
/// times anything was asked of it.
async fn site() -> (String, std::sync::Arc<std::sync::atomic::AtomicUsize>) {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let asked = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let counted = asked.clone();
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            counted.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            tokio::spawn(async move {
                let mut read = [0u8; 4096];
                let _ = stream.read(&mut read).await;
                let body = "<html><head><title>Queues and their tails</title>\
                    <meta name=\"description\" content=\"Why the last of a queue waits longest.\"></head>\
                    <body><article><h1>Queues and their tails</h1><p>The last of a queue waits longest, \
                    and the wait grows faster than the queue does as it fills.</p><p>So keep it short.</p>\
                    </article></body></html>";
                let head = format!(
                    "HTTP/1.1 200 OK\r\ncontent-type: text/html; charset=utf-8\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(head.as_bytes()).await;
                let _ = stream.write_all(body.as_bytes()).await;
            });
        }
    });
    (address, asked)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_bookmark_and_a_linked_article_are_read_from_the_terminal_and_fetched_only_where_the_factory_may() {
    let rig = Rig::signed_in().await;
    let (site, asked) = site().await;
    let url = format!("http://{site}/queues");
    let body = format!("Read [the queues piece]({url}).");
    let made: serde_json::Value =
        serde_json::from_str(&rig.run(&["page", "make", "Reading", "--body", &body, "--json"]).await.ok())
            .unwrap();
    let page = made["id"].as_str().unwrap().to_string();

    // Off, as a new factory is: nothing is fetched, and each says why, as the routes do.
    let unkept = rig.run(&["page", "bookmark", &url]).await.ok();
    assert!(unkept.contains("the factory fetches no pages from the web"), "{unkept}");
    let refused = rig.run(&["page", "bookmark", &page, &url]).await;
    assert!(refused.code != 0 && refused.err.contains("fetches no pages"), "{}", refused.err);
    let unread = rig.run(&["page", "article", &page, &url]).await;
    assert!(unread.code != 0 && unread.err.contains("fetches no pages"), "{}", unread.err);
    assert_eq!(asked.load(std::sync::atomic::Ordering::SeqCst), 0, "a site was asked with fetching off");

    // On: chosen as a bookmark in the page, fetched once, and read after without asking the site again.
    rig.run(&["factory", "icons", "on"]).await.ok();
    let chosen = rig.run(&["page", "bookmark", &page, &url]).await.ok();
    assert!(chosen.starts_with("Queues and their tails  ("), "{chosen}");
    assert!(chosen.contains("Why the last of a queue waits longest."), "{chosen}");
    let read = rig.run(&["page", "bookmark", &url]).await.ok();
    assert_eq!(read, chosen);

    // Its article, as plain words, from the page that links to it; a page that does not is refused.
    let article = rig.run(&["page", "article", &page, &url]).await.ok();
    assert!(article.starts_with("Queues and their tails"), "{article}");
    assert!(article.contains("The last of a queue waits longest") && article.contains("So keep it short."));
    let other = rig.run(&["page", "make", "Elsewhere", "--body", "Nothing linked."]).await.ok();
    assert!(other.contains("Elsewhere"), "{other}");
    let unlinked = rig.run(&["page", "article", "Elsewhere", &url]).await;
    assert!(unlinked.code != 0 && unlinked.err.contains("has no link to"), "{}", unlinked.err);

    assert!(rig.run(&["help", "page"]).await.ok().contains("page article <page> <url>"));
}

/// What a way in answers with no session at all: its status and its words.
async fn unsigned(address: &str) -> (u16, String) {
    let answer = crate::soon(address, crate::client().get(address).send()).await.unwrap();
    (answer.status().as_u16(), answer.text().await.unwrap_or_default())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_designs_version_and_pins_and_ways_in_to_a_mockup_a_page_and_a_site_are_reached_from_the_terminal()
{
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "shop", "--with", "design"]).await.ok();

    // One version whole, listed and written into a folder here.
    rig.run(&["design", "name", "shop", "First", "look"]).await.ok();
    let listed = rig.run(&["design", "versions", "shop", "First", "look"]).await.ok();
    assert!(listed.starts_with("“First look” of `shop`'s design, "), "{listed}");
    assert!(listed.contains("design/tokens.json  "), "{listed}");
    let out = rig.dir.join("first");
    let wrote =
        rig.run(&["design", "versions", "shop", "First", "look", "--out", out.to_str().unwrap()]).await.ok();
    assert!(wrote.contains("written into"), "{wrote}");
    assert!(out.join("design/tokens.json").is_file(), "{wrote}");
    let none = rig.run(&["design", "versions", "shop", "Nothing"]).await;
    assert!(none.code != 0 && none.err.contains("has no version called “Nothing”"), "{}", none.err);

    // A comment pinned to a spot of a frame, resolved and opened again; where is said, or it is refused.
    let pinned =
        rig.run(&["design", "pin", "shop", "sign-in", "Make", "it", "bigger", "--at", "10,20"]).await.ok();
    assert!(pinned.starts_with("pinned ") && pinned.contains(" on sign-in;"), "{pinned}");
    let pin = pinned.split_whitespace().nth(1).unwrap().to_string();
    assert_eq!(rig.run(&["design", "resolve", "shop", &pin]).await.ok().trim(), format!("{pin} is resolved"));
    assert_eq!(
        rig.run(&["design", "reopen", "shop", &pin]).await.ok().trim(),
        format!("{pin} is open again")
    );
    let shown = rig.run(&["record", "show", &pin]).await.ok();
    assert!(shown.contains("Make it bigger"), "{shown}");
    let nowhere = rig.run(&["design", "pin", "shop", "sign-in", "Here"]).await;
    assert!(nowhere.code != 0 && nowhere.err.contains("--at <x>,<y>"), "{}", nowhere.err);

    // A way in to a mockup, a page of the project's files and its site: an address read with no session.
    let folder = rig.project("shop");
    std::fs::create_dir_all(folder.join("mockups/pricing")).unwrap();
    std::fs::write(folder.join("mockups/pricing/index.html"), "<title>Pricing</title><h1>Three plans</h1>")
        .unwrap();
    std::fs::create_dir_all(folder.join("notes")).unwrap();
    std::fs::write(folder.join("notes/hello.html"), "<h1>Hello from the notes</h1>").unwrap();
    rig.run(&["apply", "std/mockups", "--project", "shop"]).await.ok();
    let mockup = rig.run(&["open", "mockup", "shop-mockups:pricing", "--link"]).await;
    assert_eq!(mockup.code, 0, "{}", mockup.err);
    let address = mockup.out.trim().to_string();
    assert!(address.starts_with(&format!("{}/mockups/in/", rig.url)), "{address}");
    assert!(
        mockup.err.contains("with no session, for 59 more minutes") || mockup.err.contains("for 60 more")
    );
    let (status, page) = unsigned(&address).await;
    assert_eq!(status, 200, "{page}");
    assert!(page.contains("Three plans"), "{page}");

    let page = rig.run(&["open", "page", "shop", "notes/hello.html", "--link"]).await.ok();
    let (status, said) = unsigned(page.trim()).await;
    assert_eq!((status, said.contains("Hello from the notes")), (200, true), "{page}: {said}");
    let held =
        rig.run(&["open", "page", "shop", "notes/hello.html", "--link", "--holds", page.trim()]).await.ok();
    assert_eq!(held, page, "the way in held is kept on");

    let unsited = rig.run(&["open", "site", "shop", "--link"]).await;
    assert!(unsited.code != 0 && unsited.err.contains("`shop` has no site"), "{}", unsited.err);
    let site = r#"{ "title": "Shop", "pages": [{ "route": "/", "screen": "sign-in", "title": "Shop" }] }"#;
    std::fs::write(folder.join("design/site.json"), site).unwrap();
    let site = rig.run(&["open", "site", "shop", "--link"]).await.ok();
    assert!(site.trim().starts_with(&format!("{}/sites/in/", rig.url)), "{site}");
    let (status, drawn) = unsigned(site.trim()).await;
    assert_eq!(status, 200, "{drawn}");
    let unheld = rig.run(&["open", "site", "shop", "--link", "--holds", "x"]).await;
    assert!(unheld.code != 0 && unheld.err.contains("held by nothing"), "{}", unheld.err);

    assert!(rig.run(&["help", "design"]).await.ok().contains("design pin <project> <frame>"));
    assert!(rig.run(&["help", "open"]).await.ok().contains("open site <project> [--link]"));
}
