//! A page's sub-pages as blocks of its body (card 905, B1), as plain text:
//! which paragraph of a body is a sub-page's block, a block put in, moved
//! or taken out, and what a save and another write that each changed the
//! blocks come to together. The same table of cases is read by the client
//! (`crates/kernel/tests/cases/heldcases.json`, the classic client's `src/pageblocks.ts`).
//!
//! **A block** is a paragraph at the top level of the body that is nothing
//! but a link to a page (`[words](topic:<id>)`) whose page is a sub-page of
//! this one; the first such paragraph for a page counts, and a later one, or
//! one inside a list, a quote or a fenced block, is a link. What the words
//! say is not what it is drawn by: a block is drawn by its page's title.

/// One sub-page's block: its page, and where its paragraph is in the body (its line, without the line's end).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    pub page: String,
    pub start: usize,
    pub end: usize,
}

/// The blocks of `body`, in the order they stand, of the pages `sub` says are sub-pages of it.
pub fn held(body: &str, sub: &dyn Fn(&str) -> bool) -> Vec<Held> {
    let mut found: Vec<Held> = Vec::new();
    let mut fenced: Option<(char, usize)> = None;
    let mut at = 0;
    let lines: Vec<&str> = body.split_inclusive('\n').collect();
    for (nth, line) in lines.iter().enumerate() {
        let start = at;
        at += line.len();
        let text = line.trim_end_matches(['\n', '\r']);
        let trimmed = text.trim_start();
        if let Some((mark, long)) = fenced {
            if fence_of(trimmed).is_some_and(|(one, length)| one == mark && length >= long) {
                fenced = None;
            }
            continue;
        }
        if let Some(fence) = fence_of(trimmed) {
            fenced = Some(fence);
            continue;
        }
        // A paragraph of one line: blank (or the body's edge) before and after it.
        let blank = |line: Option<&&str>| line.is_none_or(|line| line.trim().is_empty());
        let alone =
            blank(nth.checked_sub(1).and_then(|before| lines.get(before))) && blank(lines.get(nth + 1));
        if !alone || text.starts_with([' ', '\t']) {
            continue;
        }
        let Some(page) = linked_alone(text) else { continue };
        if sub(&page) && !found.iter().any(|one| one.page == page) {
            found.push(Held { page, start, end: start + text.len() });
        }
    }
    found
}

/// The mark and length of the fence a line opens or closes, where it is one: three or more of one mark.
fn fence_of(line: &str) -> Option<(char, usize)> {
    let mark = line.chars().next().filter(|one| *one == '`' || *one == '~')?;
    let long = line.chars().take_while(|one| *one == mark).count();
    (long >= 3).then_some((mark, long))
}

/// The page a line links to, where the line is nothing but one link to a page (not to one of its replies), its id
/// read as any link's is (`super::linked::link_of`).
fn linked_alone(line: &str) -> Option<String> {
    let rest = line.strip_prefix('[')?;
    let close = rest.find("](")?;
    let words = &rest[..close];
    if words.contains(['[', ']']) {
        return None;
    }
    let address = rest[close + 2..].strip_suffix(')')?;
    super::linked::link_of(address).filter(|link| link.reply.is_none()).map(|link| link.topic)
}

/// The paragraph a block of `page` called `title` is written as.
pub fn block_of(page: &str, title: &str) -> String {
    let words: String = title.chars().map(|one| if one == '[' || one == ']' { ' ' } else { one }).collect();
    let words = words.trim();
    format!(
        "[{}]({})",
        if words.is_empty() { "Untitled" } else { words },
        super::linked::address_of(page, None)
    )
}

/// `body` with the block of `page` taken out, and the blank line it stood with: as it was where it holds none.
pub fn without(body: &str, page: &str, sub: &dyn Fn(&str) -> bool) -> String {
    let Some(one) = held(body, sub).into_iter().find(|one| one.page == page) else { return body.to_string() };
    let mut end = one.end;
    // Its line's end, and one blank line after it, go with it.
    for _ in 0..2 {
        if body[end..].starts_with("\r\n") {
            end += 2;
        } else if body[end..].starts_with('\n') {
            end += 1;
        }
        if !body[end..].starts_with(['\n', '\r']) {
            break;
        }
    }
    let mut text = format!("{}{}", &body[..one.start], &body[end..]);
    // The last paragraph gone: the body ends as a body does, at one line's end.
    if body[end..].trim().is_empty() {
        text.truncate(text.trim_end_matches(['\n', '\r']).len());
        if !text.is_empty() {
            text.push('\n');
        }
    }
    text
}

