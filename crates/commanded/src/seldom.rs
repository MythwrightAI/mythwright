//! What is seldom wanted, read as the client reads it: what revoking a key would stop, before it is revoked (`GET
//! /api/credentials/{id}/withdrawing`); what the program is, its guides and what each release brought (`GET
//! /api/about`, `GET /api/about/guides/{name}`, `GET /api/releases`); the changes an inbox line told of (`GET
//! /api/inbox/{id}/changes`); Markdown shown as a library page (`POST /api/preview`); a page's hidden tests (`GET` and
//! `PUT /api/code/tests`); a channel opened to make a package with an agent (`POST /api/packages/create`); and a
//! window of a file of a folder of this machine (`GET /api/machine/file`); what a bookmarked page said of itself, and
//! an address chosen as one (`GET` and `POST /api/bookmarks`); and a linked article as plain words (`POST
//! /api/articles`); and a way in to a mockup, a project's page or its site (`POST /api/mockups/way`, `/api/livepages/way`,
//! `/api/sites/way`). Each is a door to its route.

use std::io::Write;

use reqwest::Method;
use serde_json::json;

use crate::args::Args;
use crate::client::{Client, ago, encode, now_ms, table};
use crate::shown::{list, show, text};

/// `key revoke <id> --look`: what revoking it would stop, with nothing revoked.
pub async fn withdrawing(client: &Client, args: &Args) -> Result<(), String> {
    let id = args.need(2, "the key's id, as `keys` lists it")?;
    let read = client.get(&format!("/api/credentials/{}/withdrawing", encode(id))).await?;
    show(client, &read, || {
        let names = |key: &str| -> Vec<String> {
            list(&read[key])
                .iter()
                .map(|one| one["name"].as_str().unwrap_or_else(|| text(one, "id")).to_string())
                .collect()
        };
        let mut lines = vec![format!(
            "revoking {} ({}) would stop, and nothing is revoked yet (`{} key revoke {id}` does it):",
            text(&read, "name"),
            text(&read, "key"),
            brand::CLI
        )];
        for (key, what) in [
            ("keys", "keys made with it"),
            ("agents", "agents that would stop"),
            ("invited", "agents it invited"),
        ] {
            let named = names(key);
            if !named.is_empty() {
                lines.push(format!("  {what}: {}", named.join(", ")));
            }
        }
        let running = list(&read["running"]);
        if !running.is_empty() {
            lines.push(format!("  what was applied with it, stopped: {}", running.len()));
            lines.extend(
                running.iter().map(|one| format!("    {}  {}", text(one, "id"), text(one, "blueprint"))),
            );
        }
        if lines.len() == 1 {
            lines.push("  nothing but the key itself".to_string());
        }
        lines.join("\n")
    });
    Ok(())
}

/// Markup of a page made words: tags taken out, the common entities written as what they stand for.
fn words_of(html: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for character in html.chars() {
        match character {
            '<' => inside = true,
            '>' => inside = false,
            _ if !inside => out.push(character),
            _ => {}
        }
    }
    let out = out
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&");
    let mut lines: Vec<&str> = out.lines().map(str::trim_end).collect();
    lines.dedup_by(|one, other| one.is_empty() && other.is_empty());
    lines.join("\n").trim().to_string()
}

