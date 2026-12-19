//! What happened to a card's code, as lines of its history: its branch was
//! made, what was committed on it, and what the project's own branch had
//! that names it.
//!
//! Each is an event of the card, written once, as the branch that says it
//! moved (`places::noted`): whoever moved it and however, the moment is
//! the same. Nothing of it is ever worked out again as a card is looked
//! at. A branch moved while the daemon was away is said as it is back, and
//! where the branches stood as a project's were first followed is said of
//! no card.
//!
//! A commit is by whom git says, which anybody who commits may write: it
//! is said of them (`by`) and never as their act.

use std::collections::BTreeMap;
use std::path::Path;

use kernel::Source;
use kernel::git::Commit;
use places::branches::{Heads, Moved, Says};
use places::noted::{MOST, Noted};
use serde_json::{Value, json};

use crate::state::App;

/// The events that the moves `moved` of `project`'s branches say of cards of its board.
pub async fn said(app: &App, project: &str, dir: &Path, moved: &[Moved], was: &Heads) -> Says {
    let mut says = Says::new();
    if !app.studio.board.exists(project).await {
        return says;
    }
    // What a commit's words name is asked of the board once: most of it is no card.
    // Each card with whose its events are: of a board kept private, for whoever may read it.
    let mut known: BTreeMap<String, Option<Source>> = BTreeMap::new();
    for one in places::noted::noted(dir, moved, was).await {
        let (Noted::Branched { item, .. } | Noted::Committed { item, .. } | Noted::Landed { item, .. }) =
            &one;
        if !known.contains_key(item) {
            let card = app.studio.board.card(item).await.ok().filter(|(board, _)| board.project == project);
            let source = card.map(|(board, _)| Source::actor("system").taking(board.reads.as_deref()));
            known.insert(item.clone(), source);
        }
        let Some(source) = known[item].clone() else { continue };
        match one {
            Noted::Branched { item, branch } => {
                let data = json!({ "card": item, "project": project, "branch": branch });
                says.push(("card.branched", source, data));
            }
            Noted::Committed { item, branch, commits, more } => {
                for (nth, commit) in commits.iter().enumerate() {
                    let mut data = of(commit);
                    (data["card"], data["project"], data["branch"]) =
                        (json!(item), json!(project), json!(branch));
                    // Those before the ones said are counted on the first of them.
                    if nth == 0 && more > 0 {
                        data["more"] = json!(more);
                    }
                    says.push(("card.committed", source.clone(), data));
                }
            }
            Noted::Landed { item, branch, commits } => {
                let Some(last) = commits.first() else { continue };
                let mut data = of(last);
                (data["card"], data["project"], data["branch"]) =
                    (json!(item), json!(project), json!(branch));
                if commits.len() > 1 {
                    data["count"] = json!(if commits.len() == MOST {
                        format!("{MOST} commits or more")
                    } else {
                        format!("{} commits", commits.len())
                    });
                    data["commits"] = commits.iter().map(of).collect();
                }
                says.push(("card.landed", source, data));
            }
        }
    }
    says
}

/// What an event says of a commit: whole and short, its first line, by whom and when.
fn of(commit: &Commit) -> Value {
    json!({
        "commit": commit.commit, "short": commit.commit.get(..7).unwrap_or(&commit.commit),
        "subject": commit.subject, "by": commit.author, "at": commit.at,
    })
}
