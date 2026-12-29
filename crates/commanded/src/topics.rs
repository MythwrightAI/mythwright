//! `page`: the factory's pages beside the channels, each a page of a wiki,
//! named by its title or its id, each with a discussion or without one
//! (`discussion`). What a page says (its body, its summary, where it stands)
//! is changed as any record is (`record set <page> body=...`); `icon`
//! changes its icon that way too, naming the page as these commands do,
//! and `cover` its cover, attaching a picture from a file to it first.

use reqwest::Method;
use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, encode};
use crate::shown::{list, show, text};

fn usage() -> String {
    format!(
        "usage: {} page list [--discussions] [--status S] [--followed] [--words on|off] | make <title...> [--body TEXT] \
         [--discussion] [--status open|standing] [--workspace W | --project P | --under <page>] | show <page> | \
         write <page> [--body TEXT|--file PATH] [--title T] | revisions <page> | linked <page> | \
         discussion <page> on|off | web <page> on|off | branch <page> [list|make <name>|choose <branch>] | reply <page> <words...> [--to <reply>] | answer <page> <reply>|--none | \
         decide <page> <block> [<choice>] [--comment TEXT] | blocks <page> [<id>] | move <page> --under <page>|--top [--before <page>] | move <page> --workspace W|--project P | \
         follow <page> [--with-pages] [--often once|hourly|daily|off] [--at HH:MM] [--not] | \
         icon <page> <emoji>|<name>[:<colour>]|none [--colour C] | \
         cover <page> <gallery>|--file <picture>|--library <path>|none [--position 0-100] | \
         visualise <page> [<words...>] [--heading H] [--simulation] [--changes W] [--agent A] [--environment E] | visualise <page> --again <visual> [--changes W] [--environment E] | visualise <page> --stop <visual> | visualise <page> --pick [--agent A] [--environment E] | visuals <project> [on|off] [--most N] | \
         unvisualise <page> <visual> | bookmark [<page>] <url> | article <page> <url>",
        brand::CLI
    )
}

