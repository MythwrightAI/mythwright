//! What the daemon tells somebody by itself (`talk::notices::OWN`): each
//! such telling names its kind of notice, which says whether it is told
//! and whom in place of whoever it is told as it ships. A program ended
//! for lack of memory came to the owner's inbox each time with no switch
//! for it (card 1692).

use std::sync::{Arc, Mutex};

use kernel::{ErrorKind, Principal};
use talk::inbox::Kind;
use talk::notices::{KindAsked, LINES, OWN, shipped};
use talk::noticing::Noticed;
use talk::telling::Telling;

use crate::kept::who;
use crate::telling::{rig_of, says, telling};
use crate::{Rig, agent};

/// A program ended for lack of memory, as the daemon tells it: a notice of its kind, to `to`.
fn ended(to: &[&str], says: &str, hour: u32) -> Telling {
    Telling {
        why: "failed".into(),
        notice: Some(Noticed::default()),
        kind: "memory.ended".into(),
        ..telling(to, says, "turn greedy", &format!("once memory turn greedy {hour}"))
    }
}

fn actors(told: &[&str]) -> Vec<String> {
    told.iter().map(|actor| actor.to_string()).collect()
}

#[tokio::test]
async fn what_the_factory_tells_by_itself_is_told_nobody_who_turned_its_kind_off() {
    let (ada, mira) = (who("ada", &["*"]), who("mira", &["inbox"]));
    let rig = rig_of(&[ada.clone(), mira.clone()], &[]).await;
    let (channels, system) = (&rig.channels, Principal::system());
    let both = ["user:ada", "user:mira"];

    // As it ships it is told: a notice in the box of each.
    let came = channels.tell(&system, ended(&both, "greedy's turn was ended.", 1)).await.unwrap();
    assert_eq!(came.told, actors(&both));
    let lines = channels.inbox.list(&ada, false).await.unwrap();
    assert_eq!((lines.len(), lines[0].kind), (1, Kind::Notice));

    // Ada turns the kind off: the next is told Mira alone, and nothing of Ada's is raised.
    channels.choose_notice(&ada, "memory.ended", None, false, Some(false)).await.unwrap();
    let came = channels.tell(&system, ended(&both, "greedy's turn was ended again.", 2)).await.unwrap();
    assert_eq!((came.told, came.passed), (actors(&["user:mira"]), actors(&[])));
    assert_eq!(says(&rig, &ada).await, vec![("greedy's turn was ended.".to_string(), 1)]);
    assert_eq!(says(&rig, &mira).await, vec![("greedy's turn was ended again.".to_string(), 2)]);

    // Her choice taken back, she is told as it ships again.
    channels.choose_notice(&ada, "memory.ended", None, false, None).await.unwrap();
    let came = channels.tell(&system, ended(&both, "A third.", 3)).await.unwrap();
    assert_eq!(came.told, actors(&both));

    // Turned off for the factory by whoever manages it, it is told only whoever turned it on.
    let off = KindAsked { told: Some(false), ..KindAsked::default() };
    channels.set_notice_kind(&ada, "memory.ended", off, None).await.unwrap();
    channels.choose_notice(&mira, "memory.ended", None, false, Some(true)).await.unwrap();
    let came = channels.tell(&system, ended(&both, "A fourth.", 4)).await.unwrap();
    assert_eq!(came.told, actors(&["user:mira"]));

    // What a blueprint tells names no kind, and is told whatever anybody chose of the kinds.
    let asked =
        Telling { why: "memory.ended".into(), ..telling(&both, "Look.", "shop-4", "run_1 tell try 1") };
    assert_eq!(channels.tell(&ada, asked).await.unwrap().told, actors(&both));
}

