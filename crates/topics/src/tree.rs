//! Topics as wikis, pages in a tree: a page made under another, a page
//! moved, a page put with another owner with every page under it, and every
//! page brought under a page of its own owner.
//!
//! What the tree is read as and where a page lands are the kernel's
//! (`kernel::topics::tree`); what is done here is the reading and the one
//! write. **A page and the page above it are of one owner** (a project, or
//! a workspace), and **placing a page never changes whose it is** (card
//! 905): a page is made with the owner of the page it is made under, moved
//! only under a page of its own owner, and given another owner only as it
//! is put there on purpose ([`Topics::place`]), when it is cut loose from
//! the page above it; so that whatever reads a topic's place (whose an
//! event is, the panel's workspace) is right for a page with nothing walked.
//!
//! **One turn arranges the topics** (`ARRANGING`, a turn of the table's
//! records' own): two moves that each look fine alone can make a ring
//! together, which a turn by record cannot see. Within it each record that
//! is written is held by its own turn, as any change of a record is, so
//! that a change of what a page says made meanwhile is not written over
//! with what it held before the move.

use std::collections::BTreeMap;

use kernel::topics::libraries::{Held, LIBRARIES};
use kernel::topics::{Landing, Line, PARENT, Place, Refused, TOPICS, Tree};
use kernel::{Error, Principal, Result, Source};
use serde_json::{Map, Value, json};
use studio::collections::Say;
use studio::{Collection, Record};

use crate::{FACTORY, Topics, revised, said_place, shown};

/// The turn every change of the topics' tree takes, among the turns the
/// table's records are changed under.
pub(crate) const ARRANGING: &str = "the tree of the factory's topics";

/// The cells of a topic the tree is read from, and nothing of what it says.
const CELLS: &[&str] = &[
    "title",
    "status",
    kernel::topics::DISCUSSION,
    PARENT,
    "workspace",
    "project",
    kernel::topics::HOME,
    kernel::topics::UNPLACED,
    kernel::topics::branch::OF,
    kernel::topics::libraries::LIBRARIES,
];

/// A page as the tree reads it.
pub(crate) struct Page {
    pub id: String,
    pub position: f64,
    pub cells: Map<String, Value>,
}

impl Page {
    pub(crate) fn text(&self, field: &str) -> Option<String> {
        self.cells.get(field).and_then(Value::as_str).filter(|said| !said.is_empty()).map(str::to_string)
    }

    pub fn title(&self) -> String {
        self.text("title").unwrap_or_default()
    }

    fn place(&self) -> Option<Place> {
        Place::of(&self.cells)
    }
}

/// What a write of the tree changes of one page.
#[derive(Default)]
pub(crate) struct Change {
    pub parent: Option<Option<String>>,
    pub position: Option<f64>,
    pub place: Option<Place>,
    /// The projects' libraries it holds now (card 1474), and what is said of each that changed, one `topic.library.placed` each.
    pub libraries: Option<Vec<Held>>,
    pub said: Vec<Value>,
}

impl Topics {
    /// Every page, with what the tree is read from, and its lines, each
    /// with its owner as `topic.placed` says one.
    pub(crate) async fn pages(&self, table: &Collection) -> Result<(Vec<Page>, Vec<Line>)> {
        let cells = self.studio.collections.cells(table, CELLS).await?;
        let pages: Vec<Page> =
            cells.into_iter().map(|(id, position, cells)| Page { id, position, cells }).collect();
        let lines = pages
            .iter()
            .map(|page| Line {
                id: page.id.clone(),
                parent: page.text(PARENT),
                position: page.position,
                owner: page.place().as_ref().map(said_place),
                home: kernel::topics::branch::line_home(
                    page.text(kernel::topics::HOME),
                    page.text(kernel::topics::branch::OF).as_deref(),
                ),
            })
            .collect();
        Ok((pages, lines))
    }

    /// The table of topics, held to whoever asks being able to change it.
    async fn changed_by(&self, by: &Principal) -> Result<Collection> {
        by.require("records:write")?;
        let table = self.studio.collections.get(FACTORY, TOPICS).await.map_err(|_| {
            Error::not_found(format!(
                "this factory has no pages yet: `{} page make` makes the first",
                brand::CLI
            ))
        })?;
        table.may_change(by)?;
        Ok(table)
    }

