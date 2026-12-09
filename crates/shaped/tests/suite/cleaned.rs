//! A loading screen's picture and sheet as the daemon puts them in the
//! client's page (`shaped::cleaned`): what draws and moves let through,
//! anything that could run or reach out left out with a sentence, and a
//! file that cannot be read refused with why.

use shaped::cleaned::{as_image, in_style, sheet, svg};
use shaped::sheet::Reached;

/// A picture of the application project is put in the page; a place in the
/// picture and a `data:` address are kept; anything else is left out.
fn reach(said: &str) -> Reached {
    match said {
        "glow.png" => Reached::At("data:image/png;base64,AAAA".into()),
        _ if said.starts_with('#') || said.starts_with("data:") => Reached::Kept,
        _ => Reached::Gone,
    }
}

fn cleaned(text: &str) -> (String, Vec<String>) {
    let made = svg(text, &mut reach).unwrap_or_else(|why| panic!("{text}: {why}"));
    (made.text, made.left)
}

#[test]
fn what_draws_and_moves_is_let_through_written_again() {
    let cases: &[(&str, &str)] = &[
        (
            "<svg viewBox=\"0 0 10 10\"><circle cx=\"5\" cy=\"5\" r=\"4\" fill=\"url(#g)\"/></svg>",
            "<svg viewBox=\"0 0 10 10\" aria-hidden=\"true\"><circle cx=\"5\" cy=\"5\" r=\"4\" fill=\"url(#g)\"></circle></svg>",
        ),
        (
            "<?xml version=\"1.0\"?>\n<!DOCTYPE svg [<!ENTITY a \"b\">]>\n<!-- made by hand -->\n<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\"><g><use xlink:href=\"#dot\"/></g></svg>",
            "<svg aria-hidden=\"true\"><g><use href=\"#dot\"></use></g></svg>",
        ),
        (
            "<svg><rect width='4' height='4'><animate attributeName='opacity' values='0;1;0' dur='1.6s' repeatCount='indefinite'/></rect></svg>",
            "<svg aria-hidden=\"true\"><rect width=\"4\" height=\"4\"><animate attributeName=\"opacity\" values=\"0;1;0\" dur=\"1.6s\" repeatCount=\"indefinite\"></animate></rect></svg>",
        ),
        (
            "<svg><style>circle { fill: url(glow.png); } a > b { c: 'x&amp;y' }</style></svg>",
            "<svg aria-hidden=\"true\"><style>circle { fill: url(\"data:image/png;base64,AAAA\"); } a &gt; b { c: 'x&amp;y' }</style></svg>",
        ),
        (
            "<svg><style><![CDATA[ .a { fill: red } ]]></style><text x=\"1\">5 &lt; 6 &#x263A;</text></svg>",
            "<svg aria-hidden=\"true\"><style> .a { fill: red } </style><text x=\"1\">5 &lt; 6 ☺</text></svg>",
        ),
        (
            "<svg><image href=\"glow.png\" width=\"4\"/><image href=\"data:image/png;base64,BBBB\"/></svg>",
            "<svg aria-hidden=\"true\"><image href=\"data:image/png;base64,AAAA\" width=\"4\"></image><image href=\"data:image/png;base64,BBBB\"></image></svg>",
        ),
        (
            "<svg><path d=\"M0 0\" style=\"fill: url(glow.png)\" title=\"&quot;x&quot;\"/></svg>",
            "<svg aria-hidden=\"true\"><path d=\"M0 0\" style=\"fill: url(&quot;data:image/png;base64,AAAA&quot;)\"></path></svg>",
        ),
    ];
    for (text, wanted) in cases {
        assert_eq!(cleaned(text).0, *wanted, "{text}");
    }
}