/// `about [guide <name> | releases]`: what the program is and its guides; one guide; what each release brought.
pub async fn about(client: &Client, args: &Args) -> Result<(), String> {
    match args.word(1) {
        None => {
            let read = client.get("/api/about").await?;
            show(client, &read, || {
                let mut lines = vec![words_of(text(&read, "html"))];
                let guides: Vec<Vec<String>> = list(&read["guides"])
                    .iter()
                    .map(|one| vec![text(one, "name").to_string(), text(one, "title").to_string()])
                    .collect();
                if !guides.is_empty() {
                    lines.push(format!(
                        "\nguides (`{} about guide <name>`):\n{}",
                        brand::CLI,
                        table(&guides)
                    ));
                }
                let packages: Vec<Vec<String>> = list(&read["packages"])
                    .iter()
                    .map(|one| vec![text(one, "name").to_string(), text(one, "stands").to_string()])
                    .collect();
                if !packages.is_empty() {
                    lines.push(format!("\npackages:\n{}", table(&packages)));
                }
                lines.join("\n")
            });
        }
        Some("guide") => {
            let name = args.need(2, "the guide, by its name as `about` lists it")?;
            let read = client.get(&format!("/api/about/guides/{}", encode(name))).await?;
            show(client, &read, || words_of(text(&read, "html")));
        }
        Some("releases") => {
            let whole = args.has("whole");
            let read = client.get("/api/releases").await?;
            show(client, &read, || match whole {
                true => words_of(text(&read, "html")),
                false => {
                    let rows: Vec<Vec<String>> = list(&read["releases"])
                        .iter()
                        .map(|one| {
                            vec![
                                text(one, "title").to_string(),
                                one["at"].as_str().unwrap_or_default().to_string(),
                            ]
                        })
                        .collect();
                    format!(
                        "{}\n(`{} about releases --whole` says what each brought)",
                        table(&rows),
                        brand::CLI
                    )
                }
            });
        }
        Some(other) => {
            return Err(format!(
                "`{other}` is not something `about` says: `about`, `about guide <name>` or `about releases`"
            ));
        }
    }
    Ok(())
}

/// `inbox changes <line>`: the changes a line of news told of, each with what it was of.
pub async fn changes(client: &Client, args: &Args) -> Result<(), String> {
    let line = args.need(2, "the line, by its id as `inbox` lists it")?;
    let read = client.get(&format!("/api/inbox/{}/changes", encode(line))).await?;
    show(client, &read, || {
        let changes = list(&read["changes"]);
        if changes.is_empty() {
            return format!("{line} told of no change you may read");
        }
        changes
            .iter()
            .map(|one| {
                let label = one["label"].as_str().unwrap_or_else(|| text(one, "record"));
                format!("{label}  {} {} by {}", text(one, "noun"), text(one, "verb"), text(one, "from"))
            })
            .collect::<Vec<_>>()
            .join("\n")
    });
    Ok(())
}

/// `page preview <file> [--name N] [--out FILE]`: a Markdown file shown as a library page would show it, as HTML.
pub async fn preview(client: &Client, args: &Args) -> Result<(), String> {
    let file = args.need(2, "the Markdown file to show")?;
    let source = std::fs::read_to_string(file).map_err(|err| format!("cannot read {file}: {err}"))?;
    let (name, out) = (args.value("name").unwrap_or(file), args.value("out"));
    // An agent held to its commands may write in its work alone.
    let or = "leave `--out` out to have the page printed";
    let out = out.map(|out| crate::written::file(out, or).map(|place| (out, place))).transpose()?;
    let read = client.post("/api/preview", json!({ "source": source, "name": name })).await?;
    let html = text(&read, "html");
    match out {
        Some((out, place)) => {
            place.write(html.as_bytes(), false).map_err(|err| format!("cannot write {out}: {err}"))?;
            show(client, &read, || format!("wrote {} as a page to {out}", text(&read, "title")));
        }
        None if client_is_json(args) => show(client, &read, String::new),
        None => {
            let mut out = std::io::stdout().lock();
            out.write_all(html.as_bytes())
                .and_then(|()| out.flush())
                .map_err(|err| format!("writing it out failed: {err}"))?;
        }
    }
    Ok(())
}

fn client_is_json(args: &Args) -> bool {
    args.has("json")
}

