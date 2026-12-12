//! What the window shows at once, before it knows where it is going (card
//! 1310), and how it says where the wait went.

use std::cell::Cell;
use std::time::Duration;

use desktop::{loading_page, opening, says_times, time_line};

#[test]
fn the_window_opens_on_the_loading_screen_saying_the_lines_that_ship() {
    let shipped = kernel::booting::shipped();
    let page = loading_page(2);
    assert!(page.starts_with("<!doctype html>"), "{page}");
    assert!(page.contains("<svg viewBox=\"99 88 360 360\""), "the client's mark: {page}");
    assert!(page.contains("id=\"booting\" role=\"status\" aria-label=\"Loading\""), "{page}");
    assert!(
        page.contains(&kernel::booting::said(&shipped, 2)),
        "every line that ships, from the one picked: {page}"
    );
    assert!(page.contains(&kernel::booting::sheet(shipped.len())), "shown in turn by its style: {page}");
    assert!(page.contains("prefers-color-scheme: light"), "on the ground of the system's scheme: {page}");
    assert!(!page.contains("<script") && !page.contains("http"), "nothing in it runs or reaches out: {page}");
}

#[test]
fn the_window_says_its_times_only_when_asked() {
    for (value, says) in [
        (None, false),
        (Some(""), false),
        (Some("0"), false),
        (Some("1"), true),
        (Some(" yes "), true),
        (Some("true"), true),
    ] {
        assert_eq!(says_times(value), says, "{value:?}");
    }
    assert_eq!(time_line("link", Duration::from_millis(2310)), "window: link at 2310 ms");
}

#[test]
fn the_window_goes_to_its_link_or_says_what_is_wrong_asking_only_where_it_must() {
    let asked = Cell::new(0);
    let ask = || {
        asked.set(asked.get() + 1);
        "http://127.0.0.1:7700/#once=asked".to_string()
    };
    assert_eq!(opening(Some("not running".into()), None, ask), Err("not running".to_string()));
    assert_eq!(
        opening(None, Some("http://127.0.0.1:7700/#once=given"), ask),
        Ok("http://127.0.0.1:7700/#once=given".to_string())
    );
    assert_eq!(asked.get(), 0, "nothing asked where it is not needed");
    assert_eq!(opening(None, None, ask), Ok("http://127.0.0.1:7700/#once=asked".to_string()));
    assert_eq!(asked.get(), 1);
}
