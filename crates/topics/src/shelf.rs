//! A project's libraries as pages (card 734): each library a wiki, its
//! folders and documents the pages under it, in the one tree of pages.
//!
//! **Nothing is moved or kept twice.** A document stays the Markdown file
//! it is, where it is, known by where it is (`shop-docs:guides:install`),
//! and read and written as a library's record (`studio::documents`). What
//! it has of a page beyond its words (its summary, icon, cover and whether
//! it has a discussion) is what every library is given (`typed::documents::PAGE`),
//! kept beside its file. So the tree here is read from the files as they
//! are now, as the library is, and kept nowhere:
//!
//! - **The library** is a wiki, known by what its documents' ids begin
//!   with (`shop-docs`), a page of its project, called by the project's name
//!   and its own (`Shop Docs`): every project has a library called `docs`,
//!   and wherever one is named it is told from the others (card 787). Under
//!   its project a page may say its name alone, which is `library`.
//! - **A folder** is the page of what is in it (`shop-docs:guides`), unless
//!   a document beside it is called what it is (`guides.md`): that document
//!   is the page, and what is in the folder is under it, as the files
//!   pasted into a document are kept in the folder called what it is.
//! - **A document** is a page under its folder's page, or the library's.
//!
//! Among those beside one another, folders and documents stand in the order
//! of their names, as the library lists them. Where each stands is its
//! file's: a page of a library is not carried elsewhere in the tree (move
//! its file, and it is another document), and nothing of a wiki of pages is
//! carried into a library.
//!
//! Each is held to the reader as the library is: a library kept private
//! (`reads`) is no wiki of whoever may not read it, and a document in a
//! folder kept from them no page of theirs.

use std::collections::{BTreeMap, BTreeSet};

use kernel::{Error, Principal, Result};
use serde_json::{Map, Value, json};
use studio::documents::{file_of, folder, path_of};
use studio::{Collection, Record, Store};
use typed::documents::discussion_of;

use crate::Topics;

/// What a page of a library is: the wiki the library is, the page of one of its folders, or one of its documents.
pub(crate) enum Shelved {
    Library(Collection),
    /// A folder of it, by where it is in the library (`guides`).
    Folder(Collection, String),
    Document(Collection, Box<Record>),
}

impl Shelved {
    /// The library it is of.
    pub(crate) fn library(&self) -> &Collection {
        match self {
            Shelved::Library(library) | Shelved::Folder(library, _) | Shelved::Document(library, _) => {
                library
            }
        }
    }

    /// What it is called, where it is named with its library and project.
    fn title(&self) -> String {
        match self {
            Shelved::Library(library) => library.name.clone(),
            Shelved::Folder(_, dir) => dir.rsplit('/').next().unwrap_or(dir).to_string(),
            Shelved::Document(_, record) => title_of(record),
        }
    }

    /// The folder of the library the pages under it are in: the library's own (`""`), the folder's, or the one
    /// called what the document is beside it.
    pub(crate) fn holds_in(&self) -> String {
        match self {
            Shelved::Library(_) => String::new(),
            Shelved::Folder(_, dir) => dir.clone(),
            Shelved::Document(library, record) => {
                path_of(library, &record.id).map(|path| without_ending(&path).to_string()).unwrap_or_default()
            }
        }
    }

    /// Why what is asked of a page of a wiki is not done to it, said of it by what is asked (`doing`).
    pub(crate) fn refused(&self, doing: &str) -> Error {
        let library = self.library();
        let what = match self {
            Shelved::Library(_) => {
                format!("a project's library, `{}`'s, the page of its documents", library.project)
            }
            Shelved::Folder(..) => format!("a folder of `{}`'s library `{}`", library.project, library.name),
            Shelved::Document(..) => {
                format!("a document of `{}`'s library `{}`", library.project, library.name)
            }
        };
        Error::invalid(format!(
            "`{}` is {what}, and is not {doing}: {}",
            self.title(),
            match self {
                Shelved::Document(..) => "a document is where its file is, and is written as its file",
                _ =>
                    "it is where its folder is, holds what its folder holds, and what is done so is done to one of those",
            }
        ))
    }
}

