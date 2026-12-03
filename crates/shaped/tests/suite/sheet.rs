//! A factory's own stylesheet's addresses as the daemon hands it over
//! (`shaped::sheet`): a file beside it named by its path reached through
//! the daemon, and nothing else changed.

use shaped::sheet::reached;

fn to(path: &str) -> String {
    format!("/api/parts/style/file?path={path}&by=ab")
}

#[test]
fn a_file_named_from_where_the_sheet_is_is_reached_through_the_daemon_and_nothing_else_is_changed() {
    let cases: &[(&str, &str)] = &[
        (
            "a { background: url(hud.png) }",
            "a { background: url(\"/api/parts/style/file?path=styles/hud.png&by=ab\") }",
        ),
        (
            "a{b:url('art/grid.svg#cell')}",
            "a{b:url(\"/api/parts/style/file?path=styles/art/grid.svg&by=ab#cell\")}",
        ),
        (
            "a{b:url( \"../pictures/x.png\" )}",
            "a{b:url( \"/api/parts/style/file?path=pictures/x.png&by=ab\" )}",
        ),
        ("a{b:URL(face.woff2?v=3)}", "a{b:URL(\"/api/parts/style/file?path=styles/face.woff2&by=ab\")}"),
        ("a{b:url(my%20face.woff)}", "a{b:url(\"/api/parts/style/file?path=styles/my face.woff&by=ab\")}"),
        (
            "@font-face{src:url(a.woff2) format('woff2'),url(a.woff)}",
            "@font-face{src:url(\"/api/parts/style/file?path=styles/a.woff2&by=ab\") format('woff2'),url(\"/api/parts/style/file?path=styles/a.woff&by=ab\")}",
        ),
        // Elsewhere, in the page, nothing, or above the top: as written.
        ("a{b:url(https://example.com/x.png)}", "a{b:url(https://example.com/x.png)}"),
        ("a{b:url('//example.com/x.png')}", "a{b:url('//example.com/x.png')}"),
        ("a{b:url(data:image/png;base64,AAAA)}", "a{b:url(data:image/png;base64,AAAA)}"),
        ("a{b:url(/lib/x.png)}", "a{b:url(/lib/x.png)}"),
        ("a{filter:url(#glow)}", "a{filter:url(#glow)}"),
        ("a{b:url(../../x.png)}", "a{b:url(../../x.png)}"),
        ("a{b:url()}", "a{b:url()}"),
        ("a{b:url(\"\")}", "a{b:url(\"\")}"),
        // Not a url(): in a comment, in a string, part of a longer name.
        ("/* url(hud.png) */ a{}", "/* url(hud.png) */ a{}"),
        ("a{content:'url(hud.png)'}", "a{content:'url(hud.png)'}"),
        ("a{b:my-url(hud.png)}", "a{b:my-url(hud.png)}"),
        ("a{content:\"\\\"url(x)\"}", "a{content:\"\\\"url(x)\"}"),
        // Unclosed, and letters of every kind, as they were.
        ("a{b:url(\"hud.png", "a{b:url(\"hud.png"),
        ("/* unclosed", "/* unclosed"),
        ("a::before{content:'→ ☰'}", "a::before{content:'→ ☰'}"),
    ];
    for (sheet, wanted) in cases {
        assert_eq!(reached(sheet, "styles", to), *wanted, "{sheet}");
    }
}
