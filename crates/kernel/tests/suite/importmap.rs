//! The one import map a page served for a frame is given (card 910, C7).

use kernel::importmap::mapped;

const BASE: &str = "/pages/in/w/_app/three/";
const OURS: &str = r#"<script type="importmap">{"imports":{"three":"/pages/in/w/_app/three/three.module.js","three/addons/":"/pages/in/w/_app/three/addons/"}}</script>"#;

#[test]
fn a_page_with_no_script_is_sent_as_it_is() {
    assert_eq!(mapped("<html><body><p>Words.</p></body></html>", BASE), None);
}

#[test]
fn the_map_goes_before_the_first_script_with_a_head_or_without_one() {
    let page = "<html><head><title>T</title><script type=\"module\">import 'three';</script></head></html>";
    let got = mapped(page, BASE).unwrap();
    assert_eq!(
        got,
        format!(
            "<html><head><title>T</title>{OURS}<script type=\"module\">import 'three';</script></head></html>"
        )
    );
    let bare = "<SCRIPT type=module src=scene.js></SCRIPT>";
    assert_eq!(mapped(bare, BASE).unwrap(), format!("{OURS}{bare}"));
}

#[test]
fn a_pages_own_map_is_laid_over_ours_and_taken_out_wherever_it_was() {
    let page = r#"<script src="a.js"></script><script type='importmap'>{"imports":{"d3":"lib/d3.js","three":"mine.js"},"scopes":{"x/":{"y":"z.js"}}}</script><script type="module">import 'd3';</script>"#;
    let got = mapped(page, BASE).unwrap();
    assert_eq!(got.matches("importmap").count(), 1, "{got}");
    assert!(got.starts_with(r#"<script type="importmap">"#), "{got}");
    let map: serde_json::Value = serde_json::from_str(
        got.trim_start_matches(r#"<script type="importmap">"#).split("</script>").next().unwrap(),
    )
    .unwrap();
    assert_eq!(map["imports"]["three"], "mine.js", "what the page names stands");
    assert_eq!(map["imports"]["d3"], "lib/d3.js");
    assert_eq!(map["imports"]["three/addons/"], "/pages/in/w/_app/three/addons/");
    assert_eq!(map["scopes"]["x/"]["y"], "z.js");
    assert!(
        got.ends_with(r#"<script src="a.js"></script><script type="module">import 'd3';</script>"#),
        "{got}"
    );
}

#[test]
fn a_pages_own_map_that_is_no_map_leaves_the_page_as_it_is() {
    for broken in [r#"{"imports": [1]}"#, "not json", "[]"] {
        let page = format!("<script type=\"importmap\">{broken}</script><script type=\"module\"></script>");
        assert_eq!(mapped(&page, BASE), None, "{broken}");
    }
}

#[test]
fn nothing_in_a_map_can_end_the_script_it_is_in() {
    let page = r#"<script type="importmap">{"imports":{"x":"a</b>"}}</script><script></script>"#;
    let got = mapped(page, BASE).unwrap();
    assert!(got.contains(r#""a<\/b>""#), "{got}");
}

#[test]
fn an_exported_file_names_three_by_a_path_from_where_it_is() {
    use kernel::importmap::exported_base;
    assert_eq!(exported_base("index.html"), "_app/three/");
    assert_eq!(exported_base("_frames/shop/scenes/hero/index.html"), "../../../../_app/three/");
}

#[test]
fn what_a_file_imports_of_three_is_read_from_its_words() {
    use kernel::importmap::three_named;
    let script = "import * as THREE from 'three';\nimport { OrbitControls } from \"three/addons/controls/OrbitControls.js\";\nimport x from './three.js';\nconst a = `three/addons/loaders/GLTFLoader.js`;";
    assert_eq!(
        three_named(script),
        ["three", "three/addons/controls/OrbitControls.js", "three/addons/loaders/GLTFLoader.js"]
    );
    assert!(three_named("const threeD = 'threefold';").is_empty());
}

#[test]
fn a_frames_folder_is_written_whole_unless_it_is_the_top_the_designs_or_where_the_site_goes() {
    use kernel::importmap::folder_refused;
    assert_eq!(folder_refused("scenes/hero/index.html", Some("site")), None);
    assert_eq!(folder_refused("hero.html", Some("site")), Some("is the project's top"));
    assert_eq!(folder_refused("design/x/a.html", None), Some("is the design's"));
    for (page, publish) in
        [("site/hero.html", "site"), ("site/a/b.html", "site"), ("public/a.html", "public/www")]
    {
        assert_eq!(
            folder_refused(page, Some(publish)),
            Some("is where the site is published, or holds it"),
            "{page}"
        );
    }
    assert_eq!(folder_refused("site/hero.html", None), None, "exported elsewhere, nothing is where it goes");
}

#[test]
fn a_page_with_its_map_taken_out_is_what_it_said_of_itself() {
    use kernel::importmap::unmapped;
    let page = "<p>x</p><script type=\"module\">import 'three';</script>";
    assert_eq!(unmapped(&mapped(page, BASE).unwrap()), page);
}