/// What a library is called under its project: its name, with a capital and spaces where it has dashes.
fn called(name: &str) -> String {
    let spaced = name.replace(['-', '_'], " ");
    let mut letters = spaced.chars();
    letters.next().map(|first| first.to_uppercase().chain(letters).collect()).unwrap_or_default()
}

/// What projects are called, by their ids: what their libraries are called by.
struct Names(BTreeMap<String, String>);

impl Names {
    /// What a library is called as a page: its project's name and its own (`Shop Docs`).
    fn of(&self, library: &Collection) -> String {
        let project = self.0.get(&library.project).unwrap_or(&library.project);
        format!("{project} {}", called(&library.name))
    }
}

fn title_of(record: &Record) -> String {
    record.data.get("title").and_then(Value::as_str).unwrap_or(&record.id).to_string()
}

fn without_ending(path: &str) -> &str {
    path.strip_suffix(studio::documents::ENDING).unwrap_or(path)
}

/// What a library's pages are known by: what its documents' ids begin with.
pub(crate) fn wiki_of(library: &Collection) -> String {
    format!("{}-{}", library.project, library.name)
}

/// The page a folder of a library (`a/b`) is known by, which a document called what it is is known by too.
fn page_at(library: &Collection, dir: &str) -> String {
    match dir {
        "" => wiki_of(library),
        dir => format!("{}:{}", wiki_of(library), dir.replace('/', ":")),
    }
}

/// The folder a document or a folder of a library is in (`a/b.md` is in `a`).
fn up(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(dir, _)| dir)
}

impl Topics {
    /// A page that is read, written and talked on as a page: a page of a wiki, or a document of a library (card 735),
    /// by its id or a wiki's page by its title. A library and a folder of one are refused: what is done so is done to
    /// their documents.
    pub async fn page(&self, named: &str, by: &Principal) -> Result<Record> {
        match self.shelved(named, by).await? {
            Some(Shelved::Document(_, record)) => Ok(*record),
            Some(other) => Err(other.refused("followed, answered, written in or given visuals")),
            None => self.find(named, by).await,
        }
    }

    /// The libraries `by` may read, of every project there is: none where they may read no records, and none of a
    /// project in the Trash, whose tables are kept while its folder, and so its documents, cannot be read.
    pub(crate) async fn libraries(&self, by: &Principal) -> Result<Vec<Collection>> {
        if !by.can("records:read") {
            return Ok(Vec::new());
        }
        let all = self.studio.collections.list(None).await?;
        let there = |one: &Collection| self.studio.projects.dir_of(&one.project).is_some();
        Ok(all
            .into_iter()
            .filter(|one| one.store == Store::Documents && there(one) && one.may_read(by).is_ok())
            .collect())
    }

    /// What the projects are called, for whoever may read them: for anybody else each is called by its id, which its
    /// libraries' pages begin with.
    async fn names(&self, by: &Principal) -> Result<Names> {
        if !by.can("projects:read") {
            return Ok(Names(BTreeMap::new()));
        }
        let all = self.studio.projects.list().await?;
        Ok(Names(all.into_iter().map(|project| (project.id, project.name)).collect()))
    }

    /// The page of a library `named` names, by its id, where it names one `by` may read: nothing where it names
    /// none, which is then a page of a wiki or nothing.
    pub(crate) async fn shelved(&self, named: &str, by: &Principal) -> Result<Option<Shelved>> {
        if named.starts_with(&format!("{}-", crate::FACTORY)) {
            return Ok(None);
        }
        // A library by its project's id, as a page links one (`library:shop`, `library:shop/guides`; card 1474).
        if let Some(link) = kernel::topics::libraries::library_link(named) {
            let of: Vec<Collection> =
                self.libraries(by).await?.into_iter().filter(|one| one.project == link.project).collect();
            let names: Vec<&str> = of.iter().map(|one| one.name.as_str()).collect();
            let name = link.name.as_deref().or_else(|| kernel::topics::libraries::chosen(&names));
            return Ok(name
                .and_then(|name| of.iter().find(|one| one.name == name))
                .cloned()
                .map(Shelved::Library));
        }
        let (wiki, place) = named.split_once(':').unwrap_or((named, ""));
        for library in self.libraries(by).await? {
            if wiki_of(&library) != wiki {
                continue;
            }
            if place.is_empty() {
                return Ok(Some(Shelved::Library(library)));
            }
            let Some(path) = path_of(&library, named) else { return Ok(None) };
            let dir = without_ending(&path).to_string();
            if self.kept_from(&library, &path, by) {
                return Ok(None);
            }
            if let Ok((_, record)) = self.studio.collections.record(named).await {
                return Ok(Some(Shelved::Document(library, Box::new(record))));
            }
            let documents = self.studio.collections.records(&library).await?;
            let holds = documents.iter().filter_map(|one| path_of(&library, &one.id));
            if holds.into_iter().any(|path| path.starts_with(&format!("{dir}/"))) {
                return Ok(Some(Shelved::Folder(library, dir)));
            }
            return Ok(None);
        }
        Ok(None)
    }