#[test]
fn anything_that_could_run_or_reach_out_is_left_out_and_said() {
    let cases: &[(&str, &str, &str)] = &[
        (
            "<svg><script>alert(1)</script><g/></svg>",
            "<svg aria-hidden=\"true\"><g></g></svg>",
            "`<script>` is left out",
        ),
        (
            "<svg onload=\"alert(1)\"><g OnClick='x()'/></svg>",
            "<svg aria-hidden=\"true\"><g></g></svg>",
            "`onload` is left out",
        ),
        (
            "<svg><foreignObject><div xmlns=\"http://www.w3.org/1999/xhtml\"><img src=\"x\" onerror=\"alert(1)\"/></div></foreignObject></svg>",
            "<svg aria-hidden=\"true\"></svg>",
            "`<foreignObject>` is left out",
        ),
        (
            "<svg><a href=\"javascript:alert(1)\"><circle r=\"1\"/></a></svg>",
            "<svg aria-hidden=\"true\"></svg>",
            "`<a>` is left out",
        ),
        (
            "<svg><use href=\"https://example.com/x.svg#a\"/><use href=\"data:image/svg+xml,&lt;svg/&gt;\"/></svg>",
            "<svg aria-hidden=\"true\"><use></use><use></use></svg>",
            "a link to `https://example.com/x.svg#a` is left out",
        ),
        (
            "<svg><set attributeName=\"href\" to=\"javascript:alert(1)\"/><animate attributeName=\"onbegin\" to=\"alert(1)\"/><animate attributeName=\"xlink:href\" to=\"x\"/></svg>",
            "<svg aria-hidden=\"true\"></svg>",
            "a `<set>` of a link or a handler is left out",
        ),
        (
            "<svg><rect fill=\"url(https://example.com/x.png)\" style=\"background: url(//example.com/y.png) no-repeat\"/></svg>",
            "<svg aria-hidden=\"true\"><rect fill=\"none\" style=\"background: none no-repeat\"></rect></svg>",
            "`url(https://example.com/x.png)` is left out",
        ),
        (
            "<svg><rect style=\"background: \\75 rl(https://example.com/x.png)\"/></svg>",
            "<svg aria-hidden=\"true\"><rect></rect></svg>",
            "`style` is left out: it escapes a letter",
        ),
        (
            "<svg><title>Ours<script>alert(1)</script></title></svg>",
            "<svg aria-hidden=\"true\"><title>Ours</title></svg>",
            "`<script>` inside `<title>` is left out",
        ),
        (
            "<svg><g id=\"app\" class=\"x\"/></svg>",
            "<svg aria-hidden=\"true\"><g class=\"x\"></g></svg>",
            "`id=\"app\"` is left out",
        ),
        (
            "<svg><style>&lt;/style&gt;&lt;script&gt;alert(1)&lt;/script&gt;</style></svg>",
            "<svg aria-hidden=\"true\"><style>&lt;/style&gt;&lt;script&gt;alert(1)&lt;/script&gt;</style></svg>",
            "",
        ),
        (
            "<svg><metadata><rdf:RDF/></metadata><sodipodi:namedview/><path d=\"M0 0\" inkscape:label=\"x\"/></svg>",
            "<svg aria-hidden=\"true\"><path d=\"M0 0\"></path></svg>",
            "",
        ),
    ];
    for (text, wanted, said) in cases {
        let (made, left) = cleaned(text);
        assert_eq!(made, *wanted, "{text}");
        match *said {
            "" => assert!(left.is_empty(), "{text}: nothing is said, not {left:?}"),
            said => assert!(left.iter().any(|one| one.starts_with(said)), "{text}: `{said}` in {left:?}"),
        }
    }
}

#[test]
fn a_file_that_is_no_picture_that_can_be_read_is_refused_with_why() {
    let cases: &[(&str, &str)] = &[
        ("", "it is not an SVG: it has no `<svg>`"),
        ("<html><body/></html>", "it is not an SVG: its first element is `<html>`, not `<svg>`"),
        ("<svg><g></svg>", "`</svg>` ends `<g>`: it is not well formed"),
        ("<svg><g>", "`<g>` is never ended"),
        ("<svg width=4></svg>", "the value of `width` of `<svg>` is not in quotes"),
        ("<svg a=\"1\" a=\"2\"></svg>", "`<svg>` says `a` twice"),
        ("<svg></svg><svg></svg>", "it has more than one element at its top"),
        ("<svg></svg>words", "it has words outside its `<svg>`"),
        ("<svg><!-- open</svg>", "a comment in it is not closed (`-->`)"),
    ];
    for (text, why) in cases {
        assert_eq!(svg(text, &mut reach).err().as_deref(), Some(*why), "{text}");
    }
    let deep = format!("<svg>{}{}</svg>", "<g>".repeat(80), "</g>".repeat(80));
    assert_eq!(svg(&deep, &mut reach).err().as_deref(), Some("its elements are more than 64 deep"));
}

#[test]
fn a_sheet_reaches_only_what_it_may_and_cannot_end_its_style() {
    let made = sheet(
        "#booting { background: url(glow.png) center / cover, url(https://example.com/x.png); }\n\
         @import url(\"https://example.com/x.css\");\n\
         @font-face { src: url(data:font/woff2;base64,AAAA) }\n\
         #booting::after { content: '</style><script>' }",
        &mut reach,
    )
    .unwrap();
    assert_eq!(
        made.text,
        "#booting { background: url(\"data:image/png;base64,AAAA\") center / cover, none; }\n\
         @import none;\n\
         @font-face { src: url(data:font/woff2;base64,AAAA) }\n\
         #booting::after { content: '</style><script>' }"
    );
    assert_eq!(made.left.len(), 2, "{:?}", made.left);
    assert!(made.left[0].starts_with("`url(https://example.com/x.png)` is left out"), "{:?}", made.left);
    assert_eq!(in_style(&made.text).matches("</").count(), 0);
    assert!(in_style("a::after { content: '</style>' }").contains("'\\3c /style>'"));
    assert!(
        sheet("a { b: \\75 rl(https://example.com/x.png) }", &mut reach)
            .unwrap_err()
            .starts_with("it escapes")
    );
    assert!(sheet("a::after { content: '\\2192' }", &mut reach).is_ok(), "an escape in a string is a letter");
}

#[test]
fn a_picture_that_moves_by_its_own_animations_is_said_so_and_made_an_image_of_its_own() {
    let still = svg("<svg><circle r=\"1\"/></svg>", &mut reach).unwrap();
    let moving =
        svg("<svg><circle r=\"1\"><animate attributeName=\"r\" to=\"2\"/></circle></svg>", &mut reach)
            .unwrap();
    let only_a_link = svg("<svg><set attributeName=\"href\" to=\"#x\"/></svg>", &mut reach).unwrap();
    assert_eq!((still.animated, moving.animated, only_a_link.animated), (false, true, false));
    assert_eq!(
        as_image("<svg aria-hidden=\"true\"></svg>"),
        "<img src=\"data:image/svg+xml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIGFyaWEtaGlkZGVuPSJ0cnVlIj48L3N2Zz4=\" alt=\"\" aria-hidden=\"true\">"
    );
}
