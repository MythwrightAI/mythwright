//! Where a card's change can be tried (card 1708): `try`, one web address, with at most some words after
//! it as its name (`https://staging.example/cart The new cart`). Shown as a link right above Approve and Send back,
//! so what is written there has to be one a link may lead to, whoever writes it: a page opened by a press of a
//! person who trusts the card is never an address of another kind (`javascript:`, `file:`).

use serde_json::{Map, Value};

/// The field of a card that says where it can be tried.
pub const TRY: &str = "try";

/// The most letters its name may have: it is drawn on a button.
pub const NAME_MOST: usize = 60;

/// The address said and the words after it, which may be none. Nothing where the first word is no web address.
pub fn read(said: &str) -> Option<(&str, &str)> {
    let said = said.trim();
    let (address, name) = said.split_once(char::is_whitespace).unwrap_or((said, ""));
    let (scheme, rest) = address.split_once("://")?;
    let web = scheme.eq_ignore_ascii_case("https") || scheme.eq_ignore_ascii_case("http");
    // What stands before the path names a machine: `https:///a` and `https://?a` lead nowhere.
    let names = rest.chars().next().is_some_and(|first| !matches!(first, '/' | '?' | '#' | '\\'));
    if !web || !names || address.chars().any(char::is_control) {
        return None;
    }
    url::Url::parse(address).ok()?;
    Some((address, name.trim()))
}

/// Whether a card's `name`, as the card holds it once changed, is what it may be: only `try` is held to more than its
/// kind, and may always be left empty.
pub fn fits(card: &Map<String, Value>, name: &str) -> Result<(), String> {
    if name != TRY {
        return Ok(());
    }
    let said = match card.get(TRY) {
        None | Some(Value::Null) => return Ok(()),
        Some(Value::String(said)) if said.trim().is_empty() => return Ok(()),
        Some(Value::String(said)) => said,
        // What is no words at all is refused by the field's kind.
        Some(_) => return Ok(()),
    };
    match read(said) {
        None => Err(format!(
            "`{said}` is nowhere a card can be tried: `try` is one web address, beginning `https://` or `http://`, and \
             what to call it after a space if it is to be called something"
        )),
        Some((_, name)) if name.chars().count() > NAME_MOST || name.contains(['\n', '\r']) => {
            Err(format!("what a card's `try` calls its address is one line of {NAME_MOST} letters at most"))
        }
        Some(_) => Ok(()),
    }
}
