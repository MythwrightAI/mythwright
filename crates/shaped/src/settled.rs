//! A part the factory changed whose new version changed too: the card that
//! says so, what is shown of it, and what somebody says becomes of it.
//!
//! - **take**: the two put together is written as the part, a place both
//!   changed differently marked in it (a file that holds a mark is not
//!   read until it is put right, and what ships is read meanwhile);
//! - **keep**: theirs is left as it is;
//! - **leave**: theirs is left as it is, and that part's new versions are
//!   offered no more;
//! - **hand**: the two put together, marks and all, is written as the part
//!   and committed, and the card goes to `ready` for the project's fleet to
//!   resolve, the project given the usual fleet where it has none.
//!
//! Each says what it shipped as is now what ships, so that the next
//! upgrade is offered against it.

use kernel::{Error, Principal, Result};
use serde_json::{Value, json};

use crate::merged::{self, Merged};
use crate::{Part, Shaped, Waiting, committed};

/// What becomes of a part, as somebody says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    Take,
    Keep,
    Leave,
    Hand,
}

impl How {
    pub fn read(word: &str) -> Result<How> {
        match word {
            "take" => Ok(How::Take),
            "keep" => Ok(How::Keep),
            "leave" => Ok(How::Leave),
            "hand" => Ok(How::Hand),
            other => Err(Error::invalid(format!(
                "`{other}` is not what becomes of a part: say `take` (the two put together), `keep` (yours), \
                 `leave` (yours, and offered no more) or `hand` (to an agent)"
            ))),
        }
    }

    fn word(self) -> &'static str {
        match self {
            How::Take => "take",
            How::Keep => "keep",
            How::Leave => "leave",
            How::Hand => "hand",
        }
    }
}

/// What managing the factory's parts takes.
pub const MANAGE: &str = "admin";

/// What the card of a waiting part says: what the new version changes
/// against what it began from, what was changed here against the same,
/// and the two put together.
pub fn body(path: &str, base: &str, theirs: &str, new: &str) -> String {
    let (product, cli) = (brand::DISPLAY, brand::CLI);
    let merged = merged::merge(base, theirs, new);
    let came =
        merged::diff(base, new, &format!("{path} as it shipped before"), &format!("{path} as it ships now"));
    let mine =
        merged::diff(base, theirs, &format!("{path} as it shipped before"), &format!("{path} as yours"));
    let put =
        merged::diff(theirs, &merged.text, &format!("{path} as yours"), &format!("{path} put together"));
    let together = match merged.conflicts {
        0 => "The two put together meet nowhere, so the merge is clean:".to_string(),
        1 => "The two put together meet in one place, which the merge marks:".to_string(),
        n => format!("The two put together meet in {n} places, which the merge marks:"),
    };
    format!(
        "`{path}` was changed in this factory, and this version of {product} ships it changed too. Nothing of \
         yours was replaced.\n\n\
         What the new version changes, against what yours began from:\n\n```diff\n{came}```\n\n\
         What you changed, against the same:\n\n```diff\n{mine}```\n\n\
         {together}\n\n```diff\n{put}```\n\n\
         What becomes of it (or Settings, in the client):\n\n\
         - take the merge: `{cli} part take {path}`\n\
         - keep yours: `{cli} part keep {path}`\n\
         - keep yours and be offered no more of it: `{cli} part leave {path}`\n\
         - have an agent resolve it: `{cli} part hand {path}`\n"
    )
}

/// Says that `part`, changed here from `base` to `theirs`, ships changed:
/// a card on the application project's board, raised where one says an
/// earlier version, and a line in the inbox of whom the parts are told.
pub(crate) async fn waits(shaped: &Shaped, part: &Part, base: &str, theirs: &str) {
    let hash = modules::hash(part.text.as_bytes());
    let had = shaped.state().waiting.get(&part.path).cloned();
    if had.as_ref().is_some_and(|had| had.shipped == hash) {
        return;
    }
    let merged = merged::merge(base, theirs, &part.text);
    let body = body(&part.path, base, theirs, &part.text);
    let card = card(shaped, &part.path, &body, had.and_then(|had| had.card)).await;
    let waiting = Waiting { card: card.clone(), shipped: hash, conflicts: merged.conflicts };
    let path = part.path.clone();
    let said = json!({ "path": path, "card": card, "conflicts": merged.conflicts });
    let kept = shaped
        .keep(move |state| drop(state.waiting.insert(path, waiting)), Some(("part.waiting", said)))
        .await;
    if kept.is_ok() {
        tell(shaped, &part.path, card.as_deref()).await;
    }
}

