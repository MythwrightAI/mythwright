//! A take an agent asks for (`behaviour::taking`): who may approve it, how it
//! stands, how it is kept and what it is said as, each a table of cases.

use behaviour::taking::{Deciding, Moved, Taking, decided, line, may, stands};
use kernel::approvals::{LASTS_MS, Status};

/// Who decides, a person, holding `blueprints:run`, holding all the applier holds, the applier and whether a
/// person: what that comes to.
type Case<'a> = (&'a str, bool, bool, bool, &'a str, bool, Result<(), &'a str>);

/// Whoever applied what a take moves approves it where that is a person; where it is not, a person who holds
/// everything it holds; never an agent, never whoever asked, never without what applying takes.
#[test]
fn a_take_is_approved_by_whoever_applied_what_it_moves_or_for_what_no_person_applied_by_somebody_who_holds_as_much()
 {
    let cases: &[Case<'_>] = &[
        // The person who applied it, holding what applying takes: yes.
        ("user:ada", true, true, false, "user:ada", true, Ok(())),
        // Somebody else, even holding everything: no.
        (
            "user:grace",
            true,
            true,
            true,
            "user:ada",
            true,
            Err(
                "what this take moves runs as Ada, who applied it, and they alone approve its taking another version",
            ),
        ),
        // An agent: no.
        (
            "agent:helper",
            false,
            true,
            true,
            "user:ada",
            true,
            Err("a take is approved by a person, never by an agent"),
        ),
        // Whoever asked: no, whoever else they are.
        (
            "user:joan",
            true,
            true,
            true,
            "user:joan",
            true,
            Err("you asked for this take: whoever applied what it moves approves it"),
        ),
        // The applier who no longer holds what applying takes: no.
        (
            "user:ada",
            true,
            false,
            true,
            "user:ada",
            true,
            Err(
                "taking another version is applying it, which takes `blueprints:run`, and you do not hold it",
            ),
        ),
        // What the factory applied: a person who holds everything it holds.
        ("user:grace", true, true, true, "system", false, Ok(())),
        (
            "user:grace",
            true,
            true,
            false,
            "system",
            false,
            Err(
                "what this take moves runs as Ada, and it is approved by somebody who holds everything that holds, which you do not",
            ),
        ),
    ];
    for (at, (by, person, holds, covers, applier, applier_person, want)) in cases.iter().enumerate() {
        let deciding = Deciding {
            by,
            person: *person,
            holds: *holds,
            covers: *covers,
            asker: "user:joan",
            applier,
            applier_person: *applier_person,
            applier_name: "Ada",
        };
        let asker = if *by == "user:joan" { "user:joan" } else { "agent:helper-asks" };
        let deciding = Deciding { asker, ..deciding };
        assert_eq!(may(&deciding), want.map_err(str::to_string), "case {}", at + 1);
    }
}

#[test]
fn a_take_waits_its_time_and_is_stale_once_its_name_finds_another_version() {
    let at = 1_000;
    let cases = [
        (Status::Waiting, ("2", "2"), at + 5, Status::Waiting),
        (Status::Waiting, ("2", "3"), at + 5, Status::Stale),
        (Status::Waiting, ("2", "2"), at + LASTS_MS, Status::Expired),
        // Decided, it stays as it was decided, whatever is found since.
        (Status::Approved, ("2", "3"), at + LASTS_MS, Status::Approved),
        (Status::Declined, ("2", "2"), at + 5, Status::Declined),
    ];
    for (kept, versions, now, want) in cases {
        assert_eq!(stands(kept, at, versions, now), want, "{kept:?} {versions:?} at {now}");
    }
}

fn tally(keys: &[&str]) -> Taking {
    Taking {
        behaviour: "tally@1".into(),
        version: "2".into(),
        source: "behaviour:tally@2".into(),
        applier: "user:ada".into(),
        applier_name: "Ada".into(),
        person: true,
        instances: keys
            .iter()
            .map(|key| Moved { id: format!("i-{key}"), key: key.to_string(), was: "1".into() })
            .collect(),
        needs: vec!["blueprints:run".into(), "emit".into()],
    }
}

#[test]
fn a_take_is_kept_and_read_back_whole() {
    let taking = tally(&["tally", "recount"]);
    assert_eq!(Taking::read(&taking.kept()), taking);
    assert_eq!(Taking::read(&serde_json::json!({})), Taking::default());
}

#[test]
fn a_take_is_said_by_what_it_moves_onto_which_version_and_whom_it_runs_as() {
    let one = tally(&["tally"]);
    let two = tally(&["tally", "recount"]);
    assert_eq!(
        line("helper", "shop", &one),
        "helper asks to move `tally` of tally in shop onto version 2, running as Ada as it does now"
    );
    assert_eq!(
        line("helper", "shop", &two),
        "helper asks to move 2 instances (tally, recount) of tally in shop onto version 2, running as Ada as it does now"
    );
    let cases = [
        (
            Status::Approved,
            "",
            "Ada approved your take: `tally` of tally take version 2, and run as Ada as before.",
        ),
        (
            Status::Declined,
            " not yet ",
            "Ada declined your take of `tally` of tally onto version 2: not yet.",
        ),
        (Status::Declined, "", "Ada declined your take of `tally` of tally onto version 2."),
        (
            Status::Stale,
            "",
            "Your take of `tally` of tally onto version 2 was not made: tally finds another version there since. Ask again for what it finds now.",
        ),
        (Status::Withdrawn, "", "Your take of `tally` of tally onto version 2 was withdrawn."),
    ];
    for (status, why, want) in cases {
        assert_eq!(decided(status, &one, "Ada", why), want, "{status:?}");
    }
}
