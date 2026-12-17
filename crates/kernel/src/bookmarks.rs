//! A page's bookmarks (card 967), as plain text: which paragraph of a page is a bookmark, what a fetched page says of
//! itself to be drawn by (its headline, its summary, its site's name, its picture, the day it was written), and the
//! name what is fetched for an address is kept by. Pure: what reads a page and what fetches are the daemon's. The
//! client reads a bookmark the same way, case for case (`crates/kernel/tests/cases/bookmarkcases.json`, the classic client's `src/bookmarks.ts`).
//!
//! **A bookmark** is a paragraph at the top of a page that is nothing but one link to an address outside, over `http`
//! or `https`, as a person writes one or a blueprint does (LifeOS's daily note, `bookmarkLine`). The words a layout block
//! holds are the page's too ([`HOLDERS`]): a paragraph alone in a tab, a section, a column or a card is one as well,
//! the block's marks, its keys and the lines that part its columns standing at its edges.
//!
//! ```text
//! [What it is called](https://example.com/article "What the reader made of it")
//! ```
//!
//! Its words are what it is called until the page is fetched; its link's title, where it has one, is the summary
//! somebody wrote for it, which stands over the page's own. A link inside a sentence, a list, a quote or a fenced block
//! is a link.
//!
//! **A mention** of a page outside (card 1217) is a chip among a paragraph's words of the page's site and headline,
//! written `@[What it is called](https://example.com/article)`; **an embed** is the page itself in a frame, where it lets
//! itself be framed, written as a block of code of the language `embed` whose line is the address. Each is fetched as a
//! bookmark is ([`fetched`]), and the client reads them the same way (`mentions` and `embeds` in `bookmarkcases.json`).

/// One bookmark: the address, the words of the link, and the summary its title says, where it says one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bookmark {
    pub url: String,
    pub words: String,
    pub summary: Option<String>,
}

/// What a page fetched says of itself, to be drawn by: each where it says it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Read {
    pub title: Option<String>,
    pub summary: Option<String>,
    pub site: Option<String>,
    /// Its picture, as an address over `http` or `https`, made whole from where the page is.
    pub picture: Option<String>,
    /// The day the article was written, as the page says it (`2026-12-05`), where it says one.
    pub published: Option<String>,
}

/// The most of a page that is read for what it says of itself: its head, and then some.
pub const PAGE_MOST: usize = 512 * 1024;
/// The most a picture may be.
pub const PICTURE_MOST: usize = 2 * 1024 * 1024;
/// The longest a headline, a summary or a site's name is kept.
const LONGEST: usize = 300;

/// The blocks whose words are a page's own words, read for bookmarks as the page's top is: a tabs block's tabs (but in a
/// tab, where tabs are shown as their code), a section, and the columns and cards of a block of them, as the client types
/// them in place (the classic client's `src/laidframe.ts`).
pub const HOLDERS: &[&str] = &["tabs", "section", "columns", "cards"];

/// What a line of a page is, read for its bookmarks.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Lined {
    /// The page's words, at its top or in a block that holds them.
    Words,
    /// What a paragraph ends at in a block that holds words: its marks, its keys, a line that parts two columns.
    Edge,
    /// A block of code, its marks with it.
    Code,
}

/// A block of code or a block that holds words, open: its mark, how long, and its language where it holds words.
struct Open<'a> {
    mark: char,
    long: usize,
    holds: Option<&'a str>,
    /// Whether its keys (`background: …`, `id: …`) may still stand, at its top.
    head: bool,
}

