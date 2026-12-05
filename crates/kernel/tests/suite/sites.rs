//! The sites a page links to, as their icons are fetched by (card 963).

use kernel::sites::{Linked, file_of, is_site, kind_of, linked};

#[test]
fn each_site_a_link_names_is_said_once_with_whether_it_was_said_over_tls_and_none_a_word_names() {
    let cases: &[(&str, &[(&str, bool)])] = &[
        ("[a](http://Example.com/x) and [b](http://example.com/y)", &[("example.com", false)]),
        (
            "<http://127.0.0.1:8123/page> then https://news.example.org?q=1",
            &[("127.0.0.1:8123", false), ("news.example.org", true)],
        ),
        ("[a](https://example.com/) and [b](http://example.com/)", &[("example.com", true)]),
        ("xhttp://example.com and httpx://example.com are no links", &[]),
        ("http://user@example.com/ signs in, and is no site", &[]),
        ("http://-bad.example/ http://ok.example#top", &[("ok.example", false)]),
        ("nothing here, not even http alone", &[]),
    ];
    for (text, sites) in cases {
        let wanted: Vec<Linked> =
            sites.iter().map(|(site, secure)| Linked { site: site.to_string(), secure: *secure }).collect();
        assert_eq!(linked(text), wanted, "{text}");
    }
}

#[test]
fn a_site_is_a_host_with_its_port_and_is_kept_as_a_file_named_for_it() {
    assert!(is_site("example.com") && is_site("127.0.0.1:8123"));
    for wrong in ["", "Example.com", "a..b", "a.com:", "a.com:123456", "../x", "a/b", "a.com:80:81"] {
        assert!(!is_site(wrong), "{wrong}");
        assert_eq!(file_of(wrong), None, "{wrong}");
    }
    assert_eq!(file_of("127.0.0.1:8123").as_deref(), Some("127.0.0.1_8123.icon"));
}

#[test]
fn an_icon_is_a_picture_a_page_draws_and_a_drawing_that_may_carry_script_is_not() {
    let cases: &[(&[u8], &str)] = &[
        (&[0x89, b'P', b'N', b'G', 1], "image/png"),
        (&[0, 0, 1, 0, 1], "image/x-icon"),
        (b"GIF89a", "image/gif"),
        (&[0xFF, 0xD8, 0xFF, 0xE0], "image/jpeg"),
        (b"RIFF\0\0\0\0WEBPVP8", "image/webp"),
        (b"<svg xmlns=\"http://www.w3.org/2000/svg\"><script/></svg>", "application/octet-stream"),
        (b"<!doctype html>", "application/octet-stream"),
        (b"", "application/octet-stream"),
    ];
    for (bytes, kind) in cases {
        assert_eq!(kind_of(bytes), *kind);
    }
}
