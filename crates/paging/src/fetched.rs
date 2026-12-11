//! What the factory fetches of the web for itself, once, and keeps: a site's icon (`routes::iconed`, card 963), and
//! what a bookmark or a link read into the drawer shows (cards 967 and 966), each on a setting of the factory that
//! says it does so. One thing fetched is one key of a kind (`kind`, the folder it is kept in and the small state's
//! namespace it is remembered in): asked once, whether it answered or not, and never again; what it gave kept as a
//! file of the data folder and handed to pages from there. Nothing here fetches as a page is viewed: whoever calls
//! [`Fetcher::once`] does so as something is written ([`WRITTEN`]: a page of a wiki or a document of a library, by
//! whoever writes it).
//!
//! A key is asked by one fetch at a time: what follows a page written and a person's asking for a bookmark they chose
//! (`bookmarked`) may ask for the same at once, and the second waits for the first and asks nothing ([`HELD`]).
//!
//! Over https as over http: the certificates are the system's (the platform verifier), the cryptography `ring`'s,
//! installed as the process's provider where every client is built (`link::tls`).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::Duration;

use journal::Journal;
use kernel::{Error, Event, Principal, Result, Source};
use serde_json::{Value, json};
use studio::Store;

use crate::App;

/// How long a site is given to answer, and how many times it may send the asker on.
const GIVEN: Duration = Duration::from_secs(5);
const ON: usize = 3;

/// The key each fetch under way holds, by its kind and its folder (a test's factories are many in one process): one at a
/// time, so that a key is asked once however many ask for it together.
static HELD: LazyLock<Mutex<HashMap<String, Arc<tokio::sync::Mutex<()>>>>> = LazyLock::new(Mutex::default);

/// Fetches of one kind: their client, where what they gave is kept, and where they are remembered.
#[derive(Clone)]
pub struct Fetcher {
    client: reqwest::Client,
    journal: Journal,
    folder: PathBuf,
    kind: &'static str,
}

impl Fetcher {
    /// Fetches of `kind`, kept under the data folder `data`.
    pub fn new(journal: &Journal, data: &Path, kind: &'static str) -> Result<Fetcher> {
        let client = link::tls::builder()
            .timeout(GIVEN)
            .redirect(reqwest::redirect::Policy::limited(ON))
            .user_agent(brand::DISPLAY)
            .build()
            .map_err(|err| {
                Error::internal(format!("the factory could not make what it fetches with: {err}"))
            })?;
        Ok(Fetcher { client, journal: journal.clone(), folder: data.join(kind), kind })
    }

    /// Whether `key` was asked already, and what it gave: `Some(true)` kept, `Some(false)` nothing to keep.
    pub async fn tried(&self, key: &str) -> Result<Option<bool>> {
        Ok(self.journal.kv_get(self.kind, key).await?.and_then(|value| value.as_bool()))
    }

    /// What `key` gave, as it was kept; nothing where it gave nothing or was never asked.
    pub fn kept(&self, file: &str) -> Option<Vec<u8>> {
        std::fs::read(self.folder.join(file)).ok()
    }