    /// The table of topics, held to whoever asks being able to arrange it: reorder its pages, and move one under
    /// another, without changing what any says (card 905, B1b).
    pub(crate) async fn arranged_by(&self, by: &Principal) -> Result<Collection> {
        let table = self.studio.collections.get(FACTORY, TOPICS).await.map_err(|_| {
            Error::not_found(format!(
                "this factory has no pages yet: `{} page make` makes the first",
                brand::CLI
            ))
        })?;
        table.may_arrange(by)?;
        Ok(table)
    }

    /// Makes a page called `title`, with `body`, under the page `under`
    /// names: of that page's wiki's place, after every page there is. It
    /// has a discussion, and the `status` said, as [`Topics::make`] says.
    pub async fn make_under(
        &self,
        title: &str,
        body: &str,
        under: &str,
        made: (Option<&str>, bool),
        by: &Principal,
    ) -> Result<Value> {
        self.make_under_with(title, body, under, made, Map::new(), by).await
    }

    /// The same, with `more` of what a page holds (its icon) written as it is made.
    pub(crate) async fn make_under_with(
        &self,
        title: &str,
        body: &str,
        under: &str,
        (status, discussion): (Option<&str>, bool),
        more: Map<String, Value>,
        by: &Principal,
    ) -> Result<Value> {
        // Under a library's page it is a document of the library.
        if let Some(shelved) = self.shelved(under, by).await? {
            return self.make_shelved((title, body), shelved, (status, discussion), more, by).await;
        }
        let title = kernel::topics::titled(title).map_err(Error::invalid)?;
        let status = kernel::topics::made_status(status).map_err(Error::invalid)?;
        let table = self.changed_by(by).await?;
        let above = self.find(under, by).await?;
        no_part_above(&above)?;
        let _turn = self.studio.collections.changing(ARRANGING).await;
        let (_, above) = self.studio.collections.record(&above.id).await?;
        let place = Place::of(&above.data).ok_or_else(|| {
            Error::invalid(format!(
                "`{}` is nowhere yet, so nothing can be made under it: it is put somewhere first",
                studio::models::Topic::read(&above.data).title
            ))
        })?;
        let made = crate::make_in(
            self,
            &table,
            (title, body, status, discussion),
            (place, Some(&above.id)),
            more,
            by,
        )
        .await?;
        drop(_turn);
        self.placed_now(&table, [Some(above.id)]).await;
        Ok(made)
    }