#[tokio::test]
async fn the_factorys_own_line_is_told_whom_its_kind_names_in_place_of_whoever_it_is_told_as_it_ships() {
    let ada = who("ada", &["*"]);
    // One agent that comes in from outside and has a box, and one the factory starts, which has none.
    let (keeper, starter) = (agent("keeper", &["inbox"]), agent("starter", &["channels"]));
    let rig = Rig::new().await;
    let all = Arc::new(Mutex::new(vec![ada.clone(), keeper.clone(), starter.clone()]));
    let held = all.clone();
    rig.channels.inbox.holds_with(Arc::new(move |_, actor| {
        let all = held.lock().unwrap();
        Ok(all.iter().find(|one| one.actor() == actor).map(|one| one.scopes.clone()).unwrap_or_default())
    }));
    let (channels, system) = (&rig.channels, Principal::system());
    let whom = |whom: &[&str]| KindAsked { whom: Some(actors(whom)), ..KindAsked::default() };

    // The agent that looks after the factory is told in the owner's place: a line that waits on it, no notice.
    let kind = channels.set_notice_kind(&ada, "memory.ended", whom(&["agent:keeper"]), None).await.unwrap();
    assert_eq!((kind.whom, kind.topic.as_str(), kind.told), (actors(&["agent:keeper"]), "", true));
    let came = channels.tell(&system, ended(&["user:ada"], "greedy's turn was ended.", 1)).await.unwrap();
    assert_eq!(came.told, actors(&["agent:keeper"]));
    let lines = channels.inbox.list(&keeper, false).await.unwrap();
    assert_eq!((lines.len(), lines[0].kind), (1, Kind::Told));
    assert_eq!(lines[0].says.as_deref(), Some("greedy's turn was ended."));
    assert!(channels.inbox.list(&ada, false).await.unwrap().is_empty());

    // Both, where both are named; and whoever it is told as it ships, once nobody is.
    channels.set_notice_kind(&ada, "memory.ended", whom(&["user:ada", "agent:keeper"]), None).await.unwrap();
    let came = channels.tell(&system, ended(&["user:ada"], "Again.", 2)).await.unwrap();
    assert_eq!(came.told, actors(&["user:ada", "agent:keeper"]));
    channels.set_notice_kind(&ada, "memory.ended", whom(&[]), None).await.unwrap();
    let came = channels.tell(&system, ended(&["user:ada"], "A third.", 3)).await.unwrap();
    assert_eq!(came.told, actors(&["user:ada"]));

    // Somebody who could not be told is refused as the kind is changed, with why: nobody of that name, an agent
    // with no inbox, a word that is no actor; and nothing but whom, its name and whether it is told changes.
    for (asked, why) in [
        (whom(&["agent:nobody"]), "names nobody to tell"),
        (whom(&["agent:starter"]), "`agent:starter` has no inbox"),
        (whom(&["everybody"]), "`everybody` is nobody `memory.ended` can be told"),
        (
            KindAsked { topic: Some("memory.ended".into()), ..KindAsked::default() },
            "a line the factory tells by itself",
        ),
        (
            KindAsked { says: Some("{said}".into()), ..KindAsked::default() },
            "a line the factory tells by itself",
        ),
    ] {
        let refused = channels.set_notice_kind(&ada, "memory.ended", asked, None).await.unwrap_err();
        assert_eq!(refused.kind, ErrorKind::Invalid, "{refused:?}");
        assert!(refused.message.contains(why), "{}", refused.message);
    }
    let label = KindAsked { label: Some("Out of memory".into()), ..KindAsked::default() };
    assert_eq!(
        channels.set_notice_kind(&ada, "memory.ended", label, None).await.unwrap().label,
        "Out of memory"
    );

    // One named who has no inbox any more loses nobody the line: whoever it is told as it ships is told.
    channels.set_notice_kind(&ada, "memory.ended", whom(&["agent:keeper"]), None).await.unwrap();
    all.lock().unwrap().retain(|one| one.id != "keeper");
    all.lock().unwrap().push(agent("keeper", &["channels"]));
    let came = channels.tell(&system, ended(&["user:ada"], "A fourth.", 4)).await.unwrap();
    assert_eq!(came.told, actors(&["user:ada"]));
}

#[test]
fn every_kind_that_ships_with_no_event_is_the_inboxs_own_lines_or_the_factorys_own() {
    let shipped = shipped();
    for kind in &shipped {
        let listed = LINES.contains(&kind.kind.as_str()) || OWN.contains(&kind.kind.as_str());
        assert_eq!(kind.topic.is_empty(), listed, "{}", kind.kind);
    }
    for own in OWN {
        let kind = shipped.iter().find(|kind| kind.kind == *own);
        let kind = kind.unwrap_or_else(|| panic!("`{own}` is the factory's own and no kind that ships"));
        // On as it ships, with nobody named in the place of whoever the daemon tells.
        assert!(kind.told && kind.whom.is_empty() && !LINES.contains(own), "{own}");
    }
}
