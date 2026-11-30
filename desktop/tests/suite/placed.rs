//! Where the window opens, given what was kept of it and the screens there
//! are, and what is kept of it as it is: with no window.

use std::time::{Duration, Instant};

use desktop::placed::{
    self, DEFAULT, Kept, MIN, Opening, QUIET, Rect, Screen, ScreenNamed, Seen, Settling, keeping, opening,
};

fn rect(x: i32, y: i32, width: u32, height: u32) -> Rect {
    Rect { x, y, width, height }
}

/// A screen with a bar of `bar` along its top, as most systems have.
fn screen(name: &str, x: i32, y: i32, width: u32, height: u32, bar: u32, primary: bool) -> Screen {
    Screen {
        name: Some(name.to_string()),
        area: rect(x, y, width, height),
        work: rect(x, y + bar as i32, width, height - bar),
        scale: 1.0,
        primary,
    }
}

fn named(name: &str, x: i32, y: i32) -> Option<ScreenNamed> {
    Some(ScreenNamed { name: Some(name.to_string()), x, y })
}

fn kept(width: u32, height: u32, x: i32, y: i32, on: Option<ScreenNamed>) -> Kept {
    Kept { width, height, x, y, maximized: false, fullscreen: false, screen: on }
}

fn at(width: u32, height: u32, place: (i32, i32), screen: usize) -> Opening {
    Opening { width, height, at: Some(place), maximized: false, fullscreen: false, screen: Some(screen) }
}

#[test]
fn the_window_opens_where_it_was_left_where_that_is_still_somewhere_to_be() {
    // A laptop's screen, the main one, and a bigger one to its right.
    let laptop = screen("Built-in", 0, 0, 1920, 1080, 40, true);
    let big = screen("DELL U2720Q", 1920, 0, 2560, 1440, 0, false);
    let both = [laptop.clone(), big.clone()];
    let on_big = named("DELL U2720Q", 1920, 0);
    let mut big_moved = big.clone();
    (big_moved.area.x, big_moved.work.x) = (-2560, -2560);
    let mut twin = big.clone();
    (twin.area.x, twin.work.x) = (4480, 4480);
    let mut big_scaled = big.clone();
    big_scaled.scale = 2.0;
    let mut maximized = kept(1200, 800, 100, 50, on_big.clone());
    maximized.maximized = true;
    let mut fullscreen = kept(1200, 800, 100, 50, on_big.clone());
    fullscreen.fullscreen = true;
    let nameless = Screen { name: None, ..laptop.clone() };

    for (case, was, screens, expected) in [
        (
            "nothing kept: the usual size, in the middle of the main screen's room",
            None,
            &both[..],
            at(DEFAULT.0, DEFAULT.1, ((1920 - 1360) / 2, 40 + (1040 - 860) / 2), 0),
        ),
        (
            "on the screen it was on, at its place and size",
            Some(kept(1200, 800, 100, 50, on_big.clone())),
            &both,
            at(1200, 800, (2020, 50), 1),
        ),
        (
            "that screen arranged elsewhere, found by its name: the same place on it",
            Some(kept(1200, 800, 100, 50, on_big.clone())),
            &[laptop.clone(), big_moved.clone()],
            at(1200, 800, (-2460, 50), 1),
        ),
        (
            "two screens of its model, neither where it was: no telling which, so the main one",
            Some(kept(1200, 800, 100, 50, on_big.clone())),
            &[laptop.clone(), big_moved.clone(), twin],
            at(1200, 800, (360, 40 + 120), 0),
        ),
        (
            "that screen gone: at its size in the middle of the main one",
            Some(kept(1200, 800, 100, 50, on_big.clone())),
            std::slice::from_ref(&laptop),
            at(1200, 800, (360, 160), 0),
        ),
        (
            "too big for the main screen's room: made to fit it",
            Some(kept(2400, 1400, 100, 50, on_big.clone())),
            std::slice::from_ref(&laptop),
            at(1920, 1040, (0, 40), 0),
        ),
        (
            "too big for its own screen now: made to fit that",
            Some(kept(3000, 2000, 0, 0, on_big.clone())),
            &both,
            at(2560, 1440, (1920, 0), 1),
        ),
        (
            "under the smallest it may be: raised to it",
            Some(kept(300, 200, 100, 50, on_big.clone())),
            &both,
            at(MIN.0, MIN.1, (2020, 50), 1),
        ),
        (
            "its top left off every screen: brought onto the main one",
            Some(kept(1200, 800, 5000, 3000, on_big.clone())),
            &both,
            at(1200, 800, (360, 160), 0),
        ),
        (
            "its top above the screen, nothing to take hold of: brought onto the main one",
            Some(kept(1200, 800, 100, -400, on_big.clone())),
            &both,
            at(1200, 800, (360, 160), 0),
        ),
        (
            "mostly off the screen's edge, its top still to be taken hold of: left there",
            Some(kept(1200, 800, 2400, 1300, on_big.clone())),
            &both,
            at(1200, 800, (4320, 1300), 1),
        ),
        (
            "under the main screen's bar: brought out from under it",
            Some(kept(1200, 800, 100, 10, named("Built-in", 0, 0))),
            &both,
            at(1200, 800, (360, 160), 0),
        ),
        (
            "a screen at twice the scale: its place counted in the window's pixels there",
            Some(kept(1200, 700, 100, 50, on_big.clone())),
            &[laptop.clone(), big_scaled],
            at(1200, 700, (2120, 100), 1),
        ),
        (
            "no screen said to be the main one: the first",
            Some(kept(1200, 800, 100, 50, named("gone", 9, 9))),
            &[Screen { primary: false, ..laptop.clone() }, big.clone()],
            at(1200, 800, (360, 160), 0),
        ),
        (
            "a screen with no name is found by its place",
            Some(kept(1200, 800, 100, 50, Some(ScreenNamed { name: None, x: 0, y: 0 }))),
            &[nameless],
            at(1200, 800, (100, 50), 0),
        ),
        (
            "maximised: maximised again, on the screen it was on",
            Some(maximized),
            &both,
            Opening { maximized: true, ..at(1200, 800, (2020, 50), 1) },
        ),
        (
            "full screen: full screen again, on the screen it was on",
            Some(fullscreen.clone()),
            &both,
            Opening { fullscreen: true, ..at(1200, 800, (2020, 50), 1) },
        ),
        (
            "full screen on a screen that is gone: full screen on the main one",
            Some(fullscreen),
            std::slice::from_ref(&laptop),
            Opening { fullscreen: true, ..at(1200, 800, (360, 160), 0) },
        ),
        (
            "no screens known: wherever the system puts it, no smaller than the smallest",
            Some(kept(300, 900, 0, 0, None)),
            &[],
            Opening {
                width: MIN.0,
                height: 900,
                at: None,
                maximized: false,
                fullscreen: false,
                screen: None,
            },
        ),
    ] {
        assert_eq!(opening(was.as_ref(), screens), expected, "{case}");
    }
}

