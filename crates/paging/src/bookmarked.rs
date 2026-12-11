//! A page's bookmarks (card 967): a paragraph that is nothing but a link outside (`kernel::bookmarks`) drawn as a card
//! of what the page linked to says of itself (its site, its headline, a line of summary, its picture), fetched once
//! by the factory and kept, behind the same setting as links' icons (`routes::iconed`): fetching tells a site a link
//! to it is kept here, so with it off nothing is fetched and a bookmark is a plain card of its link's words.
//!
//! As a page's revision is kept, or a library's document is written by whoever writes it (`fetched::WRITTEN`, never as
//! either is viewed), each of its bookmarks never asked is fetched (`crate::fetched`): its first
//! [`kernel::bookmarks::PAGE_MOST`] bytes, read for its `<meta>`s, its `<title>` and the day it was written, kept as
//! what it says with whether it lets itself be framed; then its picture, where it names one, at most
//! [`kernel::bookmarks::PICTURE_MOST`], kept as it came. Each is said once (`bookmark.kept`, `bookmark.picture.kept`,
//! or `.missing`), to whoever may read the page it was first written in. Pages read them from here.
//!
//! An address a person pastes into a page and chooses as a bookmark, a mention or an embed (card 1217) is fetched the
//! same way, once, as they choose it (`POST /api/bookmarks`, by whoever may write the page): a page written in a
//! sitting that already has its revision is said once a sitting, and the card is wanted as it is chosen.

