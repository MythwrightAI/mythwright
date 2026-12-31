//! The actions that ask what a card keeps beyond where it is, and what
//! follows from it, asked by what looks after the cards of a board
//! (`std/cards`). What is decided is the kernel's (`kernel::cards`,
//! offered as `studio::cards`); what is here reads the rows.

use behaviour::ActionSpec;

use behaviour::ValueType as T;
use kernel::ErrorKind;
use runner::{ActionError, Registry};
use serde_json::{Value, json};

use kernel::cards::{Awaited, Came, Columns, Kept, Row, Said, after, came, held, said, turn};

use crate::actions::{add, project_of, text};
use studio::{Item, Studio};

/// A project's cards as [`held`] reads them, and whether its board keeps
/// what a card waits for. Where it keeps it, [`held`] takes only the cards
/// that say they wait on others, and only those are read
/// ([`studio::board::Board::waiting`]): the board read whole for each card
/// that was finished cost the more the more cards there were beside it.
async fn rows(studio: &Studio, project: &str) -> Result<(Vec<Row>, bool), ActionError> {
    let keeps = keeps_waiting(studio, project).await;
    let cards = match keeps {
        true => studio.board.waiting(project).await?,
        false => studio.board.list(project).await?,
    };
    let rows = cards.iter().map(|card| Row { id: card.id.clone(), kept: Kept::of(&card.status, &card.more) });
    Ok((rows.collect(), keeps))
}

/// Whether a project's board declares the field a card says what it
/// waits for in.
async fn keeps_waiting(studio: &Studio, project: &str) -> bool {
    match studio.collections.get(project, studio::board::BOARD).await {
        Ok(board) => board.fields.iter().any(|field| field.name == "waiting"),
        Err(_) => false,
    }
}

fn kept_of(card: &Item) -> Kept {
    Kept::of(&card.status, &card.more)
}