pub async fn page(client: &Client, args: &Args) -> Result<(), String> {
    let named = || args.word(2).ok_or_else(usage);
    let place = || json!({ "workspace": args.value("workspace"), "project": args.value("project") });
    match args.word(1) {
        None | Some("list") => {
            // The forum's views: the pages with a discussion, at a status, or that whoever asks follows.
            let mut narrowed: Vec<String> = Vec::new();
            if args.has("discussions") {
                narrowed.push("discussion=on".into());
            }
            if let Some(status) = args.value("status") {
                narrowed.push(format!("status={}", encode(status)));
            }
            if args.has("followed") {
                narrowed.push("followed=true".into());
            }
            let filtered = !narrowed.is_empty();
            if let Some(words) = args.value("words").or((!client.json).then_some("off")) {
                narrowed.push(format!("words={}", encode(words)));
            }
            let found = client.get(&format!("/api/pages?{}", narrowed.join("&"))).await?;
            show(client, &found, || {
                let lines: Vec<String> = list(&found["pages"]).iter().map(topics::printed::line).collect();
                if !lines.is_empty() {
                    lines.join("\n")
                } else if filtered {
                    "no page is so".to_string()
                } else {
                    "there are no pages yet".to_string()
                }
            });
        }
        Some("discussion") => {
            let on = match args.word(3) {
                Some("on") => true,
                Some("off") => false,
                _ => return Err(usage()),
            };
            // Switched as any field of its row is, its page named as every command here names one.
            let read = client.get(&format!("/api/pages/{}", encode(named()?))).await?;
            // A library and its folders are what their documents are under: each document has a discussion of its own.
            let kind = text(&read["page"]["data"], "kind");
            if kind == "library" || kind == "folder" {
                let id = text(&read["page"], "id");
                let what = if kind == "library" { "a project's library" } else { "a folder of a library" };
                return Err(format!(
                    "`{}` is {what}, which has no discussion of its own: each of its documents has one. Name a \
                     document under it, as `{} page discussion {id}:<document> {}` (`{} page show {id}` lists them)",
                    text(&read["page"]["data"], "title"),
                    brand::CLI,
                    if on { "on" } else { "off" },
                    brand::CLI,
                ));
            }
            let path = format!("/api/records/{}", encode(text(&read["page"], "id")));
            let fields = json!({ (kernel::topics::DISCUSSION): on });
            let now = client.call(Method::PATCH, &path, Some(json!({ "fields": fields }))).await?;
            show(client, &now, || {
                format!(
                    "its discussion is {}: {}",
                    if on { "on" } else { "off" },
                    topics::printed::line(&now)
                )
            });
        }
        Some("web") => {
            // Its Web page switch (card 1221): drawn as a web page in its template and tokens, or a plain document; the
            // page's own, for everyone who reads it, and switched as any field of its row is.
            let on = match args.word(3) {
                Some("on") => true,
                Some("off") => false,
                _ => return Err(usage()),
            };
            let read = client.get(&format!("/api/pages/{}", encode(named()?))).await?;
            let path = format!("/api/records/{}", encode(text(&read["page"], "id")));
            let fields = json!({ (kernel::topics::page::WEB): on });
            let now = client.call(Method::PATCH, &path, Some(json!({ "fields": fields }))).await?;
            show(client, &now, || {
                let said = if on { "on: drawn as a web page" } else { "off: a plain document" };
                format!("web page {said}: {}", topics::printed::line(&now))
            });
        }
        Some("branch") => return crate::branched::branch(client, args).await,
        Some("make") => {
            let body = args.value("body");
            let under = args.value("under");
            let mut asked = place();
            if let Some(under) = under {
                asked["under"] = json!(under);
            }
            let title = args.rest(2);
            if title.is_empty() {
                return Err(usage());
            }
            asked["title"] = json!(title);
            asked["body"] = json!(body.unwrap_or_default());
            asked["status"] = json!(args.value("status"));
            asked["discussion"] = json!(args.has("discussion"));
            let made = client.post("/api/pages", asked).await?;
            show(client, &made, || format!("made {}", topics::printed::line(&made)));
        }
        Some("show") => {
            let read = client.get(&format!("/api/pages/{}", encode(named()?))).await?;
            // Its questions with their answers, where its words hold any: kept beside the page, never in its words.
            let decided = match text(&read["page"]["data"], "body").contains("decide") {
                true => {
                    let path = format!("/api/pages/{}/decided", encode(text(&read["page"], "id")));
                    list(&client.get(&path).await?["blocks"]).to_vec()
                }
                false => Vec::new(),
            };
            show(client, &read, || {
                let page = &read["page"];
                let mut out = Vec::new();
                let path: Vec<&str> = list(&read["path"]).iter().map(|page| text(page, "title")).collect();
                if !path.is_empty() {
                    out.push(format!("in {}", path.join(" › ")));
                }
                out.push(topics::printed::line(page));
                // A branch says whose it is; a page, its branches (card 1221, P7).
                if read["branched"].is_object() {
                    out.push(format!(
                        "a branch of {} ({}), called {}",
                        text(&read["branched"]["page"], "title"),
                        text(&read["branched"]["page"], "id"),
                        text(&read["branched"], "name")
                    ));
                }
                let branches: Vec<String> = list(&read["branches"])
                    .iter()
                    .map(|one| format!("{} ({})", text(one, "name"), text(one, "id")))
                    .collect();
                if !branches.is_empty() {
                    out.push(format!("branches: {}", branches.join(", ")));
                }
                if page["data"][kernel::topics::page::WEB].as_bool() == Some(true) {
                    out.push("web page: on, drawn as a web page".to_string());
                }
                for (part, said) in
                    [("", text(&page["data"], "body")), ("summary: ", text(&page["data"], "summary"))]
                {
                    if !said.is_empty() {
                        out.push(format!("{part}{said}"));
                    }
                }
                let pages = list(&read["pages"]);
                if !pages.is_empty() {
                    out.push(format!("pages under it ({}):", pages.len()));
                    for page in pages {
                        out.push(format!(
                            "  {}  {:<9} {}",
                            text(page, "id"),
                            text(page, "status"),
                            text(page, "title")
                        ));
                    }
                }
                out.extend(decided.iter().map(decided_line));
                topics::printed::replies(list(&read["replies"]), None, 0, &mut out);
                out.join("\n")
            });
        }
        Some("decide") => {
            let block = args.word(3).ok_or_else(usage)?;
            let (choice, comment) = (args.rest(4), args.value("comment"));
            if choice.is_empty() && comment.is_none() {
                return Err(usage());
            }
            let asked = json!({ "block": block, "choice": (!choice.is_empty()).then_some(choice), "comment": comment });
            let done = client.post(&format!("/api/pages/{}/decide", encode(named()?)), asked).await?;
            show(client, &done, || decided_line(&done["block"]));
        }
        Some("blocks") => {
            let read = client.get(&format!("/api/pages/{}/blocks", encode(named()?))).await?;
            let blocks = list(&read["blocks"]);
            let lines = blocks_printed(blocks);
            let printed = match args.word(3) {
                None if lines.is_empty() => "it has no layout blocks".to_string(),
                None => lines.join("\n"),
                Some(id) => {
                    let at = blocks.iter().position(|block| block["id"].as_str() == Some(id));
                    let Some(at) = at else {
                        return Err(format!(
                            "{} has no block `{id}`: `{} page blocks {}` lists its blocks and their ids",
                            text(&read, "page"),
                            brand::CLI,
                            text(&read, "page")
                        ));
                    };
                    lines[at].trim_start().to_string()
                }
            };
            show(client, &read, || printed.clone());
        }
        Some("reply") => {
            let words = args.rest(3);
            if words.is_empty() {
                return Err(usage());
            }
            let parent = match args.value("to") {
                Some(to) => Some(
                    to.parse::<u64>()
                        .map_err(|_| format!("`--to` is the number a reply was said at, not `{to}`"))?,
                ),
                None => None,
            };
            let said = client
                .post(
                    &format!("/api/pages/{}/replies", encode(named()?)),
                    json!({ "body": words, "parent": parent }),
                )
                .await?;
            show(client, &said, || format!("said at {}", said["seq"]));
        }
        Some("answer") => {
            let reply = if args.has("none") { Value::Null } else { json!(args.word(3).ok_or_else(usage)?) };
            let done = client
                .post(&format!("/api/pages/{}/answer", encode(named()?)), json!({ "reply": reply }))
                .await?;
            show(client, &done, || topics::printed::line(&done));
        }
        Some("move") => {
            let (under, top, before) = (args.value("under"), args.has("top"), args.value("before"));
            let asked = place();
            let path = encode(named()?);
            let moved = match (under, top) {
                (Some(_), true) => return Err("say `--under <page>` or `--top`, not both".to_string()),
                (None, false) if before.is_some() => {
                    return Err("`--before` goes with `--under <page>` or `--top`".to_string());
                }
                (None, false) => client.post(&format!("/api/pages/{path}/place"), asked).await?,
                (under, _) => {
                    let asked = json!({ "under": under, "before": before });
                    client.post(&format!("/api/pages/{path}/move"), asked).await?
                }
            };
            show(client, &moved, || {
                let under = moved["data"]["parent"].as_str().map_or("the top", |page| page);
                let library = moved["data"]["kind"] == "library";
                match (args.has("top") || args.value("under").is_some(), under) {
                    // A library at the top is listed with the libraries, after the wikis (card 1474).
                    (true, "the top") if library => {
                        format!("with the libraries: {}", topics::printed::line(&moved))
                    }
                    (true, "the top") => format!("a wiki of its own: {}", topics::printed::line(&moved)),
                    (true, page) => format!("under {page}: {}", topics::printed::line(&moved)),
                    (false, _) => topics::printed::line(&moved),
                }
            });
        }
        Some("follow") => {
            let follows = !args.has("not");
            let mut asked = crate::follows::how(args);
            asked["follows"] = json!(follows);
            let done = client.post(&format!("/api/pages/{}/follow", encode(named()?)), asked).await?;
            show(client, &done, || match (follows, args.has("with-pages")) {
                (true, true) => "you follow it, with every page under it".to_string(),
                (true, false) => "you follow it".to_string(),
                (false, _) => "you follow it no longer".to_string(),
            });
        }
        Some("icon") => {
            let said = args.word(3).ok_or_else(usage)?;
            // A colour said apart is said as the field keeps it, after the icon's name.
            let said = match args.value("colour") {
                Some(colour) => format!("{said}:{colour}"),
                None => said.to_string(),
            };
            let icon = kernel::topics::icon_said(&said)?;
            // Named as every command here names a page, by its title or its id, and then
            // changed as any record is: one change of its row, with its line of history.
            let read = client.get(&format!("/api/pages/{}", encode(named()?))).await?;
            let path = format!("/api/records/{}", encode(text(&read["page"], "id")));
            let fields = json!({ (kernel::topics::ICON): &icon });
            let now = client.call(Method::PATCH, &path, Some(json!({ "fields": fields }))).await?;
            show(client, &now, || match &icon {
                Some(icon) => format!("its icon is {icon}: {}", topics::printed::line(&now)),
                None => format!("it has the plain page's icon: {}", topics::printed::line(&now)),
            });
        }
        Some("cover") => cover(client, args, named()?).await?,
        Some("visualise") if args.has("pick") => {
            let path = format!("/api/pages/{}/visuals/pick", encode(named()?));
            let asked = json!({ "agent": args.value("agent").unwrap_or(""), "environment": args.value("environment") });
            let picked = client.post(&path, asked).await?;
            show(client, &picked, || {
                format!(
                    "its writer is asked for {} passages at most, and a visual is made of each it names",
                    picked["most"]
                )
            });
        }
        Some("visuals") => {
            let path = format!("/api/projects/{}/visuals", encode(named()?));
            let on = match args.word(3) {
                None => None,
                Some("on") => Some(true),
                Some("off") => Some(false),
                Some(_) => return Err(usage()),
            };
            let most = match args.value("most") {
                None => None,
                Some(most) => Some(
                    most.parse::<u64>()
                        .map_err(|_| format!("`--most` is a count, from 0 to 10; not {most}"))?,
                ),
            };
            let now = if on.is_none() && most.is_none() {
                client.get(&path).await?
            } else {
                client.call(Method::PUT, &path, Some(json!({ "on": on, "most": most }))).await?
            };
            show(client, &now, || {
                // The project's setting (`mw settings`'s `pages`), and what it never limits.
                let said = if now["on"] == true {
                    format!("on, up to {} a page", now["most"])
                } else {
                    "off".to_string()
                };
                format!(
                    "Visuals picked as a page is written: {said}. Asking for one at will is never limited."
                )
            });
        }
        Some("visualise") if args.value("stop").is_some() => {
            let visual = args.value("stop").unwrap_or_default();
            let path = format!("/api/pages/{}/visuals/{}/stop", encode(named()?), encode(visual));
            let stopped = client.post(&path, json!({})).await?;
            show(client, &stopped, || format!("{visual} stopped, and its agent's turn with it"));
        }
        Some("visualise") => {
            let path = format!("/api/pages/{}/visuals", encode(named()?));
            let asked = match args.value("again") {
                Some(again) => json!({
                    "again": again,
                    "asked": args.value("changes").unwrap_or(""),
                    "agent": args.value("agent").unwrap_or(""),
                    "environment": args.value("environment"),
                }),
                None => json!({
                    "kind": if args.has("simulation") { "simulation" } else { "passage" },
                    "passage": args.rest(3),
                    "heading": args.value("heading").unwrap_or(""),
                    "agent": args.value("agent").unwrap_or(""),
                    "asked": args.value("changes").unwrap_or(""),
                    "environment": args.value("environment"),
                }),
            };
            let made = client.post(&path, asked).await?;
            show(client, &made, || {
                let visual = &made["visual"];
                format!("{} is being made, as {}", text(visual, "id"), text(&made, "kept"))
            });
        }
        Some("unvisualise") => {
            let visual = args.word(3).ok_or_else(usage)?;
            let path = format!("/api/pages/{}/visuals/{}", encode(named()?), encode(visual));
            let gone = client.call(Method::DELETE, &path, None).await?;
            show(client, &gone, || {
                format!("{visual} taken away, its file into the Trash: {}", topics::printed::line(&gone))
            });
        }
        Some("revisions") => return crate::revised::revisions(client, args).await,
        Some("linked") => return crate::revised::linked(client, args).await,
        Some("write") => return crate::revised::write(client, args).await,
        Some("bookmark") => return crate::seldom::bookmark(client, args).await,
        Some("article") => return crate::seldom::article(client, args).await,
        Some(_) => return Err(usage()),
    }
    Ok(())
}

