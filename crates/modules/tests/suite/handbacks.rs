//! The watcher's decisions for one deadline, with a stand-in for delivery.
use behaviour::Answer;
use serde_json::{Value, json};

fn decisions(passed: bool, moves: &str) -> Vec<Value> {
    let source = include_str!("../../../../behaviours/std/handbacks.js");
    let watcher = modules::script(source, modules::script::FUEL).unwrap();
    let mut view = json!({
        "about":{"owner":"agent:lead","fallback":"applier","column":"review","project":"shop"},
        "by":"due", "heard":{"topic":"later.over","data":{"about":"shop-1","says":{"visit":9}}},
        "kept":{"open":[{"card":"shop-1","moves":2,"visit":9,"since":10,"after":"5m"}]},
        "done":[]
    });
    let mut decisions = vec![];
    while let Answer::Do(mut next) = crate::asked(&*watcher, &view) {
        next.retain(|step| !decisions.iter().any(|prior: &Value| prior["key"] == step.key));
        assert_eq!(next.len(), 1);
        let step = next.pop().unwrap();
        let output = match step.key.as_str() {
            "card" => json!({"status":"review","moved":["doing","agent","",moves]}),
            "owner" if passed => json!({"passed":["agent:lead"],"told":[]}),
            "owner" => json!({"passed":[],"told":["agent:lead"]}),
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
    assert_eq!(decisions(false, "4").len(), 1);
    let sent = decisions(false, "2");
    assert_eq!(sent.len(), 4);
    assert_eq!(sent[2]["with"]["fields"]["told"], "agent:lead");
    let missed = decisions(true, "2");
    assert_eq!(missed.len(), 5);
    assert_eq!(missed[2]["with"]["to"], json!(["applier"]));
    assert_eq!(missed[3]["with"]["fields"]["told"], "user:owner");
    assert_eq!(missed[3]["with"]["fields"]["passed"], json!(["agent:lead"]));
}

#[test]
fn handback_a_person_wait_cancels_and_a_review_turn_closes_the_stored_visit() {
    let source = include_str!("../../../../behaviours/std/handbacks.js");
    let watcher = modules::script(source, modules::script::FUEL).unwrap();
    let mut view = json!({
        "about":{"column":"review","after":"5m"},
        "by":"moved","heard":{"topic":"board.item.moved","seq":9,"ts":4000,
            "data":{"id":"shop-1","to":"review","moves":2}}
    });
    let next = |view: &Value| {
        let Answer::Do(steps) = crate::asked(&*watcher, view) else { panic!("{view}") };
        steps.last().unwrap().clone()
    };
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
    let told = decisions(true, "2").pop().unwrap();
    pending["kept"]["open"][0] = told["with"]["what"].clone();
    pending["by"] = json!("due");
    pending["heard"] = json!({"topic":"later.over","data":{"about":"shop-1","says":{"visit":9}}});
    assert!(matches!(crate::asked(&*watcher, &pending), Answer::End { .. }));
    pending["by"] = json!("review");
    pending["heard"] = json!({"topic":"agent.turn.started","ts":360010,"data":{"thread":"review:shop-1:1"}});
    let close = next(&pending);
    assert_eq!(close.does, "record.update");
    assert_eq!(close.with["id"], "shop-handbacks-1");
    assert_eq!(close.with["fields"]["elapsed_ms"], 360000);
}