    /// Asks `url` for `key` where it was never asked, keeps what it gave as `file` where it is at most `most` bytes
    /// and `fits`, and remembers it was asked, with what `said` says of it (`said(kept)`: a topic and its data) in
    /// the same write. Answers whether something is kept for `key` now. Asked before, it asks nothing.
    pub async fn once(
        &self,
        (key, file): (&str, &str),
        url: &str,
        (most, fits): (usize, fn(&[u8]) -> bool),
        said: impl FnOnce(bool) -> (&'static str, Value) + Send + 'static,
    ) -> Result<bool> {
        let made = move |got: Got| fits(&got.bytes).then_some(got.bytes);
        let said = move |kept: bool| {
            let (topic, data) = said(kept);
            (topic, data, Source::actor("system"))
        };
        self.once_made((key, file), url, (most, Read::Whole), made, said).await
    }

    /// The same, keeping what `make` makes of what it gave (a page's head read for what it says of itself, kept as
    /// that), nothing where it makes nothing; read whole or only its first `most` bytes as `read` says; and said as
    /// what `said` says it is from, which says who may hear it (what the page it was written in takes).
    pub async fn once_made(
        &self,
        (key, file): (&str, &str),
        url: &str,
        (most, read): (usize, Read),
        make: impl FnOnce(Got) -> Option<Vec<u8>> + Send,
        said: impl FnOnce(bool) -> (&'static str, Value, Source) + Send + 'static,
    ) -> Result<bool> {
        if let Some(kept) = self.tried(key).await? {
            return Ok(kept);
        }
        let held = format!("{}\n{key}", self.folder.display());
        let turn = HELD
            .lock()
            .map_err(|_| Error::internal("a fetch let go of its key"))?
            .entry(held.clone())
            .or_default()
            .clone();
        let _turn = turn.lock().await;
        let asked = self.once_held((key, file), url, (most, read), make, said).await;
        if let Ok(mut all) = HELD.lock()
            && Arc::strong_count(&turn) <= 2
        {
            all.remove(&held);
        }
        asked
    }

    /// The same, with the key held: asked again where another asked it meanwhile.
    async fn once_held(
        &self,
        (key, file): (&str, &str),
        url: &str,
        (most, read): (usize, Read),
        make: impl FnOnce(Got) -> Option<Vec<u8>> + Send,
        said: impl FnOnce(bool) -> (&'static str, Value, Source) + Send + 'static,
    ) -> Result<bool> {
        if let Some(kept) = self.tried(key).await? {
            return Ok(kept);
        }
        let got = self.fetch(url, most, read).await.and_then(make);
        let kept = match got {
            Some(bytes) => std::fs::create_dir_all(&self.folder)
                .and_then(|()| std::fs::write(self.folder.join(file), bytes))
                .is_ok(),
            None => false,
        };
        let (topic, data, source) = said(kept);
        let (kind, key) = (self.kind, key.to_string());
        self.journal
            .write(move |writing| {
                writing.keep(kind, &key, &json!(kept))?;
                writing.say(topic, source, data)
            })
            .await?;
        Ok(kept)
    }

    /// What `url` answers, where it answers well: with no more than `most` bytes, or its first `most` where only its
    /// head is wanted; and whether it lets itself be framed, by what it answered with.
    async fn fetch(&self, url: &str, most: usize, read: Read) -> Option<Got> {
        let answer = self.client.get(url).send().await.ok()?;
        let said = |name| -> Vec<&str> {
            answer.headers().get_all(name).iter().filter_map(|value| value.to_str().ok()).collect()
        };
        let framed = kernel::sites::framed(
            &said(reqwest::header::X_FRAME_OPTIONS),
            &said(reqwest::header::CONTENT_SECURITY_POLICY),
        );
        let whole = read == Read::Whole;
        if !answer.status().is_success()
            || (whole && answer.content_length().is_some_and(|length| length as usize > most))
        {
            return None;
        }
        // Read a piece at a time, so that a site saying nothing of its length is not read past what may be kept.
        let mut answer = answer;
        let mut bytes = Vec::new();
        while let Some(piece) = answer.chunk().await.ok()? {
            bytes.extend_from_slice(&piece);
            if bytes.len() > most {
                if whole {
                    return None;
                }
                bytes.truncate(most);
                break;
            }
        }
        (!bytes.is_empty()).then_some(Got { bytes, framed })
    }
}

/// What a site answered: its bytes, and whether its page lets itself be shown in a frame of another site's.
pub struct Got {
    pub bytes: Vec<u8>,
    pub framed: bool,
}

/// What fetching follows: a page of a wiki written (its revision kept), and a file of a project written, which is how
/// a library's document is written by whoever writes it: a person in the client, a blueprint through the runner's
/// file action, an agent, or a program whose writing a look over the folder finds. Nothing is viewed by either.
pub const WRITTEN: &str = "topic.revised,project.file.changed";

/// What `event` says was written ([`WRITTEN`]): the body and summary of a page of a wiki, or the text of a document of
/// a library; and what it takes to read it, which is who is told what was fetched for it. Nothing for anything else.
pub async fn written(
    app: &App,
    pages: &topics::Topics,
    event: &Event,
) -> Option<(String, String, Option<String>)> {
    let takes = event.source.takes.clone();
    if event.topic != "project.file.changed" {
        let page = pages.find(event.data["record"].as_str()?, &Principal::system()).await.ok()?;
        let field = |name: &str| page.data.get(name).and_then(Value::as_str).unwrap_or_default().to_string();
        return Some((field("body"), field("summary"), takes));
    }
    let (project, path) = (event.data["project"].as_str()?, event.data["path"].as_str()?);
    if event.data["change"] == "removed" || !path.ends_with(studio::documents::ENDING) {
        return None;
    }
    let libraries = app.studio.collections.list(Some(project)).await.ok()?;
    let shelved = libraries.iter().filter(|library| library.store == Store::Documents).any(|library| {
        let folder = studio::documents::folder(library);
        folder.is_empty() || path.strip_prefix(folder).is_some_and(|rest| rest.starts_with('/'))
    });
    let text = if shelved { app.studio.projects.read(project, path).await.ok()? } else { return None };
    Some((text, String::new(), takes))
}

/// How much of what is fetched is read: all of it, refused where it is more than may be kept; or its head alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Read {
    Whole,
    Head,
}