/// `page cover`: one of the gallery's by its name, a picture of a file
/// attached to the page and made its cover, a picture of its project's
/// library by its path, or none; and where the band stands on a picture
/// (`--position`, from 0 at its top to 100 at its foot), alone or with it.
async fn cover(client: &Client, args: &Args, named: &str) -> Result<(), String> {
    use kernel::topics::cover::{COVER, COVER_POSITION, Cover};
    let position = match args.value("position") {
        Some(said) => {
            let at = said.trim().trim_end_matches('%').parse::<f64>().map_err(|_| {
                format!("--position is how far down the picture the band shows, from 0 to 100; not `{said}`")
            })?;
            kernel::topics::cover::position_of(&json!(at))?
        }
        None => None,
    };
    // Every flag is read before anything is sent.
    let (file, library) = (args.value("file"), args.value("library"));
    let read = client.get(&format!("/api/pages/{}", encode(named))).await?;
    let id = text(&read["page"], "id").to_string();
    let said = match (file, library, args.word(3)) {
        (Some(file), None, None) => {
            // Attached to the page first, so that it is read by whoever reads the page and nobody else.
            let bytes =
                std::fs::read(file).map_err(|err| format!("cannot read {file} to make it a cover: {err}"))?;
            let name = std::path::Path::new(file).file_name().map(|name| name.to_string_lossy().into_owned());
            let at = format!(
                "/api/records/{}/attachments?name={}",
                encode(&id),
                encode(&name.unwrap_or_default())
            );
            let kept = client.upload(&at, bytes).await?;
            Some(Some(Cover::Attached(text(&kept, "id").to_string())))
        }
        (None, Some(path), None) => {
            let path = path.trim().trim_start_matches("./");
            Some(kernel::topics::cover_of(&format!("{}{path}", kernel::topics::cover::LIBRARY))?)
        }
        (None, None, Some(said)) => Some(kernel::topics::cover_said(said)?),
        (None, None, None) if position.is_some() => None,
        _ => return Err(usage()),
    };
    let mut fields = serde_json::Map::new();
    if let Some(cover) = &said {
        fields.insert(COVER.into(), json!(cover.as_ref().map(Cover::written)));
    }
    // A new cover is shown from its middle unless a place is said, and one taken away keeps none.
    fields.insert(COVER_POSITION.into(), json!(position));
    let path = format!("/api/records/{}", encode(&id));
    let now = client.call(Method::PATCH, &path, Some(json!({ "fields": fields }))).await?;
    let kept = text(&now["data"], COVER).to_string();
    show(client, &now, || match (kept.is_empty(), now["data"][COVER_POSITION].as_f64()) {
        (true, _) => format!("it has no cover: {}", topics::printed::line(&now)),
        (false, Some(at)) => {
            format!("its cover is {kept}, shown from {at}% down: {}", topics::printed::line(&now))
        }
        (false, None) => format!("its cover is {kept}: {}", topics::printed::line(&now)),
    });
    Ok(())
}