/// The card that says a part waits: the one there was, changed to say
/// `body`, or a new one; none where the project has no board.
async fn card(shaped: &Shaped, path: &str, body: &str, had: Option<String>) -> Option<String> {
    let (studio, system) = (shaped.studio(), Principal::system());
    let application = shaped.application()?;
    let title = format!("Merge the new {path}");
    if let Some(had) = had {
        let changes = studio::Changes { body: Some(body.to_string()), ..Default::default() };
        if studio.board.update(&had, changes, &system).await.is_ok() {
            return Some(had);
        }
    }
    let added = studio.board.add(&application, &title, body, None, Vec::new(), &system).await;
    added.ok().map(|card| card.id)
}

/// Tells whom the parts are told that a part waits.
async fn tell(shaped: &Shaped, path: &str, card: Option<&str>) {
    let Some((account, _)) = shaped.owner().await else { return };
    let telling = talk::telling::Telling {
        to: vec![format!("user:{account}")],
        says: format!(
            "`{path}` was changed in this factory, and the new version of {} changes it too: say whether to take \
             the two put together, keep yours, or have an agent resolve it.",
            brand::DISPLAY
        ),
        why: "part".to_string(),
        about: card.unwrap_or_default().to_string(),
        place: card.map_or_else(|| "settings".to_string(), |_| String::new()),
        said_by: format!("once part {path} {}", modules::hash(path.as_bytes())),
        parts: Vec::new(),
        agent: String::new(),
        notice: None,
        kind: "parts.waiting".into(),
    };
    let _ = shaped.studio().channels.tell(&Principal::system(), telling).await;
}

/// Says what becomes of the part at `path`, as `by`: what came of it.
pub async fn settle(shaped: &Shaped, path: &str, how: How, by: &Principal) -> Result<Value> {
    by.require(MANAGE)?;
    let state = shaped.state();
    let waiting = state.waiting.get(path).cloned();
    if waiting.is_none() && how != How::Leave {
        return Err(Error::not_found(format!(
            "nothing waits on `{path}`: a part waits only where it was changed here and a new version changed it too"
        )));
    }
    let shipped = shaped.shipped_at(path).ok_or_else(|| {
        Error::not_found(format!(
            "`{path}` is no part this program ships: say one as `{} part` lists it",
            brand::CLI
        ))
    })?;
    let (base, theirs) = (shaped.base(path).unwrap_or_default(), shaped.file(path));
    let merged = match &theirs {
        Some(theirs) => merged::merge(&base, theirs, &shipped.text),
        None => Merged { text: shipped.text.clone(), conflicts: 0 },
    };
    let folder =
        shaped.folder().ok_or_else(|| Error::not_found("this factory has no application project"))?;
    let mut said = String::new();
    match how {
        How::Take | How::Hand => {
            shaped.write(path, &merged.text, false)?;
            // An agent template taken is vouched for as whoever took it, where they may.
            if how == How::Take && merged.conflicts == 0 {
                shaped.vouch_taken(path, &merged.text, by).await;
            }
            committed::commit(
                &shaped.walls(),
                &folder,
                &[path.to_string()],
                &format!("{path}: the new version put together with ours"),
            );
        }
        How::Keep | How::Leave => {}
    }
    if waiting.is_some() || how == How::Leave {
        shaped.write_beside(path, &shipped.text)?;
    }
    let card = waiting.as_ref().and_then(|waiting| waiting.card.clone());
    if let (Some(card), Some(application)) = (&card, shaped.application()) {
        said = moved(shaped, &application, card, how, merged.conflicts, path, by).await;
    }
    let (owned, conflicts) = (
        path.to_string(),
        match how {
            How::Take | How::Hand => merged.conflicts,
            _ => 0,
        },
    );
    let data = json!({ "path": path, "how": how.word(), "conflicts": conflicts, "by": by.actor() });
    shaped
        .keep(
            move |state| {
                state.waiting.remove(&owned);
                if how == How::Leave {
                    state.left.insert(owned);
                }
            },
            Some(("part.settled", data.clone())),
        )
        .await?;
    let mut answer = data;
    answer["card"] = json!(card);
    answer["said"] = json!(said);
    Ok(answer)
}

