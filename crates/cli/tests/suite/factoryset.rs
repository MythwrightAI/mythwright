//! The factory's own settings, each set once, read and changed from the terminal as Settings in the client does
//! (`factory`), and one's own clock (`clock`).

use crate::Rig;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_factorys_own_settings_and_ones_clock_are_read_and_changed_from_the_terminal() {
    let rig = Rig::signed_in().await;
    let all = rig.run(&["factory"]).await.ok();
    for setting in ["experiments", "elevation", "views", "requests", "icons", "frames", "trash"] {
        assert!(all.lines().any(|line| line.starts_with(setting)), "`{setting}` in {all}");
    }

    // An experiment turned on, and off; one the program does not have is refused, saying what there is.
    let listed: serde_json::Value =
        serde_json::from_str(&rig.run(&["factory", "experiments", "--json"]).await.ok()).unwrap();
    if let Some(name) = listed["experiments"][0]["name"].as_str() {
        assert!(
            rig.run(&["factory", "experiment", name, "on"]).await.ok().starts_with(&format!("{name} is on"))
        );
        assert!(
            rig.run(&["factory", "experiment", name, "off"])
                .await
                .ok()
                .starts_with(&format!("{name} is off"))
        );
    }
    let none = rig.run(&["factory", "experiment", "no-such-thing", "on"]).await;
    assert!(none.code != 0 && !none.err.is_empty(), "{}", none.out);

    // What every page says across its top, said, quietened and said again.
    let said = rig.run(&["factory", "across", "Staging", "copy"]).await.ok();
    assert_eq!(said.trim(), "every page says across its top: Staging copy");
    assert_eq!(
        rig.run(&["factory", "across", "--quiet"]).await.ok().trim(),
        "nothing is said across the top of every page"
    );
    assert!(
        rig.run(&["factory", "across", "--unquiet"]).await.ok().starts_with("every page says across its top")
    );
    let neither = rig.run(&["factory", "across"]).await;
    assert!(neither.code != 0 && neither.err.contains("one of the three"), "{}", neither.err);

    // Elevation, views (the factory's and one's own), Agent requests, icons and frames, each read and changed.
    assert!(rig.run(&["factory", "elevation", "20"]).await.ok().contains("lasts 20 minutes"));
    assert!(rig.run(&["factory", "elevation"]).await.ok().contains("lasts 20 minutes"));
    assert!(
        rig.run(&["factory", "views", "off"]).await.ok().contains("the factory keeps who looks at what: off")
    );
    assert!(
        rig.run(&["factory", "views", "on"]).await.ok().contains("the factory keeps who looks at what: on")
    );
    assert!(
        rig.run(&["factory", "views", "off", "--mine"]).await.ok().contains("what you look at is kept: off")
    );
    assert!(rig.run(&["factory", "requests", "9"]).await.ok().starts_with("Agent requests are kept 9 days"));
    assert!(rig.run(&["factory", "icons", "on"]).await.ok().contains("site icons fetched: on"));
    assert!(rig.run(&["factory", "icons"]).await.ok().contains("site icons fetched: on"));
    // A factory with no application project keeps no frames, and says so, as the route does.
    let frames = rig.run(&["factory", "frames", "on"]).await;
    assert!(frames.code != 0 && frames.err.contains("no application project"), "{}", frames.err);
    let wrong = rig.run(&["factory", "frames", "maybe"]).await;
    assert!(wrong.code != 0 && wrong.err.contains("say `on` or `off`"), "{}", wrong.err);
    assert!(rig.run(&["factory", "trash"]).await.ok().starts_with("the Trash: "));
    assert!(rig.run(&["factory", "vars"]).await.ok().contains("the profile"));
    let unknown = rig.run(&["factory", "colour"]).await;
    assert!(unknown.code != 0 && unknown.err.contains("is no setting of the factory's"), "{}", unknown.err);

    // One's own clock: a zone kept, then the hours, the zone staying as it was.
    let zoned = rig.run(&["clock", "America/Denver"]).await.ok();
    assert!(zoned.starts_with("your times are written in America/Denver"), "{zoned}");
    let hours = rig.run(&["clock", "--hours", "24h"]).await.ok();
    assert_eq!(hours.trim(), "your times are written in America/Denver, on a 24h clock");

    assert!(rig.run(&["help", "factory"]).await.ok().contains("factory views [on|off] [--mine]"));
    assert!(rig.run(&["help", "clock"]).await.ok().contains("clock [<zone>] [--hours 12h|24h]"));
}
