//! What a factory takes on disk, as plain values (`kernel::storage`): which line a file of a project's folder is
//! counted in, the parts lines are shown under, the settings a count is held to, and bytes and ages in words.

use kernel::storage::{
    BUILT, Heard, Line, Part, Settings, Tally, Weighed, ago, bytes, is_media, restrictions, sorted,
};

fn built() -> Vec<String> {
    BUILT.iter().map(|name| name.to_string()).collect()
}

#[test]
fn a_file_of_a_projects_folder_is_counted_in_one_line_by_where_it_is() {
    let built = built();
    let cases = [
        ("README.md", Line::Folder),
        ("docs/notes/one.md", Line::Folder),
        ("assets/hero.png", Line::Pictures),
        ("assets/demo.MP4", Line::Pictures),
        ("models/car.glb", Line::Pictures),
        (".git/objects/ab/cdef", Line::History),
        (".git/HEAD", Line::History),
        (".lanes/shop-1/README.md", Line::Lanes),
        // A card's copy of a picture is the card's copy, not the project's picture.
        (".lanes/shop-1/assets/hero.png", Line::Lanes),
        (".lanes/shop-1/target/debug/shop", Line::BuiltInLanes),
        (".lanes/shop-1/web/node_modules/x/index.js", Line::BuiltInLanes),
        (".lanes/.gitignore", Line::Lanes),
        ("target/debug/shop", Line::Built),
        ("web/node_modules/left-pad/index.js", Line::Built),
        ("tools/__pycache__/a.pyc", Line::Built),
        // A file called as a folder a build makes is a file.
        ("target", Line::Folder),
        ("notes/target.md", Line::Folder),
        // A picture a build made is what the build made.
        ("dist/logo.png", Line::Built),
    ];
    for (path, line) in cases {
        assert_eq!(sorted(path, &built), line, "{path}");
    }
}

#[test]
fn which_folders_a_build_makes_is_what_the_settings_say_and_nothing_else() {
    let own = vec!["out".to_string()];
    assert_eq!(sorted("out/app.js", &own), Line::Built);
    assert_eq!(sorted("target/debug/shop", &own), Line::Folder, "no longer named");
    assert_eq!(sorted(".git/HEAD", &own), Line::History, "a repository's history whatever the names");
    assert_eq!(sorted(".lanes/a/out/app.js", &own), Line::BuiltInLanes);
}

#[test]
fn every_line_of_a_project_is_in_one_of_the_owners_five_parts_and_the_factorys_own_in_none() {
    let of_projects = [
        (Line::Folder, Part::Files),
        (Line::Kept, Part::Files),
        (Line::Lanes, Part::Files),
        (Line::Pictures, Part::Media),
        (Line::Attached, Part::Media),
        (Line::Posted, Part::Media),
        (Line::History, Part::Versions),
        (Line::Records, Part::Versions),
        (Line::Built, Part::MadeAgain),
        (Line::BuiltInLanes, Part::MadeAgain),
        (Line::Trashed, Part::Trash),
    ];
    for (line, part) in of_projects {
        assert_eq!(line.part(), Some(part), "{line:?}");
        assert!(!line.says().is_empty());
    }
    for line in [Line::Journal, Line::Search, Line::Logs, Line::Agents, Line::Program, Line::Other] {
        assert_eq!(line.part(), None, "{line:?} is the factory's own");
    }
    let said: Vec<&str> = Part::ALL.iter().map(|part| part.says()).collect();
    assert_eq!(said, ["Your files", "Media", "Versions", "Can likely be made again", "The Trash"]);
}

#[test]
fn what_is_kept_from_some_readers_is_counted_in_its_line_and_said_beside_it() {
    let mut weighed = Weighed::default();
    weighed.add(Line::Folder, 100, false);
    weighed.add(Line::Folder, 50, true);
    weighed.add(Line::Attached, 7, true);
    assert_eq!(weighed.lines[&Line::Folder], Tally { bytes: 150, files: 2 });
    assert_eq!(weighed.kept[&Line::Folder], Tally { bytes: 50, files: 1 });
    assert_eq!(weighed.whole(), Tally { bytes: 157, files: 3 }, "each byte once");
}