/// `code tests <page> [<name>] [--file F | --none]`: a page's hidden tests, listed or one whole; kept from a file, or
/// taken away. The route says who may read and change them, and what a name may be.
pub async fn tests(client: &Client, args: &Args) -> Result<(), String> {
    let page = args.need(2, "the page, as `topic:<id>` or `file:<project>:<path>`")?;
    let (file, none) = (args.value("file"), args.has("none"));
    let kept = match (args.word(3), file, none) {
        (_, Some(_), true) => {
            return Err("keep them from a file (`--file`) or take them away (`--none`): not both".into());
        }
        (None, Some(_), _) | (None, _, true) => {
            return Err(
                "say which of its tests, by the name its block's fence gives them (`tests=rate`)".into()
            );
        }
        (Some(name), Some(file), false) => {
            let tests = std::fs::read_to_string(file).map_err(|err| format!("cannot read {file}: {err}"))?;
            Some((name, tests))
        }
        (Some(name), None, true) => Some((name, String::new())),
        (_, None, false) => None,
    };
    if let Some((name, tests)) = kept {
        let body = json!({ "page": page, "name": name, "tests": tests });
        let said = client.call(Method::PUT, "/api/code/tests", Some(body)).await?;
        show(client, &said, || match said["kept"] == true {
            true => format!("the hidden tests `{name}` of {} are kept", text(&said, "page")),
            false => format!("{} keeps no hidden tests `{name}` now", text(&said, "page")),
        });
        return Ok(());
    }
    let read = client.get(&format!("/api/code/tests?page={}", encode(page))).await?;
    let all = list(&read["tests"]);
    if let Some(name) = args.word(3) {
        let one = all.iter().find(|one| text(one, "name") == name).ok_or_else(|| {
            format!(
                "{} keeps no hidden tests `{name}`; `{} code tests {page}` lists them",
                text(&read, "page"),
                brand::CLI
            )
        })?;
        show(client, one, || text(one, "tests").trim_end().to_string());
        return Ok(());
    }
    show(client, &read, || {
        if all.is_empty() {
            return format!("{} keeps no hidden tests", text(&read, "page"));
        }
        let now = now_ms();
        let rows: Vec<Vec<String>> = all
            .iter()
            .map(|one| {
                let who = one["who"].as_str().unwrap_or_else(|| text(one, "by"));
                let lines = text(one, "tests").lines().count();
                let at = one["at"].as_i64().map(|at| ago(now, at)).unwrap_or_default();
                vec![text(one, "name").to_string(), format!("{lines} lines"), format!("by {who}"), at]
            })
            .collect();
        table(&rows)
    });
    Ok(())
}

/// `package create <name> --agent A [--workspace W]`: a channel opened to make a package with an agent, the
/// factory's conductor saying there how one is made and telling the agent what the channel is for.
pub async fn create(client: &Client, args: &Args) -> Result<(), String> {
    let name = args.need(2, "what the package is to be called")?;
    let workspace = args.value("workspace");
    let agent = args.value("agent").ok_or_else(|| {
        format!("say which agent makes it with you: `--agent <name>` (`{} agent list`)", brand::CLI)
    })?;
    let mut body = json!({ "name": name, "agent": agent });
    if let Some(workspace) = workspace {
        body["workspace"] = json!(workspace);
    }
    let channel = client.post("/api/packages/create", body).await?;
    show(client, &channel, || {
        let called = text(&channel, "name");
        format!(
            "#{called} is open, with {agent} told what it is for; `{} read {called}` reads what is said there",
            brand::CLI
        )
    });
    Ok(())
}

/// `folders read <path> [--tail N] [--from N] [--upto N]`: a window of a file of a folder said with `folders add`,
/// its last part unless said, a megabyte at most, as a tab of it shows it.
pub async fn read(client: &Client, args: &Args) -> Result<(), String> {
    let path = args.need(2, "the file, from the top (`/…`)")?;
    let mut asked = format!("/api/machine/file?path={}", encode(path));
    for flag in ["tail", "from", "upto"] {
        if let Some(value) = args.value(flag) {
            let bytes: u64 =
                value.parse().map_err(|_| format!("`--{flag}` is a number of bytes, not `{value}`"))?;
            asked.push_str(&format!("&{flag}={bytes}"));
        }
    }
    let window = client.get(&asked).await?;
    if client.json {
        show(client, &window, String::new);
        return Ok(());
    }
    if window["binary"] == true {
        return Err(format!("{path} is no text: nothing of it is shown"));
    }
    // Whole to a pipe; to a terminal, with nothing in it the terminal would obey.
    let mut out = std::io::stdout().lock();
    let words = match std::io::IsTerminal::is_terminal(&out) {
        true => crate::shown::plain(text(&window, "text")),
        false => text(&window, "text").to_string(),
    };
    out.write_all(words.as_bytes())
        .and_then(|()| out.flush())
        .map_err(|err| format!("writing it out failed: {err}"))?;
    eprintln!("bytes {} to {} of {}", window["from"], window["upto"], window["size"]);
    Ok(())
}