/// What each line of `lines` is.
fn lined(lines: &[&str]) -> Vec<Lined> {
    let mut open: Vec<Open<'_>> = Vec::new();
    let mut kinds = Vec::with_capacity(lines.len());
    for line in lines {
        let trimmed = line.trim_start();
        let opens = fence_of(trimmed);
        let top = open.last();
        if let Some(code) = top.filter(|top| top.holds.is_none()) {
            if opens.is_some_and(|(one, length)| one == code.mark && length >= code.long) {
                open.pop();
            }
            kinds.push(Lined::Code);
            continue;
        }
        if let Some((mark, long)) = opens {
            let after = trimmed.trim_start_matches(mark).trim();
            if top.is_some_and(|top| top.mark == mark && long >= top.long && after.is_empty()) {
                open.pop();
                kinds.push(Lined::Edge);
                continue;
            }
            let language = after.split_whitespace().next().unwrap_or_default();
            // Tabs in a tab are shown as their code (`paged::topics::tabs`).
            let holds = HOLDERS
                .iter()
                .find(|one| language.eq_ignore_ascii_case(one))
                .copied()
                .filter(|one| *one != "tabs" || top.is_none_or(|top| top.holds != Some("tabs")));
            open.push(Open { mark, long, holds, head: holds.is_some_and(|one| one != "tabs") });
            kinds.push(if holds.is_some() { Lined::Edge } else { Lined::Code });
            continue;
        }
        if let Some(holder) = open.last_mut() {
            if holder.head && head_key(line) {
                kinds.push(Lined::Edge);
                continue;
            }
            holder.head = false;
            if matches!(holder.holds, Some("columns" | "cards")) && line.trim() == "---" {
                kinds.push(Lined::Edge);
                continue;
            }
        }
        kinds.push(Lined::Words);
    }
    kinds
}

/// Whether a line is a key at the top of a block that holds words: its id, or a key of its style.
fn head_key(line: &str) -> bool {
    let Some((key, value)) = line.trim().split_once(':') else { return false };
    let named = !key.is_empty() && key.chars().all(|one| one.is_ascii_alphanumeric() || "._-".contains(one));
    named
        && (value.is_empty() || value.starts_with([' ', '\t']))
        && (key == "id" || crate::topics::styled::is_style_key(key))
}

/// The bookmarks of `body`, in the order they stand.
pub fn held(body: &str) -> Vec<Bookmark> {
    let lines: Vec<&str> = body.lines().collect();
    let kinds = lined(&lines);
    let mut found = Vec::new();
    // Apart from what is round it: a blank line, a heading, the edge of the text or of the block it is in, on each side.
    let apart = |at: Option<usize>| {
        at.and_then(|at| lines.get(at).zip(kinds.get(at))).is_none_or(|(line, kind)| {
            *kind == Lined::Edge || (*kind == Lined::Words && (line.trim().is_empty() || heading(line)))
        })
    };
    for (nth, line) in lines.iter().enumerate() {
        let alone = kinds[nth] == Lined::Words && apart(nth.checked_sub(1)) && apart(Some(nth + 1));
        if alone && !line.starts_with([' ', '\t']) {
            found.extend(linked_alone(line.trim_end()));
        }
    }
    found
}

/// Whether a line is a heading (`## Reading`), which a paragraph ends at.
fn heading(line: &str) -> bool {
    let marks = line.chars().take_while(|one| *one == '#').count();
    (1..=6).contains(&marks) && line[marks..].starts_with([' ', '\t'])
}

/// The mark and length of a fence a line opens or closes.
fn fence_of(line: &str) -> Option<(char, usize)> {
    let mark = line.chars().next().filter(|one| *one == '`' || *one == '~')?;
    let long = line.chars().take_while(|one| *one == mark).count();
    (long >= 3).then_some((mark, long))
}

/// The bookmark a line is, where it is nothing but one link outside: `[words](url)` or `[words](url "summary")`.
fn linked_alone(line: &str) -> Option<Bookmark> {
    let rest = line.strip_prefix('[')?;
    let close = rest.find("](")?;
    let words = &rest[..close];
    if words.is_empty() || words.contains(['[', ']']) {
        return None;
    }
    let inside = rest[close + 2..].strip_suffix(')')?;
    let (url, summary) = match inside.find(char::is_whitespace) {
        Some(at) => {
            let titled = inside[at..].trim();
            let summary = titled.strip_prefix('"')?.strip_suffix('"')?;
            (&inside[..at], Some(summary))
        }
        None => (inside, None),
    };
    let outside = url.starts_with("https://") || url.starts_with("http://");
    if !outside || url.contains(['(', ')', '"', '<', '>']) || crate::sites::linked(url).is_empty() {
        return None;
    }
    let summary = summary.map(str::trim).filter(|said| !said.is_empty()).map(str::to_string);
    Some(Bookmark { url: url.to_string(), words: words.to_string(), summary })
}

