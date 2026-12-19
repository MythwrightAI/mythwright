//! The files of projects as a source: each text file of a project's
//! folder (and its own blueprints where the factory keeps them) found as
//! a file, and a Markdown file of a library found as the document it is,
//! called by its heading. Read by whoever may read the project's files,
//! and of those a table keeps private, by whoever that table lets.

use std::collections::HashMap;
use std::sync::Arc;

use kernel::{Event, Principal};
use serde_json::json;

use crate::index::{Entry, Gone};
use crate::rows::Library;
use crate::sources::{Changes, Pending, Source, text};
use crate::{Asked, Hit, Kept};

/// Files larger than this are not indexed.
const MAX_INDEXED_BYTES: u64 = 512 * 1024;
const TEXT_EXTENSIONS: &[&str] = &[
    "md", "txt", "rs", "toml", "json", "yaml", "yml", "ts", "tsx", "js", "jsx", "mjs", "css", "html", "py",
    "go", "sh", "sql", "c", "h", "cpp", "hpp", "java", "cs", "rb", "php", "swift", "kt", "tf", "proto",
    "graphql", "xml", "ini", "cfg",
];
const TEXT_NAMES: &[&str] = &["README", "LICENSE", "Makefile", "Dockerfile", "Justfile", "Procfile"];
const HEARS: &[&str] = &[
    "project.created",
    "project.removed",
    "project.rescanned",
    "project.file.changed",
    "collection.ensured",
    "collection.removed",
    "collection.restored",
    "collection.forgotten",
];

pub(crate) fn file_ref(project: &str, path: &str) -> String {
    format!("file:{project}/{path}")
}

fn is_text(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    if brand::is_text_path(name) {
        return true;
    }
    match name.rsplit_once('.') {
        Some((_, extension)) => TEXT_EXTENSIONS.contains(&extension.to_ascii_lowercase().as_str()),
        None => TEXT_NAMES.contains(&name),
    }
}

pub(crate) struct Files {
    pub(crate) kept: Arc<Kept>,
}

impl Files {
    /// Refresh only this project's part of the cache. Reading ahead into
    /// another project would hide the change when its own event arrives.
    async fn libraries_changed(&self, project: &str) -> bool {
        let Some(rows) = self.kept.rows() else { return false };
        let Ok(current) = rows.libraries(Some(project)).await else { return false };
        let mut libraries = self.kept.libraries.lock().expect("search lock");
        if libraries.iter().filter(|one| one.project == project).eq(&current) {
            return false;
        }
        libraries.retain(|one| one.project != project);
        libraries.extend(current);
        true
    }

    /// The library a file of a project is a document of, if any.
    fn library_of(&self, project: &str, path: &str) -> Option<Library> {
        self.kept.libraries.lock().expect("search lock").iter().find(|one| one.holds(project, path)).cloned()
    }

    /// What tells the index a file is to be read again: when it was last
    /// changed and how large it is, and whether it is a document, which
    /// changes as a folder comes to be a library or stops being one.
    fn stamp(&self, project: &str, path: &str, modified: i64, size: u64) -> String {
        match self.library_of(project, path) {
            Some(library) => format!("doc:{}:{}:{modified}:{size}", library.name, library.folder),
            None => format!("{modified}:{size}"),
        }
    }

    async fn of_project(&self, project: &str) -> Vec<Pending> {
        let Ok(stamps) = self.kept.studio.files(project).await else { return Vec::new() };
        stamps
            .into_iter()
            .filter(|(path, (_, size))| *size <= MAX_INDEXED_BYTES && is_text(path))
            .map(|(path, (modified, size))| Pending {
                reference: file_ref(project, &path),
                stamp: self.stamp(project, &path, modified, size),
                entry: None,
            })
            .collect()
    }
}

/// The project and path of a file's reference.
fn place(reference: &str) -> Option<(&str, &str)> {
    reference.strip_prefix("file:")?.split_once('/')
}

