//! A board's rules as whoever may read the board is shown them: each
//! column's rules in sentences with the bot's name, what a rule that
//! moves cards into a column says there, and the figures they are said
//! with (`deciding::rules::said`). Read from the project's `stages`, its
//! board and its agents as they are now; nothing is kept for it. What the
//! client's column menu, `GET /api/board/{project}/rules` and `mw board
//! rules` say.
//!
//! It came out of `agents` when that crate was at its ceiling: it asks the
//! agents only who could take work, as anybody may.

use std::collections::BTreeMap;

use deciding::rules::{BoardRules, CardAt, RoleHas, Ruled, called, said};
use kernel::{Principal, Result};
use serde_json::{Value, json};
use typed::depends::{FREED_TO, Freed};

use agents::{Agents, Order};
use studio::Studio;

/// The table whose rows are a board's rules.
const STAGES: &str = "stages";

/// The rules of `project`'s board as `by` is shown them. A board whose
/// project has no `stages` has no rules, and every column says so by
/// saying nothing.
pub async fn rules(agents: &Agents, studio: &Studio, project: &str, by: &Principal) -> Result<Value> {
    by.require("board:read")?;
    studio.collections.get(project, studio::board::BOARD).await?.may_read(by)?;
    let columns = studio.board.columns(project).await?;
    let rows = match studio.collections.get(project, STAGES).await {
        Ok(stages) if stages.may_read(by).is_ok() => studio.collections.records(&stages).await?,
        _ => Vec::new(),
    };
    let rules: Vec<Ruled> = rows.iter().map(|row| Ruled::of(&row.id, &row.data)).collect();
    let mut roles = BTreeMap::new();
    for rule in &rules {
        if roles.contains_key(&rule.role) {
            continue;
        }
        let could = agents.could_take(Some(project), Some(&rule.role), &[], Order::First).await?;
        let ours: Vec<_> = could.iter().filter(|one| one.slot.project.as_deref() == Some(project)).collect();
        let free = ours.iter().filter(|one| one.in_hand == 0).count();
        roles.insert(rule.role.clone(), RoleHas { count: ours.len() as i64, free: free as i64 });
    }
    let cards = studio
        .board
        .list(project)
        .await?
        .iter()
        .map(|card| CardAt {
            status: card.status.clone(),
            taken: card.more.get("taken").and_then(Value::as_str).unwrap_or_default().to_string(),
            assignee: card.assignee.clone().unwrap_or_default(),
        })
        .collect();
    // The factory's bot in a project is that project's conductor: what its rules do, it does.
    let bot = studio.channels.speaker.name_in(Some(project));
    let board = BoardRules { bot: bot.clone(), columns, rules, roles, cards };
    let mut columns = said(&board);
    if let Some(brings) = freed(studio, project, &bot).await?
        && let Some(ready) = columns.iter_mut().find(|column| column.column == FREED_TO)
    {
        ready.brings.push(brings);
    }
    Ok(json!({ "project": project, "bot": bot, "columns": columns }))
}

/// What Ready says where the board moves a card freed there (`freed` of its dependency, card 1079): the bot
/// brings a card from Backlog once the last card it waits on is done, as whoever chose that may.
async fn freed(studio: &Studio, project: &str, bot: &str) -> Result<Option<String>> {
    let board = studio.collections.get(project, studio::board::BOARD).await?;
    let Some(freed) = typed::depends::pair(&board.fields)
        .and_then(|pair| board.field(&pair.by).and_then(Freed::moving).cloned())
    else {
        return Ok(None);
    };
    let Some(from) = typed::depends::freed_from(&typed::boarded::columns_of(&board)).map(called) else {
        return Ok(None);
    };
    let who = match studio.identity.holder(&freed.by).await? {
        Some(chooser) => chooser.name,
        None => format!("{} (nobody here any more, so nothing is moved)", freed.by),
    };
    Ok(Some(format!(
        "{bot} brings a card here from {from} once the last card it waits on is done, on this board or another, as \
         {who} chose and may"
    )))
}
