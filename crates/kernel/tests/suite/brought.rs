//! A file brought into a project: what it is called, what kind it is and
//! how it is shown, each a table of cases.

use kernel::brought::{Shown, holds_script, media_of, numbered, range_of, safe_name, shown};

#[test]
fn a_name_brought_in_is_made_safe_to_keep_anywhere_and_to_write_in_an_address() {
    let long = format!("{}.png", "a".repeat(140));
    let kept = format!("{}.png", "a".repeat(100));
    let cases: &[(&str, &str, Option<&str>, &str)] = &[
        // (what it is, the name it came with, the kind said beside it, what it is called)
        ("a plain name", "sketch.png", None, "sketch.png"),
        ("spaces", "Map of the coast.jpg", None, "Map-of-the-coast.jpg"),
        ("a run of spaces and refused letters", "a  b<>|c.png", None, "a-b-c.png"),
        ("the last part of a path", "C:\\Users\\ada\\Pictures\\shore.webp", None, "shore.webp"),
        ("a path that climbs", "../../etc/passwd", None, "passwd"),
        ("an ending written large", "SHORE.JPEG", None, "SHORE.jpeg"),
        ("a hidden name", ".secret.png", None, "secret.png"),
        ("dots and dashes at the ends", "--notes..txt..", None, "notes.txt"),
        ("no ending, a kind said", "image", Some("image/png"), "image.png"),
        ("no ending, a kind said with more", "clip", Some("image/jpeg; q=1"), "clip.jpg"),
        ("no name at all, a picture", "", Some("image/webp"), "picture.webp"),
        ("no name at all, a file", "", None, "file"),
        ("only an ending", ".png", None, "png"),
        ("an ending kept over the kind said", "drawing.svg", Some("image/png"), "drawing.svg"),
        ("a dot that is no ending", "version 1.2 final", None, "version-1.2-final"),
        ("a Windows device", "con.txt", None, "con-file.txt"),
        ("a Windows device written large", "NUL", None, "NUL-file"),
        ("a name that only begins as a device's", "console.txt", None, "console.txt"),
        ("letters of any language", "Küste über Nacht.png", None, "Küste-über-Nacht.png"),
        ("brackets and what ends an address", "photo (1) [old] #2 100%.jpg", None, "photo-1-old-2-100.jpg"),
        ("a control character", "a\u{7}b.png", None, "a-b.png"),
        ("a long name", &long, None, &kept),
    ];
    for (what, name, media, called) in cases {
        assert_eq!(safe_name(name, *media), *called, "{what}");
    }
}

#[test]
fn a_name_taken_is_given_the_next_number_before_its_ending() {
    let cases: &[(&str, usize, &str)] = &[
        ("sketch.png", 1, "sketch.png"),
        ("sketch.png", 2, "sketch-2.png"),
        ("sketch.png", 12, "sketch-12.png"),
        ("notes", 3, "notes-3"),
        ("map.of.coast.jpg", 2, "map.of.coast-2.jpg"),
    ];
    for (name, n, called) in cases {
        assert_eq!(numbered(name, *n), *called, "{name} {n}");
    }
}

#[test]
fn a_file_is_shown_by_what_its_name_says_and_a_drawing_with_script_is_only_a_file() {
    let plain = br##"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"><rect width="10" height="10" fill="#333"/></svg>"##;
    let cases: &[(&str, &str, &[u8], Shown)] = &[
        ("a PNG", "a.png", b"", Shown::Picture),
        ("a JPEG", "a.JPG", b"", Shown::Picture),
        ("a GIF", "a.gif", b"", Shown::Picture),
        ("a WebP", "a.webp", b"", Shown::Picture),
        ("an AVIF", "a.avif", b"", Shown::Picture),
        ("a drawing", "a.svg", plain, Shown::Picture),
        ("a drawing with a script", "a.svg", b"<svg><script>alert(1)</script></svg>", Shown::File),
        ("a drawing run on an event", "a.svg", b"<svg onload=\"alert(1)\"></svg>", Shown::File),
        ("a drawing that leads to script", "a.svg", b"<svg><a href=\"javascript:x()\"/></svg>", Shown::File),
        ("a BMP, which not every browser draws", "a.bmp", b"", Shown::File),
        ("a video", "a.mp4", b"", Shown::Video),
        ("a web video", "a.webm", b"", Shown::Video),
        ("a sound", "a.mp3", b"", Shown::Sound),
        ("a sound of another kind", "a.ogg", b"", Shown::Sound),
        ("a PDF", "a.pdf", b"", Shown::Pdf),
        ("a page", "a.html", b"<script>x</script>", Shown::File),
        ("an archive", "a.zip", b"", Shown::File),
        ("no ending", "README", b"", Shown::File),
    ];
    for (what, name, bytes, how) in cases {
        assert_eq!(shown(name, bytes), *how, "{what}");
    }
    assert_eq!(media_of("a.png"), "image/png");
    assert_eq!(media_of("a.pdf"), "application/pdf");
    assert_eq!(media_of("a"), "application/octet-stream");
    assert!(!holds_script(b"<svg><text>Ones and onions</text></svg>"));
}

#[test]
fn a_range_asked_for_is_answered_in_one_part_or_not_at_all() {
    type Case = (&'static str, u64, Option<(u64, u64)>);
    let cases: &[Case] = &[
        ("bytes=0-99", 1000, Some((0, 99))),
        ("bytes=500-", 1000, Some((500, 999))),
        ("bytes=-100", 1000, Some((900, 999))),
        ("bytes=-5000", 1000, Some((0, 999))),
        ("bytes=900-5000", 1000, Some((900, 999))),
        ("bytes=1000-", 1000, None),
        ("bytes=9-3", 1000, None),
        ("bytes=0-1,5-9", 1000, None),
        ("bytes=-", 1000, None),
        ("bytes=a-b", 1000, None),
        ("items=0-9", 1000, None),
        ("bytes=0-", 0, None),
    ];
    for (said, size, part) in cases {
        assert_eq!(range_of(said, *size), *part, "{said} of {size}");
    }
}
