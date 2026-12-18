//! The watcher's decisions for one deadline, with a stand-in for delivery.
use behaviour::Answer;
use serde_json::{Value, json};

fn decisions(passed: bool, moves: u64) -> Vec<Value> {
    deadline(passed, moves, false)
}

fn deadline(passed: bool, moves: u64, fallback_passed: bool) -> Vec<Value> {
    let mut view = json!({
        "about":{"owner":"agent:lead","fallback":"applier","column":"review","project":"shop"},
        "by":"due", "heard":{"topic":"later.over","data":{"about":"shop-1","says":{"visit":9}}},
        "kept":{"open":[{"card":"shop-1","moves":2,"visit":9,"since":10,"after":"5m"}]},
        "done":[]
    });
    let mut decisions = vec![];
    while let Some(step) = resume(&view) {
        if step.does == "inbox.tell" {
            // A refusal (such as an unknown actor) must fail the run. Only
            // a successful step with a passed receipt can try the fallback.
            assert!(step.must);
        }
        let output = match step.key.as_str() {
            "card" => json!({"status":"review","moves":moves}),
            "owner" if passed => json!({"passed":["agent:lead"],"told":[]}),
            "owner" => json!({"passed":[],"told":["agent:lead"]}),
            "fallback" if fallback_passed => json!({"passed":["agent:backup"],"told":[]}),
            "fallback" => json!({"passed":[],"told":["user:owner"]}),
            "episode" => json!({"id":"shop-handbacks-1"}),
            "saved" => json!({}),
            _ => panic!("unexpected step {step:?}"),
        };
        view["done"].as_array_mut().unwrap().push(json!({
            "key":step.key,"do":step.does,"status":"ended","output":output
        }));
        decisions.push(json!({"key":step.key,"action":step.does,"with":step.with}));
        assert!(decisions.len() <= 5);
    }
    decisions
}

#[test]
fn handback_checks_the_visit_and_uses_the_delivery_receipt() {
    assert_eq!(decisions(false, 4).len(), 1);
    let sent = decisions(false, 2);
    assert_eq!(sent.len(), 4);
    assert_eq!(sent[2]["with"]["fields"]["told"], "agent:lead");
    let missed = decisions(true, 2);
    assert_eq!(missed.len(), 5);
    assert_eq!(missed[2]["with"]["to"], json!(["applier"]));
    assert_eq!(missed[3]["with"]["fields"]["told"], "user:owner");
    assert_eq!(missed[3]["with"]["fields"]["passed"], json!(["agent:lead"]));
    let neither = deadline(true, 2, true);
    assert_eq!(neither[3]["with"]["fields"]["told"], "");
    assert_eq!(neither[3]["with"]["fields"]["passed"], json!(["agent:lead", "agent:backup"]));
    for steps in [sent, missed, neither] {
        assert_eq!(steps.iter().filter(|s| s["action"] == "record.add").count(), 1);
        assert!(steps.iter().filter(|s| s["action"] == "inbox.tell").all(|s| s["with"]["once"].is_string()));
    }
}

