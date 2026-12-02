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
use crate::work::{list, show, text};

fn usage() -> String {
    format!(
        "usage: {} page list [--discussions] [--status S] [--followed] | make <title...> [--body TEXT] \
         [--discussion] [--status open|standing] [--workspace W | --project P | --under <page>] | show <page> | \
         discussion <page> on|off | reply <page> <words...> [--to <reply>] | answer <page> <reply>|--none | \
         move <page> --under <page>|--top [--before <page>] | move <wiki> --workspace W|--project P | \
         follow <page> [--with-pages] [--often once|hourly|daily|off] [--at HH:MM] [--not] | \
         icon <page> <emoji>|<name>[:<colour>]|none [--colour C] | \
         cover <page> <gallery>|--file <picture>|--library <path>|none [--position 0-100] | \
         visualise <page> [<words...>] [--heading H] [--simulation] [--agent A] | visualise <page> --again <visual> [--changes W] | visualise <page> --stop <visual> | visualise <page> --pick [--agent A] | visuals <project> [on|off] [--most N] | \
         unvisualise <page> <visual>",
        brand::CLI
    )
}

/// A page's line: its id, where it stands (a blank column where it has no
/// status), what it is called, and its discussion's replies where it has one.
fn line(topic: &Value) -> String {
    let data = &topic["data"];
    let place = match (data["project"].as_str(), data["workspace"].as_str()) {
        // A library's page, a folder's or a document's is of its project's library (`shelf`).
        (Some(project), _) if data["library"].is_string() => {
            format!("project {project}, {}", text(data, "file"))
        }
        (Some(project), _) => format!("project {project}"),
        (None, Some(workspace)) => format!("workspace {workspace}"),
        _ => "nowhere".to_string(),
    };
    let replies = match topic["replies"].as_u64() {
        _ if data[kernel::topics::DISCUSSION] == json!(false) => ", no discussion".to_string(),
        Some(0) | None => String::new(),
        Some(1) => ", 1 reply".to_string(),
        Some(many) => format!(", {many} replies"),
    };
    format!("{}  {:<9} {}  ({place}{replies})", text(topic, "id"), text(data, "status"), text(data, "title"))
}

/// The replies under `parent`, each further in than what it answers.
fn replies(all: &[Value], parent: Option<u64>, depth: usize, out: &mut Vec<String>) {
    for reply in all.iter().filter(|reply| reply["parent"].as_u64() == parent) {
        let words = text(reply, "body").replace('\n', " ");
        out.push(format!("{}{}  [{}] {words}", "  ".repeat(depth), reply["seq"], text(reply, "who")));
        replies(all, reply["seq"].as_u64(), depth + 1, out);
    }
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
            let found = client.get(&format!("/api/pages?{}", narrowed.join("&"))).await?;
            show(client, &found, || {
                let lines: Vec<String> = list(&found["pages"]).iter().map(line).collect();
                if !lines.is_empty() {
                    lines.join("\n")
                } else if narrowed.is_empty() {
                    "there are no pages yet".to_string()
                } else {
                    "no page is so".to_string()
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
                format!("its discussion is {}: {}", if on { "on" } else { "off" }, line(&now))
            });
        }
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
            show(client, &made, || format!("made {}", line(&made)));
        }
        Some("show") => {
            let read = client.get(&format!("/api/pages/{}", encode(named()?))).await?;
            show(client, &read, || {
                let page = &read["page"];
                let mut out = Vec::new();
                let path: Vec<&str> = list(&read["path"]).iter().map(|page| text(page, "title")).collect();
                if !path.is_empty() {
                    out.push(format!("in {}", path.join(" › ")));
                }
                out.push(line(page));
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
                replies(list(&read["replies"]), None, 0, &mut out);
                out.join("\n")
            });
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
            show(client, &done, || line(&done));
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
                match (args.has("top") || args.value("under").is_some(), under) {
                    (true, "the top") => format!("a wiki of its own: {}", line(&moved)),
                    (true, page) => format!("under {page}: {}", line(&moved)),
                    (false, _) => line(&moved),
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
                Some(icon) => format!("its icon is {icon}: {}", line(&now)),
                None => format!("it has the plain page's icon: {}", line(&now)),
            });
        }
        Some("cover") => cover(client, args, named()?).await?,
        Some("visualise") if args.has("pick") => {
            let path = format!("/api/pages/{}/visuals/pick", encode(named()?));
            let picked = client.post(&path, json!({ "agent": args.value("agent").unwrap_or("") })).await?;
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
                Some(again) => {
                    json!({ "again": again, "asked": args.value("changes").unwrap_or(""), "agent": args.value("agent").unwrap_or("") })
                }
                None => json!({
                    "kind": if args.has("simulation") { "simulation" } else { "passage" },
                    "passage": args.rest(3),
                    "heading": args.value("heading").unwrap_or(""),
                    "agent": args.value("agent").unwrap_or(""),
                }),
            };
            let made = client.post(&path, asked).await?;
            show(client, &made, || {
                let visual = &made["visual"];
                format!(
                    "{} is being made, as {} in {}",
                    text(visual, "id"),
                    text(visual, "file"),
                    text(&made, "project")
                )
            });
        }
        Some("unvisualise") => {
            let visual = args.word(3).ok_or_else(usage)?;
            let path = format!("/api/pages/{}/visuals/{}", encode(named()?), encode(visual));
            let gone = client.call(Method::DELETE, &path, None).await?;
            show(client, &gone, || format!("{visual} taken away, its file into the Trash: {}", line(&gone)));
        }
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
        (true, _) => format!("it has no cover: {}", line(&now)),
        (false, Some(at)) => format!("its cover is {kept}, shown from {at}% down: {}", line(&now)),
        (false, None) => format!("its cover is {kept}: {}", line(&now)),
    });
    Ok(())
}