    /// Whether the document at `path` of `library` is in a folder kept from `by`.
    fn kept_from(&self, library: &Collection, path: &str, by: &Principal) -> bool {
        self.studio.projects.is_kept_from(&library.project, &file_of(library, path), by)
    }

    /// A library as the wiki it is, as the pages list it.
    pub(crate) async fn library_page(&self, library: &Collection, by: &Principal) -> Result<Value> {
        Ok(library_shown(library, &self.names(by).await?, LAST))
    }

    /// Every page of every library `by` may read, as pages are listed, each with how many replies it has: the
    /// library's own, its folders' and its documents', with no document's words.
    pub(crate) async fn shelf(&self, by: &Principal) -> Result<Vec<Value>> {
        let mut pages = Vec::new();
        let names = self.names(by).await?;
        for (nth, library) in self.libraries(by).await?.into_iter().enumerate() {
            let documents = self.studio.collections.records(&library).await?;
            let replies = self.studio.records.commented(&library.project, &library.name, by).await?;
            // After every wiki of pages there is, in the order the libraries are listed.
            pages.push(library_shown(&library, &names, LAST + nth as f64));
            let mut shelved: Vec<(String, Value)> = Vec::new();
            let mut dirs = BTreeSet::new();
            for record in documents {
                let Some(path) = path_of(&library, &record.id) else { continue };
                if self.kept_from(&library, &path, by) {
                    continue;
                }
                let mut dir = up(&path);
                while !dir.is_empty() && dirs.insert(dir.to_string()) {
                    dir = up(dir);
                }
                let mut page = shown(&library, &record, false);
                page["replies"] = json!(replies.get(&record.id).copied().unwrap_or(0));
                shelved.push((without_ending(&path).to_string(), page));
            }
            let named: BTreeSet<String> = shelved.iter().map(|(place, _)| place.clone()).collect();
            for dir in dirs.iter().filter(|dir| !named.contains(*dir)) {
                shelved.push((dir.clone(), folder_shown(&library, dir)));
            }
            shelved.sort_by(|(a, _), (b, _)| a.to_lowercase().cmp(&b.to_lowercase()).then(a.cmp(b)));
            for (at, (_, mut page)) in shelved.into_iter().enumerate() {
                page["position"] = json!(at as f64 + 1.0);
                pages.push(page);
            }
        }
        Ok(pages)
    }

    /// A page of a library whole, as a page of a wiki is read: it, what was said on it (a document's), where it is
    /// in its library (`path`, from the library down) and the pages directly under it.
    pub(crate) async fn read_shelved(&self, shelved: Shelved, by: &Principal) -> Result<Value> {
        let library = shelved.library().clone();
        let (page, replies) = match &shelved {
            Shelved::Library(_) => (library_shown(&library, &self.names(by).await?, LAST), Vec::new()),
            Shelved::Folder(_, dir) => (folder_shown(&library, dir), Vec::new()),
            Shelved::Document(_, record) => {
                (shown(&library, record, true), self.document_replies(record).await?)
            }
        };
        let id = page["id"].as_str().unwrap_or_default().to_string();
        let all = self.shelf_of(&library, by).await?;
        let title = |id: &str| all.get(id).map_or_else(|| json!(id), |page| page["data"]["title"].clone());
        let mut path = Vec::new();
        let mut above = page["data"]["parent"].as_str().map(str::to_string);
        while let Some(at) = above {
            path.insert(0, json!({ "id": at, "title": title(&at) }));
            above = all.get(&at).and_then(|page| page["data"]["parent"].as_str()).map(str::to_string);
        }
        let mut under: Vec<&Value> = all.values().filter(|one| one["data"]["parent"] == json!(id)).collect();
        under.sort_by(|a, b| {
            a["position"].as_f64().partial_cmp(&b["position"].as_f64()).unwrap_or(std::cmp::Ordering::Equal)
        });
        let under: Vec<Value> = under
            .iter()
            .map(|one| json!({ "id": one["id"], "title": one["data"]["title"], "status": null }))
            .collect();
        Ok(json!({ "page": page, "replies": replies, "path": path, "pages": under }))
    }

