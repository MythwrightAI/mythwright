//! The design library a project starts with, asked for (`mw design
//! init`, or `--with design` as it is made): a token set with light and
//! dark, a button, an input, a card and a nav bar drawn with it, a
//! template a topic or a wiki is drawn in on the site (`article-page`), a
//! sign-in screen made of them, a canvas with that screen on it, and what a
//! page's `/` menu offers (`design/blocks.json`).

/// Each file of it, by where it goes in the project, with what it holds.
pub const FILES: &[(&str, &str)] = &[
    ("design/tokens.json", include_str!("../starter/tokens.json")),
    ("design/components/button.json", include_str!("../starter/components/button.json")),
    ("design/components/input.json", include_str!("../starter/components/input.json")),
    ("design/components/card.json", include_str!("../starter/components/card.json")),
    ("design/components/nav-bar.json", include_str!("../starter/components/nav-bar.json")),
    ("design/components/article-page.json", include_str!("../starter/components/article-page.json")),
    ("design/screens/sign-in.json", include_str!("../starter/screens/sign-in.json")),
    // What a page's `/` menu offers: the layout blocks, as the client ships them.
    (crate::blocks::FILE, crate::blocks::SHIPPED),
    // After the screens it places, so that it is never written naming one that is not there.
    ("design/canvas.json", include_str!("../starter/canvas.json")),
];