/// A `decide` block as it is printed: its id, its question, its choices with the one chosen marked, who chose it and
/// when, and each comment said on it.
/// A page's layout blocks a line each: its place, its id (`-` where it says none), its kind and its first words, a
/// block inside another two further in, and what is so of its id where something is; under it each key of its style it
/// says (card 1221), with what is wrong with one.
fn blocks_printed(blocks: &[Value]) -> Vec<String> {
    let depth = |mut at: usize| {
        let mut n = 0;
        while let Some(up) = blocks.get(at).and_then(|block| block["in"].as_u64()) {
            n += 1;
            at = up as usize;
        }
        n
    };
    blocks
        .iter()
        .enumerate()
        .map(|(at, block)| {
            let id = block["id"].as_str().unwrap_or("-");
            let mut line = format!(
                "{:>3}  {}{id:<12} {:<10} {}",
                at + 1,
                "  ".repeat(depth(at)),
                text(block, "kind"),
                text(block, "words")
            );
            if block["again"] == json!(true) {
                line.push_str("  (an earlier block says this id, and keeps it)");
            }
            if let Some(wrong) = block["wrong"].as_str() {
                line.push_str(&format!("  ({wrong})"));
            }
            let mut line = line.trim_end().to_string();
            for key in list(&block["keys"]) {
                let wrong = key["wrong"].as_str().map(|wrong| format!("  ({wrong})")).unwrap_or_default();
                let said = format!("{}: {}", text(key, "key"), text(key, "value"));
                line.push_str(&format!("\n     {}  {}{wrong}", "  ".repeat(depth(at)), said.trim_end()));
            }
            line
        })
        .collect()
}