/// `body` with `paragraph` (a block) put before the block of `before` where it holds one, else after its last block,
/// else at its end: a paragraph of its own, blank lines about it.
pub fn with(body: &str, paragraph: &str, before: Option<&str>, sub: &dyn Fn(&str) -> bool) -> String {
    let blocks = held(body, sub);
    let at = before.and_then(|before| blocks.iter().find(|one| one.page == before)).map(|one| one.start);
    if let Some(at) = at {
        return format!("{}{paragraph}\n\n{}", &body[..at], &body[at..]);
    }
    if let Some(last) = blocks.last() {
        return format!("{}\n\n{paragraph}{}", &body[..last.end], &body[last.end..]);
    }
    let kept = body.trim_end_matches(['\n', '\r', ' ', '\t']);
    if kept.is_empty() {
        return format!("{paragraph}\n");
    }
    format!("{kept}\n\n{paragraph}\n")
}

/// `body` with `paragraph` (a block) put at its end, a paragraph of its own.
pub fn at_end(body: &str, paragraph: &str) -> String {
    let kept = body.trim_end_matches(['\n', '\r', ' ', '\t']);
    match kept.is_empty() {
        true => format!("{paragraph}\n"),
        false => format!("{kept}\n\n{paragraph}\n"),
    }
}

/// What a save (`mine`) and the text there now (`there`), both from `base`, come to where one of them changed
/// nothing but blocks (put in, taken out or moved): the other's text with those changes laid in, each beside the
/// paragraph it stood after; nothing where both changed more than blocks, for the merge of lines to put together.
///
/// Where both moved the same block, the save's place stands; where one moved it and the other took it out, it is out;
/// two put in beside one paragraph stand the save's first.
pub fn merged(base: &str, mine: &str, there: &str, sub: &dyn Fn(&str) -> bool) -> Option<String> {
    let bare = |text: &str| {
        let mut out = text.to_string();
        for one in held(text, sub).into_iter().rev() {
            out = without(&out, &one.page, sub);
        }
        out
    };
    let base_bare = bare(base);
    if bare(there) == base_bare {
        return Some(laid(base, there, mine, sub, false));
    }
    if bare(mine) == base_bare {
        return Some(laid(base, mine, there, sub, true));
    }
    None
}

/// `onto` with the block changes `from` made of `base` laid in; `standing` where `from` is the save, whose moves stand.
fn laid(base: &str, from: &str, onto: &str, sub: &dyn Fn(&str) -> bool, standing: bool) -> String {
    let pages = |text: &str| held(text, sub).into_iter().map(|one| one.page).collect::<Vec<_>>();
    let (was, now) = (pages(base), pages(from));
    let mut text = onto.to_string();
    // Taken out: where `onto` still holds it.
    for page in was.iter().filter(|page| !now.contains(page)) {
        text = without(&text, page, sub);
    }
    let before_in = |list: &[String], page: &str| -> Option<String> {
        let at = list.iter().position(|one| one == page)?;
        at.checked_sub(1).map(|one| list[one].clone())
    };
    // Moved is judged among the blocks both texts hold: one whose neighbour was taken out, or put in, stands where it
    // stood (card 1129: counted as moved, the block after one taken out was put again before what follows it in
    // `from`, which, where it was the last, is after a block `onto` put in at the end).
    let both = |list: &[String], other: &[String]| -> Vec<String> {
        list.iter().filter(|one| other.contains(one)).cloned().collect()
    };
    let (was_kept, now_kept) = (both(&was, &now), both(&now, &was));
    let onto_pages = pages(onto);
    let (was_onto, onto_kept) = (both(&was, &onto_pages), both(&onto_pages, &was));
    let block_text = |page: &str| -> String {
        let one = held(from, sub).into_iter().find(|one| one.page == page).expect("a block of `from`");
        from[one.start..one.end].to_string()
    };
    for (nth, page) in now.iter().enumerate() {
        let here = pages(&text);
        let added = !was.contains(page);
        let moved = !added && before_in(&was_kept, page) != before_in(&now_kept, page);
        if !added && !moved {
            continue;
        }
        if moved && !here.contains(page) {
            // Taken out on the other side: out.
            continue;
        }
        if moved && !standing && before_in(&onto_kept, page) != before_in(&was_onto, page) {
            // Moved on both sides: the save's place stands.
            continue;
        }
        if added && here.contains(page) {
            continue;
        }
        let paragraph = if added { block_text(page) } else { text_of(&text, page, sub) };
        text = without(&text, page, sub);
        // Before the block that follows it in `from`, so after what `onto` put in beside the same neighbour.
        let standing_now = pages(&text);
        let before = now[nth + 1..].iter().find(|one| standing_now.contains(one));
        text = with(&text, &paragraph, before.map(String::as_str), sub);
    }
    text
}

/// The paragraph of `page`'s block in `text`.
fn text_of(text: &str, page: &str, sub: &dyn Fn(&str) -> bool) -> String {
    held(text, sub)
        .into_iter()
        .find(|one| one.page == page)
        .map(|one| text[one.start..one.end].to_string())
        .unwrap_or_default()
}