/// `page bookmark [<page>] <url>`: what the page at `url` said of itself, as the factory kept it; given the page it is
/// pasted into, chosen there as a bookmark, which fetches it once where the factory fetches pages from the web.
pub async fn bookmark(client: &Client, args: &Args) -> Result<(), String> {
    let (page, url) =
        match (args.word(2), args.word(3)) {
            (Some(page), Some(url)) => (Some(page), url),
            (Some(url), None) => (None, url),
            _ => return Err(
                "say the address, and the page it is pasted into to fetch it: `page bookmark [<page>] <url>`"
                    .into(),
            ),
        };
    let kept = match page {
        Some(page) => client.post("/api/bookmarks", json!({ "url": url, "page": page })).await?,
        None => client.get(&format!("/api/bookmarks?url={}", encode(url))).await?,
    };
    show(client, &kept, || {
        if kept["kept"] != true {
            return format!("{url}: {}", text(&kept, "why"));
        }
        let mut lines = vec![format!("{}  ({})", text(&kept, "title"), text(&kept, "site"))];
        for (key, said) in [("summary", ""), ("published", "published ")] {
            if let Some(words) = kept[key].as_str().filter(|words| !words.is_empty()) {
                lines.push(format!("{said}{words}"));
            }
        }
        lines.push(format!(
            "{}; {}",
            if kept["picture"] == true { "with a picture" } else { "no picture" },
            if kept["framed"] == true {
                "it may be framed beside a page"
            } else {
                "it is opened, never framed"
            }
        ));
        lines.join("\n")
    });
    Ok(())
}

/// `page article <page> <url>`: the article of the page at `url`, which `page` links to, read as plain words; fetched
/// the first time it is asked for, where the factory fetches pages from the web, and kept after.
pub async fn article(client: &Client, args: &Args) -> Result<(), String> {
    let page = args.need(2, "the page that links to it")?;
    let url = args.need(3, "the address it links to")?;
    let read = client.post("/api/articles", json!({ "url": url, "page": page })).await?;
    show(client, &read, || {
        let words = kernel::onarticle::words_of(&read["blocks"]);
        let said = match text(&read, "said") {
            "read" => String::new(),
            "kept" => "\n(it keeps the rest for its subscribers)".to_string(),
            "scripted" => "\n(its scripts draw the rest, which a browser shows)".to_string(),
            "empty" => "\n(it gave no article to read)".to_string(),
            "unreachable" => "\n(it did not answer)".to_string(),
            other => format!("\n({other})"),
        };
        let title = read["title"].as_str().unwrap_or(url);
        format!("{title}\n\n{}{said}", words.trim()).trim().to_string()
    });
    Ok(())
}

/// `open mockup <id> | page <project> <path> | site <project> [--link] [--holds <way>]`: a way in to a mockup, a
/// project's HTML page or its site drawn live, an address that reads that and nothing else for a while, with no
/// session. Its whole address, for a browser to be opened at; told `--link`, printed, and when it runs out said.
pub async fn way(client: &Client, args: &Args) -> Result<Option<String>, String> {
    let (link, holds) = (args.has("link"), args.value("holds"));
    let said = match args.word(1) {
        Some("mockup") => {
            let id = args.need(2, "the mockup, by its id as its table lists it")?;
            client.post("/api/mockups/way", json!({ "id": id, "holds": holds })).await?
        }
        Some("page") => {
            let project = args.need(2, "the project")?;
            let path = args.need(3, "the page, by its path in the project's folder (`site/index.html`)")?;
            client
                .post("/api/livepages/way", json!({ "project": project, "path": path, "holds": holds }))
                .await?
        }
        Some("site") if holds.is_some() => {
            return Err("a site's way in is given again while it lasts: it is held by nothing".into());
        }
        Some("site") => {
            let project = args.need(2, "the project")?;
            client.post("/api/sites/way", json!({ "project": project })).await?
        }
        _ => return Err(
            "open a mockup, a page or a site: `open mockup <id> | page <project> <path> | site <project>`"
                .into(),
        ),
    };
    let address = format!("{}{}", client.url, text(&said, "path"));
    if !link {
        return Ok(Some(address));
    }
    let left = said["left"].as_i64().or_else(|| Some(said["expires"].as_i64()? - now_ms())).unwrap_or(0);
    show(client, &said, || address.clone());
    if !client.json {
        eprintln!("it reads that alone, with no session, for {} more minutes", (left / 60_000).max(0));
    }
    Ok(None)
}