/// What a page fetched from `url` says of itself, from its `<meta>`s (Open Graph's first, then the plain ones) and its
/// `<title>`. Read from its text as it came: nothing of it is run.
pub fn read(html: &str, url: &str) -> Read {
    let head = match html.to_ascii_lowercase().find("</head") {
        Some(at) => &html[..at],
        None => &html[..html.len().min(PAGE_MOST)],
    };
    let metas = metas(head);
    let meta = |names: &[&str]| {
        names
            .iter()
            .find_map(|name| metas.iter().find(|(key, _)| key == name).map(|(_, value)| value.clone()))
    };
    let kept =
        |said: Option<String>| said.map(|said| shortened(&words(&said))).filter(|said| !said.is_empty());
    let title = kept(meta(&["og:title", "twitter:title"]).or_else(|| title_of(head)));
    let summary = kept(meta(&["og:description", "twitter:description", "description"]));
    let site = kept(meta(&["og:site_name", "application-name"]));
    let picture =
        meta(&["og:image", "og:image:url", "twitter:image"]).and_then(|said| whole(&words(&said), url));
    let published = meta(&PUBLISHED).and_then(|said| day_of(&said)).or_else(|| linked_data_day(html));
    Read { title, summary, site, picture, published }
}

/// The `<meta>`s a page says the day its article was written by, the likeliest first.
const PUBLISHED: [&str; 6] = [
    "article:published_time",
    "og:article:published_time",
    "datepublished",
    "publish-date",
    "pubdate",
    "date",
];

/// The day a time says, written as a page's metas and its linked data write one (`2026-12-05T09:30:00+01:00`, or
/// the day alone): the day as it was where the article was written, since that is the day it says.
pub fn day_of(said: &str) -> Option<String> {
    let said = said.trim();
    let day = said.get(..10)?;
    let bytes = day.as_bytes();
    let figures = |range: std::ops::Range<usize>| bytes[range].iter().all(u8::is_ascii_digit);
    if !(figures(0..4) && bytes[4] == b'-' && figures(5..7) && bytes[7] == b'-' && figures(8..10)) {
        return None;
    }
    let (month, date): (u32, u32) = (day[5..7].parse().ok()?, day[8..10].parse().ok()?);
    let ends = said[10..].is_empty() || said[10..].starts_with(['T', 't', ' ']);
    ((1..=12).contains(&month) && (1..=31).contains(&date) && ends).then(|| day.to_string())
}

/// The day the first `"datePublished"` of a page's linked data (JSON-LD, in the head or the body) says.
fn linked_data_day(html: &str) -> Option<String> {
    let mut rest = html;
    while let Some(at) = rest.find("\"datePublished\"") {
        rest = &rest[at + "\"datePublished\"".len()..];
        let Some(value) = rest.trim_start().strip_prefix(':').map(str::trim_start) else { continue };
        let Some(value) = value.strip_prefix('"') else { continue };
        if let Some(day) = value.split('"').next().and_then(day_of) {
            return Some(day);
        }
    }
    None
}

/// Each `<meta>` of `head` that names itself (`property` or `name`) and says something (`content`): its name in
/// lowercase and what it says, in the order they stand.
fn metas(head: &str) -> Vec<(String, String)> {
    let lower = head.to_ascii_lowercase();
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(at) = lower[from..].find("<meta") {
        let start = from + at;
        let Some(end) = lower[start..].find('>').map(|end| start + end) else { break };
        let tag = &head[start..end];
        let name = attribute(tag, "property")
            .or_else(|| attribute(tag, "name"))
            .or_else(|| attribute(tag, "itemprop"));
        if let (Some(name), Some(content)) = (name, attribute(tag, "content")) {
            found.push((name.to_ascii_lowercase(), content));
        }
        from = end;
    }
    found
}

