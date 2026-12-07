//! What a blueprint reads of what history keeps: `board.activity`, what
//! happened to a project's cards since a time, newest first, each change
//! with its card, who did it and when. Read as the board's Analytics read
//! it (`Analytics::window`, over [`crate::feed`]): the same lines, the
//! same kinds, the same check of who may read the board, and nothing kept
//! for it. So a blueprint that writes what changed somewhere (a day's
//! note) is handed the changes, and works nothing out from the cards.

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use kernel::{BoxFut, Error, Fields, Result};
use runner::{ActionCx, ActionError, ActionResult, Registry};
use serde_json::{Value, json};

use crate::{Analytics, feed, kinds, time_of};

/// Adds `board.activity`.
pub fn register(registry: &mut Registry, analytics: Analytics) {
    registry.add_fn(
        ActionSpec::new(
            "board.activity",
            "What happened to a project's cards since a time, newest first: each card made, moved, given to \
             somebody, commented on and finished, with who did it and when, as the board's Analytics show it.",
        )
        .arg("project", T::String, "which project (default: this instance's)")
        .arg(
            "since",
            T::Any,
            "only what happened at or after this time: milliseconds since 1970, or how far back from now, as `1d` \
             or `12h`. Everything where nothing is said",
        )
        .arg("until", T::Any, "only what happened at or before this time, said as `since` is")
        .arg(
            "kinds",
            T::List,
            "only changes of these kinds, a change of any of them: `made`, `moved`, `finished`, `assigned`, \
             `labelled`, `changed`, `commented`, `merged`, `worked`, `removed`, `attached` or `other`. A card \
             finished was moved, and one given to somebody was changed. Every kind where none is said",
        )
        .arg("card", T::String, "only what happened to this card, by its id")
        .arg(
            "by",
            T::String,
            "only what this one did: an actor (`user:<id>`, `agent:<name>`, or `system` for the factory's bot), a \
             person by the name on their account, or an agent by its name",
        )
        .arg(
            "limit",
            T::Int,
            "how many changes at most: 50 where nothing is said, and never more than 200; `next` says where the \
             rest go on",
        )
        .arg("before", T::String, "the `next` a call before was answered with: the changes after the last it gave")
        .capability("board:read")
        .output(
            "changes",
            "the changes, newest first, each with its card's `id` and `title`, its `kind`, `at` (milliseconds), who \
             did it (`who`, by name, and `actor`) and the sentence its history says (`said`); a card moved or \
             finished with the column it left (`from`) and came to (`to`), one made with the column it was put in \
             (`to`), one given with whom to (`assignee`, nothing where it was taken from somebody), and something \
             said on one with the words (`comment`)",
        )
        .output("count", "how many changes there are")
        .output("next", "where the changes go on past these, to give as `before`; nothing where these are the last")
        .output("finished", "the board's last column, where a card is finished")
        .idempotent(),
        move |cx, args| -> BoxFut<'static, ActionResult> {
            let analytics = analytics.clone();
            Box::pin(async move { activity(&analytics, &cx, &args).await.map_err(ActionError::from) })
        },
    );
}

/// What a step says `name` is, as text: a word, or a number.
fn said(args: &Fields, name: &str) -> Result<Option<String>> {
    match args.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(said)) => Ok(Some(said.clone()).filter(|said| !said.trim().is_empty())),
        Some(Value::Number(number)) => Ok(Some(number.to_string())),
        Some(other) => Err(Error::invalid(format!(
            "`{name}` is a time in milliseconds, or how far back from now, as `1d`; it was given {other}"
        ))),
    }
}

async fn activity(analytics: &Analytics, cx: &ActionCx, args: &Fields) -> Result<Value> {
    let project = match said(args, "project")?.or_else(|| cx.project().map(str::to_string)) {
        Some(project) => project,
        None => {
            return Err(Error::invalid("which project? give `project`, or apply this blueprint within one"));
        }
    };
    let by = cx.principal();
    // Whoever may not read the board is told so before anything asked is looked at.
    let board = studio::board::BOARD;
    let table = analytics.table(&project, board, by).await?;
    let now = analytics.now();
    let mut held = feed::Held {
        since: time_of(said(args, "since")?.as_ref(), now, "since")?,
        until: time_of(said(args, "until")?.as_ref(), now, "until")?,
        record: said(args, "card")?,
        ..feed::Held::default()
    };
    for kind in args.get("kinds").and_then(Value::as_array).into_iter().flatten() {
        let kind = kind
            .as_str()
            .ok_or_else(|| Error::invalid(format!("`kinds` is a list of words; {kind} is none")))?;
        kinds::known(kind).map_err(Error::invalid)?;
        held.kinds.push(kind.to_string());
    }
    if let Some(who) = said(args, "by")? {
        held.by = Some(analytics.actor_of(&who, by).await);
    }
    let after =
        said(args, "before")?.map(|said| feed::After::read(&said)).transpose().map_err(Error::invalid)?;
    let limit = match args.get("limit").and_then(Value::as_i64) {
        Some(limit) if limit < 1 => return Err(Error::invalid("`limit` is how many changes, at least 1")),
        Some(limit) => usize::try_from(limit).unwrap_or(feed::MOST).min(feed::MOST),
        None => feed::USUAL,
    };
    let (window, last) = analytics.window((&project, board), &table, held, after, limit).await?;
    let changes: Vec<Value> = window.lines.iter().map(change).collect();
    Ok(json!({ "changes": changes, "count": changes.len(), "next": window.next, "finished": last }))
}

/// One line of a card's history, as a change a blueprint reads.
fn change(line: &feed::Line) -> Value {
    let title =
        line.title.clone().or_else(|| line.data.get("title").and_then(Value::as_str).map(str::to_string));
    let mut change = json!({
        "id": line.record, "title": title, "kind": line.kind, "at": line.ts,
        "who": line.who, "actor": line.actor, "said": line.said,
    });
    let data = &line.data;
    let mut carry = |from: &str, to: &str| {
        if let Some(value) = data.get(from) {
            change[to] = value.clone();
        }
    };
    match line.kind {
        "moved" | "finished" => {
            carry("from", "from");
            carry("to", "to");
        }
        "made" => carry("status", "to"),
        "assigned" => change["assignee"] = data.get("assignee").cloned().unwrap_or(Value::Null),
        "commented" => carry("body", "comment"),
        _ => {}
    }
    change
}
