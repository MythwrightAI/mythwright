//! What an agent asked on words of an article is given (card 1272): an article outside read beside the page that
//! links to it, its words commented on there and the agent named in the comment. It is given that article as the
//! factory keeps it (its address, its title and its words), the words quoted, and the thread of comments on them, and
//! nothing else of the page or of its wiki: a comment on an article is about the article. A function of plain values,
//! as `context` is for a page; whoever hands an agent its turn only hands it on.

use crate::context::{MOST_BODY, MOST_CHAIN, Said};

/// The article, as an agent asked about its words is told of it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Article {
    /// Its address, as the page that links to it says it; nothing where the page says it no more.
    pub url: String,
    pub title: String,
    pub site: String,
    /// Its words as the factory keeps them (`kernel::onarticle::words_of`); nothing where it keeps none.
    pub words: String,
    /// What the page let be read, as the factory read it (`read`, `kept` for subscribers, `scripted`, `empty`).
    pub said: String,
    /// The words commented on.
    pub quote: String,
    /// The page whose link it was read from, by its title.
    pub page: String,
}

/// Cuts `text` to `most` bytes at a character's edge, saying so.
fn bounded(text: &str, most: usize) -> String {
    if text.len() <= most {
        return text.to_string();
    }
    let mut end = most;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}\n[… the rest of the article is left out here]", &text[..end])
}

/// What an agent asked on words of an article is given: where it answers and that its answer is said for it, the
/// article, the words quoted, the comments on them from the first, and last the comment that is for it.
pub fn prompt(article: &Article, chain: &[Said], newest: &Said) -> String {
    let named = match (article.title.trim(), article.url.trim()) {
        ("", "") => "an article".to_string(),
        ("", url) => format!("the article at {url}"),
        (title, "") => format!("the article \"{title}\""),
        (title, url) => format!("the article \"{title}\" ({url})"),
    };
    let mut out = format!(
        "You are answering a comment on words of {named}, which the page \"{page}\" links to and which was read \
         beside it. Your answer is said for you as a reply under the comment that asked you, so do not post it \
         yourself. You are given the article as the factory keeps it, and the comments on these words: answer from \
         them, and say plainly where the article does not settle what is asked.\n",
        page = article.page,
    );
    if !article.site.trim().is_empty() {
        out.push_str(&format!("It is from {}.\n", article.site.trim()));
    }
    let said = match article.said.as_str() {
        "kept" => Some(
            "The site keeps the rest of the article for its subscribers: what is here is what it shows anybody.",
        ),
        "scripted" => {
            Some("The page draws its article with its own scripts: little or nothing of it could be read.")
        }
        "empty" | "unreachable" | "" if article.words.trim().is_empty() => {
            Some("The factory keeps none of its words: answer from the words quoted and the comments.")
        }
        _ => None,
    };
    if let Some(said) = said {
        out.push_str(&format!("{said}\n"));
    }
    if !article.words.trim().is_empty() {
        out.push_str(&format!("\nThe article:\n{}\n", bounded(&article.words, MOST_BODY)));
    }
    out.push_str(&format!("\nThe words commented on:\n> {}\n", article.quote.replace('\n', "\n> ")));
    if !chain.is_empty() {
        out.push_str("\nThe comments on them, from the first:\n");
        let line = |said: &Said| format!("[{}] {}\n", said.who, said.body);
        let from = chain.len().saturating_sub(MOST_CHAIN);
        if from > 0 {
            out.push_str(&line(&chain[0]));
            out.push_str(&format!("[{} more comments, left out here]\n", from.saturating_sub(1)));
        }
        chain[from..].iter().for_each(|said| out.push_str(&line(said)));
    }
    out.push_str(&format!("\nThe newest comment, from {}, is for you:\n{}", newest.who, newest.body));
    out
}
