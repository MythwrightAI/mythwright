//! A project's features, carried into cards of its board as the daemon
//! starts.
//!
//! A feature was a record of a project's `features` (a table of its own,
//! `std/features`), with an instance of its own (`std/feature`) that had
//! an agent plan it, waited for a person to accept the plan, and made its
//! cards, each saying it was part of the feature (`part_of`, the feature's
//! id). Grouping is the board's now: any card may be part of another, and
//! a card's kind (Feature, Task, …) is one the board's people define. So
//! each feature becomes a card of the board, of kind Feature (the kind
//! called so, taken from what ships where the board has none, which is
//! said), in the board's first column, or its last where the feature was
//! done; the cards that were part of it, that it made or gathers, are made
//! part of that card; a segment of the fleet's that went by the feature
//! goes by the card. The card says what it was carried from, its plan as it
//! was written, and that whatever looked after it was stopped. Then
//! everything `std/features` and `std/feature` ran for the project is
//! stopped (`retired`), and the project's channel is told once. The
//! `features` table is left as it was, to be read.
//!
//! Each feature is carried once, and a start stopped anywhere carries the
//! rest at the next: what became of each is kept in the journal that keeps
//! the project's records ([`NAMESPACE`]); a card added and not yet kept is
//! found again by what was said as it was added (`doing` of
//! `board.item.created`), from where the journal was when its adding began.
//! A card's kind is given after the board is grown and has the field
//! ([`kinded`]).

use behaviours::board::{KINDS, kinds};
use conductor::{Engine, InstanceFilter};
use journal::{EventQuery, Journal};
use kernel::{Principal, Source};
use serde_json::{Map, Value, json};
use studio::board::{Changes, New, Through};
use studio::defaults::BY;
use studio::{Collection, Studio};

/// What became of each feature, by `<project>/<feature>`; and that the
/// project was told, by `<project>`.
pub const NAMESPACE: &str = "features.carried";

/// What carried features.
const FEATURES: &str = "std/features";
const FEATURE: &str = "std/feature";

/// What a card added for a feature says it is, as it is added.
fn mark(feature: &str) -> String {
    format!("carried {feature}")
}

/// Carries every project's features into cards of its board.
pub async fn take_up(engine: &Engine, studio: &Studio) {
    let Ok(projects) = studio.projects.list().await else { return };
    for project in projects {
        let id = project.id.as_str();
        let Ok(Some(table)) = studio.collections.find(id, "features").await else { continue };
        let Some(owner) = table.owner.clone() else { continue };
        let Ok(instance) = engine.instance(&owner).await else { continue };
        if instance.behaviour.split('@').next() != Some(FEATURES) || !studio.board.exists(id).await {
            continue;
        }
        // Carried, and told so, at a start before: nothing runs for features since, so nothing is owed.
        let told = studio.collections.journal_of(id).kv_get(NAMESPACE, id).await.ok().flatten().is_some();
        if told && !instance.status.is_live() {
            continue;
        }
        carry(engine, studio, id, &table, &owner).await;
    }
}

/// What is kept of one feature.
async fn kept(journal: &Journal, key: &str) -> Map<String, Value> {
    journal
        .kv_get(NAMESPACE, key)
        .await
        .ok()
        .flatten()
        .and_then(|kept| kept.as_object().cloned())
        .unwrap_or_default()
}

async fn keep(journal: &Journal, key: &str, kept: &Map<String, Value>) {
    let _ = journal.kv_set(NAMESPACE, key, &Value::Object(kept.clone())).await;
}

