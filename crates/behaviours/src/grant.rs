//! From a grant to the end of the round.

use super::*;

/// A card's turn has come: a round of it begins (`std/lane-round`), and
/// what its ending comes to is done here.
pub(super) fn go(steps: &mut Steps, recheck: bool, recover: bool) -> Option<()> {
    let id = card_said(steps, "/data/as");
    // A place given to another, which asked by this card's name, is not the stage's to take (card 1645): a grant
    // that says nobody is from a pool kept from before it kept who asked, and taken as it was.
    let given_to = heard(steps, "/data/for");
    if id.is_empty() || (!given_to.is_null() && *given_to != own(steps)) {
        return Some(());
    }
    let (project, column, pool, channel) =
        (steps.text("project"), row_text(steps, "column"), steps.text("pool"), steps.text("channel"));
    let card = steps.step("card", "board.get", json!({ "id": id }))?;
    // Even a grant kept over a restart, or given immediately without
    // a pool, may follow an earlier request by an arbitrary interval.
    if recheck
        && card.ok
        && (card.at("/status") == column.as_str() || card.at("/status") == "doing")
        && truthy(card.at("/more/after"))
        && waits(steps, &id)?
    {
        if !pool.is_empty() {
            steps.must("gone", "emit", json!({ "topic": "pool.released", "pool": pool, "as": id }))?;
        }
        return ask_after(steps, &id);
    }
    let mut board = Did::skipped();
    if card.ok && row_text(steps, "next_after") == "merged" {
        board = steps.must("board", "board.list", json!({ "project": project }))?;
    }
    let ahead = ahead(steps, &id, &card, &board)?;
    let behind = ahead.text_or("/came", "") == "behind";
    let mut turn = Did::skipped();
    if !behind {
        turn = self::turn(steps, &card)?;
    }
    let handed = recover
        && turn.holds("/round/resumed")
        && card.at("/more/again/0") == "resumed"
        && !card.text_or("/more/again/1", "").is_empty();
    if handed {
        turn.out["round"]["note"] = card.at("/more/again/1").clone();
    }
    let mut round_due = turn.text_or("/came", "") == "round";
    // Taken from its column only where the rule takes it now: the rule may
    // have been paused, or the card given to a person, while it waited.
    let held_back =
        round_due && card.text_or("/status", "") == column && !ruling::taking(steps, &card, "waits")?;
    if held_back {
        round_due = false;
    }
    if !pool.is_empty() && !round_due {
        steps.must("gone", "emit", json!({ "topic": "pool.released", "pool": pool, "as": id }))?;
    }
    let waited = truthy(&heard_or(steps, "/data/waited", json!(false)));
    if card.ok && waited && !behind && !held_back {
        steps.must("taken", "emit", json!({ "topic": "card.taken", "card": id, "project": project }))?;
    }
    let mine = turn.holds("/mine");
    if mine && !card.text_or("/more/waiting", "").is_empty() && !waited {
        steps.must("caught_up", "emit", json!({ "topic": "card.taken", "card": id, "project": project }))?;
    }
    let mut taken = Did::skipped();
    if mine {
        let fields = json!({ "taken": column, "again": turn.at("/again") });
        taken = steps.step("mine", "board.update", json!({ "id": id, "fields": fields }))?;
    }
    if taken.failed && !channel.is_empty() {
        let body = format!(
            "{id} was not begun: the project's board keeps no `taken` of its cards, which is where a stage says \
             a card is its own while it is worked. Apply `std/board` to the project again, or give a board of \
             the project's own the fields `taken` (text) and `again` (list); then put the card in {column} again."
        );
        let detail = taken.error.clone().unwrap_or_default();
        steps.must(
            "unkept",
            "channel.post",
            json!({ "channel": channel, "body": body, "detail": detail }),
        )?;
    }
    if round_due && !mine {
        steps.step("told", "board.update", json!({ "id": id, "fields": { "again": turn.at("/again") } }))?;
    }
    // Where what its worker asks or reports for a person goes, as the
    // row and the card say when its round is begun.
    let asks = deciding::asks::of(
        &steps.about("row").as_object().cloned().unwrap_or_default(),
        &card.out.as_object().cloned().unwrap_or_default(),
    );
    // Given to the agent the rule says, in its history as the bot's doing,
    // before its round asks anybody: the round's turn goes to whom the
    // card names, as it always did.
    let mut given = Did::skipped();
    if round_due && !taken.failed {
        let mut asked = json!({
            "id": id, "column": column, "role": row_text(steps, "role"), "pick": row_text(steps, "picks"),
            "gives": row_text(steps, "gives"), "gives_to": row_or(steps, "gives_to", json!([])),
            "thread": format!("lane:{id}"),
        });
        if handed {
            // A named worker is gone. Give this round to the role without
            // looking up the old conversation or a line naming that worker.
            asked["thread"] = json!("");
            asked["gives"] = json!("role");
            asked["gives_to"] = json!([]);
        }
        given = steps.step("given", "agent.assign", asked)?;
        if handed && given.at("/came") == "nobody" {
            // The last worker may have left while this card waited in
            // the pool. Keep the handoff for the next arrangement.
            let pending = json!({
                "id": id, "fields": {"again": ["released", card.at("/more/again/1")]},
                "was": {"status": "doing", "taken": column, "assignee": null, "again": turn.at("/again")}
            });
            steps.step("pending", "board.update", pending)?;
            if !pool.is_empty() {
                steps.must("returned", "emit", json!({"topic":"pool.released", "pool":pool, "as":id}))?;
            }
            return Some(());
        }
    }
    let mut round = Did::skipped();
    if round_due && !taken.failed {
        let mut called = round_of(steps, &id, &card, &turn);
        // Given to an agent of another role a line of the rule names, the
        // card's work is asked of that role, whose agent the card names.
        if given.holds("/meant")
            && !given.text_or("/role", "").is_empty()
            && given.text_or("/role", "") != row_text(steps, "role")
        {
            called["with"]["role"] = given.at("/role").clone();
        }
        // On the card first, the round leaves saying it to this; in the
        // channel first, its agent's turn and the round say it there, as
        // they always did.
        called["with"]["posts"] = json!(if asks.first == "card" { "card" } else { "turn" });
        round = steps.step("round", "call", called)?;
    }
    if !round_due {
        return Some(());
    }
    steps.must("unasked", "agent.let_go", json!({ "under": format!("round-{id}") }))?;
    let now = steps.step("now", "board.get", json!({ "id": id }))?;
    let asked = json!({
        "gave": round.out,
        "failed": round.failed,
        "untaken": taken.failed,
        "tries": turn.at("/tries"),
        "reason": stage::reason(&round),
        "status": now.text_or("/status", ""),
        "here": column,
        "doing": "doing",
        "moved": now.or("/moved", json!([])),
        "heard": turn.at("/heard"),
        // Stopped as somebody gave it to another agent (`regiven`).
        "regiven": round.failed && now.at("/more/again/0") == "given",
    });
    let came = steps.decided("ended", "work.ended", asked)?;
    // Given by the rule to one agent and worked by another, which a row of
    // the card's list named for its work: it is given to the one that did it.
    let worked_by = round.text_or("/by", "");
    if given.holds("/given")
        && !round.failed
        && !worked_by.is_empty()
        && worked_by != given.text_or("/agent", "")
    {
        let to = json!({ "id": id, "column": column, "role": row_text(steps, "role"), "to": worked_by });
        steps.step("worked_by", "agent.assign", to)?;
    }
    // What its worker asks or reports for a person, where the round left
    // that to this: who leads the card, to be named, first.
    let on_card = round.text_or("/posts", "turn") == "card";
    let in_channel = asks.first == "channel";
    let mut saying = if on_card || in_channel { saying(&came, &round) } else { None };
    // Left with nobody's words, as where there was nobody to give it to, it
    // is said where the fleet reports, as the round said it.
    if let Some(("left", says, by)) = &saying
        && by.is_empty()
    {
        if on_card && !channel.is_empty() {
            // A card given again had which giving this is written down as `told` above, and a name is one decision.
            // Where that was not decided this keeps the name it always had: a round may be in hand as the program is
            // changed, and what comes after it finds what was done.
            let told = if mine { "told" } else { "left_told" };
            steps.step(told, "channel.post", json!({ "channel": channel, "body": says }))?;
        }
        saying = None;
    }
    // What other agents' turns in the round reported, each said the same
    // way, on the card first.
    let reported: Vec<(String, String)> = match on_card && !round.failed {
        true => round
            .or("/reported", json!([]))
            .as_array()
            .into_iter()
            .flatten()
            .map(|one| (shown(&one["by"]), shown(&one["says"])))
            .filter(|(_, says)| !says.trim().is_empty())
            .collect(),
        false => Vec::new(),
    };
    let mut lead = Did::skipped();
    if asks.lead && (saying.is_some() || !reported.is_empty()) {
        let by = saying.as_ref().map(|(_, _, by)| by.clone()).unwrap_or_default();
        lead = steps.must("lead", "record.lead", json!({ "id": id, "not": by }))?;
    }
    // The agent the rule gave the card to as it took it is its worker, and
    // never its lead, whoever did the work this round (an A/B test's
    // contender); one a person gave it to leads it, as before.
    let lead = match lead.text_or("/lead", "") {
        lead if given.holds("/given") && lead == given.text_or("/agent", "") => String::new(),
        lead => lead,
    };
    // Said in the channel by its agent and the round, there is only the
    // lead to name there, where there is one.
    if in_channel && lead.is_empty() {
        saying = None;
    }
    let mut asked_at = Value::Null;
    if came.holds("/asks") {
        let mut said = json!({
            "topic": "card.asked", "card": id, "project": project, "asker": came.at("/asker"),
            "question": came.at("/question"),
        });
        // Said on the card first, the question names the card's lead there.
        if saying.is_some() && asks.first == "card" && !lead.is_empty() {
            said["naming"] = json!([lead]);
        }
        asked_at = steps.must("asked", "emit", said)?.at("/seq").clone();
    }
    let seq = shown(heard(steps, "/seq"));
    let said = |kind: &str, says: &str, by: &str, at: &Value| {
        // The lead is not named to itself.
        let lead = if lead == by { String::new() } else { lead.clone() };
        json!({
            "project": project, "item": id, "by": by, "kind": kind, "says": says,
            "channel": channel, "first": asks.first, "wait": asks.wait.clone().unwrap_or_default(),
            "then": asks.then, "lead": lead, "posted": kind == "asked",
            "after": if at.is_null() { json!(0) } else { at.clone() },
            "moved": now.or("/moved", json!([])),
        })
    };
    if let Some((kind, says, by)) = &saying {
        let mut with = said(kind, says, by, &asked_at);
        with["asking"] = json!(seq);
        let started =
            json!({ "blueprint": crate::asks::NAME, "as": format!("asks-{id}-{seq}"), "with": with });
        steps.must("asks", "start", started)?;
    }
    for (nth, (by, says)) in reported.iter().enumerate() {
        let mut with = said("report", says, by, &Value::Null);
        with["asking"] = json!(format!("{seq}-{}", nth + 1));
        let started = json!({ "blueprint": crate::asks::NAME, "as": format!("asks-{id}-{seq}-{}", nth + 1), "with": with });
        steps.must(&format!("asks-{}", nth + 1), "start", started)?;
    }
    if came.holds("/left") {
        let left_as = round.or("/left_as", json!(""));
        let mut said = json!({
            "topic": "card.left", "card": id, "project": project, "why": came.at("/leaves"), "as": left_as,
        });
        // Why is in its agent's words, but where there was nobody to give it to or it is an external
        // agent's to take up: whose they are is kept with what tells of it, whoever has the card since.
        let agent = round.text_or("/by", "");
        if !agent.is_empty() && !matches!(left_as.as_str(), Some("nobody" | "external")) {
            said["agent"] = json!(agent);
        }
        steps.must("left", "emit", said)?;
    }
    let ended_as = came.text_or("/came", "");
    let mut given = Did::skipped();
    if ended_as == "again" {
        given = steps.step(
            "given_again",
            "board.update",
            json!({ "id": id, "fields": { "again": came.at("/again") } }),
        )?;
    }
    if given.ok {
        let said = json!({ "topic": "stage.again", "card": id, "project": project, "stage": column });
        steps.must("once_more", "emit", said)?;
    }
    if !pool.is_empty() && ended_as == "freed" {
        steps.must("freed", "emit", json!({ "topic": "pool.released", "pool": pool, "as": id }))?;
    }
    // Given to another agent while it was worked: its place is given back
    // and its turn asked for again, for that agent.
    if ended_as == "given" {
        if !pool.is_empty() {
            steps.must(
                "regiven_freed",
                "emit",
                json!({ "topic": "pool.released", "pool": pool, "as": id }),
            )?;
        }
        let said = json!({ "topic": "stage.again", "card": id, "project": project, "stage": column });
        steps.must("regiven_again", "emit", said)?;
    }
    Some(())
}

