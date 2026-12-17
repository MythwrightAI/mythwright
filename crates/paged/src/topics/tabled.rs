//! A table on a page (card 905, B2), as plain text: the block that names a
//! table by its part's row, how it is to be laid out, and whether the page
//! is the table. The same table of cases is read by the client
//! (`crates/kernel/tests/cases/tabledcases.json`, the classic client's `src/tabled.ts`).
//!
//! ````text
//! ```table
//! page: @-topics-120        the table's part row: its row holds no name, so the text names no table
//! layout: board             a kind of view; or `view: <name>`, a saved view of the table
//! full: true                the page is the table, where nothing else but sub-page blocks is in its body
//! ```
//! ````
//!
//! A form on a page (card 926, F8) is a table block laid out as one, naming the form by its id and no page's row:
//! `layout: form`, `form: form_<id>` and, where it is another's than the page's, `project: <id>`. A private table
//! has no page row, and is the table a form is most for (decision 0002); so a form is named by itself. It is drawn
//! through the form, never the table: whoever the form lets in sends it there, whether or not they may read the
//! table.
//!
//! A bare `layout:` is drawn with what it goes by taken as the client takes
//! it for a new view (`goesBy`, the classic client's `src/table.ts`): a board by the first
//! choice, a calendar by the first date, else `created`; an order by the
//! first `list` or `records` field of its own table; a chart and a graph,
//! which need what no word says, as a table with a note.

use super::held;

/// What a table block lays the table out as.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shown {
    /// A kind of view, with what it goes by taken as a new view's.
    Layout(String),
    /// A saved view of the table, by its name.
    View(String),
}

/// A table block as written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tabled {
    /// The table's part row; nothing for a form, which is named by its id.
    pub page: Option<String>,
    pub shown: Shown,
    /// Whether the page is the table, where its body allows it.
    pub full: bool,
    /// Laid out as a form: the form's id (card 926, F8), and its project where it is not the page's.
    pub form: Option<String>,
    pub project: Option<String>,
}

/// The kinds of view a block may name: `typed::LAYOUTS`, which this crate cannot read, kept equal by a case.
pub const LAYOUTS: &[&str] =
    &["table", "board", "list", "gallery", "calendar", "order", "study", "chart", "graph", "form"];

/// A field of the table, as far as a bare layout needs it: its name, its kind, and for a `records` field whether it
/// is of the table's own records.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    pub name: String,
    pub kind: String,
    pub own: bool,
}

/// How a bare layout is drawn: the kind, what it goes by, and a note where it is drawn as another kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Drawn {
    pub kind: String,
    pub by: Option<String>,
    pub note: Option<String>,
}

/// Said where a layout needs what no word gives and is drawn as a table.
pub const AS_TABLE: &str = "drawn as a table: name a saved view";

/// The block read from the lines inside its fence.
pub fn read(inside: &str) -> Result<Tabled, String> {
    let (mut page, mut layout, mut view, mut full) = (None, None, None, false);
    let (mut form, mut project) = (None, None);
    for line in inside.lines().map(str::trim).filter(|line| !line.is_empty()) {
        let Some((key, value)) = line.find(':').map(|at| (line[..at].trim(), line[at + 1..].trim())) else {
            return Err(format!(
                "`{line}` is not a line of a table block: write `page:`, `layout:` or `view:`, and `full:`; or `layout: form`, `form:` and `project:`"
            ));
        };
        match key {
            "page" => page = Some(value.to_string()),
            "layout" => layout = Some(value.to_string()),
            "view" => view = Some(value.to_string()),
            "form" => form = Some(value.to_string()),
            "project" => project = Some(value.to_string()),
            "full" => match value {
                "true" | "yes" => full = true,
                "false" | "no" => full = false,
                other => {
                    return Err(format!("`full: {other}` says neither: write `full: true` or `full: false`"));
                }
            },
            other => {
                return Err(format!(
                    "a table block has no `{other}`: it says `page:`, `layout:` or `view:`, and `full:`; or `layout: form`, `form:` and `project:`"
                ));
            }
        }
    }
    let shown = match (layout, view) {
        (Some(_), Some(_)) => return Err("a table block says `layout:` or `view:`, not both".into()),
        (None, Some(view)) if view.is_empty() => return Err("`view:` names a saved view of the table".into()),
        (None, Some(view)) => Shown::View(view),
        (Some(layout), None) if !LAYOUTS.contains(&layout.as_str()) => {
            return Err(format!(
                "`layout: {layout}` is no kind of view: it is one of {}",
                LAYOUTS.join(", ")
            ));
        }
        (Some(layout), None) => Shown::Layout(layout),
        (None, None) => Shown::Layout("table".into()),
    };
    if shown != Shown::Layout("form".into()) {
        if form.is_some() || project.is_some() {
            return Err("`form:` and `project:` are said with `layout: form` and nothing else".into());
        }
        let page = page.filter(|page| is_row(page)).ok_or(
            "a table block names its table's row: `page: @-topics-<n>`, as the editor's insert writes it",
        )?;
        return Ok(Tabled { page: Some(page), shown, full, form: None, project: None });
    }
    if page.is_some() {
        return Err(
            "a form is named by its id and not by a page's row: leave `page:` out, and say `form:`".into()
        );
    }
    let form = form.filter(|form| is_row(form)).ok_or(NO_FORM)?;
    if project.as_deref().is_some_and(|project| !is_row(project)) {
        return Err("`project:` names the form's project by its id, as `project: shop`".into());
    }
    Ok(Tabled { page: None, shown, full, form: Some(form), project })
}