async fn carry(engine: &Engine, studio: &Studio, project: &str, table: &Collection, owner: &str) {
    let journal = studio.collections.journal_of(project);
    let Ok(features) = studio.collections.records(table).await else { return };
    let system = Principal::system();
    let Ok(columns) = studio.board.columns(project).await else { return };
    let (first, last) = (columns.first().cloned(), columns.last().cloned());
    let done = table.field("status").and_then(|field| field.of.last().cloned());
    let alive = live(engine, project).await;
    let mut carried = Vec::new();
    for feature in &features {
        let key = format!("{project}/{}", feature.id);
        let mut now = kept(&journal, &key).await;
        let title = feature.data.get("title").map(kernel::text::display).unwrap_or_default();
        let card = match now.get("card").and_then(Value::as_str) {
            Some(card) => card.to_string(),
            None => {
                let after = match now.get("after").and_then(Value::as_u64) {
                    Some(after) => after,
                    None => {
                        let after = journal.last_seq();
                        now.insert("after".into(), json!(after));
                        keep(&journal, &key, &now).await;
                        after
                    }
                };
                let found = added(&journal, after, &mark(&feature.id)).await;
                let card = match found {
                    Some(card) => card,
                    None => {
                        let finished = done.is_some()
                            && feature.data.get("status").and_then(Value::as_str) == done.as_deref();
                        let new = New {
                            title: if title.trim().is_empty() { feature.id.clone() } else { title.clone() },
                            body: feature.data.get("body").map(kernel::text::display).unwrap_or_default(),
                            status: if finished { last.clone() } else { first.clone() },
                            labels: Vec::new(),
                            more: Map::new(),
                        };
                        let through = Through {
                            behaviour: FEATURES.into(),
                            source: Source::instance(owner),
                            wrote: None,
                            decided: None,
                            had: None,
                            doing: Some(mark(&feature.id)),
                            uncounted: false,
                        };
                        match studio.board.add_through(project, new, &system, &through).await {
                            Ok(item) => item.id,
                            Err(_) => continue,
                        }
                    }
                };
                now.insert("card".into(), json!(card));
                keep(&journal, &key, &now).await;
                card
            }
        };
        let parts = parted(studio, project, &feature.id, &feature.data, &card).await;
        regrouped(studio, project, &feature.id, &card).await;
        if !now.get("said").and_then(Value::as_bool).unwrap_or(false) {
            let ran = alive.iter().any(|one| one.1 == feature.id);
            let body = said(&feature.id, &feature.data, parts, ran);
            if studio.records.comment(&card, &body, true, &system, None).await.is_ok() {
                now.insert("said".into(), json!(true));
                keep(&journal, &key, &now).await;
            }
        }
        carried.push((title, card));
    }
    for (instance, _) in &alive {
        let _ = engine.stop_retired(instance).await;
    }
    told(engine, studio, project, &journal, &carried).await;
}

/// What `std/features` and `std/feature` are running for `project`: each
/// by its id, with the feature it looks after (none for the table's own).
async fn live(engine: &Engine, project: &str) -> Vec<(String, String)> {
    let filter = InstanceFilter {
        live_only: true,
        project: Some(project.to_string()),
        limit: 100_000,
        ..InstanceFilter::default()
    };
    let mut found = Vec::new();
    for one in engine.instances(filter).await.unwrap_or_default() {
        match one.behaviour.split('@').next() {
            Some(FEATURES) => found.push((one.id.clone(), String::new())),
            Some(FEATURE) => {
                let feature = one.params.get("id").and_then(Value::as_str).unwrap_or_default().to_string();
                found.push((one.id.clone(), feature));
            }
            _ => {}
        }
    }
    found
}

/// The card added for a feature after `after` that says `mark`, where one was.
async fn added(journal: &Journal, after: u64, mark: &str) -> Option<String> {
    let mut from = after;
    loop {
        let query = EventQuery {
            after: from,
            topics: "board.item.created".into(),
            limit: 500,
            ..EventQuery::default()
        };
        let page = journal.read(query).await.ok()?;
        let last = page.last()?.seq;
        if let Some(found) =
            page.iter().find(|event| event.data.get("doing").and_then(Value::as_str) == Some(mark))
        {
            return found.data.get("id").and_then(Value::as_str).map(str::to_string);
        }
        from = last;
    }
}

/// Makes the cards that were part of `feature` part of `card`: those that
/// said so, those it made and those it gathers that say they are part of
/// nothing. How many they are.
async fn parted(
    studio: &Studio,
    project: &str,
    feature: &str,
    data: &Map<String, Value>,
    card: &str,
) -> usize {
    let Ok(cards) = studio.board.list(project).await else { return 0 };
    let named = |field: &str| -> Vec<String> {
        data.get(field)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_string)
            .collect()
    };
    let (made, gathers) = (named("cards"), named("gathers"));
    let mut parts = 0;
    for one in cards.iter().filter(|one| one.id != card) {
        let part_of = one.card.more.get("part_of").and_then(Value::as_str).unwrap_or_default();
        let ours = part_of == feature || part_of == card;
        let unsaid = part_of.trim().is_empty() && (made.contains(&one.id) || gathers.contains(&one.id));
        if !ours && !unsaid {
            continue;
        }
        parts += 1;
        if part_of != card {
            let mut more = Map::new();
            more.insert("part_of".into(), json!(card));
            let changes = Changes { more, ..Changes::default() };
            let _ = studio.board.update(&one.id, changes, &Principal::system()).await;
        }
    }
    parts
}

/// A segment of the fleet's that went by the feature goes by its card.
async fn regrouped(studio: &Studio, project: &str, feature: &str, card: &str) {
    let Ok(Some(_)) = studio.collections.find(project, "segments").await else { return };
    let Ok(rows) = studio.records.list(project, "segments", &Principal::system()).await else { return };
    for row in rows.iter().filter(|row| row.data.get("part_of").and_then(Value::as_str) == Some(feature)) {
        let mut fields = Map::new();
        fields.insert("part_of".into(), json!(card));
        let _ = studio.records.update(&row.id, fields, &Principal::system(), None).await;
    }
}