#[test]
fn handback_a_person_wait_cancels_and_a_review_turn_closes_the_stored_visit() {
    let mut view = json!({
        "about":{"column":"review","after":"5m"},
        "by":"moved","heard":{"topic":"board.item.moved","seq":9,"ts":4000,
            "data":{"id":"shop-1","to":"review","moves":2}}
    });
    let next = |view: &Value| resume(view).unwrap();
    let timer = next(&view);
    assert_eq!(timer.with["blueprint"], "std/later");
    assert_eq!(timer.with["with"]["after"], "5m");
    view["done"] = json!([{"key":"arm","do":"start","status":"ended"}]);
    let saved = next(&view);
    let mut pending = json!({
        "by":"person","heard":{"topic":"card.waits","data":{"card":"shop-1"}},
        "kept":{"open":[saved.with["what"]]}
    });
    let cancel = next(&pending);
    assert_eq!(cancel.does, "stop");
    assert_eq!(cancel.with["instance"], timer.with["as"]);
    let told = decisions(true, 2).pop().unwrap();
    pending["kept"]["open"][0] = told["with"]["what"].clone();
    pending["by"] = json!("due");
    pending["heard"] = json!({"topic":"later.over","data":{"about":"shop-1","says":{"visit":9}}});
    assert!(resume(&pending).is_none());
    pending["by"] = json!("queued");
    pending["heard"] =
        json!({"topic":"agent.turn.queued","seq":8,"data":{"thread":"review:shop-1:1","turn":"new"}});
    assert!(resume(&pending).is_none());
    pending["heard"]["seq"] = json!(10);
    pending["kept"]["open"][0] = next(&pending).with["what"].clone();
    pending["by"] = json!("review");
    pending["heard"] =
        json!({"topic":"agent.turn.started","ts":360010,"data":{"thread":"review:shop-1:1","turn":"old"}});
    assert!(resume(&pending).is_none());
    pending["heard"]["data"]["turn"] = json!("new");
    let close = next(&pending);
    assert_eq!(close.does, "record.update");
    assert_eq!(close.with["id"], "shop-handbacks-1");
    assert_eq!(close.with["fields"]["elapsed_ms"], 360000);
}

// A fresh host at each boundary sees only the saved visit and completed steps.
fn resume(view: &Value) -> Option<behaviour::Decision> {
    let source = include_str!("../../../../behaviours/std/handbacks.js");
    let watcher = modules::script(source, modules::script::FUEL).unwrap();
    match crate::asked(&*watcher, view) {
        Answer::End { .. } => None,
        Answer::Do(mut steps) => {
            let done = view["done"].as_array().map_or(&[][..], Vec::as_slice);
            steps.retain(|s| !done.iter().any(|d| d["key"] == s.key));
            assert_eq!(steps.len(), 1);
            steps.pop()
        }
    }
}

#[test]
fn handback_only_a_matching_hold_ends_the_delivered_visit_after_restart() {
    let saved = decisions(false, 2).pop().unwrap();
    let mut view = json!({
        "by":"held","heard":{"topic":"board.item.held","ts":360010,"data":{"card":"shop-1","coming":1}},
        "kept":{"open":[saved["with"]["what"]]}
    });
    assert!(resume(&view).is_none());
    view["heard"]["data"]["coming"] = json!(2);
    let end = resume(&view).unwrap();
    assert_eq!(end.does, "record.update");
    assert_eq!(end.with["fields"]["elapsed_ms"], 360000);
    assert_eq!(view["kept"]["open"][0]["after"], "5m");
}

#[test]
fn handback_only_a_newer_visit_replaces_a_pending_or_delivered_one() {
    for delivered in [false, true] {
        let mut view = json!({
            "about":{"column":"review","after":"5m"},
            "by":"moved","heard":{"topic":"board.item.moved","seq":12,"ts":500000,
                "data":{"id":"shop-1","to":"review","moves":4}},
            "kept":{"open":[{"card":"shop-1","moves":2,"visit":9,"since":10,"after":"5m"}]},
            "done":[]
        });
        if delivered {
            view["kept"]["open"][0] = decisions(false, 2).pop().unwrap()["with"]["what"].clone();
        }
        for moves in [1, 2] {
            view["heard"]["data"]["moves"] = json!(moves);
            assert!(resume(&view).is_none());
        }
        view["heard"]["data"]["moves"] = json!(4);
        let old = resume(&view).unwrap();
        if delivered {
            assert_eq!(old.does, "record.update");
            assert_eq!(old.with["fields"], json!({"superseded":true}));
        } else {
            assert_eq!(old.does, "stop");
            assert_eq!(old.with["instance"], "handback-9");
        }
        view["done"] = json!([{"key":old.key,"do":old.does,"status":"ended"}]);
        let arm = resume(&view).unwrap();
        assert_eq!(arm.with["as"], "handback-12");
        view["done"].as_array_mut().unwrap().push(json!({"key":"arm","do":"start","status":"ended"}));
        let saved = resume(&view).unwrap();
        assert_eq!(saved.with["what"]["moves"], 4);
        assert_eq!(saved.with["what"]["since"], 500000);
        assert!(saved.with["what"].get("row").is_none());
    }
}
