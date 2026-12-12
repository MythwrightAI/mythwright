//! Cards part of cards, as plain values (card 1355): whether a card's
//! being part of another would close a circle, every card in it part of
//! the next and the last part of the first, and what is said of one.
//!
//! What a card is part of is one card (`part_of`), so following it up
//! from any card comes to a card that is part of nothing, to one that is
//! no card, or round to a card already passed. Each walk here stops at
//! the first card it passes twice, so a board read as it is now is walked
//! at most once however its cards are tied, a circle made before any
//! door refused one included. What each card is part of is handed in
//! (`up`), so the same is asked of the rows a write holds, of what a
//! reader was given and of a plan's tickets.

/// The circle card `id` would close by being part of `parent`: `[id,
/// parent, …, id]`, following what each is part of (`up`) from `parent`
/// back to `id`; `[id, id]` where it would be part of itself. Nothing
/// where the walk comes to a card part of nothing, to one `up` does not
/// know, or round to a card it passed that is not `id`.
pub fn circle(id: &str, parent: &str, mut up: impl FnMut(&str) -> Option<String>) -> Option<Vec<String>> {
    let mut path = vec![id.to_string()];
    let mut at = parent.trim().to_string();
    while !at.is_empty() {
        path.push(at.clone());
        if at == id {
            return Some(path);
        }
        if path[..path.len() - 1].contains(&at) {
            return None;
        }
        at = up(&at).map(|next| next.trim().to_string()).unwrap_or_default();
    }
    None
}

/// The circle card `id` is in now, as `up` says what each card is part
/// of: `[id, …, id]`; nothing where following it up never comes back.
pub fn within(id: &str, mut up: impl FnMut(&str) -> Option<String>) -> Option<Vec<String>> {
    let parent = up(id)?;
    circle(id, &parent, up)
}

/// A circle as it is written: `shop-1 → shop-2 → shop-1`.
pub fn arrows(circle: &[String]) -> String {
    circle.join(" → ")
}

/// A circle in words: `shop-1 is part of shop-2, which is part of shop-1`.
fn chain(circle: &[String]) -> String {
    let mut said = String::new();
    for (at, id) in circle.iter().enumerate() {
        said.push_str(match at {
            0 => "",
            1 => " is part of ",
            _ => ", which is part of ",
        });
        said.push_str(id);
    }
    said
}

/// Why a change that would close `circle` is refused, every card by its id.
pub fn refused(circle: &[String]) -> String {
    let first = circle.first().map(String::as_str).unwrap_or_default();
    if circle.len() <= 2 {
        return format!(
            "{first} cannot be part of itself: name another card as what it is part of, or leave it part of nothing"
        );
    }
    format!(
        "{first} cannot be part of what is part of it: {} ({}), and each would be part of the next for ever. Leave \
         one of them out of what it is part of instead",
        chain(circle),
        arrows(circle)
    )
}

/// What is said of a card found in a circle made before one was refused:
/// where it is shown, so that somebody can take it apart.
pub fn found(circle: &[String]) -> String {
    format!(
        "{} is in a circle of parts: {}. Each is part of the next, so none of them is under the others: take one \
         of them out of what it is part of",
        circle.first().map(String::as_str).unwrap_or_default(),
        arrows(circle)
    )
}