#[test]
fn what_is_kept_is_where_the_window_is_and_what_it_goes_back_to() {
    let laptop = screen("Built-in", 0, 0, 1920, 1080, 40, true);
    let big = screen("DELL U2720Q", 1920, 0, 2560, 1440, 0, false);
    let on_big = named("DELL U2720Q", 1920, 0);
    let mut big_scaled = big.clone();
    big_scaled.scale = 2.0;
    let seen = |width, height, at: Option<(i32, i32)>, on: Option<&Screen>| Seen {
        width,
        height,
        at,
        maximized: false,
        fullscreen: false,
        minimized: false,
        screen: on.cloned(),
    };
    let before = kept(1200, 800, 100, 50, on_big.clone());
    let mut was_maximized = before.clone();
    was_maximized.maximized = true;

    for (case, was, now, expected) in [
        (
            "where it is, from the corner of its screen",
            None,
            seen(1200, 800, Some((2020, 50)), Some(&big)),
            Some(before.clone()),
        ),
        (
            "just as it was kept: nothing to write",
            Some(before.clone()),
            seen(1200, 800, Some((2020, 50)), Some(&big)),
            None,
        ),
        (
            "moved onto the other screen",
            Some(before.clone()),
            seen(1000, 700, Some((30, 90)), Some(&laptop)),
            Some(kept(1000, 700, 30, 90, named("Built-in", 0, 0))),
        ),
        (
            "on a screen at twice the scale, its place in its own pixels",
            None,
            seen(1200, 700, Some((2120, 100)), Some(&big_scaled)),
            Some(kept(1200, 700, 100, 50, on_big.clone())),
        ),
        (
            "maximised: the size and place it goes back to are kept with it",
            Some(before.clone()),
            Seen { maximized: true, ..seen(2560, 1440, Some((1920, 0)), Some(&big)) },
            Some(was_maximized.clone()),
        ),
        (
            "let out of maximised: as it is again",
            Some(was_maximized.clone()),
            seen(1200, 800, Some((2020, 50)), Some(&big)),
            Some(before.clone()),
        ),
        (
            "maximised on another screen: the size it goes back to, in the middle of that one",
            Some(before.clone()),
            Seen { maximized: true, ..seen(1920, 1040, Some((0, 40)), Some(&laptop)) },
            Some(Kept { maximized: true, ..kept(1200, 800, 360, 160, named("Built-in", 0, 0)) }),
        ),
        (
            "maximised with nothing kept before: the usual size to go back to",
            None,
            Seen { maximized: true, ..seen(1920, 1040, Some((0, 40)), Some(&laptop)) },
            Some(Kept { maximized: true, ..kept(DEFAULT.0, DEFAULT.1, 280, 130, named("Built-in", 0, 0)) }),
        ),
        (
            "full screen: the same",
            Some(before.clone()),
            Seen { fullscreen: true, ..seen(2560, 1440, Some((1920, 0)), Some(&big)) },
            Some(Kept { fullscreen: true, ..before.clone() }),
        ),
        (
            "minimised: not where it will be seen again, so nothing",
            Some(before.clone()),
            Seen { minimized: true, ..seen(160, 28, Some((-32000, -32000)), Some(&laptop)) },
            None,
        ),
        (
            "the system says no place (Wayland): the place it had is kept",
            Some(before.clone()),
            seen(1300, 800, None, Some(&big)),
            Some(kept(1300, 800, 100, 50, on_big.clone())),
        ),
        (
            "the system says no screen: its place as the desktop has it",
            None,
            seen(1200, 800, Some((2020, 50)), None),
            Some(kept(1200, 800, 2020, 50, None)),
        ),
    ] {
        assert_eq!(keeping(was.as_ref(), &now), expected, "{case}");
    }
}