/// A question's block with its answer and what was said under it, a page's or a message's: its chosen marked `[..]`.
pub(crate) fn decided_line(block: &Value) -> String {
    let answer = &block["answer"];
    let chosen =
        |one: &str| list(&answer["chosen"]).iter().any(|chosen| chosen == one) || answer["choice"] == one;
    let marked = |all: &Value| -> String {
        list(all)
            .iter()
            .filter_map(Value::as_str)
            .map(|one| if chosen(one) { format!("[{one}]") } else { one.to_string() })
            .collect::<Vec<_>>()
            .join(" | ")
    };
    // Under headings where it puts its choices under any (card 1479): what stands before the first, then each group.
    let groups = list(&block["groups"]);
    let choices = match groups.is_empty() {
        true => marked(&block["choices"]),
        false => {
            let grouped: Vec<&Value> = groups.iter().flat_map(|one| list(&one["choices"])).collect();
            let before: Vec<Value> =
                list(&block["choices"]).iter().filter(|one| !grouped.contains(one)).cloned().collect();
            let mut parts: Vec<String> = Vec::new();
            if !before.is_empty() {
                parts.push(marked(&Value::Array(before)));
            }
            parts.extend(
                groups.iter().map(|one| format!("{}: {}", text(one, "name"), marked(&one["choices"]))),
            );
            parts.join("; ")
        }
    };
    let question = match text(block, "question") {
        "" => String::new(),
        question => format!(" {question}"),
    };
    let many = if block["many"] == true { " (one or more)" } else { "" };
    let mut out = format!("decide {}:{question}  {choices}{many}", text(block, "block"));
    if let Some(wrong) = block["wrong"].as_str() {
        out.push_str(&format!("  (not answered as written: {wrong})"));
    } else if answer.is_object() {
        let ago = answer["at"]
            .as_i64()
            .map(|at| crate::client::ago(crate::client::now_ms(), at))
            .unwrap_or_default();
        out.push_str(&format!("  chosen by {} {ago}", text(answer, "who")));
    } else {
        out.push_str("  not answered yet");
    }
    // An agent's comment is marked as its own (card 1290): with no choice it is a reply, and answers nothing.
    for said in list(&block["history"]).iter().filter(|one| one["comment"].is_string()) {
        let agent = if text(said, "by").starts_with("agent:") { " (agent)" } else { "" };
        out.push_str(&format!("\n    {}{agent}: {}", text(said, "who"), text(said, "comment")));
    }
    out
}
