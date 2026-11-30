//! The design library a project starts with, asked for (`mw design
//! init`, or `--with design` as it is made): a token set with light and
//! dark, and a button, an input, a card and a nav bar drawn with it.

/// Each file of it, by where it goes in the project, with what it holds.
pub const FILES: &[(&str, &str)] = &[
    ("design/tokens.json", include_str!("../starter/tokens.json")),
    ("design/components/button.json", include_str!("../starter/components/button.json")),
    ("design/components/input.json", include_str!("../starter/components/input.json")),
    ("design/components/card.json", include_str!("../starter/components/card.json")),
    ("design/components/nav-bar.json", include_str!("../starter/components/nav-bar.json")),
];
