//! Which pages link to a page: read from what the pages say, as they are
//! asked for, and kept nowhere.
//!
//! A link is the page's id in a Markdown link (`[words](topic:@-topics-49)`,
//! `kernel::topics::linked`), so it is found in the bodies and summaries
//! of the other pages as they are now: a link written, changed or taken
//! out is in the next reading with nothing kept to follow it, and a page
//! renamed or moved is linked to all the same. The bodies are read in one
//! query of two cells a row: two thousand pages of 4 KB each are read and
//! looked through in about 25 ms, about what listing them takes, so
//! nothing is kept for it and no table step is added.
//!
//! Each says whether it links only through a series box, and which (by
//! the box's title): every page of a series carries the same box, and the
//! client gathers those apart from the pages that link from what they say.
//!
//! Every page is read by whoever may read records, so whoever may read the
//! page asked of may be told the title of each that links to it. Where a
//! page comes to be kept from somebody, it is left out here as well.

use kernel::topics::{Linking, Tree, held, linking_of, title_key};
use kernel::{Principal, Result};
use serde_json::{Value, json};

use crate::{FACTORY, Topics};
use kernel::topics::TOPICS;

/// The cells of a page a link is looked for in.
const SAYS: &[&str] = &["body", "summary"];

impl Topics {
    /// The pages that link to the page `named` names, each its id, its
    /// title, the wiki it is in (its id and title; nothing for a wiki) and,
    /// where it links only through a series box, that box's title
    /// (`series`; nothing where it links from anywhere else), by their
    /// titles, whatever their capitals. A page's links to itself are not
    /// counted.
    ///
    /// A document of a library is linked to as a page is, and links as one does (`[words](topic:<id>)`), and to
    /// another of its library by where that is (`usage.md`): those that link are among them, under their library.
    pub async fn linked(&self, named: &str, by: &Principal) -> Result<Vec<Value>> {
        let (id, document) = match self.shelved(named, by).await? {
            Some(crate::shelf::Shelved::Document(library, record)) => {
                let path = studio::documents::path_of(&library, &record.id);
                (record.id, path.map(|path| (library, path)))
            }
            Some(_) => return Ok(Vec::new()),
            None => (self.find(named, by).await?.id, None),
        };
        let mut linked = self.documents_linking(&id, document.as_ref(), by).await?;
        if let Ok(table) = self.studio.collections.get(FACTORY, TOPICS).await {
            linked.extend(self.pages_linking(&table, &id).await?);
        }
        linked.sort_by_cached_key(|page| title_key(page["title"].as_str().unwrap_or_default()));
        Ok(linked)
    }

    /// The pages of wikis that link to the page `id`.
    async fn pages_linking(&self, table: &studio::Collection, id: &str) -> Result<Vec<Value>> {
        let says = self.studio.collections.cells(table, SAYS).await?;
        let (pages, lines) = self.pages(table).await?;
        let tree = Tree::read(&lines);
        // A page's block in the body of the page it is under (card 905, B1) is where it stands, not a link to it.
        let above = tree.above(id);
        let linking: Vec<(&str, Linking)> = says
            .iter()
            .filter(|(other, _, _)| other != id)
            // A branch says what its page says, and is no page that links (card 1221, P7).
            .filter(|(other, _, _)| {
                !pages.iter().any(|page| page.id == *other && page.text(kernel::topics::branch::OF).is_some())
            })
            .map(|(other, _, cells)| {
                let how = SAYS
                    .iter()
                    .filter_map(|field| cells.get(*field).and_then(Value::as_str).map(|text| (*field, text)))
                    .map(|(field, text)| match field == "body" && above == Some(other.as_str()) {
                        true => linking_of(&held::without(text, id, &|page: &str| page == id), id),
                        false => linking_of(text, id),
                    })
                    .fold(Linking::default(), Linking::and);
                (other.as_str(), how)
            })
            .filter(|(_, how)| how.elsewhere || how.series.is_some())
            .collect();
        if linking.is_empty() {
            return Ok(Vec::new());
        }
        let title = |id: &str| {
            pages.iter().find(|page| page.id == id).map(crate::tree::Page::title).unwrap_or_default()
        };
        let linked: Vec<Value> = linking
            .into_iter()
            .map(|(id, how)| {
                let path = tree.path(id);
                let wiki = path
                    .first()
                    .filter(|wiki| **wiki != id)
                    .map(|wiki| json!({ "id": wiki, "title": title(wiki) }));
                json!({ "id": id, "title": title(id), "wiki": wiki, "series": how.series_only() })
            })
            .collect();
        Ok(linked)
    }
}