/// The value of `name` in a tag's text, quoted or not.
fn attribute(tag: &str, name: &str) -> Option<String> {
    let lower = tag.to_ascii_lowercase();
    let mut from = 0;
    while let Some(at) = lower[from..].find(name) {
        let start = from + at;
        from = start + name.len();
        let before = lower[..start].chars().next_back();
        if !before.is_some_and(char::is_whitespace) {
            continue;
        }
        let rest = tag[from..].trim_start();
        let Some(rest) = rest.strip_prefix('=') else { continue };
        let rest = rest.trim_start();
        let value = match rest.chars().next() {
            Some(quote @ ('"' | '\'')) => rest[1..].split(quote).next().unwrap_or_default(),
            // Unquoted, to the next space; a tag closed by `/>` leaves its slash.
            _ => {
                let value =
                    rest.split(|one: char| one.is_whitespace() || one == '>').next().unwrap_or_default();
                if rest[value.len()..].trim_start().is_empty() { value.trim_end_matches('/') } else { value }
            }
        };
        return Some(entities(value));
    }
    None
}

/// The page's `<title>`, where it has one.
fn title_of(head: &str) -> Option<String> {
    let lower = head.to_ascii_lowercase();
    let open = lower.find("<title")?;
    let start = open + lower[open..].find('>')? + 1;
    let end = start + lower[start..].find("</title")?;
    Some(entities(&head[start..end]))
}