    /// The pages of one library, by their ids.
    async fn shelf_of(&self, library: &Collection, by: &Principal) -> Result<BTreeMap<String, Value>> {
        let all = self.shelf(by).await?;
        let wiki = wiki_of(library);
        Ok(all
            .into_iter()
            .filter(|page| {
                page["data"]["library"] == json!(library.name)
                    && page["data"]["project"] == json!(library.project)
            })
            .map(|page| (page["id"].as_str().unwrap_or(&wiki).to_string(), page))
            .collect())
    }

    /// Makes a document called `title`, saying `body`, under a page of a library: a file named by its title in the
    /// folder the page holds its pages in (the next free name where that is taken), with its discussion on where
    /// `discussion` says so. What it comes to, as a page.
    pub(crate) async fn make_shelved(
        &self,
        (title, body): (&str, &str),
        under: Shelved,
        (status, discussion): (Option<&str>, bool),
        more: Map<String, Value>,
        by: &Principal,
    ) -> Result<Value> {
        by.require("records:write")?;
        let library = under.library().clone();
        if status.is_some() {
            return Err(Error::invalid(format!(
                "a document of a library has no status: `{}` is made with a discussion where it is asked for, and \
                 without a question to be answered",
                title
            )));
        }
        let title = kernel::topics::titled(title).map_err(Error::invalid)?;
        let dir = under.holds_in();
        if !dir.is_empty() && library.field("path").is_none() {
            return Err(Error::invalid(format!(
                "`{}`'s library `{}` keeps no `path` of its documents, so a document of it is where its title names \
                 it, at its top: make it under `{}`",
                library.project,
                library.name,
                wiki_of(&library)
            )));
        }
        let named = match kernel::text::slug(&title) {
            named if named.is_empty() => "untitled".to_string(),
            named => named,
        };
        let existing: BTreeSet<String> = self
            .studio
            .collections
            .records(&library)
            .await?
            .iter()
            .filter_map(|record| path_of(&library, &record.id))
            .collect();
        let at = |name: &str| if dir.is_empty() { name.to_string() } else { format!("{dir}/{name}") };
        let free = (1..1000)
            .map(|nth| if nth == 1 { at(&named) } else { at(&format!("{named}-{nth}")) })
            .find(|path| !existing.contains(&format!("{path}{}", studio::documents::ENDING)))
            .ok_or_else(|| Error::conflict(format!("there are too many documents called `{named}` there")))?;
        let mut data = more;
        data.insert("title".into(), json!(title));
        data.insert("body".into(), json!(body));
        if library.field("path").is_some() {
            data.insert("path".into(), json!(free));
        }
        if discussion {
            data.insert(kernel::topics::DISCUSSION.into(), json!(true));
        }
        let record = self.studio.records.add(&library.project, &library.name, data, by, None).await?;
        let (_, record) = self.studio.collections.record(&record.id).await?;
        Ok(shown(&library, &record, true))
    }
}

/// Where a library's wiki stands among the wikis: after every wiki of pages, whose places are counted from one.
const LAST: f64 = 1.0e12;