#[test]
fn the_settings_say_their_defaults_and_refuse_what_cannot_be_a_folders_name_or_a_time() {
    let usual = Settings::default();
    assert_eq!(usual.built, built());
    assert_eq!((usual.fresh_minutes, usual.floor_seconds), (60, 60));
    let changed =
        usual.changed(Some(vec!["out".into(), " out ".into(), "".into()]), Some(5), Some(0)).unwrap();
    assert_eq!(changed.built, vec!["out".to_string()], "trimmed, once each");
    assert_eq!((changed.fresh_minutes, changed.floor_seconds), (5, 0));
    assert_eq!(usual.changed(None, None, None).unwrap(), usual, "nothing said changes nothing");
    for refused in [vec!["a/b".to_string()], vec![".git".to_string()], vec![".lanes".to_string()]] {
        let why = usual.changed(Some(refused.clone()), None, None).unwrap_err();
        assert!(why.contains("one name each"), "{refused:?}: {why}");
    }
    assert!(usual.changed(None, Some(0), None).is_err());
    assert!(usual.changed(None, Some(24 * 60 + 1), None).is_err());
    assert!(usual.changed(None, None, Some(24 * 60 * 60 + 1)).is_err());
}

#[test]
fn bytes_and_ages_are_said_as_a_person_reads_them() {
    let cases = [
        (0, "0 B"),
        (999, "999 B"),
        (1_000, "1 KB"),
        (12 * 1024, "12 KB"),
        (1_572_864, "1.5 MB"),
        (409_567_232, "391 MB"),
        (21 * 1024 * 1024 * 1024, "21 GB"),
        (148 * 1024 * 1024 * 1024 * 1024 / 100, "1.5 TB"),
    ];
    for (count, said) in cases {
        assert_eq!(bytes(count), said, "{count}");
    }
    let now = 10_000_000_000;
    assert_eq!(ago(now, now - 5_000), "just now");
    assert_eq!(ago(now, now - 60_000), "1 minute ago");
    assert_eq!(ago(now, now - 5 * 60_000), "5 minutes ago");
    assert_eq!(ago(now, now - 3 * 3_600_000), "3 hours ago");
    assert_eq!(ago(now, now - 2 * 86_400_000), "2 days ago");
    assert_eq!(ago(now, now + 5_000), "just now", "a clock behind says no less than nothing");
}

#[test]
fn a_picture_video_sound_or_model_is_media_by_its_name() {
    for name in ["a.png", "a.JPG", "a.mp4", "a.mp3", "a.glb", "a.psd", "a.mov"] {
        assert!(is_media(name), "{name}");
    }
    for name in ["a.md", "a.rs", "a.pdf", "Makefile", "a.json"] {
        assert!(!is_media(name), "{name}");
    }
}

#[test]
fn what_is_kept_from_some_readers_is_one_number_whatever_the_order_and_another_where_anything_of_it_changed()
{
    let one = restrictions(["notes", "private"], ["att_1", "ratt_2"]);
    assert_eq!(one, restrictions(["private", "notes"], ["ratt_2", "att_1"]), "in any order");
    assert_ne!(one, restrictions(["notes", "private"], ["att_1"]), "a thing no longer kept");
    assert_ne!(one, restrictions(["notes"], ["att_1", "ratt_2"]), "a folder no longer private");
    assert_ne!(restrictions(["a"], []), restrictions([], ["a"]), "a folder is not an id");
    assert_eq!(restrictions([], []), restrictions(Vec::<&str>::new(), Vec::<&str>::new()));
}

#[test]
fn runs_that_ended_are_kept_by_instance_up_to_so_many_and_past_that_as_any_project() {
    let mut heard = Heard::of(2);
    heard.run("one", 10);
    heard.run("two", 20);
    heard.run("one", 5);
    heard.run("one", 30);
    let (each, any) = heard.taken();
    assert_eq!(
        (each.len(), each["one"], each["two"], any),
        (2, 30, 20, None),
        "each with when it last ended"
    );
    assert_eq!(heard.taken(), (Default::default(), None), "taken once");

    // One more than it keeps: none is named, and every project may have changed, as of the latest.
    heard.run("one", 10);
    heard.run("two", 40);
    heard.run("three", 20);
    heard.run("four", 25);
    let (each, any) = heard.taken();
    assert_eq!((each.len(), each["four"], any), (1, 25, Some(40)));
}