    /// Moves the page `named` names under the page `under` names, or to the
    /// top, where it is a wiki of its own; before the page `before` names,
    /// or at the end of that level. Under a page of another owner it is
    /// refused: its owner changes only as it is put there (`place`). One
    /// write, said as `topic.moved`. A page that stays where it is writes
    /// nothing and says nothing.
    pub async fn move_to(
        &self,
        named: &str,
        under: Option<&str>,
        before: Option<&str>,
        by: &Principal,
    ) -> Result<Value> {
        // A library's document is moved as its file is (`carried`), and a library is placed among the pages
        // (`libraryheld`); nothing else of a library is carried, nor into one.
        match self.shelved(named, by).await? {
            Some(crate::shelf::Shelved::Document(library, record)) => {
                return self.move_shelved((library, *record), under, by).await;
            }
            Some(crate::shelf::Shelved::Library(library)) => {
                return self.move_library(&library, under, before, by).await;
            }
            _ => {}
        }
        for one in [Some(named), under].into_iter().flatten() {
            if let Some(shelved) = self.shelved(one, by).await? {
                return Err(shelved.refused("carried elsewhere in the tree, nor is anything carried into it"));
            }
        }
        // Arranging takes `records:arrange` alone, which `records:write` stands in for (card 905, B1b).
        let table = self.arranged_by(by).await?;
        let page = self.find(named, by).await?;
        not_moved_part(&page)?;
        let page = page.id;
        let under = match under {
            Some(under) => {
                let found = self.find(under, by).await?;
                no_part_above(&found)?;
                Some(found.id)
            }
            None => None,
        };
        // A page goes before a library placed where it goes as before any page there (card 1474).
        let before = match before {
            Some(before) => Some(self.before_said(before, by).await?),
            None => None,
        };
        let _turn = self.studio.collections.changing(ARRANGING).await;
        let (pages, mut lines) = self.pages(&table).await?;
        let held = crate::libraryheld::holders(&pages);
        crate::libraryheld::with_held(&mut lines, &held);
        let tree = Tree::read(&lines);
        let of = |id: &str| pages.iter().find(|page| page.id == id);
        let landed = kernel::topics::landing(&tree, &page, under.as_deref(), before.as_deref())
            .map_err(|refused| self.refused(refused, &pages, (&page, under.as_deref(), before.as_deref())))?;
        let Landing { stays, positions } = landed;
        if stays {
            return Ok(shown(&self.studio.collections.record(&page).await?.1));
        }
        let mut changes: BTreeMap<String, Change> = BTreeMap::new();
        crate::libraryheld::stand(&mut changes, &pages, &held, positions);
        changes.entry(page.clone()).or_default().parent = Some(under.clone());
        let left = of(&page).and_then(|one| one.text(PARENT));
        let was = of(&page).map(|one| json!({ "parent": one.text(PARENT), "position": one.position }));
        let written =
            self.write(&table, changes, vec![(page.clone(), was.unwrap_or(Value::Null))], by).await?;
        if !written.iter().any(|record| record.id == page) {
            return Err(crate::none(named));
        }
        drop(_turn);
        self.placed_now(&table, [left, under]).await;
        Ok(shown(&self.studio.collections.record(&page).await?.1))
    }

    /// Puts the page `named` names, with every page under it, with another
    /// owner: in a workspace of its own or in a project, said outright. A
    /// page under another is cut loose from it, and stands at the end of the
    /// pages, a wiki of its new owner; a wiki keeps where it stands. Asked
    /// for its own owner, a wiki stays where it is, and a page under another
    /// is refused, since `move_to` the top is that door. One write, said as
    /// `topic.placed` of each page whose owner changed and, for one cut
    /// loose, `topic.moved` with where it was.
    pub async fn place(
        &self,
        named: &str,
        (workspace, project): (Option<&str>, Option<&str>),
        by: &Principal,
    ) -> Result<Value> {
        if let Some(shelved) = self.shelved(named, by).await? {
            return Err(shelved.refused("put in another place: it is its project's"));
        }
        let table = self.changed_by(by).await?;
        let found = self.find(named, by).await?;
        not_moved_part(&found)?;
        let cli = brand::CLI;
        if workspace.is_none_or(str::is_empty) && project.is_none_or(str::is_empty) {
            // Never the usual workspace by default: a page is given another owner only where one is said.
            return Err(Error::invalid(format!(
                "Say where `{title}` is to go: `{cli} page move {named} --project P` or `--workspace W` gives it to \
                 another, and `{cli} page move {named} --top` makes it a wiki of its own where it is.",
                title = studio::models::Topic::read(&found.data).title
            )));
        }
        let to = self.place_said(workspace, project, by).await?;
        let page = found.id;
        let _turn = self.studio.collections.changing(ARRANGING).await;
        let (pages, lines) = self.pages(&table).await?;
        let tree = Tree::read(&lines);
        let of = |id: &str| pages.iter().find(|one| one.id == id);
        let above = tree.above(&page);
        if of(&page).and_then(Page::place).as_ref() == Some(&to) {
            if above.is_some() {
                return Err(Error::invalid(format!(
                    "`{}` is already {}: `{cli} page move {named} --top` makes it a wiki of its own",
                    of(&page).map(Page::title).unwrap_or_default(),
                    whose(&to)
                )));
            }
            return Ok(shown(&self.studio.collections.record(&page).await?.1));
        }
        let mut changes: BTreeMap<String, Change> = BTreeMap::new();
        for id in tree.subtree(&page) {
            if of(id).and_then(Page::place).as_ref() != Some(&to) {
                changes.entry(id.to_string()).or_default().place = Some(to.clone());
            }
        }
        follow_pages(&pages, &mut changes);
        let mut moved = Vec::new();
        if let Some(above) = above {
            let one = changes.entry(page.clone()).or_default();
            one.parent = Some(None);
            one.position = Some(last_of(&lines) + 1.0);
            let position = of(&page).map(|one| one.position);
            moved.push((page.clone(), json!({ "parent": above, "position": position })));
        }
        let written = self.write(&table, changes, moved, by).await?;
        if !written.iter().any(|record| record.id == page) {
            return Err(crate::none(named));
        }
        drop(_turn);
        self.placed_now(&table, [above.map(str::to_string)]).await;
        Ok(shown(&self.studio.collections.record(&page).await?.1))
    }