/// A library as the wiki it is.
fn library_shown(library: &Collection, names: &Names, position: f64) -> Value {
    json!({
        "id": wiki_of(library),
        "number": 0,
        "position": position,
        "data": {
            "title": names.of(library), "kind": "library", "library": library.name, "project": library.project,
            "workspace": null, "parent": null, "status": null, "discussion": false, "file": folder(library),
        },
        "created": library.created,
        "created_by": "system",
        "updated": library.updated,
        "replies": 0,
    })
}

/// A folder of a library (`a/b`) as the page of what is in it.
fn folder_shown(library: &Collection, dir: &str) -> Value {
    json!({
        "id": page_at(library, dir),
        "number": 0,
        "position": 0.0,
        "data": {
            "title": dir.rsplit('/').next().unwrap_or(dir), "kind": "folder", "library": library.name,
            "project": library.project, "workspace": null, "parent": page_at(library, up(dir)), "status": null,
            "discussion": false, "file": file_of(library, dir),
        },
        "created": library.created,
        "created_by": "system",
        "updated": library.updated,
        "replies": 0,
    })
}

/// A document as a page: its record, and where it is (its library, the page it is under, its file in the
/// project), whether it has a discussion, and its words only where `whole` says so.
pub(crate) fn shown(library: &Collection, record: &Record, whole: bool) -> Value {
    let mut data = record.data.clone();
    if !whole {
        data.remove("body");
    }
    let path = path_of(library, &record.id).unwrap_or_default();
    let discussion = discussion_of(&data);
    // How it stands is its discussion's, as a page's is: none while that is off (`kernel::topics::status_of`).
    let mut held = data.clone();
    held.insert(kernel::topics::DISCUSSION.into(), json!(discussion));
    let status = kernel::topics::status_of(&held);
    // Its visuals as they are, each kept as JSON as a record keeps a list's items, handed out as a page's are.
    if let Some(held) = data.get(kernel::topics::visual::VISUALS).cloned() {
        data.insert(
            kernel::topics::visual::VISUALS.into(),
            json!(kernel::topics::visual::visuals_of(Some(&held))),
        );
    }
    for (key, value) in [
        ("status", json!(status)),
        ("kind", json!("document")),
        ("library", json!(library.name)),
        ("project", json!(library.project)),
        ("workspace", Value::Null),
        ("parent", json!(page_at(library, up(without_ending(&path))))),
        (kernel::topics::DISCUSSION, json!(discussion)),
        ("file", json!(file_of(library, &path))),
    ] {
        data.insert(key.to_string(), value);
    }
    json!({
        "id": record.id,
        "number": 0,
        "position": 0.0,
        "data": data,
        "created": record.created,
        "created_by": record.created_by,
        "updated": record.updated,
    })
}

impl Topics {
    /// The documents of every library `by` may read that link to the page `to`: by its id
    /// (`[words](topic:<id>)`), or, where `to` is a document of the same library (`document`: it and where it is in
    /// it), by where it is (`usage.md`, `../overview.md`). Each as a page that links is said, under its library.
    pub(crate) async fn documents_linking(
        &self,
        to: &str,
        document: Option<&(Collection, String)>,
        by: &Principal,
    ) -> Result<Vec<Value>> {
        let mut linking = Vec::new();
        let names = self.names(by).await?;
        for library in self.libraries(by).await? {
            let same =
                document.filter(|(of, _)| wiki_of(of) == wiki_of(&library)).map(|(_, path)| path.as_str());
            for (id, _, cells) in self.studio.collections.cells(&library, &["title", "body"]).await? {
                let Some(place) = path_of(&library, &id).filter(|_| id != to) else { continue };
                if self.kept_from(&library, &place, by) {
                    continue;
                }
                let body = cells.get("body").and_then(Value::as_str).unwrap_or_default();
                let links =
                    studio::pages::links(body).into_iter().any(|dest| match kernel::topics::link_of(&dest) {
                        Some(link) => link.topic == to,
                        None => same.is_some() && kernel::graph::led_to(&place, &dest).as_deref() == same,
                    });
                if links {
                    let title = cells.get("title").cloned().unwrap_or(Value::Null);
                    let wiki = json!({ "id": wiki_of(&library), "title": names.of(&library) });
                    linking.push(json!({ "id": id, "title": title, "wiki": wiki, "series": null }));
                }
            }
        }
        Ok(linking)
    }
}