/// What the card says of the feature it was carried from.
fn said(feature: &str, data: &Map<String, Value>, parts: usize, ran: bool) -> String {
    let status = data.get("status").and_then(Value::as_str).unwrap_or("backlog");
    let mut body = format!(
        "This card was the feature `{feature}` (it was in {status}), carried here as features became cards: it is \
         of kind Feature, and {}.",
        match parts {
            0 => "no card is part of it yet".to_string(),
            1 => "the one card that was part of it is part of it here".to_string(),
            many => format!("the {many} cards that were part of it are part of it here"),
        }
    );
    if ran {
        body.push_str(
            " What planned it and waited for its plan to be accepted no longer runs, and was stopped: to have it \
             planned into cards, ask an agent here, and the cards it adds are part of this one.",
        );
    }
    let plan = data.get("plan").map(kernel::text::display).unwrap_or_default();
    if !plan.trim().is_empty() {
        body.push_str(&format!("\n\nIts plan, as it was written:\n\n{}", plan.trim()));
    }
    let question = data.get("question").map(kernel::text::display).unwrap_or_default();
    if !question.trim().is_empty() {
        body.push_str(&format!("\n\nWhat was asked on it and not answered: {}", question.trim()));
    }
    body
}

/// Says once in the project's channel which features became which cards.
async fn told(
    engine: &Engine,
    studio: &Studio,
    project: &str,
    journal: &Journal,
    carried: &[(String, String)],
) {
    if carried.is_empty() || journal.kv_get(NAMESPACE, project).await.ok().flatten().is_some() {
        return;
    }
    let listed: Vec<String> = carried.iter().map(|(title, card)| format!("{title} ({card})")).collect();
    let body = format!(
        "`{project}`'s features are cards of its board now, each of kind Feature, with the cards that were part of \
         it part of it: {}. Its `features` table is left as it was, to be read; what planned features no longer \
         runs. A card is grouped under another by its Part of, and any card can be planned into cards by asking an \
         agent on it.",
        listed.join(", ")
    );
    crate::grown::post(engine, studio, project, &body).await;
    let _ = journal.kv_set(NAMESPACE, project, &json!({ "told": true })).await;
}

/// Gives each card carried from a feature the kind Feature, once the board
/// has kinds: the kind called so, or the one that ships as `feature`,
/// taken where the board has neither (and said, the first time).
pub async fn kinded(engine: &Engine, studio: &Studio) {
    let Ok(projects) = studio.projects.list().await else { return };
    let system = Principal::system();
    for project in projects {
        let id = project.id.as_str();
        let journal = studio.collections.journal_of(id);
        let prefix = format!("{id}/");
        let Ok(all) = journal.kv_list(NAMESPACE).await else { continue };
        let owed: Vec<(String, Map<String, Value>)> = all
            .into_iter()
            .filter(|(key, _)| key.starts_with(&prefix))
            .filter_map(|(key, kept)| Some((key, kept.as_object()?.clone())))
            .filter(|(_, kept)| kept.get("card").is_some() && kept.get("kinded").is_none())
            .collect();
        if owed.is_empty() {
            continue;
        }
        let Ok(Some(_)) = studio.collections.find(id, KINDS).await else { continue };
        let Some(kind) = feature_kind(engine, studio, id).await else { continue };
        for (key, mut kept) in owed {
            let card = kept.get("card").and_then(Value::as_str).unwrap_or_default().to_string();
            let mut more = Map::new();
            more.insert("kind".into(), json!(kind));
            let changes = Changes { more, ..Changes::default() };
            if studio.board.update(&card, changes, &system).await.is_ok() {
                kept.insert("kinded".into(), json!(true));
                keep(&journal, &key, &kept).await;
            }
        }
    }
}

/// The board's kind for what was a feature, by its id.
async fn feature_kind(engine: &Engine, studio: &Studio, project: &str) -> Option<String> {
    let system = Principal::system();
    let rows = studio.records.list(project, KINDS, &system).await.ok()?;
    let is_feature = |data: &Map<String, Value>| {
        data.get(BY).and_then(Value::as_str) == Some("feature")
            || kernel::text::slug(&data.get("title").map(kernel::text::display).unwrap_or_default())
                == "feature"
    };
    if let Some(found) = rows.iter().find(|row| is_feature(&row.data)) {
        return Some(found.id.clone());
    }
    let shipped: Vec<Map<String, Value>> =
        kinds().as_array().into_iter().flatten().filter_map(|row| row.as_object().cloned()).collect();
    let made = studio
        .records
        .take_defaults((project, KINDS), &shipped, &["feature".to_string()], BY, &system)
        .await
        .ok()?;
    let made = made.first()?.id.clone();
    let body = format!(
        "`{project}`'s board had no kind called Feature, which the cards its features became are: it was given \
         that kind, as it ships. Kinds are the board's own to add, call something else or take away."
    );
    crate::grown::post(engine, studio, project, &body).await;
    Some(made)
}