    /// Brings about that every topic is somewhere there is, and under a page
    /// of its own owner. First, from each wiki down, a page with an owner
    /// that is not the owner of the page above it is cut loose, with the
    /// pages under it, a wiki of its own at the end of the pages: its owner
    /// is never changed for where it stands (card 905). Then, as today, a
    /// wiki that says a project or a workspace that is gone, or nothing, is
    /// put with every page under it in the workspace `gone` says that
    /// workspace's things went to, or in the usual one; and a page with no
    /// owner is given its wiki's. Each said as the system; where everything
    /// is where it is to be, nothing is written and nothing said. How many
    /// pages were put somewhere or cut loose.
    pub async fn settle(&self, gone: Option<(&str, &str)>) -> Result<usize> {
        let Ok(table) = self.studio.collections.get(FACTORY, TOPICS).await else {
            return Ok(0);
        };
        let Some(usual) = self.studio.workspaces.usual().await? else {
            return Ok(0);
        };
        let workspaces: Vec<String> =
            self.studio.workspaces.list().await?.into_iter().map(|one| one.id).collect();
        let projects: Vec<String> =
            self.studio.projects.list().await?.into_iter().map(|one| one.id).collect();
        let _turn = self.studio.collections.changing(ARRANGING).await;
        let (pages, lines) = self.pages(&table).await?;
        let place_of = |id: &str| pages.iter().find(|page| page.id == id).and_then(Page::place);
        let mut changes: BTreeMap<String, Change> = BTreeMap::new();
        let mut moved = Vec::new();
        // Cut loose, in the order the tree is walked, as the rows stand.
        let tree = Tree::read(&lines);
        let mut end = last_of(&lines);
        let mut loose = Vec::new();
        for wiki in tree.beside(None) {
            for id in tree.subtree(&wiki.id) {
                let (Some(above), Some(own)) = (tree.above(id), place_of(id)) else { continue };
                if place_of(above).as_ref() != Some(&own) {
                    end += 1.0;
                    let one = changes.entry(id.to_string()).or_default();
                    one.parent = Some(None);
                    one.position = Some(end);
                    let was = pages.iter().find(|page| page.id == id).map(|page| page.position);
                    moved.push((id.to_string(), json!({ "parent": above, "position": was })));
                    loose.push(id.to_string());
                }
            }
        }
        // The tree as it stands once they are, each a wiki of its own.
        let cut: Vec<Line> = lines
            .iter()
            .map(|line| match loose.contains(&line.id) {
                true => Line { parent: None, ..line.clone() },
                false => line.clone(),
            })
            .collect();
        let tree = Tree::read(&cut);
        for wiki in tree.beside(None) {
            let into = match place_of(&wiki.id) {
                Some(Place::Project(project)) if projects.contains(&project) => Place::Project(project),
                Some(Place::Workspace(workspace)) if workspaces.contains(&workspace) => {
                    Place::Workspace(workspace)
                }
                Some(Place::Workspace(workspace)) => match gone {
                    Some((was, to)) if was == workspace && workspaces.iter().any(|one| one == to) => {
                        Place::Workspace(to.to_string())
                    }
                    _ => Place::Workspace(usual.clone()),
                },
                _ => Place::Workspace(usual.clone()),
            };
            for id in tree.subtree(&wiki.id) {
                if place_of(id).as_ref() != Some(&into) {
                    changes.entry(id.to_string()).or_default().place = Some(into.clone());
                }
            }
        }
        follow_pages(&pages, &mut changes);
        let settled = changes.len();
        if settled > 0 {
            self.write(&table, changes, moved, &Principal::system()).await?;
        }
        Ok(settled)
    }