/// What its worker asks or reports for a person, of what its round came
/// to: what it is (`asked`, `left`, `report`), what is said, and whose
/// words it is. Its question; why it is left for a person; or what it did,
/// where it was handed on and said something. Nothing where a round from
/// before gave none of it.
fn saying(came: &Did, round: &Did) -> Option<(&'static str, String, String)> {
    if round.failed {
        return None;
    }
    let by = round.text_or("/by", "");
    let (kind, said, by) = if came.holds("/asks") {
        let asker = came.text_or("/asker", "");
        ("asked", came.text_or("/question", ""), if by.is_empty() { asker } else { by })
    } else if came.holds("/left") {
        let says = round.text_or("/says", "");
        ("left", if says.trim().is_empty() { came.text_or("/leaves", "") } else { says }, by)
    } else if came.text_or("/came", "") == "done" && round.at("/again") != &json!(true) {
        ("report", round.text_or("/reply", ""), by)
    } else {
        return None;
    };
    (!said.trim().is_empty()).then_some((kind, said, by))
}

/// What the round of a card is called with: the row's say of how it is
/// worked, where its place came from, what the project lays into it, and
/// what its turn came to (`turn.round`) beside.
fn round_of(steps: &Steps, id: &str, card: &Did, turn: &Did) -> Value {
    let mut with = json!({
        "project": steps.text("project"),
        "item": id,
        "channel": steps.text("channel"),
        "role": row_text(steps, "role"),
        "picks": row_text(steps, "picks"),
        "after_restart": row_text(steps, "after_restart"),
        "restarts": row(steps, "restarts"),
        "refused_means": row_or(steps, "refused_means", json!("note")),
        "finish": row_or(steps, "finish", json!([])),
        "later": row_or(steps, "later", json!([])),
        "lasts": row_or(steps, "lasts", json!("")),
        "again_most": row_or(steps, "again_most", json!(1)),
        "branch": row_text(steps, "branch"),
        "from": row_text(steps, "column"),
        "push": row(steps, "push"),
        "fetch": row(steps, "fetch"),
        "base": row_text(steps, "base"),
        "remote": row_text(steps, "remote"),
        "key": row_text(steps, "key"),
        "place": steps.text("pool"),
        "segments": turn.or("/rows", steps.about("segments")),
        "of": { "stage": row_text(steps, "title") },
        "at": card.or("/more/at", json!([])),
        "most_done": row(steps, "most"),
        "most_of": row_text(steps, "id"),
    });
    if let (Some(with), Some(round)) = (with.as_object_mut(), turn.at("/round").as_object()) {
        with.extend(round.clone());
    }
    json!({ "blueprint": "std/lane-round", "as": format!("round-{id}"), "with": with })
}

pub(super) fn turn(steps: &mut Steps, card: &Did) -> Option<Did> {
    let asked = json!({
        "found": card.ok,
        "status": card.text_or("/status", ""),
        "here": row_text(steps, "column"),
        "doing": "doing",
        "taken": card.text_or("/more/taken", ""),
        "again": card.or("/more/again", json!([])),
        "moved": card.or("/moved", json!([])),
        "most": row(steps, "rounds"),
        "to": row(steps, "pass"),
        "else_to": "review",
        "at": heard(steps, "/seq"),
        "rows": steps.about("segments"),
    });
    steps.decided("turn", "work.turn", asked)
}