impl Source for Files {
    fn name(&self) -> &'static str {
        "files"
    }

    fn holds(&self, kind: &str) -> bool {
        matches!(kind, "file" | "document")
    }

    fn prefix(&self) -> &'static str {
        "file:"
    }

    fn hears(&self) -> &'static [&'static str] {
        HEARS
    }

    fn before_pass(&self) -> Asked<'_, ()> {
        Box::pin(async move {
            if let Some(rows) = self.kept.rows() {
                let libraries = rows.libraries(None).await?;
                *self.kept.libraries.lock().expect("search lock") = libraries;
            }
            Ok(())
        })
    }

    fn everything(&self) -> Asked<'_, Vec<Pending>> {
        Box::pin(async move {
            let mut all = Vec::new();
            for project in self.kept.studio.projects().await? {
                all.extend(self.of_project(&project).await);
            }
            Ok(all)
        })
    }

    fn load<'a>(&'a self, pending: &'a Pending) -> Asked<'a, Option<Entry>> {
        Box::pin(async move {
            let Some((project, path)) = place(&pending.reference) else { return Ok(None) };
            // Unreadable, binary or too large: simply not indexed.
            let Ok(body) = self.kept.studio.read(project, path).await else { return Ok(None) };
            let modified = pending.stamp.rsplit(':').nth(1).and_then(|ms| ms.parse().ok()).unwrap_or(0);
            if let Some(library) = self.library_of(project, path) {
                let mut entry = crate::rows::document_entry(&library, path, pending.stamp.clone(), body);
                entry.updated = modified;
                return Ok(Some(entry));
            }
            let extension = path.rsplit_once('.').map(|(_, extension)| extension.to_ascii_lowercase());
            Ok(Some(Entry {
                reference: pending.reference.clone(),
                stamp: pending.stamp.clone(),
                kind: "file".into(),
                project: Some(project.to_string()),
                title: path.to_string(),
                body,
                link: json!({ "path": path }),
                fields: crate::fts::fields([
                    ("path".into(), json!(path)),
                    ("extension".into(), json!(extension)),
                ]),
                updated: modified,
                ..Entry::default()
            }))
        })
    }

    fn heard<'a>(&'a self, event: &'a Event) -> Asked<'a, Changes> {
        Box::pin(async move {
            let (project, path) = (text(event, "project"), text(event, "path"));
            Ok(match event.topic.as_str() {
                "project.file.changed" => {
                    let reference = file_ref(&project, &path);
                    if text(event, "change") == "removed" {
                        return Ok(Changes::gone(vec![Gone::One(reference)]));
                    }
                    if !is_text(&path) {
                        return Ok(Changes::default());
                    }
                    // The same stamp a full pass would give it, so that pass
                    // finds it already current.
                    let Ok(entry) = self.kept.studio.stat(&project, &path).await else {
                        return Ok(Changes::default());
                    };
                    if entry.size > MAX_INDEXED_BYTES {
                        return Ok(Changes::gone(vec![Gone::One(reference)]));
                    }
                    let stamp = self.stamp(&project, &path, entry.modified, entry.size);
                    Changes::put(vec![Pending { reference, stamp, entry: None }])
                }
                "project.created" | "project.rescanned" => {
                    Changes { put: self.of_project(&project).await, against_kept: true, ..Changes::default() }
                }
                "project.removed" => Changes::gone(vec![Gone::Under(format!("file:{project}/"))]),
                // A folder may have come to be a library, or stopped being one:
                // its files are documents now, or files again.
                "collection.ensured"
                | "collection.removed"
                | "collection.restored"
                | "collection.forgotten" => {
                    if event.data["store"] != "documents" || !self.libraries_changed(&project).await {
                        return Ok(Changes::default());
                    }
                    Changes { put: self.of_project(&project).await, against_kept: true, ..Changes::default() }
                }
                _ => Changes::default(),
            })
        })
    }

    fn readable<'a>(&'a self, who: &'a Principal, hits: &'a [Hit]) -> Asked<'a, Vec<bool>> {
        Box::pin(async move {
            if !who.can("projects:read") {
                return Ok(vec![false; hits.len()]);
            }
            let mut asked: HashMap<(String, String), bool> = HashMap::new();
            let mut may = Vec::with_capacity(hits.len());
            for hit in hits {
                let path = hit.link.get("path").and_then(serde_json::Value::as_str).unwrap_or_default();
                let Some(project) = &hit.project else {
                    may.push(true);
                    continue;
                };
                let key = (project.clone(), path.to_string());
                let reads = match asked.get(&key) {
                    Some(reads) => *reads,
                    None => {
                        let reads = self.kept.studio.may_read_path(project, path, who).await;
                        asked.insert(key, reads);
                        reads
                    }
                };
                may.push(reads);
            }
            Ok(may)
        })
    }
}