    /// Writes what changes of each page, in one write, holding each page's
    /// own turn: `topic.moved` of each page `moved` names, with where it
    /// was, and `topic.placed` of each whose place changed. A page both
    /// moved and placed in the write says its `topic.moved` with `placed`,
    /// so that its followers are told once, by the `topic.placed`
    /// (`kernel::topics::tells_followers`).
    pub(crate) async fn write(
        &self,
        table: &Collection,
        changes: BTreeMap<String, Change>,
        moved: Vec<(String, Value)>,
        by: &Principal,
    ) -> Result<Vec<Record>> {
        let collections = &self.studio.collections;
        // Several pages may share a turn, and one of them the arranging turn held already.
        let ids: Vec<String> = changes.keys().cloned().collect();
        let turns = collections.changing_all(&[ARRANGING], &ids).await;
        let mut records = Vec::with_capacity(changes.len());
        let mut placed = Vec::new();
        let mut held_said = Vec::new();
        for (id, change) in changes {
            let (_, mut record) = collections.record(&id).await?;
            if let Some(held) = &change.libraries {
                record.data.insert(LIBRARIES.into(), kernel::topics::libraries::kept(held));
                held_said.push((records.len(), change.said));
            }
            if let Some(parent) = change.parent {
                record.data.insert(PARENT.into(), parent.map_or(Value::Null, Value::String));
            }
            if let Some(position) = change.position {
                record.position = position;
            }
            if let Some(to) = change.place {
                let was = Place::of(&record.data);
                if was.as_ref() != Some(&to) {
                    let (workspace, project) = to.cells();
                    record.data.insert("workspace".into(), workspace);
                    record.data.insert("project".into(), project);
                    placed.push((records.len(), was));
                }
            }
            records.push(record);
        }
        // A page moved among its siblings changes no cell the hook is shown: said to it, for the keeper of places.
        let moving = moved
            .iter()
            .filter_map(|(page, _)| records.iter().find(|record| record.id == *page))
            .map(|record| (record.id.clone(), record.position))
            .collect();
        let _moving = crate::placed::moving(self.journal.factory(), moving);
        let source = Source::actor(by.actor()).taking(table.reads.as_deref());
        let actor = by.actor();
        let said = move |written: &[Record]| {
            let mut said = Vec::new();
            let about = |record: &Record| {
                let mut data = revised::about(&record.id, &record.data);
                data["by"] = json!(actor);
                data
            };
            for (page, was) in &moved {
                let Some(at) = written.iter().position(|record| record.id == *page) else { continue };
                let record = &written[at];
                let mut data = about(record);
                data["parent"] = record.data.get(PARENT).cloned().unwrap_or(Value::Null);
                data["position"] = json!(record.position);
                data["was"] = was.clone();
                if placed.iter().any(|(placed, _)| *placed == at) {
                    data["placed"] = json!(true);
                }
                said.push((at, Say::new("topic.moved", (source.clone(), data))));
            }
            for (at, was) in placed {
                let mut data = about(&written[at]);
                data["was"] = json!(was.map(|was| said_place(&was)));
                said.push((at, Say::new("topic.placed", (source.clone(), data))));
            }
            // Each library placed under a page, moved there or taken from under it (card 1474), said of that page.
            for (at, payloads) in held_said {
                for payload in payloads {
                    let mut data = about(&written[at]);
                    if let (Some(data), Value::Object(payload)) = (data.as_object_mut(), payload) {
                        data.extend(payload);
                    }
                    said.push((at, Say::new("topic.library.placed", (source.clone(), data))));
                }
            }
            said
        };
        let written = collections.put_many_saying(table, records, said).await?;
        drop(turns);
        Ok(written)
    }

