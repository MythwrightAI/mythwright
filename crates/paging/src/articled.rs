//! A link to somewhere outside read in the drawer (card 966): the article of the page it leads to, read out of it as
//! plain words (`kernel::article`), fetched once by the factory and kept, behind the same setting as links' icons and
//! bookmarks (`routes::iconed`), since fetching tells a site a link to it is kept here.
//!
//! Asked for by whoever presses a link on a page they may read, of a wiki or a library's document (`POST
//! /api/articles`), and only for an address that page says: a person makes the factory fetch nothing but what a page
//! they read already links to. Fetched once, at most [`MOST`] of it read, whether it answered or not; asked again,
//! what was kept is answered and nothing is fetched. What is kept says what the page let be read (`said`: the
//! article, kept for subscribers, drawn by its scripts, or nothing), and the drawer says so and offers the browser
//! where it has little; and whether the page lets itself be framed elsewhere, by what it answered with (`framed`),
//! where the drawer shows the page itself (card 1019).
//!
//! What is kept is read again, fetching nothing, by the page that links it and its key (`GET
//! /api/pages/{id}/articles/{key}`): what an agent asked on an article's words reads it by (card 1289).

use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use kernel::principal::own;
use kernel::{Error, Source};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::ApiResult;
use crate::fetched::{Fetcher, Got, Read};
use crate::iconed::fetching;
use crate::{App, Auth};

/// What an article is kept as, by the hash of its address.
pub const KIND: &str = "articles";
/// The most of a page that is read for its article.
const MOST: usize = 3 * 1024 * 1024;
/// What is said of an article fetched, or of a page that could not be.
pub const KEPT: &str = "article.kept";
pub const MISSING: &str = "article.missing";

pub fn routes() -> Router<App> {
    Router::new().route("/articles", post(article)).route("/pages/{id}/articles/{key}", get(kept_article))
}

#[derive(Deserialize)]
struct Asked {
    url: String,
    /// The page the link was pressed on, which must say the address.
    page: String,
}

/// What a page fetched is kept as: its article, and what it says of itself.
fn made(url: &str) -> impl FnOnce(Got) -> Option<Vec<u8>> + Send + use<> {
    let url = url.to_string();
    move |got| {
        let html = String::from_utf8_lossy(&got.bytes);
        let article = kernel::article::read(&html, &url);
        let about = kernel::bookmarks::read(&html, &url);
        let kept = json!({
            "said": article.said,
            "title": about.title,
            "summary": about.summary,
            "site": about.site,
            "letters": article.letters,
            "blocks": article.blocks,
            "published": about.published,
            "framed": got.framed,
        });
        serde_json::to_vec(&kept).ok()
    }
}

/// `POST /api/articles`: `{ "url", "page" }`, the article of the page at `url`, which the page `page` links to, as the
/// factory read it: fetched the first time it is asked for, kept after. `said` is `read`, `kept` (for subscribers),
/// `scripted`, `empty`, or `unreachable` where the page did not answer; nothing is fetched with the setting off. `part`
/// is what a comment on its words says it by, on the page (`kernel::onarticle`).
async fn article(
    State(app): State<App>,
    Auth(who): Auth,
    Json(asked): Json<Asked>,
) -> ApiResult<Json<Value>> {
    if !fetching(&app).await? {
        return Err(Error::conflict(
            "the factory fetches no pages from the web: whoever manages it turns that on in Settings, Links",
        )
        .into());
    }
    let url = asked.url.trim().to_string();
    if kernel::sites::linked(&url).is_empty() || !(url.starts_with("https://") || url.starts_with("http://"))
    {
        return Err(Error::invalid(format!(
            "`{url}` is no address of a page on the web: http:// or https://"
        ))
        .into());
    }
    let pages = topics::Topics::new(app.journal.clone(), app.studio.clone(), Some(app.engine.clone()));
    // A page of a wiki or a document of a library alike: asked only whether it says the address, and nothing else of a
    // page (a document has no follows, visuals or answers of a wiki's page to be asked of).
    let page = pages.page(&asked.page, &who).await?;
    let says = ["body", "summary"].iter().filter_map(|field| page.data.get(*field).and_then(Value::as_str));
    if !says.into_iter().any(|said| said.contains(&url)) {
        return Err(Error::invalid(format!(
            "the page {} has no link to {url}: a page is read in the drawer from a link of a page you read",
            asked.page
        ))
        .into());
    }
    let fetcher = Fetcher::new(&app.journal, &app.place.data, KIND)?;
    let key = kernel::bookmarks::key_of(&url);
    let file = format!("{key}.json");
    let (address, actor) = (url.clone(), who.actor());
    // Which pages somebody reads is theirs: only they are told.
    let said = move |kept: bool| {
        let source = Source::actor(actor.clone()).taking(Some(&own(&actor)));
        (if kept { KEPT } else { MISSING }, json!({ "url": address }), source)
    };
    // What a comment on its words names it by, as a part of the page that links to it (card 1272).
    let part = kernel::onarticle::part_of(&url);
    let kept = fetcher.once_made((&key, &file), &url, (MOST, Read::Head), made(&url), said).await?;
    let read = kept
        .then(|| fetcher.kept(&file))
        .flatten()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
    Ok(Json(match read {
        Some(mut read) => {
            read["url"] = json!(url);
            read["part"] = json!(part);
            read
        }
        None => json!({ "url": url, "part": part, "said": "unreachable", "blocks": [] }),
    }))
}

/// `GET /api/pages/{id}/articles/{key}`: the article the page `id` links to that is kept by `key` (its address, written
/// as one part of a path; the 32 hex digits it is kept by; or the part `article:<key>` a comment on its words is on), as
/// the factory keeps it, for whoever may read the page:
/// what `POST /api/articles` answers, with `words`, the article as plain words. Nothing is fetched: an article never
/// opened from its link is not kept, and is said so.
async fn kept_article(
    State(app): State<App>,
    Auth(who): Auth,
    Path((id, key)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    let part = match () {
        _ if key.starts_with("https://") || key.starts_with("http://") => kernel::onarticle::part_of(&key),
        _ if key.starts_with(kernel::onarticle::PART) => key.clone(),
        _ => format!("{}{key}", kernel::onarticle::PART),
    };
    let Some(kept_as) = kernel::onarticle::key_of_part(&part) else {
        return Err(Error::invalid(format!(
            "`{key}` names no article: name one by its address, by the 32 hex digits it is kept by, or by `article:` and them, as `POST /api/articles` says its `part`"
        ))
        .into());
    };
    let pages = topics::Topics::new(app.journal.clone(), app.studio.clone(), Some(app.engine.clone()));
    let page = pages.page(&id, &who).await?;
    let says =
        ["body", "summary"].map(|field| page.data.get(field).and_then(Value::as_str).unwrap_or_default());
    let url = kernel::onarticle::linked_as(says, &part).ok_or_else(|| {
        Error::not_found(format!("the page {id} has no link to an article kept as `{kept_as}`"))
    })?;
    let fetcher = Fetcher::new(&app.journal, &app.place.data, KIND)?;
    let mut read = fetcher
        .kept(&format!("{kept_as}.json"))
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        .ok_or_else(|| {
            Error::not_found(format!(
                "the article at {url} is not kept: it is read once its link on the page is opened (`POST /api/articles`)"
            ))
        })?;
    read["words"] = json!(kernel::onarticle::words_of(&read["blocks"]));
    read["url"] = json!(url);
    read["part"] = json!(part);
    Ok(Json(read))
}
