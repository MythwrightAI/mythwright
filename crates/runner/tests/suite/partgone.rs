//! Where the steps of a list of runs acted, one of whose parts in the
//! archive cannot be read (card 1855): that run alone says why, and the
//! rest of the list is answered as it is. So does one that has gone since
//! the list was read. Neither is `unread`, which is an event a step heard.

use runner::{RunInfo, RunStatus};
use runs::handed::Places;
use serde_json::json;

use crate::Rig;

/// Packs every run that has ended, into a part of its own beside those packed before.
async fn pack(rig: &Rig) {
    let cut = rig.journal.now_ms() + 2 * 86_400_000;
    let archive = runs::archive::Archive::of(&rig.journal);
    let packed =
        archive.pack(&rig.journal, ("", &runs::archive::Days::utc()), cut, None).await.expect("it packs");
    assert_eq!((packed.parts, packed.runs), (1, 1), "{packed:?}");
}

#[tokio::test]
async fn a_run_whose_part_cannot_be_read_alone_says_why_in_a_list_and_the_others_are_answered() {
    let rig = Rig::on_a_file().await;
    let mut ids = Vec::new();
    for word in ["cut", "whole", "gone"] {
        let run = rig.run("behaviour:test/one@1", json!({ "say": word })).await;
        assert_eq!(run.status, RunStatus::Ok);
        ids.push(run.id);
        pack(&rig).await;
    }
    ids.push(rig.run("behaviour:test/one@1", json!({ "say": "kept" })).await.id);
    let listed = rig.engine.recent_runs(10, None).await.unwrap();
    let mut listed: Vec<RunInfo> = listed.into_iter().filter(|run| ids.contains(&run.id)).collect();
    assert_eq!(listed.len(), 4, "{listed:?}");

    // The first part is cut short; and one run has gone since the list was read.
    let place = &listed.iter().find(|run| run.id == ids[0]).unwrap().archived.as_ref().unwrap().place;
    let file = runs::archive::Archive::of(&rig.journal)
        .folder("")
        .unwrap()
        .join(runs::archive::Place::read(place).unwrap().file());
    let bytes = std::fs::read(&file).unwrap();
    std::fs::write(&file, &bytes[..bytes.len() / 2]).unwrap();
    listed.iter_mut().find(|run| run.id == ids[2]).unwrap().id = "run_gone".into();

    let places = rig.engine.places(&listed).await.expect("one broken part does not take the list down");
    assert_eq!(places.len(), 4);
    for (id, says) in [(ids[0].as_str(), "could not be read"), ("run_gone", "there is no run")] {
        let Places { unread, why, .. } = &places[id];
        assert!(why.as_ref().expect("it says why").contains(says), "{id}: {places:?}");
        assert!(!unread, "{id}: no event it heard was found that cannot be read: {places:?}");
    }
    for id in [&ids[1], &ids[3]] {
        assert_eq!(places[id.as_str()], Places::default(), "{id}: {places:?}");
    }

    // Read alone it says the same; and its part mended, it is read whole again.
    let alone = rig.engine.run(&ids[0]).await.unwrap();
    assert!(alone.steps.is_empty(), "{alone:?}");
    assert_eq!(runs::handed::places(&alone), places[&ids[0]], "{alone:?}");
    std::fs::write(&file, &bytes).unwrap();
    let mended = rig.engine.run(&ids[0]).await.unwrap();
    assert!(!mended.steps.is_empty(), "{mended:?}");
    assert_eq!(runs::handed::places(&mended), Places::default(), "{mended:?}");
    assert_eq!(rig.engine.places(&listed).await.unwrap()[&ids[0]], Places::default());
}
