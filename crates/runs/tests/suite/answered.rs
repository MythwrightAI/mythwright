//! Whether a run taken up after a stop has its last asking's answer in
//! hand, and so is not asked again as it is taken up (`runs::asked::answered`,
//! card 889): a table of cases, each a run's rows as a stop left them.

use runs::StepStatus::{self, Ok, Running};
use runs::asked::{ASKED, answered, asking};
use serde_json::{Value, json};

use crate::step;

/// A decision's row, `status`, with what it keeps of the asking that
/// decided it where it keeps any (`[ended, began]`).
fn row(key: &str, status: StepStatus, asked: Option<[u64; 2]>) -> runs::StepInfo {
    let mut decided = json!({ "key": key, "do": "wait" });
    if let Some([ended, began]) = asked {
        decided[ASKED] = json!({ "ended": ended, "began": began });
    }
    runs::StepInfo { step: key.into(), decided: Some(decided), ..step("run", 1, status) }
}

#[test]
fn a_run_taken_up_is_asked_again_unless_its_last_asking_is_wholly_in_hand() {
    let cases: Vec<(&str, Vec<runs::StepInfo>, bool)> = vec![
        (
            "its first asking's one decision in hand: not asked",
            vec![row("later", Running, Some([0, 1]))],
            true,
        ),
        (
            "both of an asking's decisions in hand after one ended: not asked",
            vec![row("a", Ok, None), row("b", Running, Some([1, 2])), row("c", Running, Some([1, 2]))],
            true,
        ),
        (
            "one of the two an asking began, the other's record held as the daemon stopped: asked",
            vec![row("a", Ok, None), row("b", Running, Some([1, 2]))],
            false,
        ),
        (
            "something ended since the asking whose answer is in hand: asked",
            vec![row("a", Ok, None), row("b", Running, Some([0, 2]))],
            false,
        ),
        (
            "an asking that began what was left out of one before it, after a stop: not asked",
            vec![row("a", Ok, None), row("b", Running, Some([1, 2])), row("c", Running, Some([1, 1]))],
            true,
        ),
        (
            "something counted ended as it was asked is in hand again, its ending held: not asked",
            vec![row("a", Running, Some([0, 1])), row("b", Running, Some([1, 1]))],
            true,
        ),
        ("decided by a program from before this was kept: asked", vec![row("later", Running, None)], false),
        ("nothing in hand: asked", vec![row("a", Ok, None)], false),
        ("nothing at all: asked", Vec::new(), false),
    ];
    for (case, rows, expected) in cases {
        assert_eq!(answered(&rows), expected, "{case}");
    }
}

#[test]
fn what_an_asking_keeps_is_how_many_had_ended_and_how_many_it_began() {
    let rows = [row("a", Ok, None), row("b", StepStatus::Failed, None), row("c", Running, None)];
    let mut text = row("t", Ok, None);
    text.decided = None;
    let rows: Vec<runs::StepInfo> = rows.into_iter().chain([text]).collect();
    assert_eq!(asking(&rows, 3), json!({ "ended": 2, "began": 3 }));
    assert_eq!(asking(&[], 1)["ended"], Value::from(0));
}