/// The few named and numbered entities a page's head uses in what it says.
fn entities(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let Some(end) = rest.find(';').filter(|end| *end <= 10) else {
            out.push('&');
            rest = &rest[1..];
            continue;
        };
        let named = &rest[1..end];
        let said = match named {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            "nbsp" => Some(' '),
            _ => named
                .strip_prefix("#x")
                .or_else(|| named.strip_prefix("#X"))
                .and_then(|hex| u32::from_str_radix(hex, 16).ok())
                .or_else(|| named.strip_prefix('#').and_then(|decimal| decimal.parse().ok()))
                .and_then(char::from_u32),
        };
        match said {
            Some(one) => {
                out.push(one);
                rest = &rest[end + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// Words with their spaces and lines made single spaces.
fn words(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// At most [`LONGEST`] letters, cut at a word with an ellipsis where it was longer.
fn shortened(text: &str) -> String {
    if text.chars().count() <= LONGEST {
        return text.to_string();
    }
    let cut: String = text.chars().take(LONGEST).collect();
    let at = cut.rfind(' ').unwrap_or(cut.len());
    format!("{}…", cut[..at].trim_end())
}

/// `said` made a whole address over `http` or `https` from the page at `url`: whole already, from the site's top
/// (`/a.png`), or with no scheme (`//cdn.example/a.png`); nothing where it is none of those.
fn whole(said: &str, url: &str) -> Option<String> {
    if said.starts_with("https://") || said.starts_with("http://") {
        return Some(said.to_string());
    }
    let scheme = url.split("://").next()?;
    if let Some(rest) = said.strip_prefix("//") {
        return Some(format!("{scheme}://{rest}"));
    }
    let after = url.split("://").nth(1)?;
    let site = after.split(['/', '?', '#']).next()?;
    said.starts_with('/').then(|| format!("{scheme}://{site}{said}"))
}

/// The name what is fetched for `url` is kept by: 32 letters of a hash of it (FNV-1a, 128 bits), as file names go.
pub fn key_of(url: &str) -> String {
    let mut hash: u128 = 0x6c62_272e_07bb_0142_62b8_2175_6295_c58d;
    for byte in url.bytes() {
        hash ^= u128::from(byte);
        hash = hash.wrapping_mul(0x0000_0000_0100_0000_0000_0000_0000_013b);
    }
    format!("{hash:032x}")
}

/// One mention of a page outside among a page's words: its address and its words, which it is called by until the page
/// is fetched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mention {
    pub url: String,
    pub words: String,
}

/// The mentions of `body`, in the order they stand: `@[words](url)` outside a fenced block and a span of code.
pub fn mentions(body: &str) -> Vec<Mention> {
    let mut found = Vec::new();
    let mut fence: Option<(char, usize)> = None;
    for line in body.lines() {
        let opens = fence_of(line.trim_start());
        if let Some((mark, long)) = fence {
            if opens.is_some_and(|(one, length)| one == mark && length >= long) {
                fence = None;
            }
            continue;
        }
        if opens.is_some() {
            fence = opens;
            continue;
        }
        let mut rest = line;
        let mut ticks = 0;
        while let Some(at) = rest.find(['`', '@']) {
            let from = &rest[at..];
            if let Some(after) = from.strip_prefix('`') {
                ticks += 1;
                rest = after;
                continue;
            }
            match (ticks % 2 == 0).then(|| mentioned(from)).flatten() {
                Some((mention, length)) => {
                    found.push(mention);
                    rest = &from[length..];
                }
                None => rest = &from[1..],
            }
        }
    }
    found
}

/// The mention `text` begins with, and how long it is.
fn mentioned(text: &str) -> Option<(Mention, usize)> {
    let inside = text.strip_prefix("@[")?;
    let close = inside.find("](")?;
    let words = &inside[..close];
    if words.trim().is_empty() || words.contains(['[', ']', '\n']) {
        return None;
    }
    let after = &inside[close + 2..];
    let end = after.find(')')?;
    let url = &after[..end];
    let outside = url.starts_with("https://") || url.starts_with("http://");
    if !outside
        || url.contains(|one: char| one.is_whitespace() || "(\"<>".contains(one))
        || crate::sites::linked(url).is_empty()
    {
        return None;
    }
    let mention = Mention { url: url.to_string(), words: words.to_string() };
    Some((mention, 2 + close + 2 + end + 1))
}

/// The address of each embed of `body`, in the order they stand: a fenced block of the language `embed` whose first
/// line that says anything is an address outside, and nothing else.
pub fn embeds(body: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut fence: Option<(char, usize, bool)> = None;
    let mut first: Option<String> = None;
    for line in body.lines() {
        let trimmed = line.trim_start();
        let opens = fence_of(trimmed);
        if let Some((mark, long, embed)) = fence {
            if opens.is_some_and(|(one, length)| one == mark && length >= long)
                && trimmed.trim_start_matches(mark).trim().is_empty()
            {
                if let Some(url) = first.take().filter(|_| embed) {
                    found.push(url);
                }
                fence = None;
            } else if embed && first.is_none() && !trimmed.trim().is_empty() {
                let said = trimmed.trim();
                let outside = said.starts_with("https://") || said.starts_with("http://");
                first = Some(
                    if outside
                        && !said.contains(char::is_whitespace)
                        && !crate::sites::linked(said).is_empty()
                    {
                        said.to_string()
                    } else {
                        String::new()
                    },
                );
            }
            continue;
        }
        if let Some((mark, long)) = opens {
            let language = trimmed.trim_start_matches(mark).split_whitespace().next().unwrap_or_default();
            fence = Some((mark, long, language == "embed"));
            first = None;
        }
    }
    found.retain(|url| !url.is_empty());
    found
}

/// Every address of `body` the factory fetches what it says of itself for, once each, in the order they first stand:
/// its bookmarks, its mentions and its embeds.
pub fn fetched(body: &str) -> Vec<String> {
    let mut all: Vec<String> = held(body).into_iter().map(|one| one.url).collect();
    all.extend(mentions(body).into_iter().map(|one| one.url));
    all.extend(embeds(body));
    let mut seen = std::collections::HashSet::new();
    all.retain(|url| seen.insert(url.clone()));
    all
}