use axum::extract::{Query, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use kernel::bookmarks::{self, PAGE_MOST, PICTURE_MOST};
use kernel::{Error, Source};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::ApiResult;
use crate::fetched::{Fetcher, Got, Read};
use crate::iconed::fetching;
use crate::{App, Auth};

/// What a bookmarked page is kept as, by the hash of its address; and its picture, by the same.
const PAGES: &str = "bookmarks";
const PICTURES: &str = "bookmark-pictures";
/// What is said of a page and of its picture, fetched or not had.
pub const KEPT: &str = "bookmark.kept";
pub const MISSING: &str = "bookmark.missing";
pub const PICTURED: &str = "bookmark.picture.kept";
pub const UNPICTURED: &str = "bookmark.picture.missing";

pub fn routes() -> Router<App> {
    Router::new()
        .route("/bookmarks", get(bookmark).post(chosen))
        .route("/bookmarks/picture", get(picture))
        .route("/bookmarks/framed", get(framed))
}

#[derive(Deserialize)]
struct Asked {
    url: String,
}

/// The fetchers of pages and of their pictures.
fn fetchers(app: &App) -> kernel::Result<(Fetcher, Fetcher)> {
    Ok((
        Fetcher::new(&app.journal, &app.place.data, PAGES)?,
        Fetcher::new(&app.journal, &app.place.data, PICTURES)?,
    ))
}

/// What is kept of `url`'s page, where the setting is on and something is.
async fn kept(app: &App, url: &str) -> ApiResult<Option<(Value, Fetcher)>> {
    if !fetching(app).await? {
        return Ok(None);
    }
    let (pages, pictures) = fetchers(app)?;
    let key = bookmarks::key_of(url);
    let read =
        pages.kept(&format!("{key}.json")).and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
    Ok(read.map(|read| (read, pictures)))
}

/// `GET /api/bookmarks?url=`: what the page at `url` said of itself, as the factory kept it (`kept`, `title`,
/// `summary`, `site`, the day it was `published`, whether it has a `picture` and whether it let itself be `framed`),
/// to anybody signed in; `kept` false where nothing is, or the setting is off, with `why` it is a plain card. Nothing
/// is fetched here.
async fn bookmark(
    State(app): State<App>,
    Auth(_who): Auth,
    Query(asked): Query<Asked>,
) -> ApiResult<Response> {
    let answer = answered(&app, &asked.url).await?;
    Ok(([(header::CACHE_CONTROL, "private, no-cache")], Json(answer)).into_response())
}

/// What the factory kept of the page at `url`, as both routes of a bookmark answer it.
async fn answered(app: &App, url: &str) -> ApiResult<Value> {
    let Some((read, pictures)) = kept(app, url).await? else {
        return Ok(json!({ "url": url, "kept": false, "why": why(app, url).await? }));
    };
    let pictured = pictures.kept(&bookmarks::key_of(url)).is_some();
    let said = |field: &str| read.get(field).cloned().unwrap_or(Value::Null);
    Ok(json!({
        "url": url,
        "kept": true,
        "title": said("title"),
        "summary": said("summary"),
        "site": said("site"),
        "picture": pictured,
        "published": said("published"),
        "framed": said("framed") == true,
    }))
}

/// What the factory says when fetching is off and somebody asks it to fetch.
const OFF: &str =
    "the factory fetches no pages from the web: whoever manages it turns that on in Settings, Links";

/// Why a bookmark of `url` is a plain card, said where it is pointed at: fetching off, the page never asked, or asked
/// once and nothing to draw a card of.
async fn why(app: &App, url: &str) -> kernel::Result<String> {
    if !fetching(app).await? {
        return Ok(format!("Nothing is shown of this page because {OFF}."));
    }
    let (pages, _) = fetchers(app)?;
    Ok(match pages.tried(&bookmarks::key_of(url)).await? {
        None => {
            "The factory has not fetched this page: it fetches a bookmark's page once, as the bookmark is \
                 written or chosen."
                .to_string()
        }
        Some(_) => {
            "The factory asked this page once, and it gave nothing to draw a card of: it did not answer, \
                    or it says nothing of itself. Open it to see it."
                .to_string()
        }
    })
}

#[derive(Deserialize)]
struct Chosen {
    url: String,
    /// The page the bookmark is chosen in, which whoever asks may write.
    page: String,
}

/// `POST /api/bookmarks`: `{ "url", "page" }`, an address pasted into `page` and chosen as a bookmark, a mention or an
/// embed (card 1217), by whoever may write the page: the page at `url`, its picture and its site's icon fetched once
/// each, as they are when a bookmark is written (the same fetch, the same rules, the same setting), said to whoever
/// may read the page; then answered as `GET` answers. Asked again, nothing more is fetched.
async fn chosen(State(app): State<App>, Auth(who): Auth, Json(asked): Json<Chosen>) -> ApiResult<Response> {
    who.require("records:write")?;
    let url = asked.url.trim().to_string();
    let outside = url.starts_with("https://") || url.starts_with("http://");
    if !outside || kernel::sites::linked(&url).is_empty() || url.contains(char::is_whitespace) {
        return Err(Error::invalid(format!(
            "`{url}` is no address of a page on the web: http:// or https://"
        ))
        .into());
    }
    let pages = topics::Topics::new(app.journal.clone(), app.studio.clone(), Some(app.engine.clone()));
    let page = pages.page(&asked.page, &who).await?;
    let (table, _) = app.studio.collections.record(&page.id).await?;
    table.may_change(&who)?;
    if !fetching(&app).await? {
        return Err(Error::conflict(OFF).into());
    }
    // Heard by whoever may read the page it was chosen in, as what is fetched as a page is written is.
    let source = Source::actor(who.actor()).taking(table.reads.as_deref());
    let (fetched, pictures) = fetchers(&app)?;
    fetch(&fetched, &pictures, &url, &source).await?;
    if let Some(site) = kernel::sites::linked(&url).first() {
        crate::iconed::icon_of(&crate::iconed::fetcher(&app)?, site).await?;
    }
    let answer = answered(&app, &url).await?;
    Ok(([(header::CACHE_CONTROL, "private, no-cache")], Json(answer)).into_response())
}

/// `GET /api/bookmarks/picture?url=`: the picture of the page at `url`, as the factory kept it.
async fn picture(
    State(app): State<App>,
    Auth(_who): Auth,
    Query(asked): Query<Asked>,
) -> ApiResult<Response> {
    let Some((_, pictures)) = kept(&app, &asked.url).await? else {
        return Ok(StatusCode::NOT_FOUND.into_response());
    };
    Ok(match pictures.kept(&bookmarks::key_of(&asked.url)) {
        Some(bytes) => (
            [
                (header::CONTENT_TYPE, kernel::sites::kind_of(&bytes)),
                (header::CACHE_CONTROL, "private, max-age=86400"),
            ],
            bytes,
        )
            .into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    })
}

/// `GET /api/bookmarks/framed?url=`: the page that shows the page at `url` in a frame beside a page (card 1019), where
/// the factory found as it fetched it once, as a bookmark or as a link read beside, that it lets itself be framed
/// elsewhere. Nothing is fetched here: the frame in it is the reader's browser asking the site, as a tab of it would.
async fn framed(State(app): State<App>, Auth(_who): Auth, Query(asked): Query<Asked>) -> ApiResult<Response> {
    let file = format!("{}.json", bookmarks::key_of(&asked.url));
    let said = |kind: &'static str| {
        let kept = Fetcher::new(&app.journal, &app.place.data, kind).ok()?.kept(&file)?;
        serde_json::from_slice::<Value>(&kept).ok()
    };
    let lets = [PAGES, crate::articled::KIND]
        .into_iter()
        .any(|kind| said(kind).is_some_and(|read| read["framed"] == true));
    if !(lets && fetching(&app).await?) {
        return Err(Error::not_found(format!(
            "{} is no page the factory found it may show in a frame here: open it in a browser tab",
            asked.url
        ))
        .into());
    }
    let headers = [
        (header::CONTENT_TYPE, "text/html; charset=utf-8"),
        (header::CONTENT_SECURITY_POLICY, kernel::sites::FRAMING_POLICY),
        (header::REFERRER_POLICY, "no-referrer"),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (header::CACHE_CONTROL, "private, no-cache"),
    ];
    Ok((headers, kernel::sites::framing(&asked.url)).into_response())
}