/// Moves the card of a part settled `how`, saying so on it: to `done`,
/// where the part is as somebody wanted it; to `ready` for the fleet where
/// it was handed (the project given the usual fleet where it has none).
async fn moved(
    shaped: &Shaped,
    application: &str,
    card: &str,
    how: How,
    conflicts: usize,
    path: &str,
    by: &Principal,
) -> String {
    let studio = shaped.studio();
    let columns = studio.board.columns(application).await.unwrap_or_default();
    let (to, note) = match how {
        How::Take if conflicts > 0 => (
            None,
            format!(
                "Taken: the two put together are written as `{path}`, with the {conflicts} place(s) both changed marked \
             in it. It is read as it ships until the marks are put right there."
            ),
        ),
        How::Take => (Some("done"), format!("Taken: the two put together are written as `{path}`.")),
        How::Keep => (Some("done"), format!("Kept: `{path}` is as it was changed here.")),
        How::Leave => (
            Some("done"),
            format!(
                "Kept, and offered no more: `{path}` is as it was changed here, and new versions of it are not offered."
            ),
        ),
        How::Hand => (
            Some("ready"),
            format!(
                "Handed to an agent: the two put together are written as `{path}` and committed, with the {conflicts} \
             place(s) both changed marked (between `{}` and `{}`). Put each right, keeping what both meant, and take \
             the marks out.",
                merged::MINE,
                merged::NOW
            ),
        ),
    };
    if how == How::Hand {
        let has = studio.projects.get(application).await;
        if let (Ok(project), Ok(rows)) =
            (has, setup::usual::asked_later(shaped.engine(), &json!({ "names": ["fleet"] })).await)
        {
            let _ = setup::usual::give_later(shaped.engine(), &project, by, &rows).await;
        }
    }
    let system = Principal::system();
    if let Ok(card_now) = studio.board.get(card).await {
        let body = format!("{note}\n\n{}", card_now.card.body);
        let _ = studio
            .board
            .update(card, studio::Changes { body: Some(body), ..Default::default() }, &system)
            .await;
    }
    if let Some(to) = to.filter(|to| columns.iter().any(|column| column == to)) {
        let _ = studio.board.move_to(card, to, None, &system).await;
    }
    note
}

/// What is shown of the part at `path`: what kind it is, how it stands,
/// its file, what it shipped as, what ships now, and where it waits, what
/// the card says.
pub fn shown(shaped: &Shaped, path: &str) -> Result<Value> {
    let kind = crate::catalog::kind_of(path)
        .ok_or_else(|| Error::not_found(format!("`{path}` is no part of the application project")))?;
    let shipped = shaped.shipped_at(path).map(|part| part.text);
    let (base, file) = (shaped.base(path), shaped.file(path));
    let mut shown = json!({
        "path": path, "kind": kind.word(), "standing": standing(shaped, path, base.as_deref(), file.as_deref(), shipped.as_deref()),
        "file": file, "base": base, "shipped": shipped,
    });
    if let Some(waiting) = shaped.state().waiting.get(path) {
        shown["card"] = json!(waiting.card);
        shown["conflicts"] = json!(waiting.conflicts);
        if let (Some(file), Some(shipped)) = (&file, &shipped) {
            shown["says"] = json!(body(path, base.as_deref().unwrap_or_default(), file, shipped));
        }
    }
    Ok(shown)
}

/// How a part stands: `shipped` (as it ships), `own` (changed here),
/// `waiting` (changed here, and a new version waits), `left` (changed
/// here, new versions offered no more), `marked` (holding a place both
/// changed still to be put right), `gone` (its file taken away).
fn standing(
    shaped: &Shaped,
    path: &str,
    base: Option<&str>,
    file: Option<&str>,
    shipped: Option<&str>,
) -> &'static str {
    let state = shaped.state();
    match file {
        None => "gone",
        Some(_) if state.waiting.contains_key(path) => "waiting",
        Some(file) if merged::has_conflicts(file) => "marked",
        Some(file) if Some(file) == base || (base.is_none() && Some(file) == shipped) => "shipped",
        Some(_) if state.left.contains(path) => "left",
        Some(_) => "own",
    }
}

/// Every part, with how it stands; and how the factory stands with its
/// workspace, with what setting it up would make where it is not set up
/// (`given::would_make`).
pub async fn listed(shaped: &Shaped) -> Value {
    let state = shaped.state();
    let parts: Vec<Value> = match shaped.folder() {
        None => Vec::new(),
        Some(_) => shaped
            .shipped()
            .into_iter()
            .map(|part| {
                let (base, file) = (shaped.base(&part.path), shaped.file(&part.path));
                let standing =
                    standing(shaped, &part.path, base.as_deref(), file.as_deref(), Some(&part.text));
                let mut one = json!({ "path": part.path, "kind": part.kind.word(), "standing": standing });
                if let Some(waiting) = state.waiting.get(&part.path) {
                    one["card"] = json!(waiting.card);
                    one["conflicts"] = json!(waiting.conflicts);
                }
                one
            })
            .collect(),
    };
    let mut listed = json!({
        "workspace": state.workspace, "space": state.space, "application": shaped.application(),
        "internal": state.internal, "parts": parts, "gives": shaped.gives(),
    });
    if state.workspace != crate::Standing::Given {
        listed["makes"] = crate::given::would_make(shaped).await;
    }
    listed
}