#[test]
fn what_is_kept_opens_the_window_where_it_was() {
    // The two halves together: a window kept where it is opens there.
    let screens =
        [screen("Built-in", 0, 0, 1920, 1080, 40, true), screen("DELL", 1920, 0, 2560, 1440, 0, false)];
    let seen = Seen {
        width: 1500,
        height: 900,
        at: Some((2200, 300)),
        maximized: false,
        fullscreen: false,
        minimized: false,
        screen: Some(screens[1].clone()),
    };
    let kept = keeping(None, &seen).unwrap();
    assert_eq!(opening(Some(&kept), &screens), at(1500, 900, (2200, 300), 1));
}

#[test]
fn what_is_kept_is_read_back_and_anything_broken_is_nothing() {
    let kept = Kept {
        width: 1200,
        height: 800,
        x: -40,
        y: 50,
        maximized: true,
        fullscreen: false,
        screen: named("DELL U2720Q", 1920, 0),
    };
    assert_eq!(placed::read(&placed::written(&kept)), Some(kept.clone()));
    let nameless = Kept { screen: Some(ScreenNamed { name: None, x: 0, y: 0 }), ..kept.clone() };
    assert_eq!(placed::read(&placed::written(&nameless)), Some(nameless));
    let nowhere = Kept { screen: None, ..kept.clone() };
    assert_eq!(placed::read(&placed::written(&nowhere)), Some(nowhere));
    let written = placed::written(&kept);
    assert!(written.ends_with("}\n") && written.contains("\"maximized\": true"), "{written}");

    for broken in [
        "",
        "not json",
        "[]",
        r#"{"width":1200}"#,
        r#"{"width":-1,"height":800,"x":0,"y":0,"maximized":false,"fullscreen":false}"#,
        r#"{"width":1200,"height":800,"x":0,"y":0,"maximized":"yes","fullscreen":false}"#,
        r#"{"width":1200,"height":800,"x":0,"y":0,"maximized":false,"fullscreen":false,"screen":{"name":3,"x":0,"y":0}}"#,
        r#"{"width":1200,"height":800,"x":99999999999,"y":0,"maximized":false,"fullscreen":false}"#,
    ] {
        assert_eq!(placed::read(broken), None, "{broken}");
    }
    // Something added later is passed over.
    assert_eq!(
        placed::read(
            r#"{"width":1200,"height":800,"x":0,"y":0,"maximized":false,"fullscreen":false,"later":1}"#
        ),
        Some(Kept {
            width: 1200,
            height: 800,
            x: 0,
            y: 0,
            maximized: false,
            fullscreen: false,
            screen: None
        })
    );
}

#[test]
fn the_place_is_kept_in_the_settings_folder_made_if_it_is_not_there() {
    let dir = crate::scratch("placed").join("settings");
    assert_eq!(placed::load(&dir), None, "nothing kept yet");
    let kept = kept(1200, 800, 10, 20, named("Built-in", 0, 0));
    placed::save(&dir, &kept).unwrap();
    assert_eq!(placed::load(&dir), Some(kept.clone()));
    let moved = Kept { x: 30, ..kept };
    placed::save(&dir, &moved).unwrap();
    assert_eq!(placed::load(&dir), Some(moved));
    let names: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into())
        .collect();
    assert_eq!(names, [placed::FILE], "written beside and put in place, nothing left over");
    std::fs::write(dir.join(placed::FILE), "{ cut short").unwrap();
    assert_eq!(placed::load(&dir), None, "a broken file is no file");
    let _ = std::fs::remove_dir_all(dir.parent().unwrap());
}

#[test]
fn a_move_is_written_once_the_window_has_been_still_a_while() {
    let start = Instant::now();
    let mut settling = Settling::default();
    assert!(!settling.settled(start) && settling.deadline().is_none(), "nothing moved, nothing to write");
    // A drag: one move after another, each putting it off.
    for step in 0..10 {
        settling.stirred(start + Duration::from_millis(50 * step));
        assert!(!settling.settled(start + Duration::from_millis(50 * step + 10)));
    }
    let last = start + Duration::from_millis(450);
    assert_eq!(settling.deadline(), Some(last + QUIET));
    assert!(!settling.settled(last + QUIET - Duration::from_millis(1)));
    assert!(settling.settled(last + QUIET), "still for long enough: written");
    assert!(!settling.settled(last + QUIET * 2) && settling.deadline().is_none(), "and once");
}