pub(crate) fn register(registry: &mut Registry, studio: &Studio) {
    // Before std/chain@4 the timer carried no move count. Its key still
    // names the event that began the wait, even after run logs expire.
    add(
        registry,
        studio,
        ActionSpec::new(
            "chain.visit",
            "Recover the visit a chain timer was started for from the card's history.",
        )
        .deciding()
        .required("id", T::String, "the card")
        .required("later", T::String, "the child timer that said its time was over")
        .capability("board:read")
        .output("visit", "the move count at the event that started the timer, absent for an unknown timer")
        .idempotent(),
        |studio, cx, args| async move {
            let id = text(&args, "id").unwrap_or_default();
            let timer = text(&args, "later").unwrap_or_default();
            let child = match cx.engine().process(&timer).await {
                Ok(child) if child.parent.as_deref() == Some(cx.process()) => child,
                Ok(_) => return Ok(json!({})),
                Err(e) if e.kind == ErrorKind::NotFound => return Ok(json!({})),
                Err(e) => return Err(e.into()),
            };
            let prefix = format!("later-{id}-");
            let Some(seq) = child.key.strip_prefix(&prefix).and_then(|seq| seq.parse::<u64>().ok()) else {
                return Ok(json!({}));
            };
            let card = match studio.board.get(&id).await {
                Ok(card) => card,
                Err(e) if e.kind == ErrorKind::NotFound => return Ok(json!({})),
                Err(e) => return Err(e.into()),
            };
            if child.project.as_deref() != Some(card.project.as_str()) {
                return Ok(json!({}));
            }
            // Include the move itself for a wait begun by board.item.moved.
            let history = studio.record_history(&id).await?;
            let visit = history
                .iter()
                .rev()
                .filter(|line| line.seq <= seq && line.topic == "board.item.moved")
                .find_map(|line| line.data["moves"].as_u64())
                .unwrap_or(0);
            Ok(json!({ "visit": visit }))
        },
    );

    add(
        registry,
        studio,
        ActionSpec::new(
            "board.came",
            "Say what a card's being moved means for what the card keeps: that it was taken to be worked, sent \
             back (to where cards are worked, or from where work is looked over to any column the board has \
             before that one), finished, or nothing; whether a question on it is settled by the move; and, of \
             one that is finished, which cards wait on it.",
        )
        .deciding()
        .required("id", T::String, "the card")
        .required("from", T::String, "the column it was moved from")
        .required("to", T::String, "the column it was moved to")
        .required("by_hand", T::Bool, "whether somebody moved it, and no blueprint did")
        .arg("uncounted", T::Bool, "the move said it sends it back for something other than a verdict on its work (`uncounted` of the move): it is not counted")
        .arg("given", T::Int, "how many more rounds than its stage allows the move gave it (`given` of the move): a move that gives any is not counted")
        .required("worked", T::String, "the column cards are worked in")
        .required("looked", T::String, "the column work is looked over in: a card put from there to where cards are worked was sent back")
        .required("done", T::String, "the column a card is finished in")
        .capability("board:read")
        .output("came", &format!("{}: first put where cards are worked; sent back to be worked again; finished; or anything else", Came::words()))
        .output("settles", "whether what was asked on the card is settled by the move: somebody moved it while a question was open")
        .output("rounds", "how many times it has now been sent back, where `came` is `back`")
        .output("rests", "whether it is finished and still says it waits for something")
        .output("holds", "where it is finished, the cards that wait on it, by id")
        .idempotent(),
        |studio, _cx, args| async move {
            let word = |key: &str| text(&args, key).unwrap_or_default();
            let card = studio.board.get(&word("id")).await?;
            let (worked, looked, done) = (word("worked"), word("looked"), word("done"));
            // The columns before where work is looked over, on this board;
            // none where the board has no such column.
            let board = studio.board.columns(&card.project).await.unwrap_or_default();
            let before: Vec<&str> = match board.iter().position(|column| *column == looked) {
                Some(at) => board[..at].iter().map(String::as_str).collect(),
                None => Vec::new(),
            };
            let columns = Columns { worked: &worked, looked: &looked, done: &done, before: &before };
            let flag = |key: &str| args.get(key).and_then(Value::as_bool).unwrap_or(false);
            let given = args.get("given").and_then(Value::as_u64).is_some_and(|given| given > 0);
            let counted = (flag("uncounted"), given);
            let arrived = came(&word("from"), &word("to"), flag("by_hand"), counted, &kept_of(&card), columns);
            let holds = match arrived.came {
                Came::Finished => {
                    let (rows, keeps) = rows(&studio, &card.project).await?;
                    held(&rows, &done, Some(&card.id), keeps)
                }
                _ => Vec::new(),
            };
            Ok(json!({
                "came": arrived.came.word(),
                "settles": arrived.settles,
                "rounds": arrived.rounds,
                "rests": arrived.rests,
                "holds": holds,
            }))
        },
    );

    add(
        registry,
        studio,
        ActionSpec::new(
            "board.said",
            "Say whether what was said on a card answers what was asked on it: a question is open, and it was \
             not whoever asked who spoke.",
        )
        .deciding()
        .required("id", T::String, "the card")
        .required("by", T::String, "who spoke, as `user:<id>` or `agent:<slot>`")
        .capability("board:read")
        .output("came", &format!("{}: it answers what was asked; or nothing was asked, or the asker spoke", Said::words()))
        .output("asker", "who asked, where the card says")
        .idempotent(),
        |studio, _cx, args| async move {
            let card = studio.board.get(&text(&args, "id").unwrap_or_default()).await?;
            let kept = kept_of(&card);
            let came = said(&text(&args, "by").unwrap_or_default(), &kept);
            Ok(json!({ "came": came.word(), "asker": kept.asker }))
        },
    );

    add(
        registry,
        studio,
        ActionSpec::new(
            "board.waits",
            "Say what a card says while it waits its turn where a limited number are worked at once, and whether \
             what waits is a card of this board at all.",
        )
        .deciding()
        .required("id", T::String, "what waits: a card, if it is one")
        .arg("project", T::String, "which project's board (default: this instance's)")
        .arg("why", T::String, "why nothing is being started for now, where that is why it waits")
        .arg("limit", T::Int, "how many are worked at once")
        .capability("board:read")
        .output("mine", "whether it is a card of this board")
        .output("says", "what the card is to say it waits for")
        .idempotent(),
        |studio, cx, args| async move {
            let project = project_of(&cx, &args)?;
            let mine = match studio.board.get(&text(&args, "id").unwrap_or_default()).await {
                Ok(card) if card.project == project => {
                    // A pool may have announced the wait before it heard
                    // the withdrawal. The reason on the row is also how
                    // board.held finds the card when its dependency ends.
                    let kept = kept_of(&card);
                    if kernel::cards::waits_on_others(&kept.waiting) {
                        return Ok(json!({ "mine": true, "says": kept.waiting }));
                    }
                    true
                }
                Ok(_) => false,
                // What waits may be something else than a card, or a card that is gone.
                Err(gone) if gone.kind == ErrorKind::NotFound => false,
                Err(other) => return Err(other.into()),
            };
            let limit = args.get("limit").and_then(Value::as_i64).unwrap_or(0);
            Ok(json!({ "mine": mine, "says": turn(&text(&args, "why").unwrap_or_default(), limit) }))
        },
    );

    add(
        registry,
        studio,
        ActionSpec::new(
            "board.after",
            "Say whether the cards a card waits on are done, and what follows: what it is to say it waits for, \
             whether that comes off it, and whether whoever would begin it is to be told.",
        )
        .deciding()
        .required("id", T::String, "the card")
        .required("done", T::String, "the column a card is finished in")
        .arg("asked", T::Bool, "whether something that would begin the card asked, and is owed its answer (default: no, the card is only looked at again)")
        .capability("board:read")
        .output("came", &format!("{}: nothing it waits on is left; or some are not done", Awaited::words()))
        .output("left", "the cards of its own board it waits on that are not done, by id; one that is done, or that names no card any more, is not waited for. One of another board is not named here, and is waited for until it is in that board's last column")
        .output("says", "what it is to say it waits for, where it waits")
        .output("lifts", "whether it said it waited on cards and none is left")
        .output("news", "whether its row is to say `says` and does not say it now")
        .output("answers", "whether whoever would begin it is to be told that nothing is left")
        .idempotent(),
        |studio, _cx, args| async move {
            let asked = args.get("asked").and_then(Value::as_bool).unwrap_or(false);
            let done = text(&args, "done").unwrap_or_default();
            let card = match studio.board.get(&text(&args, "id").unwrap_or_default()).await {
                Ok(card) => card,
                // Looked at again, a card that is gone waits for nothing
                // and nobody waits for it; asked for, it is not there.
                Err(gone) if gone.kind == ErrorKind::NotFound && !asked => {
                    return Ok(json!({
                        "came": Awaited::Clear.word(), "left": [], "says": "",
                        "lifts": false, "news": false, "answers": false,
                    }));
                }
                Err(other) => return Err(other.into()),
            };
            let kept = kept_of(&card);
            // What is left, as it is said: one of another board only as that, which whoever reads this card may
            // not read, and not among the ids the step returns, which are kept with its run (card 1119).
            let (mut left, mut said) = (Vec::new(), Vec::new());
            for id in &kept.after {
                match studio.board.get(id).await {
                    Ok(other) if other.project == card.project && other.status != done => {
                        left.push(id.clone());
                        said.push(id.clone());
                    }
                    // Of another board, done in that board's last column (card 1079).
                    Ok(other) if other.project != card.project => {
                        let theirs = studio.board.columns(&other.project).await?;
                        if theirs.last() != Some(&other.status) {
                            said.push(typed::depends::ELSEWHERE.to_string());
                        }
                    }
                    // Done, or naming no card any more.
                    Ok(_) => {}
                    Err(gone) if gone.kind == ErrorKind::NotFound => {}
                    Err(other) => return Err(other.into()),
                }
            }
            let keeps = keeps_waiting(&studio, &card.project).await;
            let after = after(asked, &said, &kept, keeps);
            Ok(json!({
                "came": after.came.word(),
                "left": left,
                "says": after.says,
                "lifts": after.lifts,
                "news": after.news,
                "answers": after.answers,
            }))
        },
    );

    add(
        registry,
        studio,
        ActionSpec::new(
            "board.held",
            "The cards of a board that wait on other cards: those not finished that say so, which is what says \
             they were asked whether they may begin.",
        )
        .deciding()
        .required("done", T::String, "the column a card is finished in")
        .arg("project", T::String, "which project's board (default: this instance's)")
        .arg("by", T::String, "only those that wait on this card")
        .capability("board:read")
        .output("ids", "the cards, by id, in the order of the board")
        .output("count", "how many there are")
        .idempotent(),
        |studio, cx, args| async move {
            let project = project_of(&cx, &args)?;
            let (rows, keeps) = rows(&studio, &project).await?;
            let by = text(&args, "by");
            let ids = held(&rows, &text(&args, "done").unwrap_or_default(), by.as_deref(), keeps);
            Ok(json!({ "count": ids.len(), "ids": ids }))
        },
    );
}