/// What a page fetched is kept as: what it says of itself, where it says anything.
fn made(url: &str) -> impl FnOnce(Got) -> Option<Vec<u8>> + Send + use<> {
    let url = url.to_string();
    move |got| {
        let read = bookmarks::read(&String::from_utf8_lossy(&got.bytes), &url);
        if read.title.is_none() && read.summary.is_none() && read.picture.is_none() {
            return None;
        }
        let kept = json!({
            "title": read.title,
            "summary": read.summary,
            "site": read.site,
            "picture": read.picture,
            "published": read.published,
            "framed": got.framed,
        });
        serde_json::to_vec(&kept).ok()
    }
}

/// Fetches what `url` says of itself and its picture, once each, said as `source` says (who may hear it).
async fn fetch(pages: &Fetcher, pictures: &Fetcher, url: &str, source: &Source) -> kernel::Result<()> {
    let key = bookmarks::key_of(url);
    let file = format!("{key}.json");
    let (address, from) = (url.to_string(), source.clone());
    let said = move |kept: bool| (if kept { KEPT } else { MISSING }, json!({ "url": address }), from);
    if !pages.once_made((&key, &file), url, (PAGE_MOST, Read::Head), made(url), said).await? {
        return Ok(());
    }
    let named = pages.kept(&file).and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
    let Some(at) = named.as_ref().and_then(|read| read["picture"].as_str()) else { return Ok(()) };
    let (address, from) = (url.to_string(), source.clone());
    let said = move |kept: bool| (if kept { PICTURED } else { UNPICTURED }, json!({ "url": address }), from);
    let fits = |got: Got| kernel::sites::kind_of(&got.bytes).starts_with("image/").then_some(got.bytes);
    pictures.once_made((&key, &key), at, (PICTURE_MOST, Read::Whole), fits, said).await?;
    Ok(())
}

/// Follows what is written ([`crate::fetched::WRITTEN`]: a page's revision kept, a library's document written), and
/// fetches each bookmark never asked, while the setting is on.
pub async fn follow(app: App) {
    let mut heard = app.journal.follow_every(app.journal.now(), crate::fetched::WRITTEN);
    let pages = topics::Topics::new(app.journal.clone(), app.studio.clone(), Some(app.engine.clone()));
    let Ok((fetched, pictures)) = fetchers(&app) else { return };
    while let Ok(event) = heard.next().await {
        if !fetching(&app).await.unwrap_or(false) {
            continue;
        }
        let Some((body, _, takes)) = crate::fetched::written(&app, &pages, &event).await else { continue };
        // Heard by whoever may read what it was first written in, as what was written was.
        let source = Source::actor("system").taking(takes.as_deref());
        // A mention and an embed are fetched as a bookmark is (card 1217).
        for url in bookmarks::fetched(&body) {
            let _ = fetch(&fetched, &pictures, &url, &source).await;
        }
    }
}
