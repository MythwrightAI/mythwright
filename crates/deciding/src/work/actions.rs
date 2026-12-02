//! The blocks of [`super`] as actions a text asks, and the three of them a
//! behaviour that ships calls as functions ([`turned`], [`dued`],
//! [`ended_said`]): each is handed what a step would be handed, and gives
//! what the step would give.

use behaviour::ActionSpec;

use behaviour::ValueType as T;
use conductor::{ActionError, ActionResult, Registry};
use kernel::Fields;
use serde_json::{Value, json};

use super::away::moved_away;
use super::*;
use crate::add;

/// A list that was handed, each of its entries as a word.
pub(super) fn words(args: &kernel::Fields, key: &str) -> Vec<String> {
    let entry = |entry: &Value| entry.as_str().map(str::to_string).unwrap_or_else(|| entry.to_string());
    args.get(key).and_then(Value::as_array).map(|list| list.iter().map(entry).collect()).unwrap_or_default()
}

/// Adds what is asked here to what a behaviour can do.
pub fn register(registry: &mut Registry) {
    add(
        registry,
        ActionSpec::new(
            "work.turn",
            "Say what a turn that came for an item comes to, by what its row says: a round of it begins, or the \
             turn is given back because its round is over or the item is gone.",
        )
        .deciding()
        .required("found", T::Bool, "whether the item was found")
        .arg("status", T::String, "the column it is in")
        .required("here", T::String, "the column whose items are worked by whoever asks")
        .required("doing", T::String, "the column an item is in while it is in hand")
        .arg("taken", T::String, "the column its row says it was taken from")
        .arg("again", T::List, "what its row keeps of its rounds")
        .arg("moved", T::List, "how its row says it came to be where it is")
        .arg("most", T::Int, "how often at most it is given again; twice, if 0 or not said")
        .arg("to", T::String, "where it goes on to when it is worked")
        .arg("else_to", T::String, "where it goes on to when `to` says nowhere")
        .arg("at", T::Int, "where in the journal the turn came: which turn this is")
        .arg("rows", T::List, "what more is done with it here, as it is when the turn came: handed back as it was")
        .output("came", "`round`, a round of it begins; `over`, it is in hand and owed none; `gone`, it is not there to be worked")
        .output("mine", "for a round: it is taken from the column now, and its row is to say so")
        .output("back", "for a round: it was worked before and is given again")
        .output("resumed", "for a round: it was left in hand by whoever had it, and is taken up again where it was left")
        .output("answer", "for a round: what was said is the answer to what was asked on it")
        .output("unkept", "for a round: it is given again because what was done could not be kept")
        .output("note", "for a round: what was said as it was put where it is, the answer, or why what was done was not kept")
        .output("tries", "for a round: how often it has been given again for what could not be kept")
        .output("most", "for a round: how often at most")
        .output("to", "for a round: where it goes on to")
        .output("again", "for a round: what its row is to keep of its rounds from here")
        .output("asking", "for a round: the word it is asked by and no other round is")
        .output("heard", "for a round: which of the item's moves it is told of, by the move's count")
        .output("round", "for a round: what it is handed of all this, each under the name a round takes it by")
        .output("rows", "the rows it was handed: a round asked for again after a stop goes through those, as this one did")
        .idempotent(),
        move |_, args| async move { turned(&args) },
    );
    add(
        registry,
        ActionSpec::new(
            "work.due",
            "Say what an item that was said to be due comes to where items are worked: its turn is asked for, it \
             waits on others, or nothing, it having been moved on or taken away.",
        )
        .deciding()
        .required("found", T::Bool, "whether the item was found")
        .arg("status", T::String, "the column it is in")
        .required("here", T::String, "the column whose items are worked by whoever asks")
        .arg("after", T::List, "the items it waits on, as its row says")
        .arg("clear", T::Bool, "what it waited on is done, and it is not asked again")
        .arg("item", T::String, "the item, for what is said of it where it is held")
        .arg("actions", T::List, "the rows of what can be pressed on an item, of every column (`kernel::pressed`)")
        .arg("pressed", T::List, "what the item keeps of what was pressed on it")
        .arg("moved", T::List, "how its row says it came to be where it is")
        .output("came", "`turn`, its turn is asked for; `waits`, it waits on others; `held`, it waits for something its column offers to be pressed; `nothing`")
        .output("hold", "for `held`: which coming of it this is (`at`), what is still to be pressed (`waits`) and the sentence (`says`)")
        .idempotent(),
        move |_, args| async move { dued(&args) },
    );
    add(
        registry,
        ActionSpec::new(
            "work.owed",
            "Say what an item that was said to be due is owed where something is started for each item that \
             comes to a column, by what its row says and what is kept of those begun: it is begun; or nothing, \
             this coming of it having been begun for already, or the item not being in the column.",
        )
        .deciding()
        .required("item", T::String, "the item that was said to be due")
        .required("found", T::Bool, "whether the item was found")
        .arg("status", T::String, "the column it is in")
        .required("here", T::String, "the column whose items whoever asks has")
        .arg("moved", T::List, "how its row says it came to be where it is")
        .arg("kept", T::List, "the items begun for from here, each with which coming of it that was (`card`, `at`)")
        .output("came", "`begin`, something is started for it; `had`, this coming of it was begun for already; `held`, it waits for something its column offers to be pressed; `nothing`, it is not in the column")
        .arg("actions", T::List, "the rows of what can be pressed on an item, of every column (`kernel::pressed`)")
        .arg("pressed", T::List, "what the item keeps of what was pressed on it")
        .output("hold", "for `held`: which coming of it this is (`at`), what is still to be pressed (`waits`) and the sentence (`says`)")
        .output("at", "for `begin`: which coming this is, by the count of its moves, to be kept with the item")
        .arg("name", T::String, "what is started for it: a blueprint, by its name")
        .arg("said", T::Int, "how often at most it goes round, as the row says; the usual, if 0 or not said")
        .arg("most", T::Int, "how often at most where the row says none (once, if not said)")
        .arg("rows", T::List, "the rows of a table that lay more into the things done here, as `segments.next` takes them")
        .arg("usual", T::List, "what is usually done here, as `segments.next` takes it")
        .arg("of", T::Object, "which rows are this list's, as `segments.next` takes it")
        .arg("labels", T::List, "the labels the item holds")
        .arg("part_of", T::String, "what it is part of")
        .arg("own", T::Object, "what whoever asks says of itself: who it is put to (`role`, `picks`); and, where it is not said by name, how often at most it goes round (`rounds`)")
        .output("begins", "for `begin`: what is usual is started at once, nothing being called before it")
        .output("lists", "for `begin`: something is called first, or nothing is started: the list is gone through")
        .output("usual", "only what is usual comes after what is started")
        .output("with", "who it is put to, as the row that names what is started says and as whoever asks says where it does not")
        .output("called", "with `name`: what is started is called this, the name in words a key may be made of and the item")
        .output("most", "how often at most it goes round")
        .idempotent(),
        move |_, args| async move {
            let asked = Coming {
                item: said(&args, "item"),
                found: flag(&args, "found"),
                status: said(&args, "status"),
                here: said(&args, "here"),
                moved: words(&args, "moved"),
                kept: args.get("kept").and_then(Value::as_array).cloned().unwrap_or_default(),
                held: false,
            };
            let hold = crate::pressed::of(&args, &asked.item, &asked.here);
            let asked = Coming { held: hold.is_some(), ..asked };
            let came = coming(&asked).map_err(ActionError::new)?;
            let at = match &came {
                ComingCame::Begin { at } => at.clone(),
                _ => String::new(),
            };
            let args = crate::begun::with(&args, "own", &[("said", "rounds")]);
            let begin = matches!(came, ComingCame::Begin { .. });
            let first = crate::begun::first_of(&args, &asked.item, "", 0);
            let name = said(&args, "name");
            let called = match name.is_empty() {
                true => String::new(),
                false => called(&name, &asked.item).map_err(ActionError::new)?,
            };
            let usual = args.get("most").and_then(Value::as_i64).unwrap_or(1);
            Ok(json!({
                "came": came.word(), "at": at, "begins": begin && !first.lists, "lists": begin && first.lists,
                "usual": first.usual, "with": first.with, "called": called,
                "most": most(number(&args, "said"), usual).map_err(ActionError::new)?,
                "hold": hold.map(|hold| hold.value()).unwrap_or_default(),
            }))
        },
    );
    add(
        registry,
        ActionSpec::new(
            "work.started",
            "Say what goes with something started for an item: what it is called, and how often at most it goes \
             round where its row says none.",
        )
        .deciding()
        .required("name", T::String, "what is started: a blueprint, by its name")
        .required("item", T::String, "the item it is started for")
        .arg("said", T::Int, "how often at most, as the row says; the usual, if 0 or not said")
        .arg("usual", T::Int, "how often at most where the row says none (once, if not said)")
        .output("called", "what it is called: the name in words a key may be made of, and the item")
        .output("most", "how often at most")
        .idempotent(),
        move |_, args| async move {
            let usual = args.get("usual").and_then(Value::as_i64).unwrap_or(1);
            Ok(json!({
                "called": called(&said(&args, "name"), &said(&args, "item")).map_err(ActionError::new)?,
                "most": most(number(&args, "said"), usual).map_err(ActionError::new)?,
            }))
        },
    );
    add(
        registry,
        ActionSpec::new(
            "work.held",
            "Say whether an item is still as a round has it, by what its row says of its moves: the round takes \
             it, it is the round's in hand, or it has gone on or been moved by somebody since.",
        )
        .deciding()
        .required("status", T::String, "the column it is in")
        .required("from", T::String, "the column it is taken from")
        .required("doing", T::String, "the column an item is in while it is in hand")
        .arg("moved", T::List, "how its row says it came to be where it is")
        .arg("heard", T::Int, "which of its moves the round was told of, by the move's count; not said, if less than 0")
        .output("came", "`take`, the round takes it; `mine`, it is the round's in hand; `gone`, it is no longer the round's")
        .idempotent(),
        move |_, args| async move {
            let heard = args.get("heard").and_then(Value::as_i64).unwrap_or(-1);
            let asked = Held {
                status: said(&args, "status"),
                from: said(&args, "from"),
                doing: said(&args, "doing"),
                moved: words(&args, "moved"),
                heard: u64::try_from(heard).ok(),
            };
            Ok(json!({ "came": held(&asked).map_err(ActionError::new)?.word() }))
        },
    );
    add(
        registry,
        ActionSpec::new(
            "work.worked",
            "Say what giving an item to an agent came to: it was worked and goes on, its agent asked something in \
             place of working, or there was nobody to give it to and it is left where it is.",
        )
        .deciding()
        .required("item", T::String, "the item")
        .arg("available", T::Bool, "whether there was anybody to give it to (`available` of `agent.task`)")
        .arg("named", T::String, "who it was to be given to by name, where that one is not up (`named` of `agent.task`)")
        .arg("told", T::String, "who whoever asks named for it itself; empty where the item named them")
        .arg("external", T::Bool, "whether the one named is an agent the factory does not start, which takes up what is given to it itself (`external` of `agent.task`)")
        .arg("decision", T::String, "what the agent chose")
        .arg("by", T::String, "the agent")
        .arg("reply", T::String, "what it said")
        .arg("ends", T::List, "the words the agent may end with, each as `word=what it comes to` (`turn.came`); `done=on` and `ask=asks`, if not said")
        .arg("stays", T::String, "where the item stays when there was nobody to give it to, in words that follow `it stays`; `in doing`, if not said")
        .arg("seats", T::Int, "how many looked at it at once, each for itself (`seats` of `agent.task`); none, if 0 or not said. Where several did, `ends` says what they came to together comes to (`passed`, `failed`, `undecided`), as `turn.came` does")
        .arg("decided", T::String, "with `seats`: what those who looked came to together (`came` of `agent.task`)")
        .arg("words", T::String, "with `seats`: what they said (`words` of `agent.task`)")
        .arg("refused", T::List, "what the agent's program said it was refused as it went (`refused` of `agent.task`)")
        .arg("refused_means", T::String, "what a turn whose program was refused something comes to where its agent went on: `note`, it goes on and that is only said (the usual); `blocked`, it is left for a person")
        .arg("finish", T::List, "how the work is finished, where whoever gave it says (`finish` of `turn.came`): a turn that comes to `on` goes on only where its agent said every step is done, or waits only on something checked later; nearly done, it is given again as often as `again_most` says (`again`) and then left; with none done, left")
        .arg("given", T::Int, "how often it has been given again for being nearly done")
        .arg("again_most", T::Int, "how often at most it is given again for being nearly done, or for its time running out, before it is left for a person; 1, if not said")
        .arg("cut", T::Bool, "its time ran out, its program was stopped, and what it chose and said is what it said when asked then what it had done")
        .output("came", "`left` where there was nobody to give it to; otherwise what the word the agent ended with comes to, or with `seats` what they came to together: `on`, `back`, `again`, `asks` or `left`")
        .output("nearly", "for `again`: it is given again because it was nearly done, `why` saying what is left")
        .output("time", "`cut`, its time ran out, or `kept`, it did not: a word to count it by")
        .output("says", "for `left`: the sentence for where the work is reported; for `back`: the words it goes back with")
        .output("why", "for `left`: why, in words kept with the item; for `again`: why")
        .output("asker", "for `asks`: who asked")
        .output("question", "for `asks`: what")
        .output("left_as", "for `left`, which way: `nobody`, there was nobody to give it to; `external`, an external agent takes it up; `unfinished`, not all of how it is finished was done; `cut`, its time ran out and it said nothing; or the word the agent ended with that comes to it, as `blocked`")
        .idempotent(),
        move |_, args| async move {
            let asked = Worked {
                item: said(&args, "item"),
                available: flag(&args, "available"),
                named: said(&args, "named"),
                told: !said(&args, "told").is_empty(),
                external: flag(&args, "external"),
                decision: said(&args, "decision"),
                by: said(&args, "by"),
                reply: said(&args, "reply"),
                ends: crate::turn::listed(&args, "ends"),
                stays: said(&args, "stays"),
                seats: crate::turn::seats(&args),
                decided: said(&args, "decided"),
                words: said(&args, "words"),
                refused: crate::turn::listed(&args, "refused"),
                refused_means: said(&args, "refused_means"),
                finish: crate::turn::listed(&args, "finish"),
                given: number(&args, "given"),
                again_most: args.get("again_most").and_then(Value::as_i64),
                cut: flag(&args, "cut"),
            };
            let came = worked(&asked).map_err(ActionError::new)?;
            Ok(json!({
                "came": came.came, "says": came.says, "why": came.why, "asker": came.asker,
                "question": came.question, "left_as": came.left_as, "nearly": came.nearly,
                "time": if asked.cut { "cut" } else { "kept" },
            }))
        },
    );
    add(
        registry,
        ActionSpec::new(
            "work.ended",
            "Say what a round that ended comes to for whoever asked for it: the item is given again, its place \
             is given back, or nothing more.",
        )
        .deciding()
        .arg("again", T::Bool, "the round said the item is to be given again, what was done not having been kept")
        .arg("why", T::String, "what it said of why")
        .arg("failed", T::Bool, "the round failed")
        .arg("untaken", T::Bool, "the item could not be taken, and no round was begun")
        .arg("tries", T::Int, "how often it had been given again for that before this round")
        .arg("unreached", T::Bool, "the round ended before it had got as far as asking anybody")
        .arg("asked", T::Bool, "its agent asked something in place of working")
        .arg("asker", T::String, "who asked, where the round says")
        .arg("question", T::String, "what it asked")
        .arg("back", T::Bool, "it is given again because something done with it sent it back, and not because what was done could not be kept")
        .arg("reason", T::String, "why the round failed, where it did")
        .arg("gave", T::Object, "what the round gave out, in place of saying each thing of it: `again`, `why`, `asked`, `asker`, `question`, `back`, `left`, `leaves`, and `available`, which a round that did not get as far as asking anybody leaves unsaid")
        .arg("status", T::String, "the column the item is in now; with `here`, `doing`, `moved` and `heard`, whether somebody moved it away from the round while it was at it (`work.held`), which leaves it for nobody")
        .arg("here", T::String, "the column it is taken from")
        .arg("doing", T::String, "the column an item is in while it is in hand")
        .arg("moved", T::List, "how its row says it came to be where it is now")
        .arg("heard", T::Int, "which of its moves the round was told of, by the move's count")
        .output("came", "`again`, it is given again; `freed`, its place is to be given back here; `done`, nothing more")
        .output("again", "for `again`: what its row is to keep of its rounds")
        .output("asks", "whether its agent asked something that is to be said of the item here")
        .output("asker", "for one that asks: who")
        .output("question", "for one that asks: what, or what one that said nothing is taken to have asked")
        .output("left", "whether the item is left for a person, the round having said so or failed, which is to be said of it here")
        .output("leaves", "for one that is left: why")
        .idempotent(),
        move |_, args| async move { ended_said(&args) },
    );
    away::register(registry);
}