    /// What a move that cannot be made is said as.
    pub(crate) fn refused(
        &self,
        refused: Refused,
        pages: &[Page],
        (page, under, before): (&str, Option<&str>, Option<&str>),
    ) -> Error {
        let title =
            |id: &str| pages.iter().find(|one| one.id == id).map_or_else(|| id.to_string(), Page::title);
        match refused {
            Refused::Gone(id) => crate::none(&id),
            Refused::Itself => {
                Error::invalid(format!("`{}` cannot go under itself or a page that is under it", title(page)))
            }
            Refused::Elsewhere => Error::invalid(format!(
                "`{}` is a page of {}: a page moves among its own {}'s pages, and `{cli} page move <page> \
                 --project P` (or `--workspace W`) gives it to another",
                under.map(title).unwrap_or_default(),
                under
                    .and_then(|under| pages.iter().find(|one| one.id == under))
                    .and_then(Page::place)
                    .map_or_else(
                        || "nowhere".to_string(),
                        |place| match place {
                            Place::Project(id) => format!("the project `{id}`"),
                            Place::Workspace(id) => format!("the workspace `{id}`"),
                        }
                    ),
                pages.iter().find(|one| one.id == page).and_then(Page::place).map_or("owner", |place| {
                    match place {
                        Place::Project(_) => "project",
                        Place::Workspace(_) => "workspace",
                    }
                }),
                cli = brand::CLI
            )),
            Refused::Beside => Error::invalid(format!(
                "`{}` is not beside where `{}` is to go: it is not under {}",
                before.map(title).unwrap_or_default(),
                title(page),
                under.map_or_else(|| "the top".to_string(), |under| format!("`{}`", title(under)))
            )),
        }
    }
}

/// Whose a page is, as a sentence says it.
fn whose(place: &Place) -> String {
    match place {
        Place::Project(id) => format!("the project `{id}`'s"),
        Place::Workspace(id) => format!("the workspace `{id}`'s"),
    }
}

/// Where the last page of all stands: a page put at the end stands after it, apart from every wiki there is, as one
/// made does (`make_in`).
pub(crate) fn last_of(lines: &[Line]) -> f64 {
    lines.iter().map(|line| line.position).fold(0.0_f64, f64::max)
}

/// Gives each branch the place its page is given by `changes` (card 1221, P7): a branch is of its page's place always,
/// read by whoever reads the page.
fn follow_pages(pages: &[Page], changes: &mut BTreeMap<String, Change>) {
    for branch in pages {
        let Some(page) = branch.text(kernel::topics::branch::OF) else { continue };
        let Some(to) = changes.get(&page).and_then(|change| change.place.clone()) else { continue };
        if branch.place().as_ref() != Some(&to) {
            changes.entry(branch.id.clone()).or_default().place = Some(to);
        }
    }
}

/// Refuses a branch where a page of the tree is asked for (card 1221, P7): it stands beside its page, in no tree.
fn not_a_branch(page: &Record, doing: &str) -> Result<()> {
    match kernel::topics::branch::of(&page.data) {
        None => Ok(()),
        Some(of) => Err(Error::invalid(format!(
            "`{}` is a branch of the page `{of}`, which stands beside it in no tree, and nothing is {doing}: \
             `{} page branch {of} choose {}` makes it the page's",
            studio::models::Topic::read(&page.data).title,
            brand::CLI,
            page.id
        ))),
    }
}

/// Refuses a part's row as the page another goes under, until its project's tree is drawn (card 905, B3): a page under
/// one would be drawn nowhere.
pub(crate) fn no_part_above(above: &Record) -> Result<()> {
    not_a_branch(above, "made or moved under it")?;
    match kernel::topics::home_of(&above.data) {
        None => Ok(()),
        Some(_) => Err(Error::invalid(format!(
            "pages go under {} once the project's tree is drawn",
            studio::models::Topic::read(&above.data).title
        ))),
    }
}

/// Refuses moving a part's row, or one before it, until its project's tree is drawn (card 905, B3).
pub(crate) fn not_moved_part(page: &Record) -> Result<()> {
    not_a_branch(page, "moved in the tree or put elsewhere but with its page")?;
    match kernel::topics::home_of(&page.data) {
        None => Ok(()),
        Some(_) => Err(Error::invalid(format!(
            "`{}` moves with its project's tree once it is drawn",
            studio::models::Topic::read(&page.data).title
        ))),
    }
}
