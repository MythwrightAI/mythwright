//! What the loading screen says while the client starts (`kernel::booting`,
//! card 1310): the lines a file says, as text, one at a time.

use kernel::booting::{EVERY_MS, LONGEST, MOST, SHIPPED, escaped, first, read, said, sheet, shipped};

#[test]
fn a_file_says_a_line_each_with_remarks_and_blank_lines_passed_over() {
    let cases: &[(&str, &[&str])] = &[
        ("", &[]),
        ("# only a remark\n\n   \n", &[]),
        ("Oiling the gears\n", &["Oiling the gears"]),
        ("\u{feff}First\r\nSecond\r\n", &["First", "Second"]),
        (
            "  Spaced    out \t words  \n#not said\n  # nor this\nkept # as said\n",
            &["Spaced out words", "kept # as said"],
        ),
        ("<b>Bold</b> & \"brave\"\n", &["<b>Bold</b> & \"brave\""]),
        ("bell\u{7}rung\n", &["bellrung"]),
    ];
    for (text, lines) in cases {
        let got = read(text);
        assert_eq!(got.lines, *lines, "{text:?}");
        assert!(got.left.is_empty(), "{text:?}: {:?}", got.left);
    }
}

#[test]
fn a_line_too_long_and_lines_past_the_most_are_left_out_and_said() {
    let long = "x".repeat(LONGEST + 1);
    let got = read(&format!("short\n{long}\n{}\n", "y".repeat(LONGEST)));
    assert_eq!(got.lines, ["short".to_string(), "y".repeat(LONGEST)]);
    assert_eq!(got.left, [format!("line 2 is longer than {LONGEST} letters, so it is left out")]);
    let many: String = (0..MOST + 5).map(|n| format!("line {n}\n")).collect();
    let got = read(&many);
    assert_eq!(got.lines.len(), MOST);
    assert_eq!(
        got.left,
        [format!("the lines from line {} on are left out: the screen says {MOST} at most", MOST + 1)]
    );
}

#[test]
fn the_lines_that_ship_are_short_friendly_and_about_two_dozen() {
    let lines = shipped();
    assert!((20..=40).contains(&lines.len()), "{}", lines.len());
    assert!(read(SHIPPED).left.is_empty());
    for line in &lines {
        assert!(line.chars().count() <= 40, "short: {line}");
        assert!(line.ends_with('…'), "each trails off as it waits: {line}");
        assert_eq!(&escaped(line), line, "plain words: {line}");
    }
}

#[test]
fn a_line_goes_in_the_page_as_text_and_nothing_else() {
    let cases = [
        ("plain", "plain"),
        ("<script>alert(1)</script>", "&lt;script&gt;alert(1)&lt;/script&gt;"),
        ("a & b", "a &amp; b"),
        ("\"quoted\" and 'single'", "&quot;quoted&quot; and &#39;single&#39;"),
        ("</p><p onclick=x>", "&lt;/p&gt;&lt;p onclick=x&gt;"),
    ];
    for (text, out) in cases {
        assert_eq!(escaped(text), out);
    }
}

#[test]
fn the_lines_begin_at_the_one_picked_and_go_round() {
    let lines: Vec<String> = ["One", "Two <b>", "Three"].map(String::from).to_vec();
    assert_eq!(
        said(&lines, 1),
        "<p id=\"booting-lines\" aria-hidden=\"true\"><span style=\"--n:0\">Two &lt;b&gt;</span>\
         <span style=\"--n:1\">Three</span><span style=\"--n:2\">One</span></p>"
    );
    assert_eq!(said(&lines, 4), said(&lines, 1), "a place past the end goes round");
    assert_eq!(said(&[], 0), "", "no lines, nothing in the page");
    for _ in 0..50 {
        assert!(first(3) < 3);
    }
    assert_eq!(first(0), 0);
    assert_eq!(first(1), 0);
}

#[test]
fn each_line_is_shown_in_turn_for_its_time_and_one_alone_stays() {
    let three = sheet(3);
    let round = EVERY_MS * 3;
    assert!(three.contains(&format!("animation:booting-line {round}ms linear infinite")), "{three}");
    assert!(three.contains(&format!("animation-delay:calc(var(--n) * {EVERY_MS}ms)")), "{three}");
    assert!(
        three.contains(
            "@keyframes booting-line{0%{opacity:0}4.545%{opacity:1}28.788%{opacity:1}33.333%,100%{opacity:0}}"
        ),
        "{three}"
    );
    let one = sheet(1);
    assert!(one.ends_with("#booting-lines>span{opacity:1}") && !one.contains("@keyframes"), "{one}");
    for text in [three, one] {
        assert!(!text.contains("</style") && !text.contains("url("), "nothing in it reaches out: {text}");
    }
}