fn said(args: &Fields, key: &str) -> String {
    args.get(key).and_then(Value::as_str).unwrap_or_default().to_string()
}

fn flag(args: &Fields, key: &str) -> bool {
    args.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn number(args: &Fields, key: &str) -> i64 {
    args.get(key).and_then(Value::as_i64).unwrap_or(0)
}

/// What `work.turn` answers for what it is handed.
pub fn turned(args: &Fields) -> ActionResult {
    let asked = Turn {
        found: flag(args, "found"),
        status: said(args, "status"),
        here: said(args, "here"),
        doing: said(args, "doing"),
        taken: said(args, "taken"),
        again: words(args, "again"),
        moved: words(args, "moved"),
        most: number(args, "most"),
        to: said(args, "to"),
        else_to: said(args, "else_to"),
        at: args.get("at").and_then(Value::as_u64).unwrap_or(0),
    };
    let came = turn(&asked).map_err(ActionError::new)?;
    let round = match &came {
        TurnCame::Round(round) => round.clone(),
        _ => Round::default(),
    };
    Ok(json!({
        "came": came.word(), "mine": round.mine, "back": round.back, "answer": round.answer,
        "resumed": round.resumed,
        "unkept": round.unkept, "note": round.note, "tries": round.tries, "most": round.most,
        "to": round.to, "again": round.again, "asking": round.asking, "heard": round.heard,
        "rows": args.get("rows").cloned().unwrap_or_else(|| json!([])),
        "round": {
            "asking": round.asking, "to": round.to, "back": round.back, "answer": round.answer,
            "resumed": round.resumed,
            "note": round.note, "unkept": round.unkept, "tries": round.tries, "most": round.most,
            "heard": round.heard,
        },
    }))
}

/// What `work.due` answers for what it is handed.
pub fn dued(args: &Fields) -> ActionResult {
    let here = said(args, "here");
    let hold = crate::pressed::of(args, &said(args, "item"), &here);
    let asked = Due {
        found: flag(args, "found"),
        status: said(args, "status"),
        here,
        after: words(args, "after"),
        clear: flag(args, "clear"),
        held: hold.is_some(),
    };
    let hold = hold.map(|hold| hold.value()).unwrap_or_default();
    Ok(json!({ "came": due(&asked).map_err(ActionError::new)?.word(), "hold": hold }))
}

/// What `work.ended` answers for what it is handed.
pub fn ended_said(args: &Fields) -> ActionResult {
    // What the round gave out, handed whole, says each of these
    // where nothing else does.
    let gave = args.get("gave").filter(|_| args.contains_key("gave"));
    let of = |key: &str| gave.and_then(|gave| gave.get(key)).filter(|said| !said.is_null());
    let flag = |key: &str| of(key).and_then(Value::as_bool).unwrap_or_else(|| flag(args, key));
    let said =
        |key: &str| of(key).and_then(Value::as_str).map(str::to_string).unwrap_or_else(|| said(args, key));
    let asked = Ended {
        again: flag("again"),
        why: said("why"),
        failed: flag("failed"),
        untaken: flag("untaken"),
        tries: number(args, "tries"),
        unreached: match gave {
            Some(_) => of("available").is_none(),
            None => flag("unreached"),
        },
        asked: flag("asked"),
        asker: said("asker"),
        question: said("question"),
        back: flag("back"),
        left: flag("left"),
        leaves: said("leaves"),
        reason: said("reason"),
        gone: moved_away(args),
        regiven: flag("regiven"),
    };
    let came = ended(&asked).map_err(ActionError::new)?;
    let again = match &came {
        EndedCame::Again(again) => again.clone(),
        _ => Vec::new(),
    };
    let (asker, question) = asks(&asked).unwrap_or_default();
    let leaves = left(&asked);
    Ok(json!({
        "came": came.word(), "again": again, "asks": !asker.is_empty(), "asker": asker, "question": question,
        "left": leaves.is_some(), "leaves": leaves.unwrap_or_default(),
    }))
}