/// Said where a block laid out as a form names none.
const NO_FORM: &str = "`layout: form` names its form: `form: form_<id>`, as the editor's insert writes it";

/// Whether `page` is written as a row's id is.
fn is_row(page: &str) -> bool {
    !page.is_empty() && page.chars().all(|one| one.is_ascii_alphanumeric() || "@-_:.".contains(one))
}

/// The table blocks of a body, in order, each as read (an error where it reads as none).
pub fn blocks(body: &str) -> Vec<Result<Tabled, String>> {
    let mut found = Vec::new();
    let mut lines = body.lines();
    while let Some(line) = lines.next() {
        let trimmed = line.trim();
        let long = trimmed.chars().take_while(|one| *one == '`').count();
        if long < 3 {
            continue;
        }
        let tag = trimmed[long..].trim();
        let mut inside = String::new();
        for line in lines.by_ref() {
            let closing = line.trim();
            if closing.chars().take_while(|one| *one == '`').count() >= long
                && closing.trim_matches('`').is_empty()
            {
                break;
            }
            inside.push_str(line);
            inside.push('\n');
        }
        if tag == "table" {
            found.push(read(&inside));
        }
    }
    found
}

/// The table the page is, where its body is one table block saying `full: true` and nothing else but sub-page
/// blocks (`sub` says which pages are its sub-pages): sub-page blocks never count against it.
pub fn full(body: &str, sub: &dyn Fn(&str) -> bool) -> Option<Tabled> {
    let mut rest = body.to_string();
    for one in held::held(body, sub).into_iter().rev() {
        rest = held::without(&rest, &one.page, sub);
    }
    let rest = rest.trim();
    let open = rest.lines().next()?.trim();
    let long = open.chars().take_while(|one| *one == '`').count();
    if long < 3 || open[long..].trim() != "table" {
        return None;
    }
    let close = rest.lines().last()?.trim();
    let lines: Vec<&str> = rest.lines().collect();
    if lines.len() < 2
        || close.chars().take_while(|one| *one == '`').count() < long
        || !close.trim_matches('`').is_empty()
    {
        return None;
    }
    let inside = lines[1..lines.len() - 1].join("\n");
    read(&inside).ok().filter(|block| block.full)
}

/// How a bare `layout` is drawn for a table with these fields.
pub fn bare(layout: &str, fields: &[Field]) -> Drawn {
    let first = |kinds: &[&str], own: bool| {
        fields
            .iter()
            .find(|field| {
                kinds.contains(&field.kind.as_str()) && (!own || field.kind != "records" || field.own)
            })
            .map(|field| field.name.clone())
    };
    let drawn = |kind: &str, by: Option<String>| Drawn { kind: kind.into(), by, note: None };
    let as_table = || Drawn { kind: "table".into(), by: None, note: Some(AS_TABLE.into()) };
    match layout {
        "board" => first(&["choice"], false).map_or_else(as_table, |by| drawn("board", Some(by))),
        "calendar" => drawn("calendar", Some(first(&["date"], false).unwrap_or_else(|| "created".into()))),
        "order" => first(&["list", "records"], true).map_or_else(as_table, |by| drawn("order", Some(by))),
        "chart" | "graph" => as_table(),
        other if LAYOUTS.contains(&other) => drawn(other, None),
        _ => as_table(),
    }
}
