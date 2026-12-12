//! What an agent asked on a page is told of it, worked out from the page,
//! and what comes back to the reply that asked it: the page as
//! [`crate::context`] tells it, and that a picture or a simulation of the
//! page, or of the section the reply is on, can be asked for with the
//! factory's command (`page visualise`), in the words of
//! `prompts/page/visualise.md`, a file whoever manages the factory may
//! change; and, once a visual asked for so is made or is not, a line said
//! under that reply by the factory, linking to it (`follow_visuals`).
//!
//! A visual asked for by an agent while it answers on the page is the
//! reply's: the agent is let run the blueprint that makes it, and that
//! alone ([`GRANTED`], `crate::visuals`), and the reply is kept with the
//! visual (`kernel::topics::visual::Visual::reply`), so that how it came
//! out is said where it was asked.

use blocks::prompt;
use blocks::told::Prompt;
use kernel::topics::Place;
use kernel::topics::visual::{self, FAILED, MADE, VISUALS};
use kernel::{Event, Principal, PrincipalKind};
use serde_json::Value;
use studio::Record;
use studio::models::Topic;

use crate::Topics;
use crate::context::About;

/// What an agent asked on a page of a project is told of asking for a visual of it: `on` is one of the two below.
pub const VISUALISE: Prompt = prompt!("page/visualise.md", takes: ["cli", "page", "title", "on"], needs: []);
/// The same on a page of no project, whose visual an agent of the factory makes (card 870, A2).
pub const VISUALISE_FACTORY: Prompt =
    prompt!("page/visualise-factory.md", takes: ["cli", "page", "title", "on"], needs: []);
/// Where the reply is on a section of the page: the command, with its heading.
pub const ON_SECTION: Prompt =
    prompt!("page/visualise/section.md", takes: ["cli", "page", "heading"], needs: []);
/// Where it is on the page as a whole: the command, with the heading for the agent to say.
pub const ON_PAGE: Prompt = prompt!("page/visualise/page.md", takes: ["cli", "page"], needs: []);

/// What an agent answering on a page is let do beside what it holds, for the one blueprint that makes a visual it asks
/// for there (`std/visualise`): run it, and so ask an agent of the page's project for the visual. Nothing more, for no
/// other blueprint, and for nobody who is not answering on that page.
pub const GRANTED: &[&str] = &["blueprints:run", "agents:write"];

/// Whoever asks for a visual, as the blueprint that makes it runs: an agent answering on the page given [`GRANTED`]
/// where it holds it not, anybody else as they are.
pub(crate) fn granted(by: &Principal, answering: bool) -> Principal {
    let mut by = by.clone();
    if answering && by.kind == PrincipalKind::Agent {
        let lacks: Vec<String> =
            GRANTED.iter().filter(|scope| !by.can(scope)).map(|scope| scope.to_string()).collect();
        by.scopes.extend(lacks);
    }
    by
}

/// The section a reply asks on, by its heading as the page says it: of the words it was said on, or where it says
/// none, those the reply its chain began with was said on (the innermost heading they stand under, else the heading
/// over them on the page). Nothing where it is on the page as a whole. `newest` is the words the reply itself was said
/// on, `read` the page as `Topics::read` hands it, and `chain` the replies it answers, from the top.
pub fn section_asked(body: &str, read: &Value, chain: &[u64], newest: Option<&Value>) -> String {
    let on_reply = |seq: &u64| {
        let replies = read["replies"].as_array()?;
        replies.iter().find(|reply| reply["seq"].as_u64() == Some(*seq)).map(|reply| &reply["on"])
    };
    let anchors = newest.into_iter().chain(chain.iter().filter_map(on_reply));
    for said in anchors {
        let Ok(Some(anchor)) = kernel::anchor::read(Some(said)) else { continue };
        if let Some(heading) = anchor.under.last().filter(|heading| !heading.trim().is_empty()) {
            return heading.trim().to_string();
        }
        let (heading, _) = visual::placed(body, &anchor.quote);
        if !heading.is_empty() {
            return heading;
        }
    }
    String::new()
}

/// What an agent asked on the page `page` titled so is told of asking for a visual of it, of the section `heading`
/// (nothing for the page as a whole): `told` tells words with their blanks, as the page's project says them, or the
/// factory where the page is of no project (`in_project` false), whose visual an agent of the factory makes.
pub fn visualise_told(
    page: &str,
    (title, heading): (&str, &str),
    in_project: bool,
    told: impl Fn(&Prompt, &[(&str, &str)]) -> String,
) -> String {
    let cli = brand::CLI;
    let on = match heading {
        "" => told(&ON_PAGE, &[("cli", cli), ("page", page)]),
        heading => told(&ON_SECTION, &[("cli", cli), ("page", page), ("heading", heading)]),
    };
    let words = if in_project { &VISUALISE } else { &VISUALISE_FACTORY };
    told(words, &[("cli", cli), ("page", page), ("title", title), ("on", &on)])
}

