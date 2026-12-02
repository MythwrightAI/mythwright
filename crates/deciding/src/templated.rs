//! A card's name for something git keeps, said by a template a stage's row
//! holds (card 721): what its merge's commit says (`message`) and what its
//! branch is called (`branch`), each filled as a prompt's file is
//! (`blocks::parts::filled`), with the card's `item` and `title`.

use serde_json::json;

/// What a card's merge says where its row says nothing.
pub const MESSAGE: &str = "${item}: ${title}";

/// What a card's branch is called where its row says nothing.
pub const BRANCH: &str = "lane/${item}";

/// `template` filled with `item` and `title`; where it names anything
/// else or does not read, `otherwise` filled so.
pub fn filled(template: &str, otherwise: &str, item: &str, title: &str) -> String {
    let with = json!({ "item": item, "title": title });
    let with = with.as_object();
    blocks::parts::filled(template, with)
        .or_else(|_| blocks::parts::filled(otherwise, with))
        .unwrap_or_else(|_| item.to_string())
}

/// A card's branch as its row's template says, its title made fit for a
/// branch's name; nothing where the template says what was always said.
pub fn branch(template: &str, item: &str, title: &str) -> Option<String> {
    let template = template.trim();
    if template.is_empty() || template == BRANCH {
        return None;
    }
    let named = filled(template, BRANCH, item, &kernel::text::slug(title));
    (named != filled(BRANCH, BRANCH, item, "")).then_some(named)
}