/// The line said under the reply a visual was asked for in answer to, once it came out: made, with a link to its page
/// and where on it, or not, and why. `title` is its page's, `page` its id. A library's document, which no `topic:` link
/// names (its id holds a `:`), is named by its title as the document the line is said on (card 836).
pub fn came_out_line(one: &visual::Visual, page: &str, title: &str) -> String {
    let what = if one.kind == "simulation" { "simulation" } else { "picture" };
    let of = match (one.heading.trim(), one.passage.trim()) {
        ("", "") => String::new(),
        ("", words) => format!(" of \"{}\"", words.chars().take(80).collect::<String>()),
        (heading, _) => format!(" of \"{heading}\""),
    };
    let link = match kernel::topics::link_of(&format!("{}{page}", kernel::topics::LINKED)) {
        Some(_) => format!("[{}](topic:{page})", title.replace(['[', ']'], "")),
        None => format!("this document, \"{}\"", title.trim()),
    };
    match one.status.as_str() {
        FAILED => format!(
            "The {what}{of} asked for here could not be made: {}.",
            one.why.trim().trim_end_matches('.')
        ),
        _ if one.heading.trim().is_empty() => format!(
            "The {what}{of} asked for here is ready in {link}, beside those words and in the Visual tab of the \
             page's drawer."
        ),
        _ => format!(
            "The {what}{of} asked for here is ready in {link}, beside that section and in the Visual tab of the \
             page's drawer."
        ),
    }
}

impl Topics {
    /// The page `record` as an agent asked on it is told of it: its title, where it stands and where it is, what it
    /// says, and the pages above and under it, by title.
    pub async fn about(&self, record: &Record) -> About {
        let topic = Topic::read(&record.data);
        let place = match Place::of(&record.data) {
            // A library's document is its project's, whatever its row says (card 1244).
            _ if record.project != kernel::place::FACTORY => format!("the project {}", record.project),
            Some(Place::Project(project)) => format!("the project {project}"),
            Some(Place::Workspace(workspace)) => format!("the workspace {workspace}"),
            None => "the factory".to_string(),
        };
        let (above, under) = self.whereabouts(&record.id).await.unwrap_or_default();
        let titles = |pages: Vec<Value>| -> Vec<String> {
            pages.iter().map(|page| page["title"].as_str().unwrap_or_default().to_string()).collect()
        };
        About {
            id: record.id.clone(),
            title: topic.title,
            status: topic.status.filter(|status| !status.is_empty()),
            place,
            summary: topic.summary,
            body: topic.body,
            path: titles(above),
            pages: titles(under),
            ..About::default()
        }
    }

    /// The project whose agent would make a visual of the page `record`: nothing where it is of none, and an agent of
    /// the factory makes it.
    pub async fn visualised_in(&self, record: &Record) -> Option<String> {
        self.project_of(record).await.ok().flatten()
    }

    /// Says under the reply each visual was asked for in answer to how it came out, as the factory, once: from where
    /// it had come to as the daemon stopped, so that one that came out while it was down is said all the same.
    pub async fn follow_visuals(self) {
        const KEPT: (&str, &str) = ("topics", "visuals-said");
        let cursor = match self.journal.kv_get(KEPT.0, KEPT.1).await {
            Ok(Some(kept)) => journal::Places::from_kept(&kept).unwrap_or_default(),
            _ => {
                let now = self.journal.now();
                let _ = self.journal.kv_set(KEPT.0, KEPT.1, &now.kept()).await;
                now
            }
        };
        let mut heard = self.journal.follow_every(cursor, "topic.visual");
        while let Ok(event) = heard.next().await {
            if event.is_durable() {
                self.said_back(&event).await;
            }
            let _ = self.journal.kv_set(KEPT.0, KEPT.1, &heard.places().kept()).await;
        }
    }

    /// How the visual `event` says came out, said under the reply it was asked for in answer to, where it was asked
    /// so, unless the factory said the same there already (heard again after a stop).
    async fn said_back(&self, event: &Event) {
        let text = |key: &str| event.data.get(key).and_then(Value::as_str).unwrap_or_default();
        if ![MADE, FAILED].contains(&text("status")) {
            return;
        }
        let system = Principal::system();
        let Ok(page) = self.page(text("record"), &system).await else { return };
        let found =
            visual::visuals_of(page.data.get(VISUALS)).into_iter().find(|one| one.id == text("visual"));
        let Some((one, parent)) = found.and_then(|one| one.reply.map(|reply| (one, reply))) else { return };
        let line = came_out_line(&one, &page.id, &Topic::read(&page.data).title);
        let read = self.read(&page.id, &system).await.unwrap_or_default();
        let there = read["replies"].as_array().into_iter().flatten().any(|reply| {
            reply["by"].as_str() == Some(system.actor().as_str())
                && reply["parent"].as_u64() == Some(parent)
                && reply["body"].as_str().map(str::trim) == Some(line.as_str())
        });
        if !there {
            let _ = self.studio.records.reply(&page.id, &line, Some(parent), &system, None).await;
        }
    }
}
